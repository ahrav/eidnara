/**
 * What this host has shown the daemon of the request that a session's step under way answers. A memory or note write
 * carries it as `request_shown` (host wire protocol, Section 7.21), and on a route with a transient tool the daemon
 * takes the write only where it holds the same end and no listed tool's result stands behind it. The session client
 * keeps it at each pass, also at one that brings no answer.
 */
export interface RequestShown {
    /** The id of the last message of the newest window that the session was served and the count of its parts, as `<id>#<count>`; `null` where it was served none. */
    end: string | null;
    /** The name on each tool result that stands behind that message in the request's array. */
    results_behind: string[];
}

/** Stands for a result whose tool this host cannot tell. The daemon takes it for a listed tool's on every route that lists one. */
const UNNAMED = "";
/** The daemon's bounds on the member. */
const MAX_RESULTS_BEHIND = 1024;
const MAX_NAME_BYTES = 256;

const kept = new Map<string, RequestShown>();

function isRecord(value: unknown): value is Record<string, unknown> {
    return value !== null && typeof value === "object";
}

/** How many parts `row` has, as the daemon counts them on the row that it is sent. */
function partsOf(row: unknown): number {
    return isRecord(row) && Array.isArray(row.parts) ? row.parts.length : 0;
}

/** Adds the name on each tool result that `row` holds: a message of Pi that is one, or the tool parts of a message of OpenCode. */
function addNames(row: unknown, names: string[]): void {
    const name = (value: unknown): string =>
        typeof value === "string" && Buffer.byteLength(value) <= MAX_NAME_BYTES ? value : UNNAMED;
    if (!isRecord(row)) {
        names.push(UNNAMED);
    } else if (isRecord(row.message)) {
        if (row.message.role === "toolResult") names.push(name(row.message.toolName));
    } else if (Array.isArray(row.parts)) {
        for (const part of row.parts)
            if (isRecord(part) && part.type === "tool") names.push(name(part.tool));
    } else {
        names.push(UNNAMED);
    }
}

/** The names on the results of `rows`; one that cannot be told where the rows cannot be read or hold more than the daemon takes. */
function namesIn(rows: readonly unknown[] | undefined): string[] {
    if (rows === undefined) return [UNNAMED];
    const names: string[] = [];
    for (const row of rows) addNames(row, names);
    return names.length > MAX_RESULTS_BEHIND ? [UNNAMED] : names;
}

function endOf(id: string, row: unknown): string | null {
    const end = `${id}#${partsOf(row)}`;
    return Buffer.byteLength(end) <= MAX_NAME_BYTES ? end : null;
}

/**
 * A pass of `sessionId` begins: what stands behind the end that was served last is not read, and stays so where the pass
 * brings no answer. A write of the step that answers such a request names one result that it cannot tell.
 */
export function noteRequestBegun(sessionId: string): void {
    kept.set(sessionId, { end: kept.get(sessionId)?.end ?? null, results_behind: [UNNAMED] });
}

/**
 * A pass of `sessionId` was served a window whose last message is `last`, under the id `id`, and `behind` are the rows
 * of the request's array behind it: none where the window went to the array's end, `undefined` where they cannot be read.
 */
export function noteRequestShown(
    sessionId: string,
    id: string | undefined,
    last: unknown,
    behind: readonly unknown[] | undefined,
): void {
    const end = id === undefined ? null : endOf(id, last);
    // An end that cannot be named is none that the daemon holds, so the write is refused where a tool is listed.
    kept.set(sessionId, { end, results_behind: end === null ? [UNNAMED] : namesIn(behind) });
}

/** What a write of `sessionId` names, and `undefined` for a session that no pass of this process began. */
export function requestShownOf(sessionId: string): RequestShown | undefined {
    return kept.get(sessionId);
}

export function forgetRequestShown(sessionId: string): void {
    kept.delete(sessionId);
}

/** The member that a memory or note write of `sessionId` carries, and none for a session that no pass of this process began. */
export function requestShownMember(sessionId: string): { request_shown?: RequestShown } {
    const shown = kept.get(sessionId);
    return shown ? { request_shown: shown } : {};
}
