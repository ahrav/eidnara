/**
 * The memory capture queue of the whole daemon as `metrics.memory_capture` of `host.status` says it: counts, ages and
 * waits alone, as of one sample. The first five counts name one state each and add up to the pending sources; a long
 * message is more than one of them.
 */
export type CaptureQueue = Readonly<Record<(typeof FIELDS)[number], number>>;

const FIELDS = [
    // No extraction dispatch is recorded.
    "waiting",
    // Under a lease of the daemon that holds issued work.
    "leased",
    // A dispatch is recorded, and another one is due or waits out its backoff.
    "retrying",
    // Resting behind failures or behind extractions that got no answer.
    "paused",
    // Holding a frozen plan.
    "prepared",
    "oldest_pending_age_ms",
    "next_pause_end_in_ms",
    "stored",
    // Those that the store still holds, also from before the daemon's start; its three neighbors count from there.
    "given_up",
    "ended",
    "refused",
    // The daemon's clock ahead of the read, in Unix milliseconds.
    "sampled_at_ms",
] as const;

/**
 * The block, or `null` where a field of it is missing or no count: a part of the queue is not shown for the whole. A
 * field that this build does not know is left out, since the block's fields are additive.
 */
export function parseCaptureQueue(value: unknown): CaptureQueue | null {
    if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
    const record = value as Record<string, unknown>;
    const queue: Partial<Record<keyof CaptureQueue, number>> = {};
    for (const field of FIELDS) {
        const count = record[field];
        if (!Number.isSafeInteger(count) || (count as number) < 0) return null;
        queue[field] = count as number;
    }
    return queue as CaptureQueue;
}

/** A span as an operator reads it: whole seconds, minutes, hours or days, rounded down. */
function shownSpan(ms: number): string {
    const seconds = Math.floor(ms / 1_000);
    if (seconds < 60) return `${seconds} s`;
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return `${minutes} min`;
    const hours = Math.floor(minutes / 60);
    return hours < 48 ? `${hours} h` : `${Math.floor(hours / 24)} d`;
}

/** A moment as a status shows it, by the reader's own clock and locale. */
export function shownMoment(ms: number): string {
    return new Date(ms).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
}

/**
 * What a person is told of the messages of every project that were tried and wait again, or `undefined` where none does and
 * without a block: the doctor's text, and a session's status, which tells of those alone that rest. Of `retrying` nothing
 * says how the try ended: it can have failed, been cut off, or had an answer that was not stored. The hour is the end of
 * the first pause, and nothing is tried by itself then: a project can be gone, or capture off. The age is that of every
 * message that waits, also of one that was never tried.
 */
export function triedMessagesText(
    queue: CaptureQueue | undefined,
): { doctor: string; status: string | undefined } | undefined {
    if (queue === undefined) return undefined;
    const { paused } = queue;
    const tried = queue.retrying + paused;
    if (tried === 0) return undefined;
    const hour = shownMoment(queue.sampled_at_ms + queue.next_pause_end_in_ms);
    const [messages, wait] =
        tried === 1
            ? ["message on this data root was", "waits"]
            : ["messages on this data root were", "wait"];
    const [rest, first] = paused === 1 ? ["1 rests", ""] : [`${paused} rest`, ", the first"];
    const resting = `${rest} after failed tries${first} until ${hour}`;
    const parts = "a long one counts as several.";
    const again =
        "Only the harness or the host that a message came from tries it again, in its project and while capture is on.";
    return {
        doctor: `${tried} ${messages} tried and still ${wait} to be read for memory; ${parts}${paused === 0 ? "" : ` ${resting}.`} ${again} The oldest message that waits has waited for ${shownSpan(queue.oldest_pending_age_ms)}. eidnara daemon status shows the whole queue; /eidnara-status in the harness says how many of a session's project wait.`,
        status:
            paused === 0
                ? undefined
                : `Of the messages of all projects on this data root, ${resting}; ${parts} ${again}`,
    };
}

/** What a status says of the queue at `now`: what waits in each state, and what came of the rest. */
export function captureQueueLines(queue: CaptureQueue, now: number = Date.now()): string[] {
    const pending = queue.waiting + queue.leased + queue.retrying + queue.paused + queue.prepared;
    const pause =
        queue.paused === 0
            ? ""
            : ` (next pause ends ${shownSpan(queue.next_pause_end_in_ms)} after the sample)`;
    const oldest = pending === 0 ? "" : `; oldest ${shownSpan(queue.oldest_pending_age_ms)}`;
    const age = now - queue.sampled_at_ms;
    const sampled = age < 0 ? "sampled ahead of this clock" : `sampled ${shownSpan(age)} ago`;
    return [
        `Capture queue: waiting ${queue.waiting}, leased ${queue.leased}, retrying ${queue.retrying}, paused ${queue.paused}${pause}, prepared ${queue.prepared}${oldest}; ${sampled}`,
        `Capture outcomes: given up ${queue.given_up} that the store still holds; since the daemon started, stored ${queue.stored}, ended by a delete of their session ${queue.ended}, offers refused by a full queue ${queue.refused}`,
    ];
}
