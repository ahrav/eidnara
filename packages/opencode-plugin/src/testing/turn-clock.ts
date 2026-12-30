import { __pauseForTest } from "../shared/memory-capture";
import { __blankScreenForTest, CLOCK, type TurnClock } from "../shared/notice-turn";

interface Wait {
    until: number;
    wake: () => void;
    project: string;
}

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

/** A clock that stands until the test moves it. */
function movedClock(projectOf = () => "") {
    let now = 0;
    let waits: Wait[] = [];
    const clock: TurnClock = {
        now: () => now,
        wait: (ms) =>
            new Promise<void>((wake) =>
                waits.push({ until: now + ms, wake, project: projectOf() }),
            ),
    };
    const end = async (isOver: (wait: Wait) => boolean): Promise<void> => {
        const over = waits.filter(isOver);
        waits = waits.filter((wait) => !over.includes(wait));
        for (const { wake } of over) wake();
        await Bun.sleep(0);
    };
    /** Moves it on by `ms`, and gives whatever waited until then the time to run. */
    const move = (ms: number): Promise<void> => {
        now += ms;
        return end(({ until }) => until <= now);
    };
    return { clock, end, move, waits: () => waits };
}

/** Gives the turns of the notices a clock that stands until the test moves it. */
export function movedTurnClock() {
    const { clock, move } = movedClock();
    __blankScreenForTest(clock);
    return { now: clock.now, move };
}

/** Gives the pauses of the capture drains their own clock again. */
export function pausesByTheClock(): void {
    __pauseForTest.clock = CLOCK;
}

/** Gives the pauses of the capture drains a clock that stands until the test moves it, so none ends by itself. */
export function movedPauseClock() {
    let project = "";
    const { clock, end, move, waits } = movedClock(() => project);
    __pauseForTest.clock = clock;
    return {
        now: clock.now,
        move,
        /** What is left of the pause that ends first, and `Infinity` where none stands. */
        leftMs: () => Math.min(...waits().map(({ until }) => until)) - clock.now(),
        /** Hands a trigger in, and ends the pause of its project where one stood by then, whether or not the trigger was
         * held. So each call has one drain. */
        through: async (trigger: () => unknown, ofProject = ""): Promise<void> => {
            const held = waits().filter((wait) => wait.project === ofProject);
            project = ofProject;
            await trigger();
            // It sleeps, which never returns on a test's fake timers.
            if (held.length > 0) await end((wait) => held.includes(wait));
        },
    };
}
