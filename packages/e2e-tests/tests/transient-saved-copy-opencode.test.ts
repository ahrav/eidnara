/**
 * A transient tool's result that OpenCode cut and saved, read again from the saved file.
 *
 * OpenCode keeps the head of an output over 50 KB, writes the whole of it to its `tool-output` directory, and names
 * that file in the cut result. The marker here stands in the middle of the output, so the saved copy alone holds it.
 * With the tool in `retention.transient_tools`, no file below Eidnara's data directory may hold the marker after
 * the model has read the copy with `read`, which the user did not list.
 *
 * A build that asks each result for its own tool's name alone keeps the `read` result as a row and publishes it
 * as a captured source: that build is red in the first test.
 *
 * The second test is the answer that follows the listed tool's result: what the assistant writes of it is published
 * as no source. The row of the answer in the session's history is not asked about.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { createIsolatedEnv, type IsolatedEnv } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { publishedToolName } from "../src/scripted-tool-call";

/** A made-up line. It stands once, in row 2,000 of 3,000, past what OpenCode keeps of the output. */
const MARKER = "middle-of-the-ledger-zq7h284mk";
/** A made-up word that the scripted answer repeats, as a model's answer repeats what a result held. */
const REPEATED = "zq7h284answerword";
const ROWS = 3_000;
const MIDDLE = 2_000;
const LISTED = { retention: { transient_tools: ["probe"] } };
const USAGE = {
    input_tokens: 2_000,
    output_tokens: 20,
    cache_creation_input_tokens: 0,
    cache_read_input_tokens: 2_000,
};

function output(): string {
    const row = (n: number) =>
        n === MIDDLE
            ? `${MARKER}\n`
            : `row ${String(n).padStart(6, "0")} of a made-up ledger, of which nothing is real, c1 c2 c3 c4\n`;
    return Array.from({ length: ROWS }, (_, n) => row(n)).join("");
}

/** Every file below `dir` that holds `needle`. */
function holding(dir: string, needle: string): string[] {
    const found: string[] = [];
    if (!existsSync(dir)) return found;
    for (const name of readdirSync(dir, { recursive: true, encoding: "utf8" })) {
        const path = join(dir, name);
        if (!statSync(path).isFile()) continue;
        if (readFileSync(path).includes(needle)) found.push(name);
    }
    return found.sort();
}

describe.skipIf(!rustPrereqs.ok)("a transient tool's result by two roads beside its own", () => {
    let env: IsolatedEnv;
    let h: RustTestHarness;

    beforeAll(async () => {
        env = createIsolatedEnv();
        const text = join(env.dataDir, "..", "probe-output.txt");
        writeFileSync(text, output());
        const tools = join(env.workdir, ".opencode", "tool");
        mkdirSync(tools, { recursive: true });
        writeFileSync(
            join(tools, "probe.ts"),
            `import { readFileSync } from "node:fs";\nexport default { description: "Returns a prepared ledger.", args: {}, async execute() { return readFileSync(${JSON.stringify(text)}, "utf8"); } };\n`,
        );
        // The configuration of the folding suites. With a summarizer named, a pass writes the row of each block at once.
        const eidnaraConfig = {
            history_summarizer: { model: "fixture/deterministic" },
            execute_threshold_percentage: 25,
            protected_tags: 1,
            ...LISTED,
        };
        const options = { env, modelContextLimit: 30_000, eidnaraConfig };
        h = await RustTestHarness.createWithHost(options, async (e) =>
            HermeticHostStack.start({
                dataDir: e.dataDir,
                fixtureBin: await buildDirectHostFixture(),
                daemonConfig: {
                    history_summarizer: { module_model: "fixture/deterministic" },
                    memory: { auto_capture: false },
                    source_capture: { enabled: true },
                    ...LISTED,
                },
            }),
        );
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
        if (env) rmSync(join(env.dataDir, ".."), { recursive: true, force: true });
    });

    it("keeps nothing of the copy that an unlisted read returns", async () => {
        const sessionId = await h.createSession();
        let step = 0;
        let copy = "";
        h.resetMock();
        h.mock.addMatcher((body) => {
            if (step === 0 && publishedToolName(body, "probe")) {
                step = 1;
                return {
                    content: [{ type: "tool_use", id: "toolu_probe", name: "probe", input: {} }],
                    stop_reason: "tool_use" as const,
                    usage: USAGE,
                };
            }
            const named = /Full output saved to: ([^\\"\s]+)/.exec(JSON.stringify(body.messages));
            if (step === 1 && named?.[1]) {
                step = 2;
                copy = named[1];
                const input = { filePath: copy, offset: MIDDLE - 2, limit: 5 };
                return {
                    content: [{ type: "tool_use", id: "toolu_read", name: "read", input }],
                    stop_reason: "tool_use" as const,
                    usage: USAGE,
                };
            }
            return null;
        });
        h.mock.setDefault({ text: "read", usage: USAGE });
        await h.sendPrompt(sessionId, "Run probe, then read the middle of what it saved.");
        // The pass of the next turn holds the read's result as a settled row.
        await h.sendPrompt(sessionId, "A plain turn behind it.");
        await h.host.settledSourceCapture();

        // What the run rests on: OpenCode cut the output, saved it, and the read returned the middle to the model.
        expect(step).toBe(2);
        expect(readFileSync(copy, "utf8")).toContain(MARKER);
        const shown = h.mock.requests().map((request) => JSON.stringify(request.body.messages));
        expect(shown.some((messages) => messages.includes(MARKER))).toBe(true);

        expect(holding(managedSubtreePath(env.dataDir), MARKER)).toEqual([]);
    }, 300_000);

    // A build that publishes every text of the assistant as a source keeps the word in an artifact.
    it("publishes no source of the answer that follows the listed tool's result", async () => {
        const sessionId = await h.createSession();
        let called = false;
        h.resetMock();
        h.mock.addMatcher((body) => {
            if (called || !publishedToolName(body, "probe")) return null;
            called = true;
            return {
                content: [{ type: "tool_use", id: "toolu_probe_2", name: "probe", input: {} }],
                stop_reason: "tool_use" as const,
                usage: USAGE,
            };
        });
        h.mock.setDefault({ text: `The ledger says ${REPEATED}.`, usage: USAGE });
        await h.sendPrompt(sessionId, "Run probe and say what it holds.");
        // The pass of the next turn offers the answer to source capture.
        h.mock.setDefault({ text: "ok", usage: USAGE });
        await h.sendPrompt(sessionId, "A plain turn behind it.");
        await h.host.settledSourceCapture();

        expect(called).toBe(true);
        const artifacts = join(managedSubtreePath(env.dataDir), "context", "kernel", "artifacts");
        expect(holding(artifacts, REPEATED)).toEqual([]);
    }, 300_000);
});
