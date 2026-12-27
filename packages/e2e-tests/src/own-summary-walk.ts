import { Database } from "bun:sqlite";
import { expect } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import {
    awaitStore,
    BASE_MS,
    type Binaries,
    body,
    pluginModules,
    segmentRanges,
    startFixture,
    textOf,
    untagged,
} from "./pi-runner/rust-fixture";
import type { HermeticHostStack } from "./rust-runner/hermetic-host";

type Row = Readonly<{ id: string; n: number; text: string; user: boolean }>;
type SeedFold = Readonly<{
    sequence: number;
    range: string;
    titlePrefix: string;
    titleOnly: boolean;
    read: readonly Row[];
}>;

const IMPORTS = ["own-summary-edit", "own-summary-delete", "own-summary-gap"];
const COLD = "own-summary-cold";
const UNSORTED = "own-summary-unsorted";
const ORDERED = "own-summary-ordered";
const SYNTHETIC = "own-summary-synthetic";
const SPECIAL_FOLDS = 5;

function row(n: number): Row {
    return { id: `m${n}`, n, text: body(n), user: n % 2 === 1 };
}

/** The caller's revisions, separate from the adapter's array and the daemon's ordinals. */
function native(rows: readonly Row[], session: string): unknown[] {
    return rows.map(({ id, n, text, user }) => ({
        info: {
            id,
            sessionID: session,
            role: user ? "user" : "assistant",
            time: { created: BASE_MS + n * 1_000 },
            ...(user ? {} : { providerID: "anthropic", modelID: "claude-sonnet-4-5" }),
        },
        parts: [{ id: `${id}-text`, type: "text", text }],
    }));
}

function nativeId(value: unknown): string | undefined {
    return (value as { info?: { id?: string } } | undefined)?.info?.id;
}

/** scale-seed imports two-message ranges. Record their source membership before the first RPC. */
function importedFolds(original: readonly Row[], count: number): SeedFold[] {
    return Array.from({ length: count }, (_, index) => {
        const first = index * 2 + 1;
        const distance = count - index;
        return {
            sequence: index + 1,
            range: `${first}-${first + 1}`,
            // SyntheticHistory titles name the distance from the newest. In these short seeds
            // only distance three is legacy, with no U: line, so it can render just its title.
            titlePrefix: ` · segment ${distance} `,
            titleOnly: distance === 3,
            read: original.slice(first - 1, first + 1),
        };
    });
}

function stillReads(fold: SeedFold, active: readonly Row[]): boolean {
    const at = active.findIndex((message) => message.id === fold.read[0]?.id);
    return (
        at >= 0 &&
        fold.read.every(
            (read, index) =>
                active[at + index]?.id === read.id && active[at + index]?.text === read.text,
        )
    );
}

/** Count only a rendered summary of versions in the pre-recorded import, not a live range guessed from ordinals. */
function coverage(
    label: string,
    messages: readonly unknown[],
    active: readonly Row[],
    imported: readonly SeedFold[],
): string[] {
    const live = new Map(active.map(({ id, text }) => [id, text] as const));
    const seen = new Map<string, number>();
    const add = (id: string) => seen.set(id, (seen.get(id) ?? 0) + 1);
    const headings: string[] = [];
    for (const message of messages) {
        const id = nativeId(message);
        const text = textOf(message);
        const current = id === undefined ? undefined : live.get(id);
        if (id !== undefined && current !== undefined) {
            expect(untagged(text).trim(), `${label}: wrong raw revision of ${id}`).toBe(current);
            add(id);
        }
        for (const section of text.split(/(?=^## \d+-\d+ · )/m)) {
            const [heading] = segmentRanges(section);
            if (heading === undefined) continue;
            headings.push(heading);
            const divider = section.indexOf("\n");
            const title = divider < 0 ? section : section.slice(0, divider);
            const fold = imported.find(
                ({ range, titlePrefix }) => range === heading && title.includes(titlePrefix),
            );
            expect(fold, `${label}: unexpected summary ${title}`).toBeDefined();
            const body =
                divider < 0
                    ? ""
                    : section
                          .slice(divider + 1)
                          .replace("</session-history>", "")
                          .trim();
            const isSummary =
                (fold?.titleOnly === true && body === "") ||
                /^(?:[UA]: )?(?:fold|cache|segment|decay|tier|budget) (?:fold|cache|segment|decay|tier|budget)\b/m.test(
                    body,
                );
            if (fold && isSummary && stillReads(fold, active)) {
                for (const read of fold.read) add(read.id);
            }
        }
    }
    const missing = active.filter(({ id }) => !seen.has(id));
    expect(missing, `${label}: neither the live revision nor a summary of it went out`).toEqual([]);
    const repeated = active.filter(({ id }) => (seen.get(id) ?? 0) > 1);
    if (repeated.length > 0) {
        const counts = repeated.map(({ id }) => `${id} (${seen.get(id)})`).join(", ");
        throw new Error(`${label}: live rows were represented more than once: ${counts}`);
    }
    return headings;
}

function checkCoverageOracle(): void {
    const rows = [row(1), row(2)];
    const [first, second] = native(rows, "oracle");
    const summary = { parts: [{ type: "text", text: "## 1-2 · segment 1 oracle\nfold cache" }] };
    const folds = importedFolds(rows, 1);
    coverage("one raw row per message", [first, second], rows, []);
    coverage("the summary alone", [summary], rows, folds);
    const title = (distance: number) => ({
        parts: [{ type: "text", text: `## 1-2 · segment ${distance} oracle\n</session-history>` }],
    });
    coverage("the legacy title alone", [title(3)], rows, importedFolds(rows, 3).slice(0, 1));
    expect(() => coverage("a bodyless nonlegacy fold", [title(1)], rows, folds)).toThrow();
    for (const [label, messages, known] of [
        ["two raw copies", [first, first, second], []],
        ["summary beside its raw row", [summary, first], folds],
        ["two copies of the summary", [summary, summary], folds],
    ] as const) {
        expect(() => coverage(label, messages, rows, known)).toThrow(
            "live rows were represented more than once",
        );
    }
}

/** Check durable identities separately; never pair a later store sample with a served range. */
async function durable(
    stack: HermeticHostStack,
    project: string,
    session: string,
): Promise<string[]> {
    const page = (await stack.contextRequest(
        { project_root: project, harness: "opencode", session },
        { method: "session.status", session_id: session, include_history_segments_after_seq: -1 },
    )) as {
        history_segments: {
            sequence: number;
            start_message: number;
            end_message: number;
            start_message_id: string;
            end_message_id: string;
        }[];
    };
    return page.history_segments.map(
        ({ sequence, start_message, end_message, start_message_id, end_message_id }) =>
            `${sequence}@${start_message}-${end_message}/${start_message_id}/${end_message_id}`,
    );
}

function stamps(folds: readonly SeedFold[]): string[] {
    return folds.map(
        ({ sequence, range, read }) => `${sequence}@${range}/${read[0]?.id}#0/${read[1]?.id}#0`,
    );
}

type Body = Record<string, unknown>;
type WireCall = { method: string; body: unknown; sessionId: string };
interface Frame {
    method: string;
    body: Body;
    answer: Body | undefined;
}
interface Cut {
    /** A boundary walk can use an older anchor when the newest one was absent at the client. */
    oldestOnly?: true;
    /** Send the same switched-lineage evidence as the daemon's directed switch fixture. */
    switched?: true;
    /** Drop an answer after the real transform succeeded, with the client state still alive. */
    loseNull?: true;
}

async function talkTo(stack: HermeticHostStack, project: string, stepChecked: () => void) {
    const { adapter, transport, maps } = await pluginModules();
    const connected = transport.createHostModuleClient(stack.connectionFile);
    const frames: Frame[] = [];
    let cut: Cut = {};
    let lost = 0;
    let older = 0;
    const moduleClient = {
        endBackoff: () => connected.endBackoff(),
        call: async (args: WireCall) => {
            const body = args.body as Body;
            const sent =
                args.method === "transform" && cut.switched
                    ? {
                          ...body,
                          lineage_switched: true,
                          descent_edge_id: 1,
                          prior_conversation_key: "before-own-summary-walk",
                          prior_epoch: 1,
                          new_epoch: 2,
                          constituents: [["before-own-summary-walk", args.sessionId, 2]],
                      }
                    : body;
            const answer = (await connected.call({ ...args, body: sent })) as Body;
            frames.push({ method: args.method, body: sent, answer });
            if (args.method === "transform.boundary" && cut.oldestOnly) {
                const anchors = answer.anchors as unknown[] | undefined;
                // Preserve the host's real anchor; the fixture only restricts the client's view.
                if (anchors && anchors.length > 1) {
                    older += 1;
                    return { ...answer, anchors: anchors.slice(-1) };
                }
            }
            if (
                args.method === "transform" &&
                cut.loseNull &&
                body.boundary === null &&
                answer.status === "ok"
            ) {
                lost += 1;
                cut = { ...cut };
                delete cut.loseNull;
                throw new Error("own-summary walk lost the accepted null-window reply");
            }
            return answer;
        },
    };
    const adapterFor = () =>
        adapter.createRustModeTransform(
            {
                client: {
                    app: { agents: async () => ({ data: [] }) },
                    session: { get: async () => ({ data: { directory: project } }) },
                },
                directory: project,
                contextUsageMap: new maps.BoundedSessionMap(8),
                clearReasoningAge: 50,
                cacheTtl: "5m",
                sessionDirectoryBySession: new Map(),
                isSubagentSession: () => false,
                systemPromptHashFor: () => "",
            },
            { moduleClient, projectRoot: project },
        );
    let transform = adapterFor();
    return {
        close: () => connected.end(),
        async pass(
            label: string,
            session: string,
            rows: readonly Row[],
            known: readonly SeedFold[],
            effects: Cut = {},
        ) {
            const from = frames.length;
            const oldLosses = lost;
            const oldAnchors = older;
            cut = effects;
            if (effects.oldestOnly) transform = adapterFor();
            const output = { messages: native(rows, session) };
            const outcome = await transform.run(session, output);
            const sent = frames.slice(from);
            const headings = coverage(label, output.messages, rows, known);
            if (effects.loseNull) expect(lost - oldLosses, label).toBe(1);
            if (effects.oldestOnly) {
                expect(older - oldAnchors, `${label}: the older-anchor case was reached`).toBe(1);
            }
            cut = {};
            stepChecked();
            return { outcome, sent, headings };
        },
    };
}

function rolls(seed: number) {
    let state = seed;
    return (sides: number): number => {
        state ^= state << 13;
        state ^= state >>> 17;
        state ^= state << 5;
        return (state >>> 0) % sides;
    };
}

function makeUnsorted(storePath: string): void {
    // Only the fixture's closed, disposable store. Keep the endpoints, but let a later range
    // start before the preceding one ends. It may be the only summary of its old messages.
    const db = new Database(storePath, { readwrite: true, create: false });
    try {
        const result = db
            .query("UPDATE history_segments SET start_message=1 WHERE session_id=? AND sequence=3")
            .run(UNSORTED);
        expect(result.changes).toBe(1);
    } finally {
        db.close();
    }
}

const tailSeed = (session: string): string => `${session}-staged-tail`;

/** Publish one fixture-seeded row without changing the session's rendered boundary or identities. */
function appendUnrendered(storePath: string, session: string, tail: SeedFold, label: string): void {
    const [first, last] = tail.read;
    if (!first || !last) throw new Error(`${label}: a seeded fold must have two members`);
    // The pass before this call is over. Only the disposable fixture store is written.
    const db = new Database(storePath, { readwrite: true, create: false });
    try {
        db.exec("PRAGMA busy_timeout = 1000");
        const ids = db
            .query<{ mid: string }, [string, string, string]>(
                "SELECT mid FROM block_identities WHERE session_id=? AND mid IN (?,?) ORDER BY mid",
            )
            .all(session, first.id, last.id);
        expect(
            ids.map(({ mid }) => mid),
            `${label}: both original rows have stored identities`,
        ).toEqual([first.id, last.id].sort());
        const row = db
            .query(
                `INSERT INTO history_segments
                (session_id, sequence, start_message, end_message, start_message_id,
                 end_message_id, start_date, end_date, title, content, p1, p2, p3, p4,
                 importance, episode_type, legacy, created_at, claims)
             SELECT ?, sequence, start_message, end_message, start_message_id,
                    end_message_id, start_date, end_date, title, content, p1, p2, p3, p4,
                    importance, episode_type, legacy, created_at, claims
               FROM history_segments WHERE session_id=? AND sequence=?`,
            )
            .run(session, tailSeed(session), tail.sequence);
        expect(row.changes, `${label}: the tail was added once`).toBe(1);
    } finally {
        db.close();
    }
}

/** The identity the next pass compares with the live message. */
function storedIdentity(storePath: string, session: string, mid: string): string {
    const db = new Database(storePath, { readonly: true });
    try {
        const row = db
            .query<{ identities: string }, [string, string]>(
                "SELECT identities FROM block_identities WHERE session_id=? AND mid=?",
            )
            .get(session, mid);
        if (row === null) throw new Error(`${session}: ${mid} has no stored identity`);
        return row.identities;
    } finally {
        db.close();
    }
}

/** Directed cuts that need a wire or store shape the ordinary adapter cannot manufacture. */
async function specialCuts(stack: HermeticHostStack, project: string): Promise<void> {
    const identity = (session: string) => ({ project_root: project, harness: "opencode", session });
    const request = (session: string) => ({
        kind: "transform",
        session_id: session,
        base_revision: `direct-${session}`,
        serializer_profile: "owned-llmrunner",
        render_config: "own-summary-walk",
    });
    const ck = (message: Row, synthetic = false) => ({
        mid: message.id,
        ck: {
            role: message.user ? "user" : "assistant",
            content: [{ kind: { type: "text", text: message.text } }],
            meta: { harness_id: message.id, synthetic },
        },
    });
    const other = [row(101), row(102), row(103)];
    const replace = (session: string) =>
        stack.contextRequest(identity(session), {
            ...request(session),
            boundary: null,
            messages: other.map((message) => ck(message)),
        });
    expect(await durable(stack, project, ORDERED)).toHaveLength(SPECIAL_FOLDS);
    expect((await replace(ORDERED)).status, "positive control for the reset path").toBe("ok");
    expect(await durable(stack, project, ORDERED), "the ordered store can be reset").toEqual([]);

    const unordered = await durable(stack, project, UNSORTED);
    expect(unordered[2]).toBe("3@1-6/m5#0/m6#0");
    await expect(
        replace(UNSORTED),
        "an out-of-order store must be refused before reset",
    ).rejects.toMatchObject({
        kind: "terminal",
        code: "transform_failed",
        message: expect.stringContaining("coverage overlap"),
    });
    expect(await durable(stack, project, UNSORTED)).toEqual(unordered);

    const before = await durable(stack, project, SYNTHETIC);
    expect(before).toHaveLength(SPECIAL_FOLDS);
    const end = SPECIAL_FOLDS * 2;
    const live = row(end + 1);
    const answer = await stack.contextRequest(identity(SYNTHETIC), {
        ...request(SYNTHETIC),
        boundary: { mid: `m${end}`, sequence: SPECIAL_FOLDS },
        messages: [ck({ ...row(end), text: "synthetic head" }, true), ck(live)],
    });
    expect(answer.status, "the seeded synthetic end is a valid boundary").toBe("ok");
    const operations = answer.operations as (
        | { op: "keep"; source: string; start: number; count: number }
        | { op: "insert"; values: { meta?: { harness_id?: string; synthetic?: boolean } }[] }
    )[];
    let representations = 0;
    for (const operation of operations) {
        if (operation.op === "keep") {
            if (
                operation.source === "input" &&
                operation.start <= 1 &&
                operation.start + operation.count > 1
            )
                representations += 1;
        } else {
            for (const message of operation.values) {
                if (message.meta?.harness_id !== live.id || message.meta.synthetic === true)
                    continue;
                expect(
                    JSON.stringify(message),
                    "the inserted live message keeps its text",
                ).toContain(live.text);
                representations += 1;
            }
        }
    }
    expect(
        representations,
        "the first real message must appear exactly once after the synthetic end",
    ).toBe(1);
    expect(await durable(stack, project, SYNTHETIC)).toEqual(before);
}

/** A bounded seeded walk over real OpenCode adapter requests and the fixture daemon. */
export async function ownSummaryWalk(binaries: Binaries, root: string): Promise<void> {
    checkCoverageOracle();
    const segments = new Map<string, number>();
    for (const [index, session] of IMPORTS.entries()) {
        const count = 5 + index;
        segments.set(session, index < 2 ? count - 1 : count);
        if (index < 2) segments.set(tailSeed(session), count);
    }
    segments.set(UNSORTED, SPECIAL_FOLDS);
    segments.set(ORDERED, SPECIAL_FOLDS);
    segments.set(SYNTHETIC, SPECIAL_FOLDS);
    let storePath: string | undefined;
    const { stack } = await startFixture(
        binaries,
        [...segments.keys()],
        root,
        segments,
        (dataDir) => {
            storePath = join(dataDir, "eidnara", "context", "store.db");
            makeUnsorted(storePath);
        },
    );
    const project = join(root, "walk-project");
    mkdirSync(project, { recursive: true });
    let talk: Awaited<ReturnType<typeof talkTo>> | undefined;
    let checkedPasses = 0;
    const connect = () =>
        talkTo(stack, project, () => {
            checkedPasses += 1;
        });
    try {
        if (storePath === undefined) throw new Error("the fixture did not prepare its seed store");
        talk = await connect();
        let starts = await stack.backendRequestCount();
        await specialCuts(stack, project);
        for (const [index, session] of IMPORTS.entries()) {
            const count = 5 + index;
            const covered = count * 2;
            const seed = [978, 5_375, 61_843][index] ?? 1;
            const roll = rolls(seed);
            const original = Array.from({ length: covered + 3 + roll(5) }, (_, at) => row(at + 1));
            const all = importedFolds(original, count);
            const tail = all.at(-1);
            if (!tail) throw new Error("the walk has no tail fold");
            const initial = index < 2 ? importedFolds(original, count - 1) : all;
            const folds = index < 2 ? [...initial, tail] : all;
            const label = (step: string) => `${session} seed=${seed} ${step}`;
            const read = () => durable(stack, project, session);
            const retained = folds.slice(0, -1);
            expect(await read(), label("imported records")).toEqual(stamps(initial));
            const opened = await talk.pass(label("import"), session, original, initial, {
                oldestOnly: true,
            });
            expect(opened.outcome?.kind, label("real import pass")).toBe("applied");
            expect(opened.headings, label("visible import")).toContain("1-2");
            expect(await read(), label("keep imported identities")).toEqual(stamps(initial));

            // Undo and redo an uncovered suffix first, recording the old text of the tail messages.
            const shortened = original.slice(0, covered + 1 + roll(2));
            await talk.pass(label("undo"), session, shortened, initial);
            expect(await read(), label("undo of an uncovered suffix")).toEqual(stamps(initial));
            const redo = await talk.pass(label("redo"), session, original, initial);
            expect(await read(), label("redo of an uncovered suffix")).toEqual(stamps(initial));
            const rendered = { mid: `m${covered - 2}`, sequence: count - 1 };
            if (index < 2) {
                expect(redo.outcome, label("the pass before adding the tail")).toMatchObject({
                    kind: "applied",
                    boundary: rendered,
                });
                appendUnrendered(storePath, session, tail, label("add an unrendered fold"));
                expect(await read(), label("the tail is stored before the change")).toEqual(
                    stamps(folds),
                );
                const page = await stack.contextRequest(
                    { project_root: project, harness: "opencode", session },
                    { method: "transform.boundary", session_id: session },
                );
                expect((page.anchors as unknown[])[0], label("the tail is not rendered")).toEqual(
                    rendered,
                );
            }

            let changed: Row[];
            if (index === 0) {
                const edited = covered - 1;
                changed = original.map((message) =>
                    message.n === edited
                        ? { ...message, text: `revision ${seed} of message ${edited}` }
                        : message,
                );
                const editedId = `m${edited}`;
                const beforeSwitch = storedIdentity(storePath, session, editedId);
                const switched = await talk.pass(
                    label("switch with same-id edit"),
                    session,
                    changed,
                    folds,
                    {
                        oldestOnly: true,
                        switched: true,
                    },
                );
                const switchFrame = switched.sent.find(({ method }) => method === "transform");
                expect(switchFrame?.body.lineage_switched, label("the pass was switched")).toBe(
                    true,
                );
                expect(
                    switchFrame?.answer,
                    label("the switch is acknowledged at the intact prefix"),
                ).toMatchObject({
                    status: "ok",
                    boundary: rendered,
                    lineage_switch_consumed_id: 1,
                });
                expect(switched.outcome?.kind, label("the changed revision went out")).toBe(
                    "applied",
                );
                expect(await read(), label("switch cannot remove persisted folds")).toEqual(
                    stamps(folds),
                );
                // The next pass that may remove folds compares the message with this identity.
                expect(
                    storedIdentity(storePath, session, editedId),
                    label("the switch preserves the old identity"),
                ).toBe(beforeSwitch);
            } else if (index === 1) {
                // Keep the last fold's end, but delete the message inside it.
                changed = original.filter(({ n }) => n !== covered - 1);
            } else {
                // Put a live message between two seeded ranges; a heading alone cannot cover it.
                changed = [
                    ...original.slice(0, covered - 2),
                    { id: `gap-${seed}`, n: covered - 1.5, user: true, text: `gap ${seed}` },
                    ...original.slice(covered - 2),
                ];
            }
            // Use the same client and boundary after the switch. The other edits start a real
            // backward search at the fixture's older anchor.
            const examined = await talk.pass(
                label("whole cut examination"),
                session,
                changed,
                folds,
                index === 0 ? {} : { oldestOnly: true },
            );
            expect(examined.outcome?.kind, label("the changed window was applied")).toBe("applied");
            const after = await read();
            if (index < 2) {
                expect(
                    examined.outcome,
                    label("only the intact prefix was rendered"),
                ).toMatchObject({
                    boundary: rendered,
                });
                expect(after, label("only the disproved fold was cut")).toEqual(stamps(retained));
            } else {
                for (const stamp of stamps(retained))
                    expect(after, label("keep the intact prefix")).toContain(stamp);
            }

            if (index === 0) {
                // An undo can remove one or two of the remaining folded intervals. The redo
                // holds the old raw messages again; it cannot rely on the retired summaries.
                const kept = retained.slice(0, -(1 + roll(2)));
                const cut = changed.slice(0, kept.length * 2);
                const undone = await talk.pass(label("covered undo"), session, cut, folds, {
                    oldestOnly: true,
                });
                expect(undone.outcome?.kind, label("covered undo applied")).toBe("applied");
                expect(await read(), label("covered undo keeps only the intact prefix")).toEqual(
                    stamps(kept),
                );
                await talk.pass(label("covered redo"), session, changed, kept);
                expect(await read(), label("covered redo retains the surviving summaries")).toEqual(
                    stamps(kept),
                );
            }

            if (index === 1) {
                expect(await stack.backendRequestCount(), "no untracked fold before restart").toBe(
                    starts,
                );
                talk.close();
                await stack.restartHost();
                await awaitStore(stack, root);
                starts = await stack.backendRequestCount();
                talk = await connect();
                await talk.pass(label("restart at the retained cut"), session, changed, folds);
                expect(await read(), label("the surviving fold remains after reopen")).toEqual(
                    after,
                );
            }
        }

        // A separate, as-yet-unfolded session makes the request's null-vs-unknown distinction observable.
        const plain = Array.from({ length: 7 }, (_, index) => row(index + 1));
        const first = await talk.pass("cold first", COLD, plain, []);
        expect(first.outcome?.kind).toBe("applied");
        expect(first.sent.find(({ method }) => method === "transform")?.body.boundary).toBeNull();
        const grown = [...plain, row(8), row(9)];
        await talk.pass("null with lost reply", COLD, grown, [], { loseNull: true });
        for (const label of ["null after lost reply", "null after accepted replay"]) {
            const next = await talk.pass(label, COLD, grown, []);
            expect(next.outcome?.kind, label).toBe("applied");
            expect(
                next.sent
                    .filter(({ method }) => method.startsWith("transform"))
                    .map(({ method }) => method),
                label,
            ).toEqual(["transform"]);
            const request = next.sent.find(({ method }) => method === "transform")?.body;
            expect(request?.boundary, label).toBeNull();
            expect((request?.native_messages as unknown[]).map(nativeId), label).toEqual(
                grown.map(({ id }) => id),
            );
        }
        expect(
            await stack.backendRequestCount(),
            "only the pre-registered imported folds may cover rows",
        ).toBe(starts);
        expect(checkedPasses, "all seeded adapter steps were checked").toBe(20);
        console.log(
            `[own-summary walk] ${checkedPasses + 3} steps (${checkedPasses} adapter, 3 directed)`,
        );
    } finally {
        talk?.close();
        await stack.stop();
    }
}
