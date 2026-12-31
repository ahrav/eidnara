/**
 * The longest that a pass waits for a running summary before a request that would pass the model's
 * limit. The harness's own compaction at that point is one call of a model that the user waits for too.
 */
export const SUMMARY_WAIT_MS = 90_000;
/** How often it looks whether the run has ended. */
export const SUMMARY_LOOK_MS = 1_000;

/**
 * What the user is told of a wait: when it begins, and when it ended without what it was for. `begins` and `without` are of
 * a summary, the others of the daemon. Each is chosen for more than one cause, so it says of the daemon only what holds
 * for all of them: one that is busy gives no usable answer either, and one of another install runs and is healthy.
 */
export const SUMMARY_WAIT_NOTICES = {
    begins:
        "This conversation has reached the model's limit. Eidnara waits for a summary of its beginning " +
        "before the next request goes out, a minute and a half at most.",
    without:
        "There is no summary that makes enough room yet, so the request goes out as it is. If the " +
        "model refuses it as too long, your message stays in the session: send a short one in a " +
        'minute, such as "go on".',
    absent:
        "Eidnara's daemon gives no usable answer yet, and without it this conversation may be longer than the " +
        "model takes. The request waits for the daemon, a minute and a half at most. Escape ends the wait.",
    starting:
        "Eidnara's daemon is not ready yet, and without it this conversation may be longer than the model " +
        "takes. The request waits for the daemon, a minute and a half at most. Escape ends the wait.",
    unanswered:
        "Eidnara got no usable answer from its daemon, so the request goes out as it is. If the model " +
        "refuses the conversation as too long, your message stays in the session: send it again in a " +
        "while. `eidnara doctor` says whether the daemon runs.",
    failed:
        "Eidnara's daemon cannot serve this session as things stand, and no waiting changes that, so " +
        "the request goes out as it is. Eidnara's notice on the start of its daemon says what helps. It " +
        "is in the plugin log too, whose path `eidnara doctor` prints. If the model refuses the " +
        "conversation as too long, your message stays in the session: send it again behind that.",
    full:
        "Eidnara serves as many terminals as it can and has no place for this one, so the request goes " +
        "out as it is. Close another terminal, wait half a minute, and send your next message here.",
} as const;
export type SummaryWait = keyof typeof SUMMARY_WAIT_NOTICES;

const BEGINS: ReadonlySet<SummaryWait> = new Set(["begins", "absent", "starting"]);
/** Whether `wait` tells of a wait that was for nothing. */
export const isInVain = (wait: SummaryWait): boolean => !BEGINS.has(wait);

/** What a request of a session was made of, to compare a later one with. */
export interface SentRequest {
    /** The id of the harness's newest message then. */
    readonly newestId: string;
    /** What a pass published in the place of the window; absent where none did, or where the window has no last id. */
    readonly window?: {
        /** The id of the last message of the window that the daemon was sent. */
        readonly endId: string;
        /** The text of the output that was published, as {@link textBytesOf} counts it. */
        readonly bytes: number;
    };
    /**
     * The first id of the harness's own array, where a pass left that as it was behind a compaction of the harness. What
     * a pass published has none, also where its window has no last id, and neither has a request without a pass or one
     * whose pass another call overtook.
     */
    readonly hostHead?: string;
}

/**
 * How many requests of a session are kept. The provider's latest count can be of one behind which others
 * were stopped or refused, and only the one that it counted can be compared with. Behind more of those
 * than this in a row, nothing is counted until the next answer.
 */
const REQUESTS_KEPT = 32;

/** Adds `request` to the ones that went out before, in the place of an earlier try of the same one. */
export function noteRequest(requests: SentRequest[], request: SentRequest): void {
    if (requests.at(-1)?.newestId === request.newestId) requests.pop();
    requests.push(request);
    if (requests.length > REQUESTS_KEPT) requests.shift();
}

/**
 * What a harness keeps for itself on a message or a part: ids, its own records, a tool's details and the title that it
 * shows for the call. No provider is sent it, but for the one member that {@link stoppedCallText} reads.
 */
const UNSENT: ReadonlySet<string> = new Set([
    "details",
    "errorMessage",
    "files",
    "id",
    "info",
    "messageID",
    "metadata",
    "parentId",
    "raw",
    "sessionID",
    "snapshot",
    "title",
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

/**
 * The text that OpenCode sends a provider for a failed call that the user stopped, whose `state` this is, and
 * `undefined` for another call: what the tool had put out by then, an empty text too, which stands in the metadata,
 * else the error. OpenCode sends no other output and no attachment that the call still holds.
 */
export function stoppedCallText(state: Record<string, unknown>): string | undefined {
    const metadata = state.metadata as Record<string, unknown> | null | undefined;
    if (metadata?.interrupted !== true) return undefined;
    if (typeof metadata.output === "string") return metadata.output;
    return typeof state.error === "string" ? state.error : "";
}

/** The members in which a call's `state` can hold a result. */
const RESULT_MEMBERS: ReadonlySet<string> = new Set(["attachments", "error", "output"]);

/** How the text of a message is counted: the bytes of one text, and which parts of the harness are left out. */
interface TextCount {
    bytes(text: string): number;
    leavesOut(part: Record<string, unknown>): boolean;
}
/**
 * Whether `row` is an answer that ended in an error and is not sent again. Pi leaves out each one that failed or was
 * stopped. OpenCode keeps one that the user stopped where it holds a text or a tool call, so that one counts here.
 */
function isFailedAnswer(row: Record<string, unknown>): boolean {
    if (row.role === "assistant") return row.stopReason === "error" || row.stopReason === "aborted";
    const info = (row.info ?? undefined) as
        | { role?: unknown; error?: { name?: unknown } | null }
        | undefined;
    return (
        info?.role === "assistant" &&
        (info.error ?? undefined) !== undefined &&
        info.error?.name !== "MessageAbortedError"
    );
}
const EVERY_TEXT: TextCount = { bytes: Buffer.byteLength, leavesOut: isFailedAnswer };

/** UTF-8 bytes of the text in a message, for plain data that a capture's inspection has admitted. */
export function textBytes(value: unknown): number {
    return textBytesIn(value, true, EVERY_TEXT);
}

/** `isHarness` says that the members of `value` are the harness's own, and not a tool call's arguments. */
function textBytesIn(value: unknown, isHarness: boolean, count: TextCount): number {
    if (typeof value === "string") return count.bytes(value);
    if (value === null || typeof value !== "object") return 0;
    let bytes = 0;
    if (Array.isArray(value)) {
        for (const item of value) bytes += textBytesIn(item, isHarness, count);
        return bytes;
    }
    const members = value as Record<string, unknown>;
    if (isHarness && count.leavesOut(members)) return 0;
    const stopped = isHarness && members.status === "error" ? stoppedCallText(members) : undefined;
    if (stopped !== undefined) bytes += count.bytes(stopped);
    for (const [key, member] of Object.entries(members)) {
        if (isHarness && (UNSENT.has(key) || isOpaque(members, key))) continue;
        if (stopped !== undefined && RESULT_MEMBERS.has(key)) continue;
        bytes += textBytesIn(member, isHarness && !ARGUMENTS.has(key), count);
    }
    return bytes;
}

/**
 * More bytes than a token of a whole session has on average, by {@link sureTextBytes}. In the two encodings that were
 * measured, prose, code, tables and logs stay below it, and English prose comes nearest.
 */
export const MOST_BYTES_A_TOKEN = 5;

/** The parts of OpenCode and of Pi that a provider is not sent, or not sent again. A model's thinking is one. */
const UNSENT_PARTS: ReadonlySet<unknown> = new Set([
    "agent",
    "patch",
    "reasoning",
    "redacted_thinking",
    "retry",
    "snapshot",
    "step-finish",
    "step-start",
    "subtask",
    "thinking",
]);

/**
 * The text that a provider is sent for sure, for a yes that has to be sure. A run of one blank or sign counts as one, since
 * a table or a log can hold thousands of them in a few tokens, and a long one of a letter or a digit does too.
 */
const SURE_TEXT: TextCount = {
    bytes: (text) => Buffer.byteLength(text.replace(/([^\p{L}\p{N}])\1+|(.)\2{3,}/gsu, "$1$2")),
    leavesOut(part) {
        if (UNSENT_PARTS.has(part.type) || isFailedAnswer(part)) return true;
        if (part.ignored === true || part.excludeFromContext === true) return true;
        // OpenCode clears the output of a tool call that it has compacted.
        const { time } = part;
        return time !== null && typeof time === "object" && "compacted" in time;
    },
};

/** The bytes of a message of which a provider makes a token from {@link MOST_BYTES_A_TOKEN} at the most. */
export function sureTextBytes(value: unknown): number {
    return textBytesIn(value, true, SURE_TEXT);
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
