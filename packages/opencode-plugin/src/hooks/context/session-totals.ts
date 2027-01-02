/**
 * Keeps what Eidnara's readings of messages for memory and its summaries took in OpenCode's own accounting and out of
 * the totals of the person's session: in a child session of that session, as `step-finish` parts on one message that
 * no model answers. OpenCode adds a session's parts up, so `opencode stats` holds the figures, and it replaces a part
 * that is written again under its id. So each part holds a whole count under an id made from what it counts, one
 * model's summaries since one start of the daemon's count or the readings of one account of this process, and a
 * second write puts no figure there twice, whichever process makes it.
 */

import { createHash, randomUUID } from "node:crypto";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { sessionLog } from "../../shared/logger";
import { resolvedSdkError } from "../../shared/model-suggestion-retry";
import { isTokenCount } from "../../shared/model-usage";
import { normalizeSDKResponse } from "../../shared/normalize-sdk-response";
import { isRecord } from "../../shared/record-type-guard";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import { INTERNAL_CHILD_TITLE_PREFIX, MAX_TRACKED_SESSIONS } from "./live-session-state";

/** What a call took: its cost, then its input, output, reasoning, cache read and cache write tokens. */
export type Figure = readonly number[];
/** What the readings of this process took for each session, and what names their part: an account that was let go
 * begins a part of its own, and the old one keeps its count. */
export type Readings = BoundedSessionMap<{ took: Figure; key: string }>;
interface Account {
    /** The daemon's named summary rows by the `reason` of their parts. */
    rows: Map<string, { model: string; counts: number[] }>;
    /** The counts that the child holds since the last write that OpenCode took whole. */
    kept?: string;
    isAsked?: boolean;
    isLogged?: boolean;
    /** The write under way, and whether a turn's end or a reading came since it began: one more follows it then. */
    writing?: Promise<void>;
    isDue?: boolean;
}
type Listed = { id?: string; models?: Record<string, { cost?: Record<string, unknown> }> }[];
type Routes = Record<string, (asked: object) => unknown>;

/** The child's name, which OpenCode shows among the session's subagents. Its first word marks a child of the plugin's. */
const TITLE = `${INTERNAL_CHILD_TITLE_PREFIX}usage: what Eidnara's readings and summaries took`;
const TEXT =
    "What Eidnara's readings of messages for memory and its summaries took for the session that this one stands under. `opencode stats` counts it, and that session's own total leaves it out.";
const TOLD = "OpenCode took no part for what Eidnara's calls took: its totals leave them out";
/** The part route, which the plugin's client has no name for. */
const PART = "/session/{sessionID}/message/{messageID}/part/{partID}";
const plus = (a: Figure | undefined, b: Figure): Figure => (a ? a.map((n, at) => n + b[at]) : b);
const idOf = (named: unknown): unknown => (isRecord(named) ? named.id : undefined);

export function createSessionTotals(deps: {
    client: { session: object; config: { providers(options: object): unknown } };
    /** The daemon's `session.status` of a session; `undefined` where it has no route or gives no answer. */
    status: (sessionId: string) => Promise<unknown>;
    directory: (sessionId: string) => string | Promise<string>;
    /** Of every instance of the process: a terminal's instance can read for a session that another one runs. */
    readings: Readings;
    /** Hears the id of each child, which the plugin leaves out of all that it does for a session. */
    own: (childId: string) => void;
}) {
    const accounts = new BoundedSessionMap<Account>(MAX_TRACKED_SESSIONS);
    const accountOf = (sessionId: string): Account => {
        const account = accounts.get(sessionId) ?? { rows: new Map() };
        accounts.set(sessionId, account);
        return account;
    };
    // Read at each call: a plugin that OpenCode gave no client is made all the same, and writes nothing.
    const session = () => deps.client.session as Routes & { _client?: Routes };
    const read = async (asked: unknown): Promise<unknown> =>
        normalizeSDKResponse<unknown>(
            await withTimeout(Promise.resolve(asked), HOST_SDK_READ_TIMEOUT_MS, "totals"),
            undefined,
        );
    /** The children of `sessionId` that hold its figures, by their ids. The first is the one; each other came from a
     * process that made its own in the same instant. */
    const holders = async (sessionId: string, directory: string): Promise<string[] | undefined> => {
        const asked = { path: { id: sessionId }, query: { directory } };
        const children = await read(session().children(asked));
        if (!Array.isArray(children)) return undefined;
        const named = children.filter((child) => isRecord(child) && child.title === TITLE);
        return named.map((child) => String(child.id)).sort();
    };
    /** Asks the daemon what the session's summaries took, by their model, and says whether it answered for the session. */
    const ask = async (sessionId: string): Promise<boolean> => {
        const status = await deps.status(sessionId).catch(() => undefined);
        const usage = isRecord(status) && isRecord(status.model_usage) ? status.model_usage : {};
        const account = accountOf(sessionId);
        account.isAsked ||= isRecord(status);
        for (const row of Array.isArray(usage.session) ? usage.session.filter(isRecord) : []) {
            const { kind, model, since_ms: since = usage.since_ms } = row;
            const counts = [row.input, row.output, row.cache_read, row.cache_write] as number[];
            // A row without `model` has no price, and one without its counts or its start names no tokens of a count.
            const from = new Date(isTokenCount(since) ? since : Number.NaN);
            const isNamed = kind === "summary" && typeof model === "string" && !Number.isNaN(+from);
            if (!isNamed || !counts.every(isTokenCount)) continue;
            const start = from.toISOString();
            const reason = `eidnara_summary, session ${sessionId}, counted since ${start}, ${model}`;
            account.rows.set(reason, { model: model as string, counts });
        }
        return isRecord(status);
    };
    /** Whether OpenCode took each write; the child then holds each count of the session. */
    const write = async (sessionId: string): Promise<boolean> => {
        const account = accountOf(sessionId);
        // Nothing is kept for a session that the daemon does not answer for in this moment: it can be another person's.
        if (!(await ask(sessionId))) return true;
        const readings = deps.readings.get(sessionId);
        const counted = JSON.stringify([readings, [...account.rows]]);
        if (counted === account.kept || (!readings && account.rows.size === 0)) return true;
        const directory = await deps.directory(sessionId);
        // Two processes can each have made a child in one instant. Both then keep the one with the smaller id. Where the
        // children cannot be read the session can be gone, and OpenCode would make a child under it all the same.
        const known = await holders(sessionId, directory);
        if (!known) return false;
        const [first, ...others] = known;
        for (const other of others)
            await read(session().delete({ path: { id: other }, query: { directory } }));
        const born = { body: { parentID: sessionId, title: TITLE }, query: { directory } };
        const child = first ?? idOf(await read(session().create(born)));
        if (typeof child !== "string") return false;
        deps.own(child);
        const within = { path: { id: child }, query: { directory } };
        const said = await read(session().messages(within));
        const text = { noReply: true, parts: [{ type: "text", text: TEXT }] };
        const [held] = Array.isArray(said) ? said : [];
        const one = held ?? (await read(session().prompt({ ...within, body: text })));
        const ids = { sessionID: child, messageID: idOf(isRecord(one) ? one.info : undefined) };
        if (typeof ids.messageID !== "string") return false;
        /** Whether the part that counts `name` holds `figure` now. */
        const put = async (name: string, reason: string, figure: Figure): Promise<boolean> => {
            const [cost, input, output, reasoning, cached, stored] = figure;
            const tokens = { input, output, reasoning, cache: { read: cached, write: stored } };
            const digest = createHash("sha256").update(`${child} ${name}`).digest("hex");
            const path = { ...ids, partID: `prt_${digest.slice(0, 26)}` };
            const body = { ...ids, id: path.partID, type: "step-finish", reason, cost, tokens };
            const headers = { "Content-Type": "application/json" };
            const sent = { url: PART, path, query: { directory }, body, headers };
            const answer = await session()._client?.patch(sent);
            return isRecord(answer) && resolvedSdkError(answer) === undefined;
        };
        const { key, took } = readings ?? {};
        if (took && !(await put(`eidnara_extraction ${key}`, "eidnara_extraction", took)))
            return false;
        const listed = await read(deps.client.config.providers({ query: { directory } }));
        // Without OpenCode's list no summary has its price yet: each waits for the next write.
        const prices = isRecord(listed) && Array.isArray(listed.providers) && listed.providers;
        for (const [reason, { model, counts }] of prices ? account.rows : []) {
            const [provider, ...name] = model.split("/");
            const found = (prices as Listed).find((one) => one?.id === provider);
            const price = found?.models?.[name.join("/")]?.cost;
            const cache = isRecord(price?.cache) ? price.cache : {};
            // The base price of a million tokens, and none where OpenCode lists none or no such number. A count can
            // cover several calls, so it has no tier of one long request.
            const rates = [price?.input, price?.output, cache.read, cache.write].map((rate) =>
                typeof rate === "number" && rate > 0 && rate < Infinity ? rate : 0,
            );
            const cost = counts.reduce((sum, count, at) => sum + count * rates[at], 0);
            const [input, output, cached, stored] = counts;
            if (!(await put(reason, reason, [cost / 1e6, input, output, 0, cached, stored])))
                return false;
        }
        // Another process can have made a child with a smaller id meanwhile: then one more write goes to that one.
        const now = await holders(sessionId, directory);
        account.kept = prices && now?.[0] === child ? counted : undefined;
        account.isDue ||= (now?.[0] ?? child) < child;
        return true;
    };
    const totals = {
        /** A reading's own session took `figure`, for the session whose drain asked for it. It is kept at once. */
        reading(sessionId: string, figure: Figure): void {
            const { took, key = randomUUID() } = deps.readings.get(sessionId) ?? {};
            deps.readings.set(sessionId, { took: plus(took, figure), key });
            void totals.idle(sessionId);
        },
        /** The session is opened: what its summaries took is asked until the daemon has answered once. Nothing is written. */
        ask: async (id: string) => accountOf(id).isAsked || ask(id).catch(() => undefined),
        /** The session's turn is over: the counts that moved are kept, one write at a time. A write that OpenCode does
         * not take is silent for the person, logged once a session, and tried again with the next one. */
        async idle(sessionId: string): Promise<void> {
            const account = accountOf(sessionId);
            account.isDue = true;
            account.writing ??= (async () => {
                // Three at the most, whatever OpenCode answers: the next turn's end begins anew.
                for (let tries = 0; account.isDue && tries < 3; tries += 1) {
                    account.isDue = false;
                    if (await write(sessionId).catch(() => false)) continue;
                    if (!account.isLogged) sessionLog.warn(sessionId, TOLD);
                    account.isLogged = true;
                }
                account.writing = undefined;
            })();
            await account.writing;
        },
    };
    return totals;
}
