import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as logger from "../../shared/logger";
import { Database } from "../../shared/sqlite";
import { closeReadOnlySessionDb } from "./read-session-db";
import { createSessionTotals } from "./session-totals";

const S = "ses_one";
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
const row = (model: string | undefined, [input, output, cache_read, cache_write]: number[]) => ({
    kind: "summary",
    calls: 2,
    unreported: 0,
    refused: 0,
    model,
    input,
    output,
    cache_read,
    cache_write,
});
/** USD for a million tokens, as OpenCode lists them. `other/unlisted` has no entry. */
const PROVIDERS = [
    {
        id: "priced",
        models: { sonnet: { cost: { input: 3, output: 15, cache: { read: 0.3, write: 3.75 } } } },
    },
    {
        id: "other",
        models: { haiku: { cost: { input: 1, output: 5, cache: { read: 0.1, write: 1.25 } } } },
    },
];

let directory = "";
beforeEach(() => {
    directory = mkdtempSync(join(tmpdir(), "eidnara-totals-"));
    process.env.OPENCODE_DB = join(directory, "opencode.db");
});
afterEach(() => {
    closeReadOnlySessionDb();
    delete process.env.OPENCODE_DB;
    rmSync(directory, { recursive: true, force: true });
});

/** OpenCode's store, and the routes of it that the totals use, over a database of its own. */
function openCode() {
    const db = new Database(process.env.OPENCODE_DB as string);
    for (const [table, owner] of [
        ["message", ""],
        ["part", "message_id TEXT, "],
    ])
        db.exec(`CREATE TABLE ${table} (id TEXT PRIMARY KEY, ${owner}session_id TEXT, data TEXT)`);
    let made = 0;
    const id = (prefix: string) => `${prefix}_${String(++made).padStart(4, "0")}`;
    const store = {
        status: new Map<string, unknown>(),
        undone: new Set<string>(),
        deleted: new Set<string>(),
        refuses: false,
        /** Runs inside each write of a part, behind the plugin's send and ahead of the store's row. */
        midWrite: undefined as (() => unknown) | undefined,
        sent: [] as string[],
        /** A message of `role`; an answer is a finished one unless `info` says otherwise. */
        add(session: string, role: "user" | "assistant", info: object = {}, parts: object[] = []) {
            const message = id("msg");
            const done = role === "assistant" ? { finish: "stop", time: { completed: 2 } } : {};
            const data = JSON.stringify({ role, ...done, ...info });
            db.prepare("INSERT INTO message VALUES (?, ?, ?)").run(message, session, data);
            for (const part of parts) store.part(session, message, id("prt"), part);
            return message;
        },
        part(session: string, message: string, part: string, data: object) {
            db.prepare("INSERT INTO part VALUES (?, ?, ?, ?)").run(
                part,
                message,
                session,
                JSON.stringify(data),
            );
        },
        /** The session's messages as OpenCode hands them to a pass and to a reader of its API. */
        window(session: string) {
            const messages = db.prepare(
                "SELECT id, data FROM message WHERE session_id = ? ORDER BY id",
            );
            const parts = db.prepare("SELECT id, data FROM part WHERE message_id = ? ORDER BY id");
            return (messages.all(session) as { id: string; data: string }[]).map((message) => ({
                info: { id: message.id, sessionID: session, ...JSON.parse(message.data) },
                parts: (parts.all(message.id) as { id: string; data: string }[]).map((part) => ({
                    id: part.id,
                    ...JSON.parse(part.data),
                })),
            }));
        },
        /** Each part of Eidnara's in the session, with the message that holds it and without its id. */
        /** Takes a message away with its parts, as OpenCode does with what was undone. */
        remove(message: string) {
            db.prepare("DELETE FROM part WHERE message_id = ?").run(message);
            db.prepare("DELETE FROM message WHERE id = ?").run(message);
        },
        figures(session: string) {
            return store
                .window(session)
                .flatMap(({ info, parts }) =>
                    parts
                        .filter((part) => String(part.reason).startsWith("eidnara_"))
                        .map(({ id: _, type: __, ...figure }) => ({ message: info.id, ...figure })),
                );
        },
    };
    return store;
}

type Store = ReturnType<typeof openCode>;

/** The totals of one OpenCode process over `store`, with the client that OpenCode hands a plugin. */
function pluginOver(store: Store) {
    const db = new Database(process.env.OPENCODE_DB as string);
    const answered = (data: unknown) => ({ data, response: {} });
    const refused = { error: { _tag: "BadRequest" }, response: {} };
    const session = {
        get: async ({ path }: { path: { id: string } }) =>
            store.deleted.has(path.id)
                ? refused
                : answered({ id: path.id, revert: store.undone.has(path.id) ? {} : undefined }),
        messages: async ({ path, query }: { path: { id: string }; query: { limit: number } }) =>
            answered(store.window(path.id).slice(-query.limit)),
        _client: {
            patch: async ({ path, body }: { path: Record<string, string>; body: object }) => {
                store.sent.push("patch");
                await store.midWrite?.();
                await Promise.resolve();
                if (store.refuses) return refused;
                const {
                    id: _,
                    sessionID: __,
                    messageID: ___,
                    ...data
                } = body as Record<string, unknown>;
                store.part(path.sessionID, path.messageID, path.partID, data);
                return answered(body);
            },
            delete: async ({ path }: { path: Record<string, string> }) => {
                store.sent.push("delete");
                db.prepare("DELETE FROM part WHERE id = ?").run(path.partID);
                return answered(true);
            },
        },
    };
    const config = { providers: async () => answered({ providers: PROVIDERS }) };
    return createSessionTotals({
        client: { session, config },
        status: async (sessionId) => store.status.get(sessionId),
        directory: () => "/project",
    });
}

type Totals = ReturnType<typeof pluginOver>;

/** One turn of `session`: a prompt, the pass that takes the session as it stands, an answer, the idle session. */
async function turn(store: Store, totals: Totals, session = S): Promise<string> {
    store.add(session, "user");
    await totals.passTakes(session, store.window(session));
    const answer = store.add(session, "assistant");
    await totals.idle(session);
    return answer;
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

describe("OpenCode's own totals of a session", () => {
    // Rejects one part for all figures, a price of another model's, a cost of the reading that is worked out anew, output
    // that loses the reasoning of a reading, and a row without a model that is added at no price.
    it("puts a reading and two summaries by two models onto the newest answer, each with its own figures", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        const nameless = row(undefined, [9, 9, 9, 9]);
        store.status.set(
            S,
            usage(nameless, row("priced/sonnet", SONNET), row("other/haiku", [400, 100, 0, 0])),
        );
        totals.reading(S, READING);
        const answer = await turn(store, totals);
        expect(store.figures(S)).toEqual([
            { message: answer, ...READ },
            { message: answer, ...SUMMED },
            // 400 and 500 micro-USD.
            {
                message: answer,
                reason: reasonOf("other/haiku"),
                cost: 0.0009,
                tokens: tokensOf([400, 100, 0, 0, 0]),
            },
        ]);
    });

    // Rejects a count of what was added that lives in one process alone, a sum over the parts that leaves the start of the
    // count out, and a start that is taken from the status where the row has its own.
    it("adds nothing twice behind a restart of OpenCode or of the daemon, a second opening and a second process", async () => {
        const store = openCode();
        const first = pluginOver(store);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        const once = [{ message: await turn(store, first), ...SUMMED }];
        expect(store.figures(S)).toEqual(once);
        // OpenCode starts again: the process remembers nothing, the session is opened and a turn ends.
        const restarted = pluginOver(store);
        await restarted.ask(S);
        await turn(store, restarted);
        // The session is opened once more in that process.
        await restarted.ask(S);
        await turn(store, restarted);
        expect(store.figures(S)).toEqual(once);
        // The daemon counts a call more, and a turn ends in the process that wrote first and then in the second one.
        store.status.set(S, usage(row("priced/sonnet", [12_500, 5_100, 30_000, 2_400])));
        const more = await turn(store, first);
        await turn(store, restarted);
        // 1,500 + 1,500 + 1,500 micro-USD.
        const grown = {
            message: more,
            ...SUMMED,
            cost: 0.0045,
            tokens: tokensOf([500, 100, 0, 0, 400]),
        };
        expect(store.figures(S)).toEqual([...once, grown]);
        // The daemon starts again. Its count begins anew under the row's own start, and what it counts is of new calls.
        const anew = { ...row("priced/sonnet", [1_000, 200, 0, 0]), since_ms: SINCE + 3_600_000 };
        store.status.set(S, usage(anew));
        const behind = await turn(store, first);
        await turn(store, restarted);
        const reason = reasonOf("priced/sonnet", S, "2027-01-01T18:00:00.000Z");
        const fresh = {
            message: behind,
            reason,
            cost: 0.006,
            tokens: tokensOf([1_000, 200, 0, 0, 0]),
        };
        expect(store.figures(S)).toEqual([...once, grown, fresh]);
    });

    // Rejects a sum over the parts that leaves the session's name out of the `reason`.
    it("adds a fork's own summaries in full beside the figures that its copied answers carry", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        // OpenCode copies each message with its parts, so a fork holds the figures of the session it was cut from.
        const copied = store.add("ses_fork", "assistant", {}, [{ type: "step-finish", ...SUMMED }]);
        const carried = [{ message: copied, ...SUMMED }];
        await turn(store, totals, "ses_fork");
        expect(store.figures("ses_fork")).toEqual(carried);
        store.status.set("ses_fork", usage(row("priced/sonnet", [1_000, 200, 0, 0])));
        const answer = await turn(store, totals, "ses_fork");
        const reason = reasonOf("priced/sonnet", "ses_fork");
        const own = {
            message: answer,
            reason,
            cost: 0.006,
            tokens: tokensOf([1_000, 200, 0, 0, 0]),
        };
        expect(store.figures("ses_fork")).toEqual([...carried, own]);
    });

    // Rejects a write into a session that is being undone, and a summary that the process which wrote it adds again once
    // the undo has taken it away, by itself or with the next call that the daemon counts.
    it("writes nothing while an undo is open, and adds no summary again that an undo took away", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        const undone = await turn(store, totals);
        // The person undoes that turn: OpenCode marks the session, and takes the messages away at the next prompt.
        store.undone.add(S);
        totals.reading(S, READING);
        await totals.idle(S);
        expect(store.figures(S)).toEqual([{ message: undone, ...SUMMED }]);
        store.remove(undone);
        store.undone.delete(S);
        const answer = await turn(store, totals);
        expect(store.figures(S)).toEqual([{ message: answer, ...READ }]);
        store.status.set(S, usage(row("priced/sonnet", [12_500, 5_100, 30_000, 2_400])));
        const next = await turn(store, totals);
        const grown = {
            message: next,
            ...SUMMED,
            cost: 0.0045,
            tokens: tokensOf([500, 100, 0, 0, 400]),
        };
        expect(store.figures(S)).toEqual([{ message: answer, ...READ }, grown]);
    });

    // Rejects a write onto a message that OpenCode can still change or take away, and a figure that is dropped there.
    it.each<[string, (store: Store) => unknown]>([
        ["an answer that is not finished", (store) => store.add(S, "assistant", { time: {} })],
        [
            "an answer that calls a tool",
            (store) => store.add(S, "assistant", { finish: "tool-calls" }),
        ],
        ["an answer that ended in an error", (store) => store.add(S, "assistant", { error: {} })],
        ["the summary of a compaction", (store) => store.add(S, "assistant", { summary: true })],
        ["a message of the user", (store) => store.add(S, "user")],
        ["of a deleted session", (store) => store.deleted.add(store.add(S, "assistant") && S)],
    ])("keeps the figure where the newest message is %s", async (_name, arrange) => {
        const store = openCode();
        const totals = pluginOver(store);
        store.add(S, "user");
        await totals.passTakes(S, store.window(S));
        arrange(store);
        totals.reading(S, READING);
        await totals.idle(S);
        expect(store.sent).toEqual([]);
        store.deleted.clear();
        const answer = await turn(store, totals);
        expect(store.figures(S)).toEqual([{ message: answer, ...READ }]);
    });

    // Rejects a write onto an answer that a pass has served, and one by a process that has seen no pass of the session:
    // behind a restart the newest answer can be one that the process before it served.
    it("writes only onto an answer that no pass of this process has taken", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        store.add(S, "user");
        store.add(S, "assistant");
        totals.reading(S, READING);
        await totals.idle(S);
        // A pass takes the answer, and the session comes to rest once more with that answer its newest.
        await totals.passTakes(S, store.window(S));
        await totals.idle(S);
        expect(store.sent).toEqual([]);
        const answer = await turn(store, totals);
        expect(store.figures(S)).toEqual([{ message: answer, ...READ }]);
    });

    // Rejects a part that stays on an answer which a pass took without it, a figure that the take-off loses or doubles, a
    // second part that is sent behind the pass, and a take-off of parts that the pass has seen.
    it("takes a part off again that a pass did not see, and keeps its figure for the next answer", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        store.status.set(S, usage(row("priced/sonnet", SONNET)));
        store.add(S, "user");
        await totals.passTakes(S, store.window(S));
        store.add(S, "assistant");
        totals.reading(S, READING);
        let pass: Promise<void> | undefined;
        // The next prompt comes while the first part is on its way: OpenCode has read the session without it.
        store.midWrite = () => {
            store.midWrite = undefined;
            store.add(S, "user");
            pass = totals.passTakes(S, store.window(S));
        };
        await totals.idle(S);
        await pass;
        expect(store.sent).toEqual(["patch", "delete"]);
        expect(store.figures(S)).toEqual([]);
        const answer = store.add(S, "assistant");
        await totals.idle(S);
        const both = [
            { message: answer, ...READ },
            { message: answer, ...SUMMED },
        ];
        expect(store.figures(S)).toEqual(both);
        await turn(store, totals);
        expect(store.sent).toEqual(["patch", "delete", "patch", "patch"]);
        expect(store.figures(S)).toEqual(both);
    });

    // Rejects a second write of a session beside one that is under way: its parts would take the first one's place in
    // the look of the next pass, and the first one's part would stay where that pass did not see it.
    it("begins no second write of a session while one is under way", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        store.add(S, "user");
        await totals.passTakes(S, store.window(S));
        store.add(S, "assistant");
        totals.reading(S, READING);
        const landing = Promise.withResolvers<void>();
        store.midWrite = () => {
            store.midWrite = undefined;
            return landing.promise;
        };
        const first = totals.idle(S);
        while (store.sent.length === 0) await Promise.resolve();
        // The first part is on its way. Another reading is answered, the session is reported idle once more, and a
        // prompt comes: OpenCode has read the session without the first part.
        totals.reading(S, READING);
        await totals.idle(S);
        store.add(S, "user");
        const pass = totals.passTakes(S, store.window(S));
        landing.resolve();
        await Promise.all([first, pass]);
        expect(store.figures(S)).toEqual([]);
        const answer = store.add(S, "assistant");
        await totals.idle(S);
        const twice = { ...READ, cost: 0.005574, tokens: tokensOf([1_400, 50, 10, 80, 120]) };
        expect(store.figures(S)).toEqual([{ message: answer, ...twice }]);
    });

    // Rejects a second try on the same answer, a line in the log for each refusal, a figure that a refusal drops, and a
    // refusal that the session's event hears of as an error.
    it("logs a refused write once a session, leaves that answer alone and tries the next one", async () => {
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        try {
            const store = openCode();
            const totals = pluginOver(store);
            store.refuses = true;
            totals.reading(S, READING);
            await turn(store, totals);
            await totals.idle(S);
            expect(store.sent).toEqual(["patch"]);
            await turn(store, totals);
            expect(store.sent).toEqual(["patch", "patch"]);
            expect(warn.mock.calls.map(([session]) => session)).toEqual([S]);
            store.refuses = false;
            const answer = await turn(store, totals);
            expect(store.figures(S)).toEqual([{ message: answer, ...READ }]);
        } finally {
            warn.mockRestore();
        }
    });

    // Rejects a sum that takes the figures of OpenCode's own steps, or a text that holds the word, for what Eidnara
    // added, and a price from another model where OpenCode lists none.
    it("adds a row in full to a session that holds no part of Eidnara's, at no cost for a model that OpenCode does not list", async () => {
        const store = openCode();
        const totals = pluginOver(store);
        const step = {
            type: "step-finish",
            reason: "stop",
            cost: 9,
            tokens: tokensOf([50_000, 9_000, 100, 7, 7]),
        };
        store.add(S, "assistant", {}, [{ type: "text", text: reasonOf("other/unlisted") }, step]);
        store.status.set(S, usage(row("other/unlisted", [800, 90, 70, 60])));
        const answer = await turn(store, totals);
        const tokens = tokensOf([800, 90, 0, 70, 60]);
        expect(store.figures(S)).toEqual([
            { message: answer, reason: reasonOf("other/unlisted"), cost: 0, tokens },
        ]);
    });

    // The pass reads OpenCode's array by own data alone, and so does the look ahead of it. Rejects a read that runs a
    // getter or a trap of that array.
    it("runs no getter and no trap of the array that a pass takes", async () => {
        const totals = pluginOver(openCode());
        const fail = () => {
            throw new Error("read");
        };
        const message = Object.defineProperty({}, "info", { get: fail });
        await totals.passTakes(S, [
            message,
            new Proxy({}, { get: fail, getOwnPropertyDescriptor: fail }),
        ]);
        await totals.passTakes(S, new Proxy([], { get: fail, getOwnPropertyDescriptor: fail }));
    });
});
