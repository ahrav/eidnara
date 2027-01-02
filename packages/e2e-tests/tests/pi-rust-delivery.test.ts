import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { createdId, rowFor } from "../src/memory-tool-results";
import {
    assistantTurn,
    awaitStore,
    callTool,
    memoryId,
    occurrences,
    pluginModules,
    textOf,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;

const COMPACTION_OFF = { compaction: { enabled: false } };
const PROJECT_MEMORY = "<project-memory>";
const FIRST = { category: "PROJECT_RULES", text: "Serve every Pi message after m0 and m1." };
const SECOND = {
    category: "CONSTRAINTS",
    text: "A memory written mid-session waits for the session's next HARD.",
};

type PiHarness = {
    session: {
        prompt(text: string): Promise<void>;
        compact(): Promise<unknown>;
        messages: { role?: string }[];
    };
    sessionManager: { getEntries(): { type: string; summary?: string }[] };
    requests: { messages: unknown[]; systemPrompt: string | undefined }[];
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
};

describe.skipIf(!active)("pi knowledge delivery under native authority", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    it("serves stored project memory once per request across turns and a Pi compaction", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-delivery-")));
        roots.push(noteFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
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
        try {
            const project = join(root, "project");
            mkdirSync(project, { recursive: true });
            const configHome = join(root, "config");
            userConfig(configHome, stack.connectionFile, COMPACTION_OFF);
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
            await awaitStore(stack, project);

            const anchor = createdId(
                await callTool(open, "eidnara_memory", {
                    action: "create",
                    content: FIRST.text,
                    category: FIRST.category,
                }),
            );
            const first = memoryId("pi-delivery-first");
            const admitted = await stack.memorySeed(anchor, first, FIRST.category, FIRST.text);
            expect([admitted.effectiveMaturity, admitted.visibility]).toEqual([
                "verified",
                "automatic",
            ]);

            const h = await open({
                settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
            });
            try {
                const prompts: string[] = [];
                let compactionRequests = 0;
                const turn = async (prompt: string, lines: string[]) => {
                    await h.session.prompt(prompt);
                    prompts.push(prompt);
                    expect(h.requests).toHaveLength(prompts.length + compactionRequests);
                    const request = h.requests.at(-1);
                    const served = (request?.messages ?? []).map(textOf);
                    expect(served[0]).toContain("<session-history></session-history>");
                    expect(occurrences(served[0] ?? "", PROJECT_MEMORY)).toBe(1);
                    expect(occurrences(JSON.stringify(request?.messages), PROJECT_MEMORY)).toBe(1);
                    for (const line of lines) {
                        expect(served[0]).toContain(`\n${line}\n`);
                        expect(occurrences(JSON.stringify(request), line)).toBe(1);
                    }
                    expect(served[0]).not.toContain(anchor);
                    expect(served.at(-1)).toBe(prompt);
                    return served;
                };
                const firstLine = `${first}: ${FIRST.text}`;
                await turn("turn one", [firstLine]);
                await turn("turn two", [firstLine]);

                const second = memoryId("pi-delivery-second");
                const mid = await stack.memorySeed(anchor, second, SECOND.category, SECOND.text);
                expect([mid.effectiveMaturity, mid.visibility]).toEqual(["verified", "automatic"]);
                const beforeCompaction = await turn("turn three", [firstLine]);
                expect(beforeCompaction[0]).not.toContain(SECOND.text);
                for (const prompt of prompts)
                    expect(beforeCompaction.filter((text) => text === prompt)).toHaveLength(1);

                const sentinel = "PI-COMPACTION-SUMMARY-7f3a";
                h.respond([
                    assistantTurn([{ type: "text", text: sentinel }], "stop"),
                    assistantTurn([{ type: "text", text: sentinel }], "stop"),
                ]);
                const requestsBefore = h.requests.length;
                const outcome = await h.session.compact().then(
                    () => "compacted",
                    (error: Error) => error.message,
                );
                expect(outcome).toBe("compacted");
                compactionRequests = h.requests.length - requestsBefore;
                expect(compactionRequests).toBe(2);
                for (const request of h.requests.slice(requestsBefore)) {
                    const whole = JSON.stringify(request);
                    expect(whole).not.toContain(PROJECT_MEMORY);
                    expect(whole).not.toContain("<session-history>");
                }

                const afterCompaction = await turn("turn four", [firstLine]);
                expect(afterCompaction[0]).not.toContain(SECOND.text);
                // Pi 1.8 keeps its system messages in session.messages; the conversation the
                // context event carries starts at the compaction summary.
                expect(h.session.messages.find((message) => message.role !== "system")?.role).toBe(
                    "compactionSummary",
                );
                const summary = h.sessionManager
                    .getEntries()
                    .find((entry) => entry.type === "compaction")?.summary;
                expect(summary).toContain(sentinel);
                expect(afterCompaction.some((text) => text.includes(summary ?? ""))).toBe(true);
                expect(occurrences(JSON.stringify(h.requests.at(-1)?.messages), sentinel)).toBe(
                    occurrences(summary ?? "", sentinel),
                );

                expect(await stack.historySummarizerLive()).toBe(false);
                expect((await stack.backendCounters()).started).toBe(0);
            } finally {
                await h.dispose();
            }
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }, 300_000);

    // On this host no search is ranked, so a search reads the rows that the session's route is served. That the ranking
    // holds no such note, and that the search reads it beside the ranking, is held by the daemon's test
    // the_ranked_search_returns_no_record_of_one_principal and by the plugin's route-search.test.ts.
    it("keeps a note that the agent writes in a named session for that person, and for the project where the call says so", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-note-")));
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
        try {
            await awaitStore(stack, project);
            /** Alice's agent writes `content`; the answer names `reader`, and the memory's id is given back. */
            const written = async (args: object, content: string, reader: string) => {
                const note = { category: "PROJECT_RULES", content, ...args };
                const answer = await callAs("alice", "eidnara_memory", note);
                expect(answer).toContain(`"note":"Kept for ${reader}`);
                return { id: createdId(answer), content };
            };
            /** Each reader is served the texts of `all`, or `shared` alone and no word of the others. */
            const servedTo = async (all: { id: string; content: string }[], shared: number) => {
                const objectIds = all.map(({ id }) => id);
                for (const person of ["alice", "bob", undefined]) {
                    const served = person === "alice" ? all : all.slice(0, shared);
                    const found = await callAs(person, "eidnara_search", { query: "kite tents" });
                    const got = await callAs(person, "eidnara_memory", {
                        action: "get",
                        objectIds,
                    });
                    const { memories, missingObjectIds } = JSON.parse(got) as {
                        memories: { objectId: string; content: string }[];
                        missingObjectIds: string[];
                    };
                    for (const { id, content } of served) {
                        expect(rowFor(found, id)?.body, person).toContain(content);
                        const read = memories.find(({ objectId }) => objectId === id);
                        expect(read?.content, person).toBe(content);
                    }
                    const hidden = all.slice(served.length);
                    expect(memories, person).toHaveLength(served.length);
                    expect(missingObjectIds, person).toEqual(hidden.map(({ id }) => id));
                    for (const { content } of hidden) {
                        expect(found, person).not.toContain(content);
                        expect(got, person).not.toContain(content);
                    }
                }
            };
            const create = { action: "create" };
            const open = { ...create, forProject: true };
            const shared = await written(open, "The kite tents open at nine.", "the project ");
            const blue = await written(create, "The kite tents are blue.", "alice alone: ");
            const dry = await written(create, "The kite tents are kept dry.", "alice alone: ");
            await servedTo([shared, blue, dry], 1);
            // The daemon keeps a successor under its predecessor's reader, or refuses it.
            const revise = { action: "revise", objectId: blue.id };
            const navy = await written(revise, "The kite tents are navy.", "alice alone: ");
            const merge = { action: "merge", objectIds: [navy.id, dry.id] };
            const both = await written(merge, "The kite tents are navy and dry.", "alice alone: ");
            await servedTo([shared, both], 1);
            // Against the daemon's own rows: a change of the project's note needs the word, and reaches every reader with
            // it. Rejects a revise without the guard, and a guard behind the commit, which leaves nothing to revise.
            const later = { ...revise, objectId: shared.id };
            const content = "The kite tents open at ten.";
            const refused = await callAs("alice", "eidnara_memory", { ...later, content });
            expect(refused).toStartWith(`Error: ${shared.id} is a memory of the whole project, `);
            const word = { ...later, forProject: true };
            await servedTo([await written(word, content, "the project "), both], 1);
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("pi knowledge delivery prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
