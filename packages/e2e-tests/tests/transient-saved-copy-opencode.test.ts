/**
 * OpenCode 1.19.6 shortens a large result, saves the whole to a file and names that file in the result. What the agent
 * reads from the file is the result of another tool. With the first tool in `retention.transient_tools`, no file below
 * Eidnara's data directory holds a line that the agent read there. With no tool listed one does, which also shows that the
 * search sees it, and so does one where the list names another tool alone: a rule by the directory of the saved files, or
 * for each later read, keeps nothing there.
 */

import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { closeSession } from "../src/corpus-sessions/opencode-mix";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const PLANTED = "amber lantern folds seven quiet maps";
const LINES = 6_000;
const PLANTED_AT = LINES / 2;

type Part = { tool?: string; state?: { metadata?: { outputPath?: string } } };

/**
 * The files below `root` whose bytes hold `text`. The daemon is at work there, so a file can go or get another name
 * between the listing and its read. Then all are listed again, since it can hold the text under the new name.
 */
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

describe.skipIf(!rustPrereqs.ok)("a read of the file to which OpenCode saved a result", () => {
    it.each([
        { listed: ["bash"] },
        { listed: ["glob"] },
        { listed: [] },
    ])("leaves its text in a file of Eidnara's only where the list does not name the tool: $listed", async ({
        listed,
    }) => {
        const config = {
            history_summarizer: { module_model: "fixture/deterministic" },
            memory: { auto_capture: false },
            source_capture: { enabled: true },
            retention: { transient_tools: listed },
        };
        // Ahead of the harness, so that a failed build leaves no process and no directory of it.
        const fixtureBin = await buildDirectHostFixture();
        const h = await RustTestHarness.createWithHost(
            {
                // A summarizer model turns the folds on, and a pass then stores a row for each block that it serves.
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    retention: config.retention,
                },
            },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin,
                    daemonConfig: config,
                }),
        );
        try {
            const lines = Array.from({ length: LINES }, (_, at) => `made line ${at + 1}`);
            lines[PLANTED_AT - 1] = PLANTED;
            writeFileSync(join(h.env.workdir, "made.txt"), lines.join("\n"));
            const sessionId = await h.createSession();
            const shortened = await runScriptedToolCall(h, sessionId, {
                tool: "bash",
                input: { command: "cat made.txt", description: "Print the file" },
                prompt: "Print it.",
            });
            expect(shortened.resultText).not.toContain(PLANTED);
            const messages = (await h.listMessages(sessionId)) as { parts?: Part[] }[];
            const parts = messages.flatMap((message) => message.parts ?? []);
            const saved = parts.find((part) => part.tool === "bash")?.state?.metadata?.outputPath;
            expect(saved, JSON.stringify(parts)).toBeString();

            const read = await runScriptedToolCall(h, sessionId, {
                tool: "read",
                input: { filePath: saved, offset: PLANTED_AT - 5, limit: 10 },
                prompt: "Read the middle of it.",
            });
            expect(read.resultText).toContain(PLANTED);
            // The pass that brings the read can find the job of the one ahead of it still at work.
            await closeSession(h, sessionId);
            await h.host.settledSourceCapture();
            const placesOf = (text: string) => {
                const files = filesWith(managedSubtreePath(h.env.dataDir), text);
                const isIn = (place: string) => files.some((file) => file.includes(place));
                return { files, row: isIn("/store.db"), source: isIn("/artifacts/objects/") };
            };
            // The turn behind the read is stored and captured, so its pass, which offers the read too, was.
            expect(placesOf("close the session")).toMatchObject({ row: true, source: true });
            const isKept = !(listed as readonly string[]).includes("bash");
            const planted = placesOf(PLANTED);
            expect(planted).toMatchObject({ row: isKept, source: isKept });
            expect(planted.files.length > 0, planted.files.join("\n")).toBe(isKept);
        } finally {
            await h.dispose();
        }
    }, 600_000);
});
