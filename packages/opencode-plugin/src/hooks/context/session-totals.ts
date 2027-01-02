/**
 * Keeps what Eidnara's readings of messages for memory and its summaries took in OpenCode's own accounting and out of
 * the totals of the person's session: in a child session of that session, as `step-finish` parts on one message that
 * no model answers. OpenCode adds a session's parts up, so `opencode stats` holds the figures, and it replaces a part
 * that is written again under its id.
 *
 * The child is known by its one message, whose id is made from the child's own, and not by its name, which a person
 * can change. Each part holds a whole count under an id made from what it counts: the readings of one account of a
 * process, or one model's summaries since one start of the daemon's count under one project root. A count only grows,
 * so a part gets the largest count that stands for it, and a restart, a second opening and a second process add
 * nothing twice. OpenCode has no write that depends on what stands: a process that read a part ahead of another one's
 * larger count and writes behind it puts its own count there until its next write.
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
    /** The daemon's named summary rows by what names their parts: the `reason`, and the project root that was asked. */
    rows: Map<string, { reason: string; model: string; counts: number[] }>;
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
type Stored = Record<string, unknown>[];

/** The child's name, which OpenCode shows among the session's subagents. Its first word marks a child of the plugin's,
 * and `NAME` is where a child of this kind is looked for first. */
const NAME = `${INTERNAL_CHILD_TITLE_PREFIX}usage`;
const TITLE = `${NAME}: what Eidnara's readings and summaries took`;
const TEXT =
    "What Eidnara's readings of messages for memory and its summaries took for the session that this one stands under. `opencode stats` counts it, and that session's own total leaves it out.";
const TOLD = "OpenCode took no part for what Eidnara's calls took: its totals leave them out";
/** The part route, which the plugin's client has no name for. */
const PART = "/session/{sessionID}/message/{messageID}/part/{partID}";
const plus = (a: Figure | undefined, b: Figure): Figure => (a ? a.map((n, at) => n + b[at]) : b);
const idOf = (named: unknown): unknown => (isRecord(named) ? named.id : undefined);
/** An id of OpenCode's kind `kind` that `named` alone gives, the same in each process. */
const idFor = (kind: "msg" | "prt", named: string) =>
    `${kind}_${createHash("sha256").update(named).digest("hex").slice(0, 26)}`;
/** A stored part as a figure; `undefined` where it holds none. */
const figureOf = ({ cost, tokens }: Record<string, unknown>): Figure | undefined => {
    const { input, output, reasoning, cache } = isRecord(tokens) ? tokens : {};
    const { read, write } = isRecord(cache) ? cache : {};
    const figure = [cost, input, output, reasoning, read, write];
    return figure.every((n) => typeof n === "number") ? (figure as number[]) : undefined;
};

export function createSessionTotals(deps: {
    client: { session: object; config: { providers(options: object): unknown } };
    /** The daemon's `session.status` of a session, with the project `root` that was asked; `undefined` where the
     * session has no route or the daemon gives no answer. */
    status: (sessionId: string) => Promise<unknown>;
    /** The directory that OpenCode itself named for the session; `undefined` where it has named none. */
    directory: (sessionId: string) => Promise<string | undefined>;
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
    const within = (asked: unknown) =>
        withTimeout(Promise.resolve(asked), HOST_SDK_READ_TIMEOUT_MS, "totals");
    const read = async (asked: unknown): Promise<unknown> =>
        normalizeSDKResponse<unknown>(await within(asked), undefined);
    /** Asks the daemon what the session's summaries took, by their model, and says whether it answered for the session. */
    const ask = async (sessionId: string): Promise<boolean> => {
        const status = await deps.status(sessionId).catch(() => undefined);
        const isAnswered = isRecord(status) && status.ok === true;
        const usage = isAnswered && isRecord(status.model_usage) ? status.model_usage : {};
        const account = accountOf(sessionId);
        account.isAsked ||= isAnswered;
        for (const row of Array.isArray(usage.session) ? usage.session.filter(isRecord) : []) {
            const { kind, model, since_ms: since = usage.since_ms } = row;
            const counts = [row.input, row.output, row.cache_read, row.cache_write] as number[];
            // A row without `model` has no price, and one without its counts or its start names no tokens of a count.
            const from = new Date(isTokenCount(since) ? since : Number.NaN);
            const isNamed = kind === "summary" && typeof model === "string" && !Number.isNaN(+from);
            if (!isNamed || !counts.every(isTokenCount)) continue;
            const start = from.toISOString();
            const reason = `eidnara_summary, session ${sessionId}, counted since ${start}, ${model}`;
            const root = isAnswered ? status.root : undefined;
            account.rows.set(`${reason} under ${root}`, { reason, model: model as string, counts });
        }
        return isAnswered;
    };
    /** `true` where the child holds each count of the session now, `"again"` where one more write has to follow by
     * itself, `false` where OpenCode did not take a write. */
    const write = async (sessionId: string): Promise<boolean | "again"> => {
        const account = accountOf(sessionId);
        // Nothing is kept for a session that the daemon does not answer for in this moment: it can be another person's.
        if (!(await ask(sessionId))) return true;
        const readings = deps.readings.get(sessionId);
        const counted = JSON.stringify([readings, [...account.rows]]);
        if (counted === account.kept || (!readings && account.rows.size === 0)) return true;
        // In no other directory: OpenCode would make the child in another project, at that one's prices.
        const directory = await deps.directory(sessionId);
        if (directory === undefined) return true;
        const at = (id: string, more = {}) => ({ path: { id, ...more }, query: { directory } });
        /** The parts of the child's own message, where `child` is one of the plugin's; `undefined` where it is not. */
        const partsOf = async (child: string): Promise<Stored | undefined> => {
            const messageID = idFor("msg", child);
            const answer = await within(session().message(at(child, { messageID })));
            const own = normalizeSDKResponse<unknown>(answer, undefined);
            if (isRecord(own) && Array.isArray(own.parts)) return own.parts.filter(isRecord);
            // Any other answer leaves open whose child it is: then nothing is made and nothing is taken off.
            const error = resolvedSdkError(answer);
            if (isRecord(error) && error.name === "NotFoundError") return undefined;
            throw new Error("a child's message could not be read");
        };
        /** A child's place among the children: the one that was made first stands first, for each process alike. */
        const placeOf = ({ time, id }: Record<string, unknown>) =>
            `${String(isRecord(time) ? time.created : "").padStart(16, "0")} ${id}`;
        /** The plugin's own among `children`, each with its parts, in the order of their places. */
        const ownAmong = async (children: Stored): Promise<[string, Stored][]> => {
            const held: [string, Stored][] = [];
            for (const one of children.sort((a, b) => (placeOf(a) < placeOf(b) ? -1 : 1))) {
                const parts = await partsOf(String(one.id));
                if (parts) held.push([String(one.id), parts]);
            }
            return held;
        };
        /** The one message of `child`, under ids that its own id gives: sent again, it stands once all the same. */
        const marked = (child: string) => {
            const parts = [{ type: "text", text: TEXT, id: idFor("prt", `${child} text`) }];
            return { ...at(child), body: { noReply: true, messageID: idFor("msg", child), parts } };
        };
        const listed = async (): Promise<Record<string, unknown>[] | undefined> => {
            const children = await read(session().children(at(sessionId)));
            return Array.isArray(children) ? children.filter(isRecord) : undefined;
        };
        // Without OpenCode's list no summary has its price yet: each waits for the next write. The list is read ahead
        // of the children, so that little stands between the read of what they hold and the writes.
        const query = { query: { directory } };
        const list = account.rows.size > 0 && (await read(deps.client.config.providers(query)));
        const prices =
            isRecord(list) && Array.isArray(list.providers) ? (list.providers as Listed) : [];
        // Where the children cannot be read the session can be gone, and OpenCode would make a child under it all the same.
        const children = await listed();
        if (!children) return false;
        const isNamed = ({ title }: Record<string, unknown>) => String(title).startsWith(NAME);
        const named = await ownAmong(children.filter(isNamed));
        // A child that the person gave another name is looked for among the others, ahead of making one anew.
        const others = children.filter((child) => !isNamed(child));
        const holders = named.length > 0 ? named : await ownAmong(others);
        const isNew = holders.length === 0;
        if (isNew) {
            const born = { body: { parentID: sessionId, title: TITLE }, query: { directory } };
            const made = idOf(await read(session().create(born)));
            if (typeof made !== "string") return false;
            holders.push([made, []]);
            // A child without its message is no one's: it goes again, and so does one whose session went meanwhile.
            if (!isRecord(await read(session().prompt(marked(made)))) || !(await listed())) {
                await read(session().delete(at(made))).catch(() => undefined);
                return false;
            }
        }
        // Two processes can each have made a child in one instant. Both then keep the one that was made first.
        const [[child, first], ...rest] = holders;
        for (const [holder] of holders) deps.own(holder);
        const ids = { sessionID: child, messageID: idFor("msg", child) };
        const partOf = (holder: string, name: string) => idFor("prt", `${holder} ${name}`);
        const same = (part: Record<string, unknown>, id: string, figure: string) =>
            part.id === id && JSON.stringify(figureOf(part)) === figure;
        /** The counts of this write by their names, each with the figure that the first child is to hold. */
        const put: [string, string][] = [];
        let isMoved = false;
        /** Whether the first child's part of the count `name` holds the largest of its counts now: `figure`, or
         * what a child holds for it already. So a process with an older count writes none over a newer one. */
        const keep = async (name: string, reason: string, figure: Figure): Promise<boolean> => {
            const stored = holders.flatMap(([holder, parts]) =>
                parts.filter(({ id }) => id === partOf(holder, name)).map(figureOf),
            );
            const sum = (one: Figure) => one.slice(1).reduce((all, count) => all + count, 0);
            const [cost, input, output, reasoning, cached, kept] = stored.reduce<Figure>(
                (top, one) => (one && sum(one) > sum(top) ? one : top),
                figure,
            );
            const tokens = { input, output, reasoning, cache: { read: cached, write: kept } };
            const path = { ...ids, partID: partOf(child, name) };
            const body = { ...ids, id: path.partID, type: "step-finish", reason, cost, tokens };
            const headers = { "Content-Type": "application/json" };
            const sent = { url: PART, path, query: { directory }, body, headers };
            const held = JSON.stringify(figureOf(body));
            put.push([name, held]);
            if (first.some((part) => same(part, path.partID, held))) return true;
            isMoved = true;
            return isRecord(await read(session()._client?.patch(sent)));
        };
        const { key, took } = readings ?? {};
        if (took && !(await keep(`eidnara_extraction ${key}`, "eidnara_extraction", took)))
            return false;
        for (const [name, { reason, model, counts }] of prices.length > 0 ? account.rows : []) {
            const [provider, ...modelName] = model.split("/");
            const price = prices.find((one) => one?.id === provider)?.models?.[modelName.join("/")]
                ?.cost;
            const cache = isRecord(price?.cache) ? price.cache : {};
            // The base price of a million tokens, and none where OpenCode lists none or no such number. A count can
            // cover several calls, so it has no tier of one long request.
            const rates = [price?.input, price?.output, cache.read, cache.write].map((rate) =>
                typeof rate === "number" && rate > 0 && rate < Infinity ? rate : 0,
            );
            const cost = counts.reduce((sum, count, i) => sum + count * rates[i], 0);
            const [input, output, cached, stored] = counts;
            if (!(await keep(name, reason, [cost / 1e6, input, output, 0, cached, stored])))
                return false;
        }
        // A part moves no date of its session, and `opencode stats --days` counts a session by that date: the
        // child's message is sent once more where a count moved. It is the same message then, with its parts.
        if (isMoved && !isNew) await read(session().prompt(marked(child)));
        // Another child's part of a count goes once the first child holds that count, read back from the store, and
        // the other child goes once it holds no count. One with a count of a process that is gone stays.
        const back = rest.length > 0 ? ((await partsOf(child)) ?? []) : [];
        let isOnce = true;
        for (const [other] of rest) {
            for (const [name, figure] of put) {
                const partID = partOf(other, name);
                const gone = { sessionID: other, messageID: idFor("msg", other), partID };
                const off = { url: PART, path: gone, query: { directory } };
                const stands = back.some((part) => same(part, partOf(child, name), figure));
                const isOff = stands && (await read(session()._client?.delete(off))) === true;
                isOnce &&= isOff;
            }
            if ((await partsOf(other))?.every(({ type }) => type !== "step-finish"))
                await read(session().delete(at(other)));
        }
        // Another process can have made its child ahead of this one meanwhile: then one more write goes to that one.
        const now = await listed();
        // The session went during the write: a child that this write made goes with it.
        if (!now && isNew) await read(session().delete(at(child))).catch(() => undefined);
        const self = now?.find(({ id }) => id === child);
        const ahead = (now ?? []).filter(
            (one) => self && isNamed(one) && placeOf(one) < placeOf(self),
        );
        const isFirst = self !== undefined && (await ownAmong(ahead)).length === 0;
        const isPriced = account.rows.size === 0 || prices.length > 0;
        account.kept = isFirst && isPriced && isOnce ? counted : undefined;
        return now && !isFirst ? "again" : true;
    };
    const totals = {
        /** A reading's own session took `figure`, for the session whose drain asked for it. It is kept at once. */
        reading(sessionId: string, figure: Figure): void {
            const { took, key = randomUUID() } = deps.readings.get(sessionId) ?? {};
            deps.readings.set(sessionId, { took: plus(took, figure), key });
            void totals.idle(sessionId);
        },
        /** The session is opened: what its summaries took is asked, and kept, until the daemon has answered once. */
        open: async (id: string) => accountOf(id).isAsked || totals.idle(id),
        /** The session's turn is over: the counts that moved are kept, one write at a time. A write that OpenCode does
         * not take is silent for the person, logged once a session, and tried again with the next one. */
        async idle(sessionId: string): Promise<void> {
            const account = accountOf(sessionId);
            account.isDue = true;
            account.writing ??= (async () => {
                // One write follows each turn's end and each reading that came meanwhile. A write that asks for one
                // more by itself gets it three times at the most, whatever OpenCode answers.
                let repeats = 0;
                while (account.isDue) {
                    account.isDue = false;
                    const done = await write(sessionId).catch(() => false);
                    if (done === "again" && (repeats += 1) <= 3) account.isDue = true;
                    if (done !== false || account.isLogged) continue;
                    sessionLog.warn(sessionId, TOLD);
                    account.isLogged = true;
                }
                account.writing = undefined;
            })();
            await account.writing;
        },
    };
    return totals;
}
