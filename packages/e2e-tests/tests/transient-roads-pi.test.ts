/**
 * Three roads by which Pi left something of a listed tool with Eidnara, or said nothing of what it did not keep, each walked
 * by the real Pi with the built plugin and the real daemon. With no tool listed the same search finds the same text, which
 * shows that it sees it.
 */

import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { FLUSH_INTERVAL_MS } from "@eidnara/opencode/shared/logger";
import { filesWith } from "../src/files-with";
import { waitFor } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { PiScreen } from "../src/pi-runner/screen";
import {
    childEnv,
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { findToolResultText, scriptToolCalls } from "../src/scripted-tool-call";

const piPrereqs = detectPiPrereqs();
const rustPrereqs = detectRustModePrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

const PLANTED = "amber lantern folds seven quiet maps";
const NOT_KEPT = "Eidnara does not keep this to-do list";
const NO_ANSWER = "Eidnara did not say that it keeps this to-do list";

describe.skipIf(!prereqs.ok)("what a listed tool of Pi gave stays out of Eidnara's store", () => {
    let h: PiTestHarness | undefined;
    let env: PiIsolatedEnv | undefined;
    let stack: HermeticHostStack | undefined;
    let hostRoot: string | undefined;
    let dataDir = "";

    afterEach(async () => {
        await h?.dispose();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        if (hostRoot) removeFixtureRoot(hostRoot);
        h = env = stack = hostRoot = undefined;
    });

    /** Starts the daemon, and gives Pi's directories and how its user starts it with the tools `listed`. */
    async function prepare(listed: readonly string[]) {
        hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-roads-"))));
        dataDir = join(hostRoot, "data");
        mkdirSync(dataDir, { recursive: true });
        const shared = {
            retention: { transient_tools: listed },
            memory: { auto_capture: true },
        };
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            // It names no model, so what waits to be read for memory keeps its text in the queue.
            daemonConfig: { ...shared, source_capture: { enabled: true } },
        });
        env = createPiIsolatedEnv();
        await awaitStore(stack, env.workdir);
        if (PI_CLI === null) throw new Error("Pi is not installed");
        return {
            env,
            // Started as its user starts it, since a flag of the runner's turns Pi's own extensions off, scripts among them.
            command: PI_CLI,
            // Pi saves long outputs there, and the directory goes with the test.
            extraEnv: { TMPDIR: env.baseDir, EIDNARA_LOG_LEVEL: "debug" },
            piSettingsExtra: { defaultTools: ["+codemode"] },
            eidnaraConfig: {
                ...shared,
                history_summarizer: { model: "fixture/deterministic" },
                host: { connection_file: stack.connectionFile },
            },
        };
    }

    async function open(listed: readonly string[]): Promise<{ pi: PiTestHarness; work: string }> {
        const options = await prepare(listed);
        h = await PiTestHarness.create(options);
        return { pi: h, work: options.env.workdir };
    }

    /** Whether a file below Eidnara's data directory holds `PLANTED`. The plugin's log never does, or another line of `text`. */
    async function isPlantedKept(baseDir: string, line = PLANTED): Promise<boolean> {
        await Bun.sleep(2 * FLUSH_INTERVAL_MS);
        const log = readFileSync(join(baseDir, "eidnara.log"), "utf8");
        expect(log).toContain("fact configuration");
        expect(log).not.toContain(PLANTED);
        // The log cuts a long text, so what stands deep in one is not seen by itself.
        expect(log).not.toContain(line);
        return filesWith(managedSubtreePath(dataDir), PLANTED).length > 0;
    }

    it.each([
        { listed: ["bash"] },
        { listed: [] },
    ])("a read of the file that bash gave a script: $listed", async ({ listed }) => {
        const { pi, work } = await open(listed);
        // More than the 1 MiB of a command's output that a script gets, and more than the 40,000 characters that it can print.
        const lines = Array.from(
            { length: 60_000 },
            (_, at) => `made line ${at + 1} of the long output`,
        );
        lines[30_000] = PLANTED;
        writeFileSync(join(work, "made.txt"), lines.join("\n"));
        const printed = await runScriptedPiToolCall(pi, "codemode", {
            code: 'return await tools.bash({ command: "cat made.txt" });',
        });
        expect(printed).not.toContain(PLANTED);
        const written = /"full_output_path":("(?:[^"\\]|\\.)+")/.exec(printed)?.[1];
        expect(written, printed.slice(-500)).toBeString();
        const saved = JSON.parse(written ?? "");
        const read = await runScriptedPiToolCall(pi, "read", {
            path: saved,
            offset: 29_995,
            limit: 12,
        });
        expect(read).toContain(PLANTED);
        await pi.sendPrompt("close the session");
        await pi.sendPrompt("close it again");
        await stack?.settledSourceCapture();
        const closed = filesWith(managedSubtreePath(dataDir), "close the session");
        expect(closed.length).toBeGreaterThan(0);
        expect(await isPlantedKept(pi.env.baseDir)).toBe(listed.length === 0);
    }, 600_000);

    it.each([
        { listed: ["read"] },
        { listed: [] },
    ])("a file of 200 KiB that is given at the terminal: $listed", async ({ listed }) => {
        const options = await prepare(listed);
        const { workdir, baseDir } = options.env;
        const filler = "a made up line of the notes that says nothing at all\n";
        // Behind the first 80 KiB, which the daemon reads as the file's by its opening.
        const notes = `${filler.repeat(2_300)}We always ${PLANTED}.\n${filler.repeat(1_500)}`;
        writeFileSync(join(workdir, "notes.md"), notes);
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        mock.setDefault({ text: "Counted them.", usage: { input_tokens: 100, output_tokens: 10 } });
        writeConfigs(options.env, { ...options, mockProviderURL: baseURL });
        const typed = ["@notes.md", "Count the coins."];
        const screen = new PiScreen(
            options.command,
            workdir,
            childEnv(options.env, options),
            typed,
        );
        try {
            await screen.until("Counted them.");
            // The model has the file and what was typed behind it in one message.
            const sent = mock.requests().flatMap(({ body }) => body.messages ?? []);
            const texts = sent.map((message) => JSON.stringify(message));
            const isWhole = (text: string) =>
                text.includes(PLANTED) && text.includes("</file>\\nCount the coins.");
            expect(texts.filter(isWhole).length).toBeGreaterThan(0);
            // What was typed behind the file is read for memory in each case.
            const queued = await waitFor(
                "the part with the typed words in the queue",
                () => {
                    const jobs = captureJobs(dataDir).filter((job) => job.role === "user");
                    const isLast = jobs.at(-1)?.text.endsWith("\n</file>\nCount the coins.");
                    return isLast ? jobs : undefined;
                },
                30_000,
                () => screen.text().slice(-1_000),
            );
            expect(queued.some((job) => job.text.includes(filler))).toBe(listed.length === 0);
            expect(await isPlantedKept(baseDir, filler.trim())).toBe(listed.length === 0);
        } finally {
            await screen.close();
            await mock.stop();
        }
    }, 600_000);

    it.each([
        { listed: ["bash"] },
        { listed: [] },
    ])("a to-do list in the answer to a listed tool, and one in a later turn: $listed", async ({
        listed,
    }) => {
        const { pi } = await open(listed);
        const todos = [{ content: "Count the coins", status: "in_progress", priority: "high" }];
        const isToldOf = async (prompt: string, calls: Parameters<typeof scriptToolCalls>[1]) => {
            for (const attempt of [1, 2, 3]) {
                const asked = calls.map((call) => ({ ...call, id: `${call.id}_${attempt}` }));
                scriptToolCalls(pi.mock, asked);
                await pi.sendPrompt(prompt);
                const result = findToolResultText(pi, asked.at(-1)?.id ?? "");
                expect(result).toContain("Count the coins");
                // A busy daemon can answer too late, which the result says in other words.
                if (!result?.includes(NO_ANSWER)) return result?.includes(NOT_KEPT);
            }
            throw new Error("the daemon gave no answer in time");
        };
        const writes = (id: string) => ({ id, name: "todowrite", input: { todos } });
        const runs = { id: "toolu_run", name: "bash", input: { command: "echo made" } };
        expect(await isToldOf("Count them.", [runs, writes("toolu_at_once")])).toBe(
            listed.length > 0,
        );
        expect(await isToldOf("Write the list.", [writes("toolu_later")])).toBe(false);
    }, 600_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi prerequisites of the three roads", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
