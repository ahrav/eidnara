/**
 * Puts what Eidnara's readings of messages for memory and its summaries took into OpenCode's own totals of a session.
 * OpenCode raises a session's cost and tokens by each `step-finish` part, so each figure goes as one such part onto the
 * session's newest answer once the turn is over.
 *
 * The daemon keeps each part as a block of its message. A message that changed behind a pass is taken anew by the next
 * one, which lets go of a cut of the whole message that the daemon had stored. So a part goes only onto an answer that
 * no pass of this process has taken, and a pass that takes the answer without a part that was on its way takes that
 * part off again. A second process that serves the session in the same instant is not seen here. Two processes can
 * also add one summary twice, since each reads the store and writes behind that read.
 */

import { randomUUID } from "node:crypto";
import { generatePartId } from "../../features/context/compaction-marker";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { sessionLog } from "../../shared/logger";
import { resolvedSdkError } from "../../shared/model-suggestion-retry";
import { isTokenCount } from "../../shared/model-usage";
import { normalizeSDKResponse } from "../../shared/normalize-sdk-response";
import { isRecord } from "../../shared/record-type-guard";
import { jsonField } from "../../shared/sqlite-helpers";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import { MAX_TRACKED_SESSIONS } from "./live-session-state";
import { withReadOnlySessionDb } from "./read-session-db";
import { messageId, readOwnDataProperty } from "./transform-capture";

/** What a call took: its cost, then its input, output, reasoning, cache read and cache write tokens. */
export type Figure = readonly number[];

interface Account {
    /** The newest message that a pass of this process has taken. */
    served?: string;
    /** The readings that no answer holds yet. */
    reading?: Figure;
    /** The daemon's named summary rows by the `reason` of their parts; `held` are the counts that parts are known to hold. */
    rows: Map<string, { model: string; counts: number[]; held?: number[] }>;
    /** The parts on an answer that no pass has taken yet, each with what gives its figure back. */
    written?: { answer: string; directory: string; parts: Map<string, Sent> };
    /** The answer on which a write failed: it gets no other. */
    refused?: string;
    isLogged?: boolean;
    isWriting?: boolean;
}
type Sent = { sent: Promise<boolean>; undo: () => void };
type Listed = { id?: string; models?: Record<string, { cost?: Record<string, unknown> }> }[];

/** What the parts of one `reason` hold in a session, in the four counts of a row. */
const sumOf = (count: string) => `COALESCE(SUM(json_extract(data, '$.tokens.${count}')), 0)`;
const HELD = ["input", "output", "cache.read", "cache.write"].map(sumOf).join(", ");
const HELD_SQL = `SELECT ${HELD} FROM part WHERE session_id = ? AND ${jsonField("data", "$.reason")} = ?`;
const plus = (a: Figure | undefined, b: Figure): Figure => (a ? a.map((n, at) => n + b[at]) : b);

export function createSessionTotals(deps: {
    client: { session: object; config: { providers(): unknown } };
    /** The daemon's `session.status` of a session; `undefined` where it has no route or gives no answer. */
    status: (sessionId: string) => Promise<unknown>;
    directory: (sessionId: string) => string | Promise<string>;
}) {
    const accounts = new BoundedSessionMap<Account>(MAX_TRACKED_SESSIONS);
    const accountOf = (sessionId: string): Account => {
        const account = accounts.get(sessionId) ?? { rows: new Map() };
        accounts.set(sessionId, account);
        return account;
    };
    // Read at each call: a plugin that OpenCode gave no client is made all the same, and writes nothing.
    const session = () =>
        deps.client.session as {
            get(options: object): unknown;
            messages(options: object): unknown;
            _client?: Record<"patch" | "delete", (options: object) => Promise<unknown>>;
        };
    const read = async (asked: unknown): Promise<unknown> =>
        normalizeSDKResponse<unknown>(
            await withTimeout(Promise.resolve(asked), HOST_SDK_READ_TIMEOUT_MS, "totals"),
            undefined,
        );
    /** Whether OpenCode took the call of its part route, which the plugin's client has no name for. */
    const sendPart = (
        method: "patch" | "delete",
        path: object,
        directory: string,
        body?: object,
    ) => {
        const url = "/session/{sessionID}/message/{messageID}/part/{partID}";
        const headers = { "Content-Type": "application/json" };
        return Promise.resolve()
            .then(() =>
                session()._client?.[method]({ url, path, query: { directory }, body, headers }),
            )
            .then((answer) => isRecord(answer) && resolvedSdkError(answer) === undefined)
            .catch(() => false);
    };
    /** The session's newest message where it is a finished answer and nothing of the session is being undone. */
    const newestAnswer = async (
        sessionId: string,
        directory: string,
    ): Promise<string | undefined> => {
        const asked = { path: { id: sessionId }, query: { directory, limit: 1 } };
        const open = await read(session().get(asked));
        const last = await read(session().messages(asked));
        const newest: unknown = Array.isArray(last) ? last.at(-1) : undefined;
        const info = isRecord(newest) ? newest.info : undefined;
        if (!isRecord(open) || open.revert || !isRecord(info) || info.role !== "assistant") return;
        const isOver = isRecord(info.time) && info.time.completed && !info.error && !info.summary;
        const { finish, id } = info;
        const isLast = typeof finish === "string" && !/^(tool-calls|unknown)$/.test(finish);
        return isOver && isLast && typeof id === "string" ? id : undefined;
    };
    /** Asks the daemon what the session's summaries took, by their model. */
    const ask = async (sessionId: string): Promise<void> => {
        const status = await deps.status(sessionId).catch(() => undefined);
        const usage = isRecord(status) && isRecord(status.model_usage) ? status.model_usage : {};
        const { rows } = accountOf(sessionId);
        for (const row of Array.isArray(usage.session) ? usage.session.filter(isRecord) : []) {
            const { kind, model, since_ms: since = usage.since_ms } = row;
            const counts = [row.input, row.output, row.cache_read, row.cache_write] as number[];
            // A row without `model` has no price, and one without its counts or its start names no tokens of a count.
            const from = new Date(isTokenCount(since) ? since : Number.NaN);
            const isNamed = kind === "summary" && typeof model === "string" && !Number.isNaN(+from);
            if (!isNamed || !counts.every(isTokenCount)) continue;
            const start = from.toISOString();
            const reason = `eidnara_summary, session ${sessionId}, counted since ${start}, ${model}`;
            const known = rows.get(reason);
            if (known) known.counts = counts;
            else rows.set(reason, { model: model as string, counts });
        }
    };
    const write = async (sessionId: string): Promise<void> => {
        const account = accountOf(sessionId);
        await ask(sessionId);
        const isDue = (row: { counts: number[]; held?: number[] }) =>
            row.counts.some((count, at) => count > (row.held?.[at] ?? -1));
        const due = [...account.rows].filter(([, row]) => isDue(row));
        if (!account.reading && due.length === 0) return;
        const directory = await deps.directory(sessionId);
        const answer = await newestAnswer(sessionId, directory);
        if (answer === undefined || answer === account.refused) return;
        const listed = due.length > 0 ? await read(deps.client.config.providers()) : undefined;
        const prices = (isRecord(listed) ? listed.providers : undefined) as Listed | undefined;
        const parts = new Map<string, Sent>();
        /** Whether `figure` stands on the answer and the next one can follow. `undo` gives it back to its queue. */
        const put = async (reason: string, figure: Figure, undo: () => void): Promise<boolean> => {
            // No wait stands between this look and the send, so a pass that comes behind it finds the part named.
            if (account.served === undefined || answer <= account.served) {
                undo();
                return false;
            }
            const [cost, input, output, reasoning, cached, stored] = figure;
            const tokens = { input, output, reasoning, cache: { read: cached, write: stored } };
            const partID = generatePartId(Date.now(), BigInt(parts.size), randomUUID());
            const path = { sessionID: sessionId, messageID: answer, partID };
            const part = {
                id: partID,
                sessionID: sessionId,
                messageID: answer,
                type: "step-finish",
            };
            const sent = sendPart("patch", path, directory, { ...part, reason, cost, tokens });
            parts.set(partID, { sent, undo });
            account.written = { answer, directory, parts };
            if (await sent) return parts.has(partID);
            // A pass that took the answer meanwhile has given the figure back by itself.
            if (!parts.delete(partID)) return false;
            undo();
            account.refused = answer;
            const told = "OpenCode took no part for its totals: they leave Eidnara's calls out";
            if (!account.isLogged) sessionLog.warn(sessionId, told);
            account.isLogged = true;
            return false;
        };
        const { reading } = account;
        account.reading = undefined;
        const giveBack = () => reading && (account.reading = plus(account.reading, reading));
        if (reading && !(await put("eidnara_extraction", reading, giveBack))) return;
        for (const [reason, row] of due) {
            // Read and write follow each other with no wait, as far as one process can see to it. What this process
            // wrote counts as held also where an undo has taken it away since.
            const stored = withReadOnlySessionDb((db) =>
                db.prepare(HELD_SQL).get(sessionId, reason),
            );
            const held = Object.values(stored as Record<string, number>).map((count, at) =>
                Math.max(count, row.held?.[at] ?? 0),
            );
            const more = row.counts.map((count, at) => Math.max(0, count - held[at]));
            row.held = row.counts.map((count, at) => Math.max(count, held[at]));
            if (more.every((count) => count === 0)) continue;
            const [provider, ...name] = row.model.split("/");
            const price = prices?.find(({ id }) => id === provider)?.models?.[name.join("/")]?.cost;
            const cache = isRecord(price?.cache) ? price.cache : {};
            // The base price of a million tokens, and none where OpenCode lists none. A difference can cover several
            // calls, so it has no tier of one long request.
            const listed = [price?.input, price?.output, cache.read, cache.write];
            const cost = more.reduce((sum, count, at) => sum + count * Number(listed[at] ?? 0), 0);
            const figure = [cost / 1e6, more[0], more[1], 0, more[2], more[3]];
            if (!(await put(reason, figure, () => (row.held = held)))) return;
        }
    };
    return {
        /** A reading's own session took `figure`; it waits for the next answer of `sessionId`. */
        reading(sessionId: string, figure: Figure): void {
            const account = accountOf(sessionId);
            account.reading = plus(account.reading, figure);
        },
        /** The session is opened: what its summaries took is asked once, and nothing is written. */
        ask: (sessionId: string) => ask(sessionId).catch(() => undefined),
        /** The session's turn is over: each figure that waits goes onto its newest answer, one write at a time. */
        async idle(sessionId: string): Promise<void> {
            const account = accountOf(sessionId);
            if (account.isWriting) return;
            account.isWriting = true;
            const untold = (error: unknown) =>
                sessionLog.debug(sessionId, "totals not written:", error);
            await write(sessionId).catch(untold);
            account.isWriting = false;
        },
        /** A pass takes `messages`. It goes on only once no part that it does not see is on its way to one of them. */
        async passTakes(sessionId: string, messages: unknown): Promise<void> {
            const account = accountOf(sessionId);
            const { written } = account;
            // By own data alone, as the pass reads OpenCode's array: no getter or trap of it runs here.
            const each = (list: unknown, see: (item: unknown) => void): void => {
                const length = readOwnDataProperty(list, "length");
                for (let at = 0; at < (typeof length === "number" ? length : 0); at += 1)
                    see(readOwnDataProperty(list, at));
            };
            const seen = new Set<unknown>();
            let holds = false;
            each(messages, (message) => {
                const id = messageId(message);
                if (id !== undefined && id > (account.served ?? "")) account.served = id;
                if (id === undefined || id !== written?.answer) return;
                holds = true;
                each(readOwnDataProperty(message, "parts"), (part) =>
                    seen.add(readOwnDataProperty(part, "id")),
                );
            });
            if (!written || !holds) return;
            account.written = undefined;
            const parts = [...written.parts];
            // The write that sent them sees it, and sends no other.
            written.parts.clear();
            for (const [partID, { sent, undo }] of parts) {
                if (seen.has(partID)) continue;
                const path = { sessionID: sessionId, messageID: written.answer, partID };
                const off = sent.then((is) => !is || sendPart("delete", path, written.directory));
                // OpenCode reads the session again only behind this pass, and then the part must be gone.
                if (await withTimeout(off, HOST_SDK_READ_TIMEOUT_MS, "totals").catch(() => false))
                    undo();
                else
                    sessionLog.warn(
                        sessionId,
                        "a part for OpenCode's totals was not taken off again",
                    );
            }
        },
    };
}
