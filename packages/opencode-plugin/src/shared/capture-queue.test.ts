import { describe, expect, it } from "bun:test";
import { CAPTURE_QUEUE, PAUSE_END } from "../testing/capture-queue-block";
import { captureQueueLines, parseCaptureQueue, triedMessagesText } from "./capture-queue";

const QUEUE = {
    waiting: 3,
    leased: 4,
    retrying: 2,
    paused: 1,
    prepared: 5,
    oldest_pending_age_ms: 93_600_000,
    next_pause_end_in_ms: 1_767_000,
    stored: 12,
    given_up: 6,
    ended: 7,
    refused: 16,
    sampled_at_ms: 1_798_337_218_984,
};
/** 12 seconds and 999 ms behind the sample. */
const NOW = 1_798_337_231_983;

describe("parseCaptureQueue", () => {
    it("takes the block's counts and leaves out a field it does not know", () => {
        expect(parseCaptureQueue({ ...QUEUE, later: 5 })).toEqual(QUEUE);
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

describe("triedMessagesText", () => {
    const again =
        "Only a session of a message's own project and harness tries it again, while capture is on.";
    const doctor = (messages: string, pause: string) =>
        `Calls for ${messages} to be read for memory failed or got no answer.${pause} ${again} The oldest message that waits has waited for 2 h. /eidnara-status in the harness says how many wait.`;
    const status = (rest: string) =>
        `Of the messages of all projects on this data root, ${rest} until ${PAUSE_END}. ${again}`;
    const untried = { waiting: 4, leased: 3, prepared: 2 };

    it("names what was tried and the end of the first pause, and says nothing where nothing was", () => {
        for (const [retrying, paused, messages, pause, rest] of [
            [
                2,
                1,
                "3 messages that wait",
                ` 1 rests until ${PAUSE_END}.`,
                "1 rests after failed tries",
            ],
            [
                0,
                3,
                "3 messages that wait",
                ` 3 rest, the first until ${PAUSE_END}.`,
                "3 rest after failed tries, the first",
            ],
            [
                0,
                1,
                "1 message that waits",
                ` 1 rests until ${PAUSE_END}.`,
                "1 rests after failed tries",
            ],
            [1, 0, "1 message that waits", "", undefined],
        ] as const)
            for (const others of [{}, untried])
                expect(
                    triedMessagesText({ ...CAPTURE_QUEUE, ...others, retrying, paused }),
                ).toEqual({
                    doctor: doctor(messages, pause),
                    status: rest && status(rest),
                });
        expect(triedMessagesText({ ...CAPTURE_QUEUE, ...untried })).toBeUndefined();
        expect(triedMessagesText(undefined)).toBeUndefined();
    });
});

describe("captureQueueLines", () => {
    // 93,600,000 ms are 26 hours; 1,767,000 ms are 29 minutes and 27 seconds.
    it("names each state's count, the next pause's end, the oldest statement's age and the sample's", () => {
        expect(captureQueueLines(QUEUE, NOW)).toEqual([
            "Capture queue: waiting 3, leased 4, retrying 2, paused 1 (next pause ends 29 min after the sample), prepared 5; oldest 26 h; sampled 12 s ago",
            "Capture outcomes: given up 6 that the store still holds; since the daemon started, stored 12, ended with their session 7, offers refused by a full queue 16",
        ]);
    });

    it("names no age for an empty queue and no end where nothing is paused", () => {
        const empty = {
            ...QUEUE,
            waiting: 0,
            leased: 0,
            retrying: 0,
            paused: 0,
            prepared: 0,
            oldest_pending_age_ms: 0,
            next_pause_end_in_ms: 0,
        };
        // The clock went back behind the sample.
        expect(captureQueueLines(empty, QUEUE.sampled_at_ms - 1)[0]).toBe(
            "Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0; sampled ahead of this clock",
        );
    });

    // Each state alone holds a statement, which then is the oldest one: the queue is not empty where none of them waits.
    it("names the oldest statement's age where one state alone holds one", () => {
        const none = { waiting: 0, leased: 0, retrying: 0, paused: 0, prepared: 0 };
        for (const state of ["waiting", "leased", "retrying", "paused", "prepared"] as const) {
            const line = captureQueueLines({ ...QUEUE, ...none, [state]: 1 }, NOW)[0];
            expect(line?.split("; ")[1]).toBe("oldest 26 h");
        }
    });

    // 59,999 ms; 60,000 ms; 3,599,999 ms; 3,600,000 ms; 172,799,999 ms, a millisecond under two days; 172,800,000 ms;
    // 259,199,999 ms, a millisecond under three days.
    it("shows a span in whole seconds, minutes, hours and days, rounded down", () => {
        const oldest = (ms: number) =>
            captureQueueLines({ ...QUEUE, oldest_pending_age_ms: ms }, NOW)[0]?.split("; ")[1];
        const spans = [59_999, 60_000, 3_599_999, 3_600_000, 172_799_999, 172_800_000, 259_199_999];
        expect(spans.map(oldest)).toEqual([
            "oldest 59 s",
            "oldest 1 min",
            "oldest 59 min",
            "oldest 1 h",
            "oldest 47 h",
            "oldest 2 d",
            "oldest 2 d",
        ]);
    });
});
