import { __blankScreenForTest } from "../shared/notice-turn";

/** Gives the turns of the notices a clock on which each look comes long behind the last one, so none waits. */
export function noNoticeWaits(): void {
    let now = 0;
    __blankScreenForTest({
        now: () => {
            now += 86_400_000;
            return now;
        },
        wait: () => Promise.resolve(),
    });
}

/** Gives the turns of the notices a clock that stands until the test moves it. */
export function movedTurnClock() {
    let now = 0;
    let waits: { until: number; wake: () => void }[] = [];
    __blankScreenForTest({
        now: () => now,
        wait: (ms) => new Promise<void>((wake) => waits.push({ until: now + ms, wake })),
    });
    return {
        now: () => now,
        /** Moves it on by `ms`, and gives whatever has its turn by then the time to be shown. */
        move: async (ms: number): Promise<void> => {
            now += ms;
            const due = waits.filter(({ until }) => until <= now);
            waits = waits.filter(({ until }) => until > now);
            for (const { wake } of due) wake();
            await Bun.sleep(0);
        },
    };
}
