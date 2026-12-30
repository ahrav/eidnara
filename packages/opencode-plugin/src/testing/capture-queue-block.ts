import type { CaptureQueue } from "../shared/capture-queue";

/** A block of `metrics.memory_capture` in which nothing waits, sampled on 27 December 2026 at 02:06:58 UTC. */
export const CAPTURE_QUEUE: CaptureQueue = {
    waiting: 0,
    leased: 0,
    retrying: 0,
    paused: 0,
    prepared: 0,
    // Two hours.
    oldest_pending_age_ms: 7_200_000,
    // 29 minutes and 27 seconds, so the pause ends at 02:36:25 UTC.
    next_pause_end_in_ms: 1_767_000,
    stored: 12,
    given_up: 0,
    ended: 0,
    refused: 0,
    sampled_at_ms: 1_798_337_218_984,
};

/** The end of the block's pause as the doctors and the status show it. */
export const PAUSE_END = new Date(Date.UTC(2026, 11, 27, 2, 36)).toLocaleString(undefined, {
    dateStyle: "medium",
    timeStyle: "short",
});

const AGAIN =
    "Only the harness or the host that a message came from tries it again, in its project and while capture is on.";

/** What a status says where one message rests, and where `count` do. Written by hand, and not taken from the code. */
export const ONE_RESTS = `Of the messages of all projects on this data root, 1 rests after failed tries until ${PAUSE_END}; a long one counts as several. ${AGAIN}`;
export const severalRest = (count: number) =>
    `Of the messages of all projects on this data root, ${count} rest after failed tries, the first until ${PAUSE_END}; a long one counts as several. ${AGAIN}`;
