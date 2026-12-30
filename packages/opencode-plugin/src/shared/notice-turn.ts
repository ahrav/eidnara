import { setTimeout as delay } from "node:timers/promises";

/** OpenCode's own time for a toast that names none. */
const HOST_TOAST_MS = 5_000;

/** What the turns go by. */
export interface TurnClock {
    now: () => number;
    wait: (ms: number) => Promise<unknown>;
}

export const CLOCK: TurnClock = {
    now: () => performance.now(),
    wait: (ms) => delay(ms, undefined, { ref: false }),
};

/** How a notice that comes once waits. */
export interface Turn {
    /** One that says where text goes, or that nothing is kept, goes ahead of the others that wait. */
    isAhead: boolean;
    /** Whether the notice is still true. It is asked when the turn has come, and one that is not is dropped, untold. */
    holds: () => boolean;
}

interface WaitingTurn extends Turn {
    /** The client of the instance that tells it. */
    owner: object;
    show: () => boolean | Promise<boolean>;
    settle: (isShown: boolean) => void;
}

/**
 * What the terminals of this process show. A toast without a session reaches each of them, whichever directory's instance
 * sends it, so there is one for all.
 */
interface Screen {
    clock: TurnClock;
    /** Until when, by its clock, the newest notice has it. */
    until: number;
    waiting: WaitingTurn[];
    isServed: boolean;
}

const blank = (clock: TurnClock): Screen => ({ clock, until: 0, waiting: [], isServed: false });
let screen = blank(CLOCK);
/** The clients of the instances that have ended. */
const ended = new WeakSet<object>();

/** A screen with nothing on it, by `clock`. */
export function __blankScreenForTest(clock = CLOCK): void {
    for (const { settle } of screen.waiting.splice(0)) settle(false);
    screen = blank(clock);
}

/**
 * Notes that a notice has just come on the screen, for `forMs`. One of no time is not shown, so it takes none from the
 * notice that stands. True, for the end of a condition.
 */
export function holdScreen(forMs = HOST_TOAST_MS): true {
    if (forMs > 0) screen.until = screen.clock.now() + forMs;
    return true;
}

/**
 * Runs `show` for a notice that comes once, when the notice before it has had its time: OpenCode shows one at a time, and
 * a newer one takes its place. `show` holds the screen, and answers whether the notice was shown. So does the promise,
 * and the end of the process finds a notice that waits untold. The answer to a command, the word on a request that runs
 * and the count of messages that capture gave up on do not wait.
 */
export function inTurn(client: object, turn: Turn, show: WaitingTurn["show"]): Promise<boolean> {
    if (ended.has(client)) return Promise.resolve(false);
    return new Promise((settle) => {
        screen.waiting.push({ ...turn, owner: client, show, settle });
        if (!screen.isServed) void serve(screen);
    });
}

/**
 * Leaves what waits untold, now and from here on, since the instance of `client` ends. A later call through it could
 * begin an instance anew. What the other instances have waiting stays.
 */
export function endTurns(client: object): void {
    ended.add(client);
    const { waiting } = screen;
    screen.waiting = waiting.filter(({ owner }) => owner !== client);
    for (const { owner, settle } of waiting) if (owner === client) settle(false);
}

/** Whether the instance of `client` has ended, so that nothing is told through it any more. */
export const hasEnded = (client: object): boolean => ended.has(client);

async function serve(screen: Screen): Promise<void> {
    screen.isServed = true;
    while (screen.waiting.length > 0) {
        const left = screen.until - screen.clock.now();
        if (left > 0) {
            await screen.clock.wait(left);
            continue;
        }
        const ahead = screen.waiting.findIndex(({ isAhead }) => isAhead);
        const [next] = screen.waiting.splice(Math.max(ahead, 0), 1);
        try {
            next?.settle(next.holds() && (await next.show()));
        } catch {
            next?.settle(false);
        }
    }
    screen.isServed = false;
}
