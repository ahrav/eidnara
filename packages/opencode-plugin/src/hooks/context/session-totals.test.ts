import { describe, expect, it, jest, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import * as logger from "../../shared/logger";
import { createSessionTotals, type Readings } from "./session-totals";

const S = "ses_one";
const TITLE = "eidnara-usage: what Eidnara's readings and summaries took";
const SINCE = Date.UTC(2027, 0, 1, 17);
const reasonOf = (model: string, session = S, since = "2027-01-01T17:00:00.000Z") =>
    `eidnara_summary, session ${session}, counted since ${since}, ${model}`;
/** A part's figure as OpenCode holds it: the count's name, its cost, and the five token counts. */
const figure = (
    reason: string,
    cost: number,
    [input, output, reasoning, read, write]: number[],
) => {
    return { reason, cost, tokens: { input, output, reasoning, cache: { read, write } } };
};
/** A `summary` row of `session.status`, as the wire has one for each model. */
const row = (model: string | undefined, [input, output, cache_read, cache_write]: number[]) => {
    const counted = { kind: "summary", calls: 2, unreported: 0, refused: 0 };
    return { ...counted, model, input, output, cache_read, cache_write };
};
/** USD for a million tokens, as OpenCode lists them. `other/unlisted` has no entry, and `other/odd` no price that is an amount. */
const PROVIDERS = [
    null,
    {
        id: "priced",
        models: { sonnet: { cost: { input: 3, output: 15, cache: { read: 0.3, write: 3.75 } } } },
    },
    {
        id: "other",
        models: {
            "org/haiku": { cost: { input: 1, output: 5, cache: { read: 0.1, write: 1.25 } } },
            odd: { cost: { input: "3", output: -15, cache: { read: Number.NaN, write: null } } },
        },
    },
];
/** The ids that the plugin gives the one message of its child and the part of a count, worked out here by its rule. */
const idFor = (kind: string, named: string) =>
    `${kind}_${createHash("sha256").update(named).digest("hex").slice(0, 26)}`;
const markOf = (child: string) => idFor("msg", child);

type Part = Record<string, unknown>;
/** OpenCode's store and the routes of it that the totals use. It replaces a part that is written again under its id. */
function openCode() {
    type Session = { parentID?: string; title?: string; time?: { created: number } };
    const sessions = new Map<string, Session>([[S, {}]]);
    /** Each message by its id, with its session. */
    const messages = new Map<string, string>();
    const parts = new Map<string, Part>();
    let made = 5000;
    const store = {
        sessions,
        status: new Map<string, unknown>(),
        /** OpenCode refuses each part, each message that no model answers, or the read of a child's message, or it
         * answers each part and holds none. */
        refuses: false as boolean | "message" | "read" | "hold",
        /** OpenCode's list of providers; an error where there is none. */
        prices: PROVIDERS as unknown,
        /** The directory that OpenCode named for each session; none where it has named none. */
        directory: "/project" as string | undefined,
        /** How often the daemon was asked for a session's status, and OpenCode for its list of prices. */
        asked: 0,
        lists: 0,
        /** Runs inside each write of a part, and inside each making of a session, ahead of the store's row. */
        midWrite: undefined as (() => unknown) | undefined,
        midCreate: undefined as (() => unknown) | undefined,
        /** What was made, written and taken off, in its order, and how often a session's children were asked for. */
        sent: [] as string[],
        looks: 0,
        /** Runs behind each such look. */
        afterLook: undefined as (() => unknown) | undefined,
        /** The children that the plugin was told of as its own. */
        known: [] as string[],
        /** A session as the person, OpenCode or another process of the plugin makes one, at the time `created`. Its
         * ids fall with time, as OpenCode's do. */
        create(
            body: { parentID?: string; title?: string },
            isOwn = false,
            created = 10_000 - made,
        ) {
            made -= 1;
            const session = `ses_${made}`;
            sessions.set(session, { ...body, time: { created } });
            if (isOwn) messages.set(markOf(session), session);
            return session;
        },
        /** A part of the count `name` in `child`, as another process of the plugin wrote it. */
        hold(child: string, name: string, reason: string, [cost, ...counts]: number[]) {
            const id = idFor("prt", `${child} ${name}`);
            const names = { id, sessionID: child, messageID: markOf(child), type: "step-finish" };
            parts.set(id, { ...names, ...figure(reason, cost, counts) });
        },
        children: (session: string) =>
            [...sessions]
                .filter(([, { parentID }]) => parentID === session)
                .map(([child, { title, time }]) => ({ id: child, title, parentID: session, time })),
        /** The parts of a step's end that `child` holds, without their names. */
        own: (child: string) =>
            [...parts.values()]
                .filter((part) => part.sessionID === child && part.type === "step-finish")
                .map(({ id: _, sessionID: __, messageID: ___, type: ____, ...figure }) => figure),
        /** What OpenCode counts in the children of `session`. */
        figures: (session: string) => store.children(session).flatMap(({ id }) => store.own(id)),
    };
    const answered = (data: unknown) => ({ data, response: {} });
    const refused = { error: { name: "UnknownError" }, response: {} };
    const missing = { error: { name: "NotFoundError" }, response: {} };
    type Asked = { path: Record<string, string>; query: Record<string, unknown>; body: never };
    const inProject = ({ query }: Asked) => query.directory === "/project";
    const client = {
        children: async (asked: Asked) => {
            const held = store.children(asked.path.id);
            store.looks += 1;
            store.afterLook?.();
            return sessions.has(asked.path.id) && inProject(asked) ? answered(held) : missing;
        },
        create: async ({ body }: Asked) => {
            await store.midCreate?.();
            store.sent.push("session");
            return answered({ id: store.create(body) });
        },
        delete: async ({ path }: Asked) => {
            store.sent.push("gone");
            for (const [id, part] of parts) if (part.sessionID === path.id) parts.delete(id);
            return sessions.delete(path.id) ? answered(true) : missing;
        },
        message: async ({ path }: Asked) => {
            if (store.refuses === "read") return refused;
            if (messages.get(path.messageID) !== path.id) return missing;
            const held = [...parts.values()].filter((part) => part.messageID === path.messageID);
            return answered({ info: { id: path.messageID }, parts: held });
        },
        prompt: async ({ path, body }: Asked) => {
            const { noReply, messageID } = body as { noReply?: boolean; messageID: string };
            // A call to a model is none that the totals may make, and the child's message has the id that they name.
            const isOwn =
                noReply === true && sessions.has(path.id) && messageID === markOf(path.id);
            if (!isOwn || store.refuses === "message") return refused;
            store.sent.push("message");
            messages.set(messageID, path.id);
            return answered({ info: { id: messageID }, parts: [] });
        },
        _client: {
            patch: async ({ path, body }: { path: Record<string, string>; body: Part }) => {
                store.sent.push("part");
                await store.midWrite?.();
                const { id, sessionID, messageID } = body;
                // OpenCode takes no part whose own names differ from those of its place. 1.15.0 takes one on a message
                // that is none.
                const isNamed = [sessionID, messageID, id].join() === Object.values(path).join();
                if (store.refuses === true || !isNamed) return refused;
                if (store.refuses !== "hold") parts.set(path.partID, body);
                return answered(body);
            },
            // OpenCode answers the take-off of a part that is none as that of one that is.
            delete: async ({ path }: { path: Record<string, string> }) => {
                if (parts.delete(path.partID)) store.sent.push("off");
                return answered(true);
            },
        },
    };
    // OpenCode lists the prices of the directory that is named.
    const providers = async (asked: Asked) => {
        store.lists += 1;
        return store.prices && inProject(asked) ? answered({ providers: store.prices }) : refused;
    };
    /** The totals of one instance of the plugin; `readings` is the process's, and `isRouted` whether the daemon answers it. */
    const plugin = (readings: Readings = new BoundedSessionMap(8), isRouted = true) =>
        createSessionTotals({
            client: { session: client, config: { providers } },
            status: async (sessionId) => {
                store.asked += 1;
                const status = store.status.has(sessionId) ? store.status.get(sessionId) : {};
                return isRouted && status ? { ok: true, root: "/project", ...status } : undefined;
            },
            directory: async () => store.directory,
            readings,
            own: (child) => store.known.push(child),
        });
    return { store, plugin };
}

const usage = (...rows: object[]) => ({ model_usage: { since_ms: SINCE, session: rows } });
const READING = [0.002787, 700, 25, 5, 40, 60];
const READ = figure("eidnara_extraction", 0.002787, [700, 25, 5, 40, 60]);
const TWICE = figure("eidnara_extraction", 0.005574, [1_400, 50, 10, 80, 120]);
/** What two summaries of `priced/sonnet` took, and their price by hand: 36,000 + 75,000 + 9,000 + 7,500 micro-USD. */
const SONNET = [12_000, 5_000, 30_000, 2_000];
const SUMMED = figure(reasonOf("priced/sonnet"), 0.1275, [12_000, 5_000, 0, 30_000, 2_000]);
/** The same count with a call more: 37,500 + 76,500 + 9,000 + 9,000 micro-USD. */
const MORE = [12_500, 5_100, 30_000, 2_400];
const GROWN = figure(SUMMED.reason, 0.132, [12_500, 5_100, 0, 30_000, 2_400]);
/** The daemon's count behind its restart: its own start, and 3,000 + 3,000 micro-USD. */
const ANEW = { ...row("priced/sonnet", [1_000, 200, 0, 0]), since_ms: SINCE + 3_600_000 };
const fresh = (session = S, since = "2027-01-01T18:00:00.000Z") =>
    figure(reasonOf("priced/sonnet", session, since), 0.006, [1_000, 200, 0, 0, 0]);

describe("OpenCode's own accounting of what Eidnara's calls took", () => {
    // Rejects a part on a message of the person's session, one part for all figures, a price of another model's, a cost
    // of the reading that is worked out anew, output that loses the reasoning of a reading, a row that is added without
    // a model, a whole count or a start, a price from another model where OpenCode lists none or one that is no amount
    // of at least zero, and a child that the plugin does not know for its own by its id.
    it("keeps a reading and two summaries by two models in a child of the session, each with its own figures", async () => {
        const { store, plugin } = openCode();
        const nameless = row(undefined, [9, 9, 9, 9]);
        const broken = { ...row("other/org/haiku", [9, 9, 9, 9]), input: 1.5 };
        const undated = { ...row("other/org/haiku", [9, 9, 9, 9]), since_ms: "then" };
        const named = [row("priced/sonnet", SONNET), row("other/org/haiku", [400, 100, 0, 0])];
        const unpriced = [row("other/unlisted", [800, 90, 70, 60]), row("other/odd", [5, 6, 7, 8])];
        store.status.set(S, usage(nameless, broken, undated, ...named, ...unpriced));
        const totals = plugin();
        totals.reading(S, READING);
        await totals.idle(S);
        // 400 and 500 micro-USD.
        const haiku = figure(reasonOf("other/org/haiku"), 0.0009, [400, 100, 0, 0, 0]);
        // `other/unlisted` has no price and `other/odd` none that is an amount: their tokens count at no cost.
        const unlisted = figure(reasonOf("other/unlisted"), 0, [800, 90, 0, 70, 60]);
        const odd = figure(reasonOf("other/odd"), 0, [5, 6, 0, 7, 8]);
        expect(store.figures(S)).toEqual([READ, SUMMED, haiku, unlisted, odd]);
        expect(store.own(S)).toEqual([]);
        expect(store.children(S).map(({ title }) => title)).toEqual([TITLE]);
        expect(new Set(store.known)).toEqual(new Set(store.children(S).map((child) => child.id)));
        expect(store.sent.slice(0, 2)).toEqual(["session", "message"]);
    });

    // Rejects a second child or a second part for a count that stands, a part that adds a difference to a count which
    // another process has written, a start that is taken from the status where the row has its own, a part that is
    // written again though it holds the count, and a count that a process with an older one puts in the place of a
    // larger one: the first process never saw the call more, and writes its old rows with the new one. Rejects a child
    // whose date stays that of its making, by which `opencode stats --days` would leave a count of today out.
    it("keeps nothing twice behind a restart of OpenCode or of the daemon, a second opening and a second process, and lets no count fall", async () => {
        const { store, plugin } = openCode();
        const first = plugin();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        await first.idle(S);
        // OpenCode starts again: the process remembers nothing, the session is opened twice and a turn ends.
        const restarted = plugin();
        await restarted.open(S);
        await restarted.open(S);
        await restarted.idle(S);
        expect(store.figures(S)).toEqual([SUMMED]);
        // The daemon counts a call more, and a turn ends in the second process alone.
        store.status.set(S, usage(row("priced/sonnet", MORE)));
        await restarted.idle(S);
        expect(store.figures(S)).toEqual([GROWN]);
        // The daemon starts again. Its count begins anew under the row's own start, and a turn ends in the first process.
        store.status.set(S, usage(ANEW));
        await first.idle(S);
        expect(store.figures(S)).toEqual([GROWN, fresh()]);
        await restarted.idle(S);
        expect(store.figures(S)).toEqual([GROWN, fresh()]);
        // The child's message goes once more behind each count that moved, which gives the child the day of that count.
        const moved = ["part", "message"];
        expect(store.sent).toEqual(["session", "message", "part", ...moved, ...moved]);
    });

    // Rejects an ask at each opening of a session, as each message of a run is one, an opening that keeps nothing of
    // what it asked, so that a summary which ended behind the last turn waits for a turn that may not come, and a child
    // for a session that the daemon gives this person no answer for, or one that is no `ok`, which can be another
    // person's.
    it("keeps what an opening asked until the daemon has answered once, and nothing where it gives no answer", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        for (const none of [undefined, { ok: false, ...usage(row("priced/sonnet", SONNET)) }]) {
            store.status.set(S, none);
            await totals.open(S);
            totals.reading(S, READING);
            await totals.idle(S);
        }
        expect([store.asked, store.sent]).toEqual([6, []]);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        await totals.open(S);
        expect(store.figures(S)).toEqual([TWICE, SUMMED]);
        await totals.open(S);
        expect(store.asked).toBe(7);
    });

    // Rejects readings that each instance of the plugin keeps to itself: a terminal that was started in another
    // directory reads for the session at its opening, and the daemon answers the session's own instance alone. Rejects
    // a reading that waits for a turn's end, a second part for the next one, and a count that begins at nothing in the
    // same part where the process had let the session's account go.
    it("keeps each reading at once in one part of the process, whichever instance of the plugin made it", async () => {
        const { store, plugin } = openCode();
        const readings: Readings = new BoundedSessionMap(8);
        const terminal = plugin(readings, false);
        const own = plugin(readings);
        terminal.reading(S, READING);
        await terminal.idle(S);
        expect(store.sent).toEqual([]);
        own.reading(S, READING);
        // No turn's end follows: the reading begins its own write.
        for (let turns = 0; store.figures(S).length === 0 && turns < 1_000; turns += 1)
            await Promise.resolve();
        expect(store.figures(S)).toEqual([TWICE]);
        readings.delete(S);
        own.reading(S, READING);
        await own.idle(S);
        expect(store.figures(S)).toEqual([TWICE, READ]);
        // No summary stands, so no list of prices was read.
        expect(store.lists).toBe(0);
    });

    // Rejects a reading that comes while a write is under way and is left to a turn's end that may not come, a fourth
    // write by itself where another child that was made ahead stands behind each one, and a reading that comes while
    // the last of those is under way and is left out.
    it("follows a write with one more for each reading that came meanwhile, and by itself three times at the most", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        store.midWrite = () => {
            store.midWrite = undefined;
            totals.reading(S, READING);
        };
        // One turn's end, and the only reading comes inside its write of the summary.
        await totals.idle(S);
        expect(store.figures(S)).toEqual([SUMMED, READ]);
        // Behind each look at the session's children stands one more child of the plugin's that was made ahead of the
        // last one, ten times over, and a reading comes inside the last write that follows by itself.
        let late = 10;
        store.afterLook = () => {
            if ((late -= 1) >= 0) store.create({ parentID: S, title: TITLE }, true, late);
            if (late === 3) totals.reading(S, READING);
        };
        store.status.set(S, usage(row("priced/sonnet", MORE)));
        store.looks = 0;
        await totals.idle(S);
        // Two looks a write: the turn's end, three by itself, and the one that the reading asked for.
        expect(store.looks).toBe(10);
        expect(store.figures(S)).toEqual([TWICE, GROWN]);
    });

    // Rejects a summary that is booked at no cost because OpenCode's list of prices did not come or came empty, and a
    // list that is read where no summary stands.
    it("keeps a summary out until OpenCode's prices are there", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.prices = undefined;
        totals.reading(S, READING);
        await totals.idle(S);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        for (const none of [undefined, []]) {
            store.prices = none;
            await totals.idle(S);
            expect(store.figures(S)).toEqual([READ]);
        }
        store.prices = PROVIDERS;
        await totals.idle(S);
        expect(store.figures(S)).toEqual([READ, SUMMED]);
        expect(store.sent).toEqual(["session", "message", "part", "part", "message"]);
    });

    // Rejects a fork that writes into the child of the session it was cut from, a count of that session that a
    // fork's child passes for, and one part for the counts that the daemon keeps for one session under two roots.
    it("keeps a fork's own summaries in a child of the fork, and a count for each project root", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        await totals.idle(S);
        // OpenCode copies a session's messages into a fork, and none of its children.
        const fork = store.create({ title: "A fork" });
        store.status.set(fork, usage(ANEW));
        await totals.idle(fork);
        expect(store.figures(fork)).toEqual([fresh(fork)]);
        // The session goes on under another root, where the daemon counts anew from the same start.
        store.status.set(S, { ...usage(row("priced/sonnet", MORE)), root: "/elsewhere" });
        await totals.idle(S);
        expect(store.figures(S)).toEqual([SUMMED, GROWN]);
    });

    // Rejects a line in the log for each refusal, a refusal that the session's event hears of as an error, a count
    // that a refusal drops, a child that is made anew for each try or stays without its message, a part that is sent
    // with no message of the child's to stand on, a child in a directory that OpenCode did not name for the session,
    // and a child under a session that is gone: OpenCode makes one all the same.
    it("logs a refused write once a session, and keeps the count when OpenCode takes the part", async () => {
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        try {
            const { store, plugin } = openCode();
            const totals = plugin();
            // OpenCode does not answer for the session's children in the directory, and then names none for it.
            store.directory = "/elsewhere";
            totals.reading(S, READING);
            await totals.idle(S);
            const looks = store.looks;
            store.directory = undefined;
            await totals.idle(S);
            expect([store.sent, store.looks - looks, warn.mock.calls.length]).toEqual([[], 0, 1]);
            store.directory = "/project";
            store.refuses = "message";
            await totals.idle(S);
            expect([store.children(S), store.sent]).toEqual([[], ["session", "gone"]]);
            store.refuses = true;
            await totals.idle(S);
            expect(store.figures(S)).toEqual([]);
            expect(warn.mock.calls.map(([session]) => session)).toEqual([S]);
            store.refuses = false;
            await totals.idle(S);
            expect(store.figures(S)).toEqual([READ]);
            expect(store.children(S)).toHaveLength(1);
            // Her session goes between the look at its children and the making of a child, and then for good. The
            // child goes at once, also where OpenCode then takes no part of it.
            const gone = store.create({});
            store.midCreate = () => store.sessions.delete(gone);
            store.refuses = true;
            totals.reading(gone, READING);
            await totals.idle(gone);
            store.refuses = false;
            totals.reading(gone, READING);
            await totals.idle(gone);
            expect([...store.sessions.keys()]).toEqual([S, store.children(S)[0]?.id]);
        } finally {
            warn.mockRestore();
        }
    });

    // Rejects a child that is taken for the plugin's own by its name, which a person can give to a session of her own
    // or take from the plugin's; a second child that is deleted with a count which only it holds; one count that stands
    // in both children; a second child without a count that stays; and a write into a child whose message cannot be read.
    it("knows its child by the child's own message, keeps the first of two, and takes off the other's parts of its counts", async () => {
        const { store, plugin } = openCode();
        const hers = store.create({ parentID: S, title: TITLE });
        const first = store.create({ parentID: S, title: TITLE }, true);
        const spare = store.create({ parentID: S, title: TITLE }, true);
        const second = store.create({ parentID: S, title: TITLE }, true);
        const alsoHers = store.create({ parentID: S, title: TITLE });
        // OpenCode's ids fall with time: the child that was made first has the largest one of the plugin's three.
        expect(second < spare && spare < first && first < hers).toBe(true);
        // The second child holds a reading of a process that is gone, and the summary's count with a call more. The
        // spare one holds the summary's older count alone.
        const summary = `${SUMMED.reason} under /project`;
        store.hold(second, "a reading of a process that is gone", READ.reason, READING);
        store.hold(second, summary, SUMMED.reason, [0.132, 12_500, 5_100, 0, 30_000, 2_400]);
        store.hold(spare, summary, SUMMED.reason, [0.1275, 12_000, 5_000, 0, 30_000, 2_000]);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        const totals = plugin();
        store.refuses = "read";
        await totals.idle(S);
        expect(store.sent).toEqual([]);
        // OpenCode answers the part and holds none of it: the other children keep theirs.
        store.refuses = "hold";
        await totals.idle(S);
        expect([store.own(second).length, store.own(spare).length]).toEqual([2, 1]);
        store.sent.length = 0;
        store.refuses = false;
        await totals.idle(S);
        // The child that was made first is the one, and it gets the largest of the three counts. The second child
        // keeps the reading that only it holds; the spare one holds nothing any more and goes; hers are not touched.
        expect(store.children(S).map(({ id }) => id)).toEqual([hers, first, second, alsoHers]);
        expect([store.own(first), store.own(second)]).toEqual([[GROWN], [READ]]);
        expect(store.sent).toEqual(["part", "message", "off", "gone", "off"]);
        // A child that she gave another name is found again by its message, and none is made beside it.
        const fork = store.create({ title: "A fork" });
        const renamed = store.create({ parentID: fork, title: "A name that she gave it" }, true);
        store.status.set(fork, usage(ANEW));
        await totals.idle(fork);
        expect(store.children(fork).map(({ id }) => id)).toEqual([renamed]);
        expect(store.own(renamed)).toEqual([fresh(fork)]);
    });

    // Rejects a process that goes on with the child that it made where another process made one ahead of it in the
    // same instant, a part of a count that stays in the child which lost, so that the figures stand in both, and a
    // choice by the smaller id: OpenCode's ids fall with time, so the process of the first child never sees the other.
    it("writes once more to a child that was made ahead of its own, and takes its own parts off the other", async () => {
        const { store, plugin } = openCode();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        const totals = plugin();
        totals.reading(S, READING);
        let other = "";
        // Another process looked at the children in the same instant, and made its child a moment ahead of this one.
        store.midWrite = () => {
            store.midWrite = undefined;
            other = store.create({ parentID: S, title: TITLE }, true, 0);
        };
        await totals.idle(S);
        // A child that is made behind the first one changes nothing of that.
        const late = store.create({ parentID: S, title: TITLE }, true);
        store.status.set(S, usage(row("priced/sonnet", MORE)));
        await totals.idle(S);
        expect(store.children(S).map((child) => child.id)).toEqual([other]);
        expect(store.sessions.has(late)).toBe(false);
        expect(store.own(other)).toEqual([READ, GROWN]);
    });

    // Rejects a send of a part that OpenCode never answers and that holds each later write of the session back.
    it("gives a write up that OpenCode does not answer, and writes the whole count with the next one", async () => {
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        jest.useFakeTimers();
        try {
            const { store, plugin } = openCode();
            const totals = plugin();
            store.midWrite = () => new Promise(() => {});
            store.status.set(S, usage(row("priced/sonnet", SONNET)));
            const ended = totals.idle(S);
            for (let turns = 0; !store.sent.includes("part") && turns < 1_000; turns += 1)
                await Promise.resolve();
            jest.advanceTimersByTime(2_000);
            // The clock stands: a write that waits on is not waited for.
            for (let turns = 0; turns < 1_000; turns += 1) await Promise.resolve();
            expect(warn).toHaveBeenCalledTimes(1);
            await ended;
            store.midWrite = undefined;
            await totals.idle(S);
            expect(store.figures(S)).toEqual([SUMMED]);
        } finally {
            jest.useRealTimers();
            warn.mockRestore();
        }
    });
});
