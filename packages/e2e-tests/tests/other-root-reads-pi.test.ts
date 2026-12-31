/**
 * What a route bound at one project root is given of what another root on the same daemon holds: of a session whose
 * transform lineage is there, and of a note.
 *
 * A Pi session with folded history runs at a first root and writes a note there. A route bound at a second root under
 * the same session id is refused by the facade tools (Section 7.2 of `docs/host-wire-protocol.md`). `session.status`
 * and `session.delete` answer the same refusal there: the page of the session's history segments is not served, and its
 * rows stay. A daemon that asks only whether the route names its own session id fails both of these tests.
 *
 * A pass at the second root under the same session id is refused as well, unless it shows a message that the daemon holds
 * of the session, with its bytes. So another conversation there reads no history segment and removes none: as the bare
 * request, in a Pi session with the extension's source, and through OpenCode's transform adapter, under message ids of its
 * own and under those of the first root's messages with other text. A daemon that takes such a pass, or takes the ids for
 * the proof, fails these tests.
 *
 * The person of the Pi session that is refused there is told so once, in the plugin's words and the daemon's, and that of
 * the first root's session and of a session that joins there with the first one's messages is told nothing of it. A plugin
 * that says nothing, or says it at each refused pass, fails this test.
 *
 * In the last test a route bound at the second root, under a session id of its own, sends `mirror.pull`. An answer
 * that holds the note's text fails the test, as that of a daemon which answers the name with a page of the notes
 * changefeed does; a call that is refused or that fails passes it. That the daemon answers the name as an unknown
 * method is the check of its unit test `mirror_pull_is_answered_as_an_unknown_method_and_gives_no_note`.
 */
import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

import {
    type Binaries,
    buildBinaries,
    COVERED,
    CROSS_ROOT,
    MESSAGES,
    noteCall,
    openCodeTranscript,
    openPiSession,
    pluginModules,
    startFixture,
    type Told,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;
const SESSION = "pi-first-root";
const NOTE = "Check the zorblaquin rollout before the release.";
const PAGE = {
    method: "session.status",
    session_id: SESSION,
    include_history_segments_after_seq: -1,
};
const REFUSAL = { kind: "terminal", code: "session_unresolved", message: CROSS_ROOT };
/** What the plugin says of a refused session, ahead of the daemon's message. */
const LEFT_ALONE =
    "Eidnara leaves this session's requests as they are, so the session goes on here without Eidnara's summaries and memory (session_unresolved):";

let binaries: Binaries;
const roots: string[] = [];

/** Another conversation: under the ids of the first root's messages, and under ids of its own. */
const HERON = (n: number) => `heron message ${n}`;
const EQUAL_IDS: Told = { id: (n) => `m${n}`, text: HERON };
const OWN_IDS: Told = { id: (n) => `heron-${n}`, text: HERON };

interface Segment {
    title: string;
    content: string;
}

type FirstRoot = Awaited<ReturnType<typeof firstRootWithNote>>;

/** Every string that `value` holds, at any depth, a line each. */
const stringsIn = (value: unknown): string[] =>
    typeof value === "string"
        ? [value]
        : value && typeof value === "object"
          ? Object.values(value).flatMap(stringsIn)
          : [];

/** The segments of which `sent` holds the whole content or the title, as a low tier renders one. */
const shownIn = (sent: string, segments: Segment[]) =>
    segments.filter(({ title, content }) =>
        [title, content].some((part) => part.length > 0 && sent.includes(part)),
    );

/** What a provider is sent for one turn of a second Pi session, with a home and a session file of its own. */
async function piTurnAtSecondRoot({ root, stack, rootB }: FirstRoot, told: Told): Promise<string> {
    const home = join(root, "second-home");
    mkdirSync(home);
    const second = await openPiSession(
        home,
        stack,
        SESSION,
        rootB,
        undefined,
        undefined,
        MESSAGES,
        undefined,
        told,
    );
    try {
        await second.harness.session.prompt("in the second project");
        expect(second.harness.requests).toHaveLength(1);
        return stringsIn(second.harness.requests[0]).join("\n");
    } finally {
        await second.close();
    }
}

/** The window that OpenCode's transform adapter leaves of a second session's transcript. */
async function openCodeWindowAtSecondRoot({ client, rootB }: FirstRoot, told: Told) {
    const { adapter, maps } = await pluginModules();
    const openCode = adapter.createRustModeTransform(
        {
            client: {
                app: { agents: async () => ({ data: [] }) },
                session: { get: async () => ({ data: { directory: rootB } }) },
            },
            contextUsageMap: new maps.BoundedSessionMap(8),
            clearReasoningAge: 50,
            cacheTtl: "5m",
            directory: rootB,
            sessionDirectoryBySession: new Map(),
            isSubagentSession: () => false,
            systemPromptHashFor: () => "",
        },
        { moduleClient: client, projectRoot: rootB },
    );
    const output = { messages: openCodeTranscript(SESSION, MESSAGES + 1, told) };
    await openCode.run(SESSION, output);
    return stringsIn(output.messages).join("\n");
}

/** What `turn` gives, with the daemon's refusals of its passes as the plugin has logged them. */
async function withRefusals<T>(turn: () => Promise<T>) {
    const { sessionLog } = (await pluginModules()).logger;
    const warned = spyOn(sessionLog, "warn");
    try {
        const given = await turn();
        const refusals = warned.mock.calls
            .map(([, , error]) => error as { code?: string; message: string } | undefined)
            .filter((error) => error?.code === REFUSAL.code);
        return { given, refusals };
    } finally {
        warned.mockRestore();
    }
}

/** What `turn` gives, where the plugin has logged the daemon's refusal of its one pass. A plugin that sends none shows nothing. */
async function refusedTurn(turn: () => Promise<string>): Promise<string> {
    const { given, refusals } = await withRefusals(turn);
    expect(refusals).toHaveLength(1);
    return given;
}

/** A daemon whose store holds a folded session, that session opened in Pi at the first root, and a note of it. */
async function firstRootWithNote(notify?: (notice: string) => void) {
    let dataDir = "";
    const fixture = await startFixture(binaries, [SESSION], undefined, undefined, (dir) => {
        dataDir = dir;
    });
    roots.push(noteFixtureRoot(fixture.root));
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    let first: Awaited<ReturnType<typeof openPiSession>> | undefined;
    let disconnect = () => {};
    const close = async () => {
        await first?.close().catch(() => undefined);
        disconnect();
        await fixture.stack.stop();
    };
    try {
        mkdirSync(rootB, { recursive: true });
        const { transport } = await pluginModules();
        const client = transport.createHostModuleClient(fixture.stack.connectionFile);
        disconnect = () => client.disconnect();
        first = await openPiSession(
            fixture.root,
            fixture.stack,
            SESSION,
            rootA,
            undefined,
            undefined,
            MESSAGES,
            undefined,
            undefined,
            notify,
        );
        // The first pass forms the session's lineage on the first root.
        await first.harness.session.prompt("in the first project");
        const served = stringsIn(first.harness.requests[0]).join("\n");
        // A message whose id the second session's window shows too has a stored identity, so its bytes decide there.
        const store = new Database(join(dataDir, "eidnara", "context", "store.db"), {
            readonly: true,
        });
        try {
            const stored = store
                .query<{ identities: string }, [string, string]>(
                    "SELECT identities FROM block_identities WHERE session_id = ? AND mid = ?",
                )
                .get(SESSION, EQUAL_IDS.id(MESSAGES));
            expect(JSON.parse(stored?.identities ?? "[]")).not.toEqual([]);
        } finally {
            store.close();
        }
        await client.call({
            sessionId: SESSION,
            projectRoot: rootA,
            method: "eidnara_note",
            body: { name: "eidnara_note", arguments: { action: "write", content: NOTE } },
        });
        // The controls: the first root reads its note, and the facade refuses the session on the second root.
        expect(JSON.stringify(await noteCall(client, SESSION, rootA))).toContain(NOTE);
        await expect(noteCall(client, SESSION, rootB)).rejects.toMatchObject(REFUSAL);
        const note = async () => JSON.stringify(await noteCall(client, SESSION, rootA));
        const own = { project_root: rootA, harness: "pi", session: SESSION };
        const held = async () => {
            const { row_version, history_segments } = await fixture.stack.contextRequest(own, PAGE);
            expect(row_version).toBeNumber();
            const segments = history_segments as Segment[];
            for (const { title, content } of segments) {
                expect([typeof title, typeof content]).toEqual(["string", "string"]);
            }
            return { row_version, segments };
        };
        return {
            root: fixture.root,
            stack: fixture.stack,
            client,
            harness: first.harness,
            rootA,
            rootB,
            served,
            note,
            held,
            close,
        };
    } catch (error) {
        await close();
        throw error;
    }
}

describe.skipIf(!active)("a route of one project root and what another root holds", () => {
    beforeAll(async () => {
        binaries = await buildBinaries();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    it("is given no history segment of a session whose lineage is on the other root", async () => {
        const { stack, rootA, rootB, close } = await firstRootWithNote();
        try {
            // The control: the first root's own route is given the session's segments.
            const own = await stack.contextRequest(
                { project_root: rootA, harness: "pi", session: SESSION },
                PAGE,
            );
            expect(own.history_segments).toContainEqual(
                expect.objectContaining({ sequence: 1, content: expect.any(String) }),
            );
            await expect(
                stack.contextRequest(
                    { project_root: rootB, harness: "pi", session: SESSION },
                    PAGE,
                ),
            ).rejects.toMatchObject(REFUSAL);
        } finally {
            await close();
        }
    }, 300_000);

    it("deletes no session whose lineage is on the other root", async () => {
        const { stack, rootA, rootB, note, close } = await firstRootWithNote();
        try {
            const own = { project_root: rootA, harness: "pi", session: SESSION };
            const segments = async () =>
                (await stack.contextRequest(own, { method: "session.status", session_id: SESSION }))
                    .history_segment_count;
            const before = await segments();
            expect(before).toBeGreaterThan(0);
            await expect(
                stack.contextRequest(
                    { project_root: rootB, harness: "pi", session: SESSION },
                    { method: "session.delete", session_id: SESSION },
                ),
            ).rejects.toMatchObject(REFUSAL);
            expect(await segments()).toBe(before);
            expect(await note()).toContain(NOTE);
        } finally {
            await close();
        }
    }, 300_000);

    it("changes nothing of a session whose lineage is on the other root by a pass of another conversation", async () => {
        const first = await firstRootWithNote();
        try {
            const before = await first.held();
            expect(before.segments).toHaveLength(COVERED / 2);
            const second = { project_root: first.rootB, harness: "pi", session: SESSION };
            const message = { role: "user", content: HERON(1), timestamp: Date.UTC(2026, 0, 1) };
            for (const request of [
                {
                    kind: "transform",
                    session_id: SESSION,
                    boundary: null,
                    base_revision: "heron-1",
                    serializer_profile: "pi",
                    render_config: "heron",
                    native_messages: [
                        { type: "message", id: OWN_IDS.id(1), parentId: null, message },
                    ],
                },
                { method: "session.delete", session_id: SESSION },
            ]) {
                await expect(first.stack.contextRequest(second, request)).rejects.toMatchObject(
                    REFUSAL,
                );
                expect(await first.held()).toEqual(before);
            }
        } finally {
            await first.close();
        }
    }, 300_000);

    for (const [host, turn] of [
        ["a Pi session", piTurnAtSecondRoot],
        ["OpenCode's transform adapter", openCodeWindowAtSecondRoot],
    ] as const) {
        it(`gives ${host} there no history segment for the session's id and its messages' ids`, async () => {
            const first = await firstRootWithNote();
            try {
                const { segments } = await first.held();
                expect(segments).toHaveLength(COVERED / 2);
                // The control: the same look finds the segments in what the first root's own turn sent.
                expect(shownIn(first.served, segments).length).toBeGreaterThan(COVERED / 4);
                const sent = await refusedTurn(() => turn(first, EQUAL_IDS));
                expect(sent).toContain(HERON(MESSAGES));
                expect(shownIn(sent, segments)).toEqual([]);
            } finally {
                await first.close();
            }
        }, 300_000);

        it(`leaves the session's history segments behind a turn of ${host} there`, async () => {
            const first = await firstRootWithNote();
            try {
                const before = await first.held();
                expect(before.segments).toHaveLength(COVERED / 2);
                const sent = await refusedTurn(() => turn(first, OWN_IDS));
                expect(sent).toContain(HERON(MESSAGES));
                expect(await first.held()).toEqual(before);
            } finally {
                await first.close();
            }
        }, 300_000);
    }

    it("tells the person of a refused Pi session once, and nobody of a session that has its pass", async () => {
        const atFirst: string[] = [];
        const first = await firstRootWithNote((notice) => atFirst.push(notice));
        const ofRefusal = (notices: string[]) =>
            notices.filter((notice) => notice.includes(REFUSAL.code));
        /** Two turns of a session at the second root: what each sent, its refusals, and the notices of one up to its end. */
        const turnsAtSecondRoot = async (home: string, told?: Told) => {
            mkdirSync(home);
            const notices: string[] = [];
            const { harness, close } = await openPiSession(
                home,
                first.stack,
                SESSION,
                first.rootB,
                undefined,
                undefined,
                MESSAGES,
                undefined,
                told,
                (notice) => notices.push(notice),
            );
            try {
                const turns = [];
                for (const prompt of ["in the second project", "and once more"]) {
                    const { refusals } = await withRefusals(() => harness.session.prompt(prompt));
                    expect(harness.requests).toHaveLength(turns.length + 1);
                    const sent = stringsIn(harness.requests.at(-1)).join("\n");
                    expect(sent).toContain(prompt);
                    turns.push({ sent, refusals, said: ofRefusal(notices) });
                }
                return turns;
            } finally {
                await close();
            }
        };
        try {
            const { segments } = await first.held();
            const herons = Array.from({ length: MESSAGES }, (_, index) => HERON(index + 1));
            for (const { sent, refusals, said } of await turnsAtSecondRoot(
                join(first.root, "second-home"),
                OWN_IDS,
            )) {
                expect(refusals).toMatchObject([REFUSAL]);
                expect(said).toEqual([`${LEFT_ALONE} ${refusals[0]?.message}`]);
                expect(said[0]).not.toMatch(/[/\\]|another project/i);
                // The harness's own messages go out, each once and in their order, and nothing of the first root.
                expect(sent.split("\n").filter((line) => herons.includes(line))).toEqual(herons);
                expect(shownIn(sent, segments)).toEqual([]);
            }

            // A session that shows the first one's messages joins it there, so its turns have the history segments.
            for (const { sent, refusals, said } of await turnsAtSecondRoot(
                join(first.root, "third-home"),
            )) {
                expect(shownIn(sent, segments).length).toBeGreaterThan(COVERED / 4);
                expect([refusals, said]).toEqual([[], []]);
            }

            await first.harness.session.prompt("in the first project again");
            expect(first.harness.requests).toHaveLength(2);
            const last = stringsIn(first.harness.requests.at(-1)).join("\n");
            expect(shownIn(last, segments).length).toBeGreaterThan(COVERED / 4);
            expect(ofRefusal(atFirst)).toEqual([]);
        } finally {
            await first.close();
        }
    }, 300_000);

    it("is given no note of the other root through mirror.pull", async () => {
        const { stack, rootB, close } = await firstRootWithNote();
        try {
            const second = { project_root: rootB, harness: "pi", session: "pi-second-root" };
            const pulled = await stack
                .contextRequest(second, {
                    method: "mirror.pull",
                    domain: "notes",
                    session_id: second.session,
                })
                // A refusal gives the route nothing, which is what the test asks for.
                .catch(() => ({}));
            expect(JSON.stringify(pulled)).not.toContain(NOTE);
        } finally {
            await close();
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("prerequisites of the two-root tests", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rust.skipReason ?? ""} ${pi.skipReason ?? ""}`).toBe(true);
    });
});
