/**
 * The memory capture queue of the whole daemon as `metrics.memory_capture` of `host.status` says it: counts, ages and
 * waits alone. The first five counts name one state each and add up to the statements that are not yet stored.
 */
export interface CaptureQueue {
    /** Not read by a model yet. */
    readonly waiting: number;
    /** Out for a reading under a lease of the daemon. */
    readonly leased: number;
    /** Read before and given back for another try. */
    readonly retrying: number;
    /** Resting behind failures or behind readings that got no answer. */
    readonly paused: number;
    /** Read, and not yet committed to memory. */
    readonly prepared: number;
    readonly oldest_pending_age_ms: number;
    readonly next_pause_end_in_ms: number;
    /** These four count from the daemon's start. */
    readonly stored: number;
    readonly given_up: number;
    readonly ended: number;
    readonly refused: number;
}

const FIELDS = [
    "waiting",
    "leased",
    "retrying",
    "paused",
    "prepared",
    "oldest_pending_age_ms",
    "next_pause_end_in_ms",
    "stored",
    "given_up",
    "ended",
    "refused",
] as const satisfies readonly (keyof CaptureQueue)[];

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

/** A span as an operator reads it: whole minutes, hours or days, rounded down. */
function shownSpan(ms: number): string {
    const minutes = Math.floor(ms / 60_000);
    if (minutes < 1) return "under a minute";
    if (minutes < 60) return `${minutes} min`;
    const hours = Math.floor(minutes / 60);
    return hours < 48 ? `${hours} h` : `${Math.floor(hours / 24)} d`;
}

/** What a status says of the queue: what waits in each state, and what left the queue since the daemon started. */
export function captureQueueLines(queue: CaptureQueue): string[] {
    const pending = queue.waiting + queue.leased + queue.retrying + queue.paused + queue.prepared;
    const pause =
        queue.paused === 0 ? "" : ` (next pause ends in ${shownSpan(queue.next_pause_end_in_ms)})`;
    const oldest = pending === 0 ? "" : `; oldest ${shownSpan(queue.oldest_pending_age_ms)}`;
    return [
        `Capture queue: waiting ${queue.waiting}, leased ${queue.leased}, retrying ${queue.retrying}, paused ${queue.paused}${pause}, prepared ${queue.prepared}${oldest}`,
        `Capture since the daemon started: stored ${queue.stored}, given up ${queue.given_up}, ended with their session ${queue.ended}, offers refused by a full queue ${queue.refused}`,
    ];
}
