/**
 * Outside seat h383 (use, usability): what the agent's reads say of whom a memory is kept for, in a real OpenCode
 * session whose user file names a person. It stands on the seat's own branch and belongs to no pull request.
 *
 * The README has two kinds for what `eidnara_memory` writes: "kept for search or, in a session that names you, for you
 * alone, and its answer says which". The answer to the write says which. Here the agent of a session under
 * `principal` alice writes one note of each kind, and the agent of a second session reads them with `eidnara_search`
 * and with `get`: the expectation is that a read does not call the person's own note "kept for search", and that each
 * read tells the two kinds apart.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

const OWN = "Alice wants the bandicoot report on Fridays.";
const SHARED = "The bandicoot report goes to the whole team on Fridays.";

describe.skipIf(!prereqs.ok)(
    "whom a memory is kept for, as the agent's reads say it in OpenCode",
    () => {
        let h: RustTestHarness<HermeticHostStack>;

        /** One call of a tool by the scripted model in a session of its own; the tool's answer. */
        async function called(tool: string, input: Record<string, unknown>): Promise<string> {
            const { resultText } = await runScriptedToolCall(h, await h.createSession(), {
                tool,
                input,
                prompt: "Use the tool.",
            });
            h.resetMock();
            return resultText;
        }

        beforeAll(async () => {
            h = await RustTestHarness.createWithHost(
                {
                    mockDefault: { text: "Done." },
                    eidnaraConfig: {
                        principal: "alice",
                        history_summarizer: { model: "fixture/deterministic" },
                    },
                },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        startTimeoutMs: 120_000,
                    }),
            );
        }, 600_000);

        afterAll(async () => {
            await h?.dispose();
        });

        it("a search's line and a get tell a note of the person's own from one of the project's", async () => {
            const create = { action: "create", category: "PROJECT_RULES" };
            const own = await called("eidnara_memory", { ...create, content: OWN });
            expect(own).toContain('"note":"Kept for alice alone');
            const shared = await called("eidnara_memory", {
                ...create,
                content: SHARED,
                forProject: true,
            });
            expect(shared).toContain('"note":"Kept for the project and stored for search');
            const idOf = (answer: string) =>
                /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1] ?? "";
            const [ownId, sharedId] = [idOf(own), idOf(shared)];
            expect([ownId, sharedId]).not.toContain("");

            const found = await called("eidnara_search", { query: "bandicoot report" });
            /** The line of the result that names `id`, which holds what the search says of the row. */
            const lineOf = (id: string) =>
                found.split("\n").find((line) => line.includes(`id=${id}`));
            expect(lineOf(sharedId)).toContain("(kept for search;");
            // The README's other kind: "for you alone".
            expect(lineOf(ownId)).not.toContain("(kept for search;");

            const got = await called("eidnara_memory", {
                action: "get",
                objectIds: [ownId, sharedId],
            });
            const read = JSON.parse(got.slice(got.indexOf("{"))) as {
                memories: Record<string, unknown>[];
            };
            const viewOf = (id: string) => {
                const {
                    objectId: _id,
                    content: _text,
                    ...rest
                } = read.memories.find(({ objectId }) => objectId === id) ?? {};
                return JSON.stringify(rest);
            };
            // Apart from the id and the text, the two views differ in what says whom the memory is kept for.
            expect(viewOf(ownId)).not.toBe(viewOf(sharedId));
        }, 300_000);
    },
);
