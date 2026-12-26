/**
 * The longest that a pass waits for a running summary before a request that would pass the model's
 * limit. The harness's own compaction at that point is one call of a model that the user waits for too.
 */
export const SUMMARY_WAIT_MS = 90_000;
/** How often it looks whether the run has ended. */
export const SUMMARY_LOOK_MS = 1_000;

/** What the user is told of a wait: when it begins, and when it ended without the summary. */
export const SUMMARY_WAIT_NOTICES = {
    begins:
        "This conversation has reached the model's limit. Eidnara waits for a summary of its beginning " +
        "before the next request goes out, a minute and a half at most.",
    without:
        "There is no summary that makes enough room yet, so the request goes out as it is. If the " +
        "model refuses it as too long, your message stays in the session: send a short one in a " +
        'minute, such as "go on".',
} as const;
export type SummaryWait = keyof typeof SUMMARY_WAIT_NOTICES;

/** What a session's latest request was made of, to compare the next one with. */
export interface SentRequest {
    /** The id of the harness's newest message then. */
    readonly newestId: string;
    /** The id of the last message of the window that the daemon was sent. */
    readonly windowEndId: string;
}

/** What a harness keeps for itself on a message or a part: ids, its own records, a tool's details. No provider is sent it. */
const UNSENT: ReadonlySet<string> = new Set([
    "details",
    "files",
    "id",
    "info",
    "messageID",
    "metadata",
    "parentId",
    "sessionID",
    "snapshot",
    "typedLine",
]);

/** The arguments of a tool call, in OpenCode and in Pi. Their members are the model's own, and a provider is sent each. */
const ARGUMENTS: ReadonlySet<string> = new Set(["arguments", "input"]);

/**
 * Whether the member `key` of `part` is one that a provider does not count by its length: the data of
 * a picture, a file, or a signature. It is told by its place, since a text can look like any of them.
 */
function isOpaque(part: Record<string, unknown>, key: string): boolean {
    switch (key) {
        case "data":
            return part.type === "image";
        case "url":
            return part.type === "file";
        case "textSignature":
        case "thinkingSignature":
        case "thoughtSignature":
            return true;
        default:
            return false;
    }
}

/** UTF-8 bytes of the text in a message, for plain data that a capture's inspection has admitted. */
export function textBytes(value: unknown): number {
    return textBytesIn(value, true);
}

/** `isHarness` says that the members of `value` are the harness's own, and not a tool call's arguments. */
function textBytesIn(value: unknown, isHarness: boolean): number {
    if (typeof value === "string") return Buffer.byteLength(value);
    if (value === null || typeof value !== "object") return 0;
    let bytes = 0;
    if (Array.isArray(value)) {
        for (const item of value) bytes += textBytesIn(item, isHarness);
        return bytes;
    }
    const members = value as Record<string, unknown>;
    for (const [key, member] of Object.entries(members)) {
        if (isHarness && (UNSENT.has(key) || isOpaque(members, key))) continue;
        bytes += textBytesIn(member, isHarness && !ARGUMENTS.has(key));
    }
    return bytes;
}

export function textBytesOf(values: readonly unknown[]): number {
    let bytes = 0;
    for (const value of values) bytes += textBytes(value);
    return bytes;
}

function summarizerOf(answer: unknown): Record<string, unknown> {
    const summarizer = (answer as Record<string, unknown> | null | undefined)?.history_summarizer;
    return summarizer !== null && typeof summarizer === "object"
        ? (summarizer as Record<string, unknown>)
        : {};
}

/** Why the daemon begins no run where it follows one: its own, or one of an earlier process. */
const FOLLOWS: ReadonlySet<unknown> = new Set(["busy", "reattaching", "recovering"]);

/** Whether the answer to a pass names a run of the History Summarizer to wait for. */
export function namesSummaryRun(response: unknown): boolean {
    const { fired, started, no_fire: noFire } = summarizerOf(response);
    return FOLLOWS.has(noFire) || (fired === true && started !== false);
}

/**
 * Whether the daemon follows a run of the session, by its answer to `session.status`. It is `undefined`
 * where the answer does not say it.
 */
export function isSummaryRunAlive(status: unknown): boolean | undefined {
    const { run_alive: isAlive } = summarizerOf(status);
    return typeof isAlive === "boolean" ? isAlive : undefined;
}

/** Resolves after `ms`, or as soon as `signal` aborts. */
export function pause(ms: number, signal: AbortSignal): Promise<void> {
    if (ms <= 0 || signal.aborted) return Promise.resolve();
    return new Promise((resolve) => {
        const end = (): void => {
            clearTimeout(timer);
            signal.removeEventListener("abort", end);
            resolve();
        };
        const timer = setTimeout(end, ms);
        signal.addEventListener("abort", end);
    });
}
