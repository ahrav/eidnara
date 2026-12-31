import { isRecord } from "./record-type-guard";

/**
 * What this host has shown the daemon of the request that a session's step under way answers. A memory or note write
 * carries it as `request_shown` (host wire protocol, Section 7.21), and the daemon refuses the write where a listed
 * tool's result can wait for its answer in what it was not shown.
 */
export interface RequestShown {
    /** The last message of the newest window that the daemon has answered for, as `<id>#<count of its parts>`. */
    readonly end: string | null;
    /** The tool of each result behind that message in the request, {@link UNKNOWN} for one that this host cannot tell. */
    readonly results_behind: readonly string[];
}

/** The daemon takes it for a listed tool's name on every route that lists one. */
const UNKNOWN = "";
/** The daemon's bounds on the member. */
const MAX_RESULTS_BEHIND = 1024;
const MAX_STRING_BYTES = 256;

/** By session, for those whose user lists a tool, until a deletion in OpenCode or the end of the session's runtime in Pi. */
const kept = new Map<string, RequestShown>();

const isShort = (text: string): boolean => Buffer.byteLength(text) <= MAX_STRING_BYTES;

/** The tools of the results in `row`: a message of Pi that is one or that is the user's `!` line, or OpenCode's tool parts. */
function resultsIn(row: unknown): string[] {
    const { message, parts } = isRecord(row) ? row : {};
    let tools: unknown[] = [];
    if (isRecord(message)) {
        if (message.role === "toolResult") tools = [message.toolName];
        else if (message.role === "bashExecution" && message.excludeFromContext !== true)
            tools = ["bash"];
    } else if (Array.isArray(parts))
        tools = parts.filter((part) => part?.type === "tool").map((part) => part.tool);
    else tools = [UNKNOWN];
    return tools.map((tool) => (typeof tool === "string" && isShort(tool) ? tool : UNKNOWN));
}

/** `row` as an end. `null` for a message that the daemon's bounds or a missing id leave without a name. */
function endAt(row: unknown): string | null {
    const { info, id, parts } = isRecord(row) ? row : {};
    const own = isRecord(info) ? info.id : id;
    const end = `${own}#${Array.isArray(parts) ? parts.length : 0}`;
    return typeof own === "string" && isShort(end) ? end : null;
}

/**
 * A request of `sessionId` goes out. Until its pass says more, one unknown result stands behind the end that was served
 * last. Where the user lists no tool nothing is kept, so a write names nothing.
 */
export function noteRequestBegun(sessionId: string, withholdsResults: boolean): void {
    const end = kept.get(sessionId)?.end ?? null;
    if (withholdsResults) kept.set(sessionId, { end, results_behind: [UNKNOWN] });
    else kept.delete(sessionId);
}

/**
 * The pass of the request has captured `window`, and `behind` are the rows that follow it, `undefined` where nobody has
 * read them. As the daemon answers for the window, `isShown`, its last message becomes the end. The results behind the end
 * in the window are named, all of them where it is not there, and then those of `behind`.
 */
export function noteRequestWindow(
    sessionId: string,
    window: readonly unknown[],
    behind: readonly unknown[] | undefined,
    isShown = false,
): void {
    const last = kept.get(sessionId);
    if (!last) return;
    const end = isShown ? endAt(window.at(-1)) : last.end;
    const from = end === null ? 0 : window.findIndex((row) => endAt(row) === end) + 1;
    // A row that is none reads as one unknown result.
    const results = [...window.slice(from), ...(behind ?? [undefined])].flatMap(resultsIn);
    const isTooMany = results.length > MAX_RESULTS_BEHIND;
    kept.set(sessionId, { end, results_behind: isTooMany ? [UNKNOWN] : results });
}

/** What a write of `sessionId` carries. */
export function requestShownOf(sessionId: string): RequestShown | undefined {
    return kept.get(sessionId);
}

export function forgetRequestShown(sessionId: string): void {
    kept.delete(sessionId);
}
