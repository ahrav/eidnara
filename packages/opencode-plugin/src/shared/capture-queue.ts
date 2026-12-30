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
