import { describe, expect, it } from "bun:test";
import { type GatherTimers, gatherTurnDrains } from "./gather-turn-drains";
import {
    createMemoryCaptureDrain,
    type MemoryCaptureDrain,
    type MemoryCaptureScope,
} from "./memory-capture";

/** A clock that a test moves, with the timers that are due run in the order of their times. */
function fakeTimers() {
    let now = 0;
    let next = 0;
    const timers = new Map<number, { at: number; run: () => void }>();
    const api: GatherTimers = {
        now: () => now,
        set: (run, delayMs) => {
            timers.set(++next, { at: now + delayMs, run });
            return next;
        },
        clear: (timer) => {
            timers.delete(timer as number);
        },
    };
    function advanceTo(time: number): void {
        for (;;) {
            const due = [...timers.entries()]
                .filter(([, timer]) => timer.at <= time)
                .sort((a, b) => a[1].at - b[1].at)[0];
            if (!due) break;
            timers.delete(due[0]);
            now = due[1].at;
            due[1].run();
        }
        now = time;
    }
    return { api, advanceTo, waiting: () => timers.size };
}

/** A drain that only notes what starts it. */
function notingDrain() {
    const started: string[] = [];
    let closes = 0;
    const drain: MemoryCaptureDrain = {
        schedule: (scope) => {
            started.push(scope.sessionId);
        },
        pending: () => undefined,
        settle: async () => undefined,
        close: async () => {
            closes += 1;
        },
    };
    return { drain, started, closes: () => closes };
}

const turn = (sessionId: string, projectRoot = "/project"): MemoryCaptureScope => ({
    sessionId,
    projectRoot,
});

describe("gatherTurnDrains", () => {
    it("starts one drain of turns in a span of the wait, with the scope of the latest turn", async () => {
        // Worked by hand for a wait of 300 s. A debounce, which begins its wait anew at each turn, would start
        // nothing at 300 s; a throttle that drops what it holds would never start the turn of 180 s.
        const { api, advanceTo, waiting } = fakeTimers();
        const { drain, started, closes } = notingDrain();
        const gathered = gatherTurnDrains(drain, 300_000, api);
        gathered.schedule(turn("at 0 s"));
        expect(started).toEqual(["at 0 s"]);
        advanceTo(90_000);
        gathered.schedule(turn("at 90 s"));
        advanceTo(180_000);
        gathered.schedule(turn("at 180 s"));
        advanceTo(299_999);
        expect(started).toEqual(["at 0 s"]);
        advanceTo(300_000);
        expect(started).toEqual(["at 0 s", "at 180 s"]);
        // The last start lies 700 s back, so the next turn waits for nothing.
        advanceTo(1_000_000);
        gathered.schedule(turn("at 1000 s"));
        expect(started).toEqual(["at 0 s", "at 180 s", "at 1000 s"]);
        // An opening is held by no wait, and it does not count as a start of turns.
        advanceTo(1_010_000);
        gathered.schedule({ ...turn("opening"), isOpening: true });
        expect(started).toEqual(["at 0 s", "at 180 s", "at 1000 s", "opening"]);
        advanceTo(1_020_000);
        gathered.schedule(turn("at 1020 s"));
        expect(waiting()).toBe(1);
        // A close drops the turn that waits and closes the drain once.
        await gathered.close();
        expect(waiting()).toBe(0);
        advanceTo(2_000_000);
        gathered.schedule(turn("behind the close"));
        expect(started).toEqual(["at 0 s", "at 180 s", "at 1000 s", "opening"]);
        expect(closes()).toBe(1);
    });

    it("starts 19 drains for sixty turns that are 90 s apart, where a drain a turn starts 60", () => {
        // By hand: one at 0 s, one at each 300 s up to 5100 s (17 more), and one at 5400 s for the turns of 5130 s,
        // 5220 s and 5310 s. A timer that is due at a turn's own second runs ahead of that turn.
        const { api, advanceTo } = fakeTimers();
        const { drain, started } = notingDrain();
        const gathered = gatherTurnDrains(drain, 300_000, api);
        for (let i = 0; i < 60; i++) {
            advanceTo(i * 90_000);
            gathered.schedule(turn(`turn ${i}`));
        }
        advanceTo(5_400_000);
        expect(started.length).toBe(19);
        expect(started.slice(0, 5)).toEqual(["turn 0", "turn 3", "turn 6", "turn 9", "turn 13"]);
        expect(started.at(-1)).toBe("turn 59");
    });

    it("holds each project by its own starts, and is the drain itself under a wait of zero", () => {
        const { api, advanceTo } = fakeTimers();
        const { drain, started } = notingDrain();
        const gathered = gatherTurnDrains(drain, 300_000, api);
        gathered.schedule(turn("a1", "/a"));
        advanceTo(10_000);
        gathered.schedule(turn("b1", "/b"));
        gathered.schedule(turn("a2", "/a"));
        expect(started).toEqual(["a1", "b1"]);
        advanceTo(300_000);
        expect(started).toEqual(["a1", "b1", "a2"]);
        expect(gatherTurnDrains(drain, 0, api)).toBe(drain);
    });
});

/** A daemon that cuts one piece from all the turns that wait when it is asked for work, as `memory.capture.next`
 * does for up to 32 sources. `pieces` holds the turns of each piece. */
function gatheringDaemon() {
    let waiting = 0;
    const pieces: number[] = [];
    const work = {
        state: "work",
        lease: "a".repeat(32),
        model: "custom/model",
        system: "Extract facts.",
        prompt: "A fact.",
        max_output_tokens: 8192,
        max_output_bytes: 131072,
        max_duration_ms: 90000,
    };
    return {
        pieces,
        offer: () => {
            waiting += 1;
        },
        client: {
            call: async ({ body }: { body: unknown }) => {
                if ((body as Record<string, unknown>).method === "memory.capture.submit")
                    return { state: "processed" };
                if (waiting === 0) return { state: "ready" };
                pieces.push(waiting);
                waiting = 0;
                return work;
            },
        },
    };
}

describe("gatherTurnDrains over the drain of the plugins", () => {
    it.each([
        [0, 60, [1, 1, 1, 1, 1]],
        [300_000, 19, [1, 3, 3, 3, 4]],
    ])("under a wait of %i ms sixty turns of 90 s cost %i calls of the model", async (waitMs, calls, firstPieces) => {
        const { api, advanceTo } = fakeTimers();
        const daemon = gatheringDaemon();
        const failed: unknown[] = [];
        let executed = 0;
        const everyTurn = createMemoryCaptureDrain(
            daemon.client,
            async (request) => {
                executed += 1;
                return { model: request.model, text: '{"version":1}' };
            },
            {
                onSettled: () => undefined,
                onFailed: (_scope, error) => failed.push(error),
                onGivenUp: () => undefined,
            },
        );
        const gathered = gatherTurnDrains(everyTurn, waitMs, api);
        const scope = { ...turn("s"), model: "custom/model" };
        for (let i = 0; i < 60; i++) {
            advanceTo(i * 90_000);
            await gathered.settle();
            daemon.offer();
            gathered.schedule(scope);
            await gathered.settle();
        }
        advanceTo(5_400_000);
        await gathered.settle();
        expect(failed).toEqual([]);
        expect(executed).toBe(calls);
        expect(daemon.pieces.slice(0, 5)).toEqual(firstPieces);
        expect(daemon.pieces.reduce((sum, turns) => sum + turns, 0)).toBe(60);
    });
});
