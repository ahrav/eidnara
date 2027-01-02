/**
 * With a tool in `retention.transient_tools`, the first answer to its result is withheld, and a to-do list in that answer
 * with it: no later pass brings the list behind a summary. The agent reads so in the result of OpenCode's own to-do tool,
 * and nothing of it where it writes the list in a later turn or where the list names no tool.
 */

import { describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { findToolResultText, scriptToolCalls } from "../src/scripted-tool-call";

const NOT_KEPT = "Eidnara does not keep this to-do list";
const NO_ANSWER = "Eidnara did not say that it keeps this to-do list";
const LIST = { todos: [{ content: "Count the coins", status: "in_progress", priority: "high" }] };

describe.skipIf(!rustPrereqs.ok)("a to-do list in the answer to a listed tool in OpenCode", () => {
    it.each([
        { listed: ["bash"] },
        { listed: [] },
    ])("is said not to be kept where the list names the tool: $listed", async ({ listed }) => {
        const shared = { retention: { transient_tools: listed } };
        const fixtureBin = await buildDirectHostFixture();
        const h = await RustTestHarness.createWithHost(
            {
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    ...shared,
                },
            },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin,
                    daemonConfig: {
                        history_summarizer: { module_model: "fixture/deterministic" },
                        ...shared,
                    },
                }),
        );
        try {
            const sessionId = await h.createSession();
            const isToldOf = async (
                prompt: string,
                calls: Parameters<typeof scriptToolCalls>[1],
            ) => {
                for (const attempt of [1, 2, 3]) {
                    const asked = calls.map((call) => ({ ...call, id: `${call.id}_${attempt}` }));
                    scriptToolCalls(h.mock, asked);
                    await h.sendPrompt(sessionId, prompt);
                    const result = findToolResultText(h, asked.at(-1)?.id ?? "");
                    expect(result).toContain("Count the coins");
                    // A busy daemon can answer too late, which the result says in other words.
                    if (!result?.includes(NO_ANSWER)) return result?.includes(NOT_KEPT);
                }
                throw new Error("the daemon gave no answer in time");
            };
            const writes = (id: string) => ({ id, name: "todowrite", input: LIST });
            const runs = {
                id: "toolu_run",
                name: "bash",
                input: { command: "echo made", description: "Print a word" },
            };
            expect(await isToldOf("Count them.", [runs, writes("toolu_at_once")])).toBe(
                listed.length > 0,
            );
            expect(await isToldOf("Write the list.", [writes("toolu_later")])).toBe(false);
        } finally {
            await h.dispose();
        }
    }, 600_000);
});
