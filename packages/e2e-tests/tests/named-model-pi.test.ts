/**
 * `/eidnara-aug` in Pi sends what the user types to the models that `context_researcher` names. Pi takes an id that it does
 * not have for a pattern, and `anthropic/claude-opus` for a later Opus. Over the installed Pi, its own list of models and a
 * scripted provider: the model near such a name gets no request, the next one of the list answers, and the user is told.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { requireShortRoot } from "../src/rust-runner/data-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const active = rustPrereqs.ok && detectPiPrereqs().ok;
const usage = { input_tokens: 10, output_tokens: 5 };
const NEAR = "anthropic/claude-opus";
const LISTED = "claude-haiku-4-5";

describe.skipIf(!active)("the researcher of Pi and a name that Pi does not have", () => {
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let pi: PiTestHarness | undefined;

    beforeAll(async () => {
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-named-model-pi-"));
        requireShortRoot(dataDir);
        host = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
        });
        pi = await PiTestHarness.create({
            mockDefault: { text: "Done.", usage },
            eidnaraConfig: {
                host: { connection_file: host.connectionFile },
                // Two children start one behind the other, and a busy machine takes long over each. The test has the limit.
                context_researcher: {
                    model: NEAR,
                    fallback_models: [`anthropic/${LISTED}`],
                    timeout_ms: 0,
                },
            },
        });
    }, 300_000);

    afterAll(async () => {
        await pi?.dispose();
        await host?.stop();
        if (dataDir) rmSync(dataDir, { recursive: true, force: true });
    });

    it("asks the listed model alone, and names the other one", async () => {
        if (!pi) throw new Error("nothing was started");
        const asked: unknown[] = [];
        pi.mock.addMatcher((body) => {
            if (!JSON.stringify(body.system).includes("You are ContextResearcher")) return null;
            asked.push(body.model);
            const input = { query: "prefix" };
            return asked.length === 1
                ? {
                      content: [{ type: "tool_use", id: "toolu_1", name: "eidnara_search", input }],
                      stop_reason: "tool_use",
                      usage,
                  }
                : { text: "No relevant memories found.", usage };
        });
        const told: unknown[] = [];
        pi.onEvent((event) => {
            if (String(event.message).startsWith("/eidnara-aug:")) told.push(event.message);
        });

        await pi.sendPrompt("/eidnara-aug Which prefix do temporary files take here?", {
            timeoutMs: 280_000,
        });

        expect(asked).toEqual([LISTED, LISTED]);
        // A refused answer of the listed model would have a notice of its own.
        expect(told).toEqual([
            `/eidnara-aug: Pi took another model in place of ${NEAR}, and it was not asked. Check the name in context_researcher in your settings.`,
        ]);
        // The store holds no memory, so the prompt goes out alone.
        const sent = JSON.stringify(pi.mock.requests().at(-1)?.body.messages);
        expect(sent).toContain("Which prefix do temporary files take here?");
        expect(sent).not.toContain("context_researcher-augmentation");
    }, 300_000);
});
