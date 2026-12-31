/**
 * Outside seat h463 (explore, fields): an explicit create that is said again, in the two real harnesses, on one daemon
 * and one project. It stands on the seat's own branch and belongs to no pull request.
 *
 * The agent of a real OpenCode session writes a rule with `eidnara_memory`. The same create, with the same words, is
 * then sent as a new tool call by that session's agent, by the agent of a second OpenCode session and by the agent of
 * a real Pi that works in the same directory. One memory is meant. The memory tool's calls are the scripted model's.
 *
 * At the default branch's `execute.ts` each of the three stores a memory of its own, since a write is known by its
 * tool call alone; the prints say what each harness answered and what the kernel store holds.
 */

import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    publishedToolName,
    runScriptedToolCall,
} from "../src/scripted-tool-call";

const active = RustTestHarness.detectPrereqs().ok && detectPiPrereqs().ok;

/** A made-up word that no other text of the store holds. */
const WORD = "quillonberry";
const RULE = {
    action: "create",
    category: "PROJECT_RULES",
    content: `Run the ${WORD} check before every release.`,
    reason: "the user asked the agent to remember it",
};

const idOf = (answer: string) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1];
const outcomeOf = (answer: string) => /"outcome":"([^"]+)"/.exec(answer)?.[1];

describe.skipIf(!active)(
    "an explicit create said again, in OpenCode and in Pi, one project",
    () => {
        let h: RustTestHarness<HermeticHostStack>;
        let pi: PiTestHarness;
        let piBase: string;

        /** `all|live` rows of the kernel store's decisions whose text holds `word`. */
        function rows(word: string): string {
            const store = new Database(
                join(h.env.dataDir, "eidnara/context/kernel/kernel.sqlite"),
                {
                    readonly: true,
                },
            );
            try {
                const row = store
                    .query(
                        "select count(*) as n, coalesce(sum(invalidated_commit_seq is null),0) as live from decisions where cast(decision_payload as text) like ?",
                    )
                    .get(`%${word}%`) as { n: number; live: number };
                return `${row.n}|${row.live}`;
            } finally {
                store.close();
            }
        }

        /** One call of a tool by the scripted model in the OpenCode session `sessionId`; the tool's answer. */
        async function openCodeCalls(
            sessionId: string,
            tool: string,
            input: Record<string, unknown>,
        ): Promise<string> {
            const { resultText } = await runScriptedToolCall(h, sessionId, {
                tool,
                input,
                prompt: "Remember that.",
            });
            h.resetMock();
            return resultText;
        }

        /** One Pi turn in which the scripted model calls `eidnara_memory` once with `input` under `callId`; the tool's answer as Pi's events of the turn give it. */
        async function piCalls(callId: string, input: Record<string, unknown>): Promise<string> {
            let published = false;
            pi.mock.reset();
            pi.mock.addMatcher((body) => {
                if (published) return null;
                const name = publishedToolName(body, "eidnara_memory");
                if (!name) return null;
                published = true;
                return {
                    content: [{ type: "tool_use", id: callId, name, input }],
                    stop_reason: "tool_use" as const,
                    usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                };
            });
            pi.mock.setDefault({
                text: "scripted tool follow-up",
                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
            });
            const run = await pi.sendPrompt("Remember that.");
            const ends = (run.events as Record<string, unknown>[]).filter(
                (event) => event.type === "tool_execution_end",
            );
            return ends
                .map((event) => {
                    const result = event.result as { content?: { text?: string }[] } | undefined;
                    return result?.content?.map((part) => part.text ?? "").join("") ?? "";
                })
                .join("\n");
        }

        beforeAll(async () => {
            h = await RustTestHarness.createWithHost(
                {
                    mockDefault: { text: "Done." },
                    eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" } },
                },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        startTimeoutMs: 120_000,
                    }),
            );
            // Pi's own home and configuration, and OpenCode's directory as the directory it works in.
            const own = createPiIsolatedEnv();
            noteFixtureRoot(own.baseDir);
            piBase = own.baseDir;
            pi = await PiTestHarness.create({
                env: { ...own, workdir: h.env.workdir },
                eidnaraConfig: { host: { connection_file: h.host.connectionFile } },
            });
        }, 600_000);

        afterAll(async () => {
            await pi?.dispose();
            await h?.dispose();
            if (piBase) removeFixtureRoot(piBase);
        });

        it("is stored once, whichever agent says it again, and each is told the memory that stands", async () => {
            const session = await h.createSession();
            const first = await openCodeCalls(session, "eidnara_memory", RULE);
            console.log(`H463 OpenCode, first call: ${first}`);
            expect(outcomeOf(first)).toBe("applied");
            const written = idOf(first);

            const again = await openCodeCalls(session, "eidnara_memory", RULE);
            console.log(`H463 OpenCode, the same session, a new tool call: ${again}`);
            const other = await openCodeCalls(await h.createSession(), "eidnara_memory", RULE);
            console.log(`H463 OpenCode, a second session: ${other}`);
            const fromPi = await piCalls("toolu_h463_said_again", RULE);
            console.log(`H463 Pi, the same directory: ${fromPi}`);
            console.log(
                `H463 rows of the kernel store that hold the word (all|live): ${rows(WORD)}`,
            );
            const found = await openCodeCalls(await h.createSession(), "eidnara_search", {
                query: WORD,
                sources: ["memory"],
            });
            console.log(`H463 a later session's search: ${found}`);

            expect(rows(WORD)).toBe("1|1");
            for (const answer of [again, other, fromPi]) {
                expect([outcomeOf(answer), idOf(answer)]).toEqual(["already stored", written]);
            }
            expect(found).toContain(`Found 1 result for "${WORD}"`);
        }, 300_000);
    },
);
