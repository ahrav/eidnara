/**
 * Three roads by which Pi left something of a listed tool with Eidnara, or said nothing of what it did not keep, each walked
 * by the real Pi with the built plugin and the real daemon. With no tool listed the same search finds the same text, which
 * shows that it sees it.
 */

import { afterEach, describe, expect, it } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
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

/** The files below `root` whose bytes hold `text`. The daemon is at work there, so a file can go between the listing and its read. */
function filesWith(root: string, text: string): string[] {
    for (let left = 5; ; left--) {
        try {
            const files = readdirSync(root, { recursive: true, withFileTypes: true });
            return files
                .filter((entry) => entry.isFile())
                .map((entry) => join(entry.parentPath, entry.name))
                .filter((path) => readFileSync(path).includes(text));
        } catch (error) {
            if ((error as NodeJS.ErrnoException).code !== "ENOENT" || left === 0) throw error;
        }
    }
}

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

    async function open(listed: readonly string[]): Promise<{ pi: PiTestHarness; work: string }> {
        hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-roads-"))));
        dataDir = join(hostRoot, "data");
        mkdirSync(dataDir, { recursive: true });
        const shared = {
            history_summarizer: { model: "fixture/deterministic" },
            retention: { transient_tools: listed },
            memory: { auto_capture: true },
        };
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: {
                ...shared,
                history_summarizer: { module_model: "fixture/deterministic" },
                source_capture: { enabled: true },
            },
        });
        env = createPiIsolatedEnv();
        await awaitStore(stack, env.workdir);
        h = await PiTestHarness.create({
            env,
            // Started as its user starts it, since a flag of the runner's turns Pi's own extensions off, scripts among them.
            ...(PI_CLI ? { command: PI_CLI } : {}),
            // Pi saves long outputs there, and the directory goes with the test.
            extraEnv: { TMPDIR: env.baseDir },
            piSettingsExtra: { defaultTools: ["+codemode"] },
            eidnaraConfig: { ...shared, host: { connection_file: stack.connectionFile } },
        });
        return { pi: h, work: env.workdir };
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
        const saved = /"full_output_path":"([^"]+)"/.exec(printed)?.[1];
        expect(saved, printed.slice(-500)).toBeString();
        const read = await runScriptedPiToolCall(pi, "read", {
            path: saved,
            offset: 29_995,
            limit: 12,
        });
        expect(read).toContain(PLANTED);
        await pi.sendPrompt("close the session");
        await pi.sendPrompt("close it again");
        await stack?.settledSourceCapture();
        const root = managedSubtreePath(dataDir);
        expect(filesWith(root, "close the session").length).toBeGreaterThan(0);
        expect(filesWith(root, PLANTED).length > 0).toBe(listed.length === 0);
    }, 600_000);

    it.each([
        { listed: ["read"] },
        { listed: [] },
    ])("a file of 200 KiB that was given with a message: $listed", async ({ listed }) => {
        const { pi } = await open(listed);
        const filler = "a made up line of the notes that says nothing at all\n";
        const ahead = filler.repeat(Math.ceil(120_000 / filler.length));
        const text = `<file name="/w/notes.md">\n${ahead}We always ${PLANTED}.\n${filler.repeat(1_500)}\n</file>\nCount the coins.`;
        await pi.sendPrompt(text);
        const queued = captureJobs(dataDir).filter((job) => job.role === "user");
        // What was typed behind the file is read for memory in each case.
        expect(queued.at(-1)?.text).toEndWith("\n</file>\nCount the coins.");
        const isQueued = queued.some((job) => job.text.includes("a made up line"));
        expect(isQueued).toBe(listed.length === 0);
        const found = filesWith(managedSubtreePath(dataDir), PLANTED);
        expect(found.length > 0).toBe(listed.length === 0);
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
            scriptToolCalls(pi.mock, calls);
            await pi.sendPrompt(prompt);
            const result = findToolResultText(pi, calls.at(-1)?.id ?? "");
            expect(result).toContain("Count the coins");
            return result?.includes(NOT_KEPT);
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
