/**
 * OpenCode 1.19.6 shortens a large result, saves the whole to a file and names that file in the result. What the agent
 * reads from the file is the result of another tool, and a subagent that is handed the path reads it in a session that holds
 * no result which named it. With the first tool in `retention.transient_tools`, no file below Eidnara's data directory holds
 * a line that either read there. With no tool listed one does, which also shows that the search sees it, and so does one that
 * the agent read where the list names another tool alone: a rule by the directory of the saved files, or for each later read,
 * keeps nothing there. Of a subagent's read nothing tells whose result the file holds, so any list withholds it.
 */

import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { closeSession } from "../src/corpus-sessions/opencode-mix";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    findToolResultText,
    publishedToolName,
    runScriptedToolCall,
    DEFAULT_SCRIPTED_TOOL_USAGE as usage,
} from "../src/scripted-tool-call";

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
        { reader: "the agent", listed: ["bash"], isKept: false },
        { reader: "the agent", listed: ["glob"], isKept: true },
        { reader: "the agent", listed: [], isKept: true },
        { reader: "a subagent", listed: ["bash"], isKept: false },
        { reader: "a subagent", listed: ["glob"], isKept: false },
        { reader: "a subagent", listed: [], isKept: true },
    ])("leaves its text in a file of Eidnara's only where nothing withholds it: $reader, $listed", async ({
        reader,
        isKept,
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

            const input = { filePath: saved, offset: PLANTED_AT - 5, limit: 10 };
            const prompt = "Read the middle of it.";
            if (reader === "the agent") {
                const read = await runScriptedToolCall(h, sessionId, {
                    tool: "read",
                    input,
                    prompt,
                });
                expect(read.resultText).toContain(PLANTED);
            } else {
                h.resetMock();
                const isHanded = { task: false, read: false };
                const handed = {
                    description: "Read a file",
                    prompt: `Read ${saved}`,
                    subagent_type: "general",
                };
                h.mock.addMatcher((body) => {
                    const text = JSON.stringify(body.messages);
                    const tool = text.includes(prompt) ? "task" : "read";
                    const name = publishedToolName(body, tool);
                    if (tool === "read" && text.includes(PLANTED)) {
                        return { text: `It says: ${PLANTED}`, usage };
                    }
                    if (!name || isHanded[tool]) return null;
                    isHanded[tool] = true;
                    const call = {
                        id: `toolu_${tool}`,
                        name,
                        input: tool === "task" ? handed : input,
                    };
                    return {
                        content: [{ type: "tool_use", ...call }],
                        stop_reason: "tool_use" as const,
                        usage,
                    };
                });
                h.mock.setDefault({ text: "I had it read.", usage });
                await h.sendPrompt(sessionId, prompt);
                expect(isHanded).toEqual({ task: true, read: true });
                // The parent is given the report, and the child's session stored a pass.
                expect(findToolResultText(h, "toolu_task")).toContain(PLANTED);
                await h.host.settledSourceCapture();
                const stored = filesWith(managedSubtreePath(h.env.dataDir), handed.prompt);
                expect(stored.some((file) => file.includes("/store.db"))).toBeTrue();
            }
            // The pass that brings the read can find the job of the one ahead of it still at work.
            await closeSession(h, sessionId);
            await h.host.settledSourceCapture();
            const placesOf = (text: string) => {
                const files = filesWith(managedSubtreePath(h.env.dataDir), text);
                const isIn = (place: string) => files.some((file) => file.includes(place));
                return { files, row: isIn("/store.db"), source: isIn("/artifacts/objects/") };
            };
            // The turn behind the read is stored and captured, so its pass, which offers what this session read or was told, was.
            expect(placesOf("close the session")).toMatchObject({ row: true, source: true });
            const planted = placesOf(PLANTED);
            expect(planted).toMatchObject({ row: isKept, source: isKept });
            expect(planted.files.length > 0, planted.files.join("\n")).toBe(isKept);
            // No report repeats this line of the read, so it stands only where the reader's own session stored it.
            expect(placesOf(`made line ${PLANTED_AT - 1}`).row).toBe(isKept);
        } finally {
            await h.dispose();
        }
    }, 600_000);
});
