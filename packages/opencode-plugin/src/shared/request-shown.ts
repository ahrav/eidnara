import { isRecord } from "./record-type-guard";

/**
 * What this host has shown the daemon of the request that a session's step under way answers. A memory or note write
 * carries it as `request_shown` (host wire protocol, Section 7.21), and the daemon refuses the write where a listed
 * tool's result can wait for its answer in what it was not shown.
 */
export interface RequestShown {
    /** The last message of the newest window that the daemon has answered for and kept, as `<id>#<count of its parts>`. */
    readonly end: string | null;
    /** The tool of each result behind that message, as far as the pass has read, and each that it called, {@link UNKNOWN} for one that this host cannot tell. */
    readonly results_behind: readonly string[];
}

/** What a write can name of one row of a request, as the row stood when it was read: the host can change its own objects later. */
export interface RowShown {
    /** The row as an end. `null` for a message that the daemon's bounds or a missing id leave without a name. */
    readonly end: string | null;
    /** The tools of the results in the row, and `null` for each tool of OpenCode that still runs there. */
    readonly results: readonly (string | null)[];
}

/** The daemon takes it for a listed tool's name on every route that lists one. */
const UNKNOWN = "";
/** Stands for rows that nobody has read. */
export const UNREAD: readonly RowShown[] = [{ end: null, results: [UNKNOWN] }];
/** The daemon's bounds on the member. */
const MAX_RESULTS_BEHIND = 1024;
const MAX_STRING_BYTES = 256;

/**
 * By session, for those whose user lists a tool, until a deletion in OpenCode or the end of the session's runtime in Pi.
 * `running` are the messages in which a tool still ran as the daemon was shown them: the tool finishes there later, often
 * under the same count of parts. An entry `isUnread` from a request that nobody read on to the next
 * one, and a pass that was under way ahead of that moves the end alone.
 */
type Kept = { shown: RequestShown; running: RowShown[]; isUnread: boolean };
const kept = new Map<string, Kept>();

const isText = (value: unknown): value is string => typeof value === "string";
/** The wire takes no half of a surrogate pair. */
const isSendable = (text: string): boolean =>
    Buffer.byteLength(text) <= MAX_STRING_BYTES && !/\p{Surrogate}/u.test(text);

/** The tools that the tool of Pi's result `message` called, as the daemon reads them from Pi's record of a script's calls. */
function calledTools({ nestedCalls }: Record<string, unknown>): unknown[] {
    if (nestedCalls === undefined) return [];
    const { calls, complete } = isRecord(nestedCalls) ? nestedCalls : {};
    return complete === true && Array.isArray(calls) ? calls.map((call) => call?.name) : [UNKNOWN];
}

/**
 * The files to which Pi saved the whole output of `message`: the one of its record, or each that a notice in its text
 * names, as the daemon reads one: `[... Full output: <path>]` or `[Full output: <path> (read ...)]`.
 */
function savedCopies({ fullOutputPath, details, content }: Record<string, unknown>): unknown[] {
    const own = fullOutputPath ?? (isRecord(details) ? details.fullOutputPath : undefined);
    if (own !== undefined) return [own];
    const texts = Array.isArray(content) ? content.map((part) => part?.text).filter(isText) : [];
    const notices = texts.join("\n").match(/^\[.*\]$/gm) ?? [];
    // Another tool's output can hold anything, so no expression here looks for a line's parts in each place.
    const named = notices.map((line) => line.slice(0, -1).split("Full output: ")[1]);
    return named.map((path) => path?.replace(/ \(read.*$/, ""));
}

/** What the rows so far say of the later ones: the files with saved results, as JSON has them, and the arguments of Pi's calls. */
export class RowsSoFar {
    readonly calls = new Map<unknown, unknown>();
    private readonly saved: string[] = [];

    /** The `tools` of a result, or one unknown where the `input` of its call names a saved one: whose that was, the daemon tells. */
    named(tools: unknown[], input: unknown, copies: unknown[]): unknown[] {
        const text = this.saved.length > 0 ? (JSON.stringify(input) ?? "") : "";
        const isRead = this.saved.some((path) => text.includes(path));
        const files = copies.filter((path) => isText(path) && /^\/./.test(path));
        this.saved.push(...files.map((path) => JSON.stringify(path).slice(1, -1)));
        return isRead ? [UNKNOWN] : tools;
    }
}

/**
 * The tool of OpenCode's `part` where that is one, `null` while it runs, by the fields that the daemon's codec reads. The
 * daemon judges a subagent's report by what that session waits for, which this host cannot tell.
 */
function toolOf(part: unknown, soFar: RowsSoFar): unknown[] {
    if (!isRecord(part) || part.type !== "tool") return [];
    const state = isRecord(part.state) ? part.state : {};
    const status = [state.status, part.status].find(isText);
    if (status !== "completed" && status !== "error") return [null];
    const tool = [part.tool, part.toolName, part.name].find(isText);
    const metadata = isRecord(state.metadata) ? state.metadata : {};
    const isReport = tool === "task" && metadata.sessionId;
    return soFar.named([isReport ? UNKNOWN : tool], state.input, [metadata.outputPath]);
}

/** The tools of the results in `row`: OpenCode's tool parts, or a message of Pi that is a result or the user's `!` line. */
function resultsIn(row: unknown, soFar: RowsSoFar): (string | null)[] {
    const { message, parts } = isRecord(row) ? row : {};
    let tools: unknown[] = [];
    if (Array.isArray(parts)) tools = parts.flatMap((part) => toolOf(part, soFar));
    else if (parts !== undefined || !isRecord(message)) tools = [UNKNOWN];
    else if (message.role === "toolResult") {
        const input = soFar.calls.get(message.toolCallId);
        tools = [message.toolName, ...calledTools(message)];
        tools = soFar.named(tools, input, savedCopies(message));
    } else if (message.role === "bashExecution" && message.excludeFromContext !== true)
        tools = soFar.named(["bash"], undefined, savedCopies(message));
    else if (Array.isArray(message.content))
        for (const part of message.content)
            if (part?.type === "toolCall") soFar.calls.set(part.id, part.arguments);
    const isName = (tool: unknown) => tool === null || (isText(tool) && isSendable(tool));
    return tools.map((tool) => (isName(tool) ? (tool as string | null) : UNKNOWN));
}

function endAt(row: unknown): string | null {
    const { info, id, parts } = isRecord(row) ? row : {};
    const own = isRecord(info) && isText(info.id) ? info.id : id;
    const end = isText(own) ? `${own}#${Array.isArray(parts) ? parts.length : 0}` : null;
    return end !== null && isSendable(end) ? end : null;
}

/** What a write can name of `rows`, which hold plain data and stand behind those that `soFar` has seen. */
export function rowsShown(rows: readonly unknown[], soFar = new RowsSoFar()): RowShown[] {
    return rows.map((row) => ({ end: endAt(row), results: resultsIn(row, soFar) }));
}

/**
 * A request of `sessionId` goes out. Until its pass says more, one unknown result stands behind the end that was served
 * last. Where the user lists no tool nothing is kept, so a write names nothing.
 */
export function noteRequestBegun(id: string, withholdsResults: boolean, isUnread = false): void {
    const { shown, running = [] } = kept.get(id) ?? {};
    const begun = { end: shown?.end ?? null, results_behind: [UNKNOWN] };
    if (withholdsResults) kept.set(id, { shown: begun, running, isUnread });
    else kept.delete(id);
}

/**
 * A request goes out that nobody reads: of `sessionId`, or of a session that cannot be told, so that each one kept here
 * can be it. A session that had no request before has nothing here, and its write still names nothing.
 */
export function noteRequestUnread(sessionId?: string): void {
    for (const id of sessionId === undefined ? [...kept.keys()] : [sessionId])
        noteRequestBegun(id, kept.has(id), true);
}

const idOf = ({ end }: RowShown) => end?.slice(0, end.lastIndexOf("#"));
/** Whether `row` is the message `was` with a result that stood there as no result then. */
const hasMore = (was: RowShown, row: RowShown): boolean =>
    idOf(was) === idOf(row) && row.results.some((tool, at) => tool !== was.results[at]);

/** The daemon has answered for `window`, whose last message is the end from now on. */
export function noteRequestShown(id: string, window: readonly RowShown[]): void {
    const shown = { end: window.at(-1)?.end ?? null, results_behind: [UNKNOWN] };
    const running = window.filter(({ results }) => results.includes(null));
    if (kept.has(id)) kept.set(id, { isUnread: false, ...kept.get(id), shown, running });
}

/**
 * The pass of the request has read `window` and then `behind`. Each result behind the end is named, all of them where the
 * window does not hold it, and so are those of each message in which a tool has finished since the daemon was shown it.
 */
export function noteRequestBehind(
    sessionId: string,
    window: readonly RowShown[],
    behind: readonly RowShown[],
): void {
    const last = kept.get(sessionId);
    if (!last || last.isUnread) return;
    const at = window.findIndex(({ end }) => end !== null && end === last.shown.end);
    const isUnseen = (row: RowShown, index: number) =>
        index > at || last.running.some((was) => hasMore(was, row));
    const rows = [...window.filter(isUnseen), ...behind];
    const names = rows.flatMap(({ results }) => results).filter(isText);
    const results_behind = names.length > MAX_RESULTS_BEHIND ? [UNKNOWN] : names;
    kept.set(sessionId, { ...last, shown: { ...last.shown, results_behind } });
}

/** What a write of `sessionId` carries. */
export function requestShownOf(sessionId: string): RequestShown | undefined {
    return kept.get(sessionId)?.shown;
}

export function forgetRequestShown(sessionId: string): void {
    kept.delete(sessionId);
}
