// Seat h424's prototype (outside seat, explore, statement O2.5), on its own branch and in no tree that a ticket lands:
// the memory tool's move from "kept for one person" to "the project's", run through Pi's tool path against the fixture
// daemon. Each line that begins `H424` is a cell of the seat's table.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { createdId, rowFor } from "../src/memory-tool-results";
import { awaitStore, callTool, pluginModules, userConfig } from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const active = detectRustModePrereqs().ok && detectPiPrereqs().ok;
const COMPACTION_OFF = { compaction: { enabled: false } };
const READERS = ["alice", "bob", undefined] as const;

type PiHarness = {
    session: { prompt(text: string): Promise<void>; messages: { role?: string }[] };
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
};

describe.skipIf(!active)(
    "outside h424: the memory tool's move, in Pi over the fixture daemon",
    () => {
        let fixtureBin: string;
        const roots: string[] = [];

        beforeAll(async () => {
            fixtureBin = await buildDirectHostFixture();
        }, 600_000);

        afterAll(() => {
            for (const root of roots.splice(0)) removeFixtureRoot(root);
        });

        // Rejects a revise that leaves the note with its person, a move in two commits, and a second note beside the first.
        it("moves a note of alice's own to the project in one call, for every reader", async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-h424-move-")));
            roots.push(noteFixtureRoot(root));
            const [dataDir, project] = [join(root, "data"), join(root, "project")];
            for (const dir of [dataDir, project]) mkdirSync(dir);
            const { agent, extension } = await pluginModules();
            const saved = process.env.XDG_CONFIG_HOME;
            const stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin,
                startTimeoutMs: 120_000,
                daemonConfig: {
                    history_summarizer: { module_model: "fixture/deterministic" },
                    ...COMPACTION_OFF,
                    memory: { auto_capture: false },
                },
            });
            /** One call of a tool in a session of its own, whose user file names `principal` or nobody. */
            const callAs = (principal: string | undefined, name: string, args: object) => {
                const configHome = join(root, "config");
                const named = principal === undefined ? {} : { principal };
                userConfig(configHome, stack.connectionFile, { ...COMPACTION_OFF, ...named });
                process.env.XDG_CONFIG_HOME = configHome;
                const open = (options: Record<string, unknown>): Promise<PiHarness> => {
                    extension.__test.clearPiEidnaraActive();
                    return agent.createTestAgentSession({
                        cwd: project,
                        extensionFactories: [extension.default],
                        contextWindow: 1_000_000,
                        ...options,
                    });
                };
                return callTool(open, name, { ...args });
            };
            /** What each reader's search and `get` hold of the ids: `found` and `read` per reader. */
            const look = async (step: string, ids: string[], words: string) => {
                const seen: Record<string, { found: string[]; read: string[] }> = {};
                for (const person of READERS) {
                    const found = await callAs(person, "eidnara_search", { query: words });
                    const got = await callAs(person, "eidnara_memory", {
                        action: "get",
                        objectIds: ids,
                    });
                    const { memories } = JSON.parse(got) as { memories: { objectId: string }[] };
                    const name = person ?? "nobody";
                    seen[name] = {
                        found: ids.filter((id) => rowFor(found, id) !== null),
                        read: memories.map(({ objectId }) => objectId),
                    };
                    console.log(
                        `H424 pi | ${step} | ${name} | search finds ${seen[name].found.length} of ${ids.length} | get reads ${seen[name].read.length} of ${ids.length}`,
                    );
                }
                return seen;
            };
            try {
                await awaitStore(stack, project);
                const content = "The ferry tents are striped qvx41.";
                const created = await callAs("alice", "eidnara_memory", {
                    action: "create",
                    category: "PROJECT_RULES",
                    content,
                });
                expect(created).toContain('"note":"Kept for alice alone: ');
                const own = createdId(created);
                const before = await look(
                    "1 alice's agent keeps a note for her",
                    [own],
                    "ferry tents",
                );
                expect(before.alice).toEqual({ found: [own], read: [own] });
                expect([before.bob, before.nobody]).toEqual(Array(2).fill({ found: [], read: [] }));

                const moved = await callAs("alice", "eidnara_memory", {
                    action: "revise",
                    objectId: own,
                    content,
                    forProject: true,
                });
                console.log(`H424 pi | 2 the revise that says forProject | answer | ${moved}`);
                const answer = JSON.parse(moved) as {
                    outcome: string;
                    note: string;
                    objectId: string;
                };
                expect(answer.outcome).toBe("applied");
                expect(answer.note).toStartWith(
                    `Moved to the project: \`${own}\` was kept for alice alone and is archived by this call, and its words stand under this new id. Kept for the project and stored for search: `,
                );
                const ours = answer.objectId;
                expect(ours).not.toBe(own);
                const after = await look("2 behind the move", [own, ours], "ferry tents");
                for (const person of ["alice", "bob", "nobody"]) {
                    expect(after[person], person).toEqual({ found: [ours], read: [ours] });
                }
                // What the tool answers an agent that still holds the old id: the move leaves no word of where the note went.
                const stale = await callAs("alice", "eidnara_memory", {
                    action: "revise",
                    objectId: own,
                    content: "The ferry tents are plain qvx41.",
                }).catch((error: unknown) => String(error));
                console.log(
                    `H424 pi | 2 a revise of the old id behind the move | answer | ${stale}`,
                );
                expect(stale).toContain(own);
                expect(stale).not.toContain(ours);

                // The README's road for a second note, in the tool's own two calls: the words stand twice between them.
                const words = "The ferry tents are dried at noon qvx42.";
                const note = { category: "PROJECT_RULES", content: words };
                const hers = createdId(
                    await callAs("alice", "eidnara_memory", { action: "create", ...note }),
                );
                const copied = await callAs("alice", "eidnara_memory", {
                    action: "create",
                    ...note,
                    forProject: true,
                });
                const copy = createdId(copied);
                const between = await look(
                    "3 the README's road, between its two calls",
                    [hers, copy],
                    "dried at noon",
                );
                expect(between.alice).toEqual({ found: [hers, copy], read: [copy, hers] });
                const archived = await callAs("alice", "eidnara_memory", {
                    action: "archive",
                    objectId: hers,
                });
                expect(JSON.parse(archived).outcome).toBe("applied");
                const behind = await look(
                    "4 the README's road, behind its second call",
                    [hers, copy],
                    "dried at noon",
                );
                for (const person of ["alice", "bob", "nobody"]) {
                    expect(behind[person], person).toEqual({ found: [copy], read: [copy] });
                }
            } finally {
                if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
                else process.env.XDG_CONFIG_HOME = saved;
                await stack.stop();
            }
        }, 300_000);
    },
);
