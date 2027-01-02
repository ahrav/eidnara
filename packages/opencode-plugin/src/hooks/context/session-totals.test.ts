import { describe, expect, it, spyOn } from "bun:test";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import * as logger from "../../shared/logger";
import { createSessionTotals, type Readings } from "./session-totals";

const S = "ses_one";
const TITLE = "eidnara-usage: what Eidnara's readings and summaries took";
const SINCE = Date.UTC(2027, 0, 1, 17);
const reasonOf = (model: string, session = S, since = "2027-01-01T17:00:00.000Z") =>
    `eidnara_summary, session ${session}, counted since ${since}, ${model}`;
const tokensOf = ([input, output, reasoning, read, write]: number[]) => ({
    input,
    output,
    reasoning,
    cache: { read, write },
});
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

/** OpenCode's store and the routes of it that the totals use. It replaces a part that is written again under its id. */
function openCode() {
    const sessions = new Map<string, { parentID?: string; title?: string }>([[S, {}]]);
    const messages = new Map<string, string>();
    const parts = new Map<string, Record<string, unknown>>();
    let made = 0;
    const id = (prefix: string) => `${prefix}_${String(++made).padStart(4, "0")}`;
    const store = {
        sessions,
        status: new Map<string, unknown>(),
        /** OpenCode refuses each part, or each message that no model answers. */
        refuses: false as boolean | "message",
        /** OpenCode's list of providers; an error where there is none. */
        prices: PROVIDERS as unknown,
        /** How often the daemon was asked for a session's status. */
        asked: 0,
        /** Runs inside each write of a part, ahead of the store's row. */
        midWrite: undefined as (() => unknown) | undefined,
        /** What was made and written, in its order. */
        sent: [] as string[],
        /** The children that the plugin was told of as its own. */
        known: [] as string[],
        /** A session of `body`, as the person or the plugin makes one. */
        create(body: { parentID?: string; title?: string }) {
            const session = id("ses");
            sessions.set(session, body);
            return session;
        },
        /** A message in `session` that no model answers. */
        say(session: string) {
            const message = id("msg");
            messages.set(message, session);
            return message;
        },
        children: (session: string) =>
            [...sessions]
                .filter(([, { parentID }]) => parentID === session)
                .map(([child, { title }]) => ({ id: child, title, parentID: session })),
        /** What OpenCode counts in the children of `session`: each part of a step's end, without its names. */
        figures(session: string) {
            const own = new Set(store.children(session).map((child) => child.id));
            return [...parts.values()]
                .filter((part) => own.has(String(part.sessionID)) && part.type === "step-finish")
                .map(({ id: _, sessionID: __, messageID: ___, type: ____, ...figure }) => figure);
        },
        /** The parts that `session` holds itself. */
        own: (session: string) => [...parts.values()].filter((part) => part.sessionID === session),
    };
    const answered = (data: unknown) => ({ data, response: {} });
    const refused = { error: { _tag: "BadRequest" }, response: {} };
    type Asked = { path: Record<string, string>; query: Record<string, unknown>; body: never };
    const client = {
        children: async ({ path }: Asked) =>
            sessions.has(path.id) ? answered(store.children(path.id)) : refused,
        create: async ({ body }: Asked) => {
            store.sent.push("session");
            return answered({ id: store.create(body) });
        },
        delete: async ({ path }: Asked) => {
            store.sent.push("delete");
            return sessions.delete(path.id) ? answered(true) : refused;
        },
        messages: async ({ path }: Asked) => {
            const held = [...messages].filter(([, session]) => session === path.id);
            return answered(held.map(([message]) => ({ info: { id: message } })));
        },
        prompt: async ({ path, body }: Asked) => {
            // A call to a model is none that the totals may make.
            const isOwn = (body as { noReply?: boolean }).noReply === true && sessions.has(path.id);
            if (!isOwn || store.refuses === "message") return refused;
            store.sent.push("message");
            return answered({ info: { id: store.say(path.id) }, parts: [] });
        },
        _client: {
            patch: async ({
                path,
                body,
            }: {
                path: Record<string, string>;
                body: Record<string, unknown>;
            }) => {
                store.sent.push("part");
                await store.midWrite?.();
                const { id: part, sessionID, messageID } = body;
                // OpenCode takes no part whose own names differ from those of its place. 1.15.0 takes one on a message
                // that is none.
                const isNamed = [sessionID, messageID, part].join() === Object.values(path).join();
                if (store.refuses === true || !isNamed) return refused;
                parts.set(path.partID, body);
                return answered(body);
            },
        },
    };
    // OpenCode lists the prices of the directory that is named, and the session's is `/project`.
    const providers = async ({ query }: { query: { directory: string } }) =>
        store.prices && query.directory === "/project"
            ? answered({ providers: store.prices })
            : refused;
    /** The totals of one instance of the plugin; `readings` is the process's, and `isRouted` whether the daemon answers it. */
    const plugin = (readings: Readings = new BoundedSessionMap(8), isRouted = true) =>
        createSessionTotals({
            client: { session: client, config: { providers } },
            status: async (sessionId) => {
                store.asked += 1;
                const status = store.status.has(sessionId) ? store.status.get(sessionId) : {};
                return isRouted ? status : undefined;
            },
            directory: () => "/project",
            readings,
            own: (child) => store.known.push(child),
        });
    return { store, plugin };
}

const usage = (...rows: object[]) => ({ model_usage: { since_ms: SINCE, session: rows } });
const READING = [0.002787, 700, 25, 5, 40, 60];
const READ = {
    reason: "eidnara_extraction",
    cost: 0.002787,
    tokens: tokensOf([700, 25, 5, 40, 60]),
};
/** What two summaries of `priced/sonnet` took, and their price by hand: 36,000 + 75,000 + 9,000 + 7,500 micro-USD. */
const SONNET = [12_000, 5_000, 30_000, 2_000];
const SUMMED = {
    reason: reasonOf("priced/sonnet"),
    cost: 0.1275,
    tokens: tokensOf([12_000, 5_000, 0, 30_000, 2_000]),
};
/** The same count with a call more: 37,500 + 76,500 + 9,000 + 9,000 micro-USD. */
const MORE = [12_500, 5_100, 30_000, 2_400];
const GROWN = { ...SUMMED, cost: 0.132, tokens: tokensOf([12_500, 5_100, 0, 30_000, 2_400]) };

describe("OpenCode's own accounting of what Eidnara's calls took", () => {
    // Rejects a part on a message of the person's session, one part for all figures, a price of another model's, a cost
    // of the reading that is worked out anew, output that loses the reasoning of a reading, a row that is added without
    // a model, a whole count or a start, a price from another model where OpenCode lists none or one that is no amount
    // of at least zero, and a child that the plugin does not know for its own by its name and its id.
    it("keeps a reading and two summaries by two models in a child of the session, each with its own figures", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        const nameless = row(undefined, [9, 9, 9, 9]);
        const broken = { ...row("other/org/haiku", [9, 9, 9, 9]), input: 1.5 };
        const undated = { ...row("other/org/haiku", [9, 9, 9, 9]), since_ms: "then" };
        const named = [row("priced/sonnet", SONNET), row("other/org/haiku", [400, 100, 0, 0])];
        const unpriced = [row("other/unlisted", [800, 90, 70, 60]), row("other/odd", [5, 6, 7, 8])];
        store.status.set(S, usage(nameless, broken, undated, ...named, ...unpriced));
        totals.reading(S, READING);
        await totals.idle(S);
        // 400 and 500 micro-USD.
        const haiku = {
            reason: reasonOf("other/org/haiku"),
            cost: 0.0009,
            tokens: tokensOf([400, 100, 0, 0, 0]),
        };
        // `other/unlisted` has no price and `other/odd` none that is an amount: their tokens count at no cost.
        const unlisted = { cost: 0, tokens: tokensOf([800, 90, 0, 70, 60]) };
        const free = [
            { reason: reasonOf("other/unlisted"), ...unlisted },
            { reason: reasonOf("other/odd"), cost: 0, tokens: tokensOf([5, 6, 0, 7, 8]) },
        ];
        expect(store.figures(S)).toEqual([READ, SUMMED, haiku, ...free]);
        expect(store.own(S)).toEqual([]);
        expect(store.children(S).map(({ title }) => title?.slice(0, 8))).toEqual(["eidnara-"]);
        expect(new Set(store.known)).toEqual(new Set(store.children(S).map((child) => child.id)));
        expect(store.sent.slice(0, 2)).toEqual(["session", "message"]);
    });

    // Rejects a second child or a second part for a count that stands, a part that adds a difference to a count which
    // another process has written, and a start that is taken from the status where the row has its own.
    it("keeps nothing twice behind a restart of OpenCode or of the daemon, a second opening and a second process", async () => {
        const { store, plugin } = openCode();
        const first = plugin();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        await first.idle(S);
        // OpenCode starts again: the process remembers nothing, the session is opened twice and a turn ends.
        const restarted = plugin();
        await restarted.ask(S);
        await restarted.ask(S);
        await restarted.idle(S);
        expect(store.figures(S)).toEqual([SUMMED]);
        // The daemon counts a call more, and a turn ends in the process that wrote first and then in the second one.
        store.status.set(S, usage(row("priced/sonnet", MORE)));
        await first.idle(S);
        await restarted.idle(S);
        expect(store.figures(S)).toEqual([GROWN]);
        // The daemon starts again. Its count begins anew under the row's own start, and what it counts is of new calls.
        const anew = { ...row("priced/sonnet", [1_000, 200, 0, 0]), since_ms: SINCE + 3_600_000 };
        store.status.set(S, usage(anew));
        await first.idle(S);
        await restarted.idle(S);
        const reason = reasonOf("priced/sonnet", S, "2027-01-01T18:00:00.000Z");
        const fresh = { reason, cost: 0.006, tokens: tokensOf([1_000, 200, 0, 0, 0]) };
        expect(store.figures(S)).toEqual([GROWN, fresh]);
        expect(store.sent.filter((what) => what !== "part")).toEqual(["session", "message"]);
    });

    // Rejects an ask at each opening of a session, as each message of a run is one, and a child for a session that the
    // daemon gives this person no answer for, which can be another person's.
    it("asks at openings until the daemon has answered once, and keeps nothing where it gives no answer", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.status.set(S, undefined);
        await totals.ask(S);
        totals.reading(S, READING);
        await totals.idle(S);
        expect([store.asked, store.sent]).toEqual([3, []]);
        store.status.delete(S);
        await totals.ask(S);
        await totals.ask(S);
        expect(store.asked).toBe(4);
        await totals.idle(S);
        expect(store.figures(S)).toEqual([READ]);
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
        const twice = { ...READ, cost: 0.005574, tokens: tokensOf([1_400, 50, 10, 80, 120]) };
        expect(store.figures(S)).toEqual([twice]);
        readings.delete(S);
        own.reading(S, READING);
        await own.idle(S);
        expect(store.figures(S)).toEqual([twice, READ]);
    });

    // Rejects a reading that comes while a write is under way and is left to a turn's end that may not come.
    it("follows a write with one more where a reading came meanwhile", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.midWrite = () => {
            store.midWrite = undefined;
            totals.reading(S, READING);
        };
        totals.reading(S, READING);
        await totals.idle(S);
        const twice = { ...READ, cost: 0.005574, tokens: tokensOf([1_400, 50, 10, 80, 120]) };
        expect(store.figures(S)).toEqual([twice]);
    });

    // Rejects a summary that is booked at no cost because OpenCode's list of prices did not come.
    it("keeps a summary out until OpenCode's prices are there", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        store.prices = undefined;
        await totals.idle(S);
        expect(store.figures(S)).toEqual([]);
        store.prices = PROVIDERS;
        await totals.idle(S);
        expect(store.figures(S)).toEqual([SUMMED]);
    });

    // Rejects a fork that writes into the child of the session it was cut from, and a count of that session that a
    // fork's child passes for.
    it("keeps a fork's own summaries in a child of the fork", async () => {
        const { store, plugin } = openCode();
        const totals = plugin();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        await totals.idle(S);
        // OpenCode copies a session's messages into a fork, and none of its children.
        const fork = store.create({ title: "A fork" });
        store.status.set(fork, usage(row("priced/sonnet", [1_000, 200, 0, 0])));
        await totals.idle(fork);
        const own = {
            reason: reasonOf("priced/sonnet", fork),
            cost: 0.006,
            tokens: tokensOf([1_000, 200, 0, 0, 0]),
        };
        expect(store.figures(fork)).toEqual([own]);
        store.status.set(S, usage(row("priced/sonnet", MORE)));
        await totals.idle(S);
        expect(store.figures(S)).toEqual([GROWN]);
    });

    // Rejects a line in the log for each refusal, a refusal that the session's event hears of as an error, a count
    // that a refusal drops, a child that is made anew for each try, a part that is sent with no message of the child's
    // to stand on, and a child under a session that is gone: OpenCode makes one all the same.
    it("logs a refused write once a session, and keeps the count when OpenCode takes the part", async () => {
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        try {
            const { store, plugin } = openCode();
            const totals = plugin();
            store.refuses = "message";
            totals.reading(S, READING);
            await totals.idle(S);
            store.refuses = true;
            await totals.idle(S);
            expect(store.figures(S)).toEqual([]);
            expect(warn.mock.calls.map(([session]) => session)).toEqual([S]);
            store.refuses = false;
            await totals.idle(S);
            expect(store.figures(S)).toEqual([READ]);
            store.sessions.delete(S);
            totals.reading(S, READING);
            await totals.idle(S);
            expect(store.sent.filter((what) => what !== "part")).toEqual(["session", "message"]);
        } finally {
            warn.mockRestore();
        }
    });

    // Rejects a figure that stands twice where two processes made a child each in one instant, a child of another kind
    // that is taken for the one of the figures, and a child without its message that gets no part.
    it("keeps the first of two children of its name, deletes the other, and leaves a child of another kind alone", async () => {
        const { store, plugin } = openCode();
        const other = store.create({ parentID: S, title: "eidnara-context_researcher" });
        const first = store.create({ parentID: S, title: TITLE });
        const second = store.create({ parentID: S, title: TITLE });
        store.say(second);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        await plugin().idle(S);
        expect(store.children(S).map((child) => child.id)).toEqual([other, first]);
        expect(store.own(first).map(({ reason }) => reason)).toEqual([SUMMED.reason]);
        expect(store.sent).toEqual(["delete", "message", "part"]);
    });

    // Rejects a process that goes on with the child that it made where another process made one with a smaller id in
    // the same instant: the figures would stand in both.
    it("writes once more to a child with a smaller id that came meanwhile, and deletes its own", async () => {
        const { store, plugin } = openCode();
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        store.midWrite = () => {
            store.midWrite = undefined;
            store.sessions.set("ses_0000", { parentID: S, title: TITLE });
        };
        await plugin().idle(S);
        expect(store.children(S).map((child) => child.id)).toEqual(["ses_0000"]);
        expect(store.own("ses_0000").map(({ reason }) => reason)).toEqual([SUMMED.reason]);
    });
});
