import { describe, expect, it } from "bun:test";
import { captureQueueLines, parseCaptureQueue } from "./capture-queue";

const QUEUE = {
    waiting: 3,
    leased: 1,
    retrying: 2,
    paused: 1,
    prepared: 0,
    oldest_pending_age_ms: 93_600_000,
    next_pause_end_in_ms: 1_767_000,
    stored: 12,
    given_up: 1,
    ended: 0,
    refused: 16,
};

describe("parseCaptureQueue", () => {
    it("takes the block's counts and leaves out a field it does not know", () => {
        expect(parseCaptureQueue({ ...QUEUE, sampled_at_ms: 1_798_337_218_984, later: 5 })).toEqual(
            QUEUE,
        );
    });

    it("takes no part of the queue for the whole", () => {
        const { paused: _, ...withoutPaused } = QUEUE;
        for (const block of [
            undefined,
            null,
            "ready",
            [QUEUE],
            withoutPaused,
            { ...QUEUE, waiting: -1 },
            { ...QUEUE, stored: 1.5 },
            { ...QUEUE, given_up: "1" },
            { ...QUEUE, refused: 2 ** 53 },
        ]) {
            expect(parseCaptureQueue(block)).toBeNull();
        }
    });
});

describe("captureQueueLines", () => {
    // 93,600,000 ms are 26 hours; 1,767,000 ms are 29 minutes and 27 seconds.
    it("names each state's count, the next pause's end and the oldest statement's age", () => {
        expect(captureQueueLines(QUEUE)).toEqual([
            "Capture queue: waiting 3, leased 1, retrying 2, paused 1 (next pause ends in 29 min), prepared 0; oldest 26 h",
            "Capture since the daemon started: stored 12, given up 1, ended with their session 0, offers refused by a full queue 16",
        ]);
    });

    it("names no age for an empty queue and no end where nothing is paused", () => {
        const empty = {
            ...QUEUE,
            waiting: 0,
            leased: 0,
            retrying: 0,
            paused: 0,
            oldest_pending_age_ms: 0,
            next_pause_end_in_ms: 0,
        };
        expect(captureQueueLines(empty)[0]).toBe(
            "Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0",
        );
    });

    // 59,999 ms; 3,600,000 ms; 172,799,999 ms, a millisecond under two days; 172,800,000 ms.
    it("shows a span in whole minutes, hours and days, rounded down", () => {
        const oldest = (ms: number) =>
            captureQueueLines({ ...QUEUE, oldest_pending_age_ms: ms })[0]?.split("; oldest ")[1];
        expect([59_999, 3_600_000, 172_799_999, 172_800_000].map(oldest)).toEqual([
            "under a minute",
            "1 h",
            "47 h",
            "2 d",
        ]);
    });
});
