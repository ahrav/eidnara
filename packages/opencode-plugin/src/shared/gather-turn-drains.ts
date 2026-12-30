import type { MemoryCaptureDrain, MemoryCaptureScope } from "./memory-capture";

/** The clock and the timers of {@link gatherTurnDrains}, which a test replaces. */
export interface GatherTimers {
    now(): number;
    set(run: () => void, delayMs: number): unknown;
    clear(timer: unknown): void;
}

const systemTimers: GatherTimers = {
    now: () => Date.now(),
    set: (run, delayMs) => {
        const timer = setTimeout(run, delayMs);
        timer.unref?.();
        return timer;
    },
    clear: (timer) => clearTimeout(timer as ReturnType<typeof setTimeout>),
};

/**
 * A prototype of the outside seat h353: gathers the drains of turns as a database gathers commits into one flush.
 *
 * The daemon cuts one extraction from all the text that waits when a drain asks for work, and each extraction carries
 * the same instructions and up to 64 stored memories beside the text. So the drains of `waitMs` cost one request where
 * a drain behind each turn costs one a turn. A project's drain of a turn starts at once where the last one started
 * `waitMs` or longer ago, and else `waitMs` behind that start, with the scope of the latest turn: one such drain in each
 * span of `waitMs` at the most, and none where no turn asked. A drain of an opening starts as it did, and so does every
 * drain under a `waitMs` of zero. A close drops what waits for its timer: the text stands in the daemon's queue, where
 * the next opening finds it, as it finds the last turn of a session today.
 */
export function gatherTurnDrains(
    drain: MemoryCaptureDrain,
    waitMs: number,
    timers: GatherTimers = systemTimers,
): MemoryCaptureDrain {
    if (!(waitMs > 0)) return drain;
    interface Held {
        startedAt?: number;
        scope?: MemoryCaptureScope;
        timer?: unknown;
    }
    const held = new Map<string, Held>();
    let isClosed = false;
    function start(entry: Held): void {
        const scope = entry.scope;
        entry.scope = undefined;
        entry.timer = undefined;
        if (!scope || isClosed) return;
        entry.startedAt = timers.now();
        drain.schedule(scope);
    }
    return {
        schedule(scope) {
            if (isClosed) return;
            if (scope.isOpening) {
                drain.schedule(scope);
                return;
            }
            let entry = held.get(scope.projectRoot);
            if (!entry) {
                entry = {};
                held.set(scope.projectRoot, entry);
            }
            entry.scope = scope;
            if (entry.timer !== undefined) return;
            const waits =
                entry.startedAt === undefined ? 0 : entry.startedAt + waitMs - timers.now();
            if (waits <= 0) {
                start(entry);
                return;
            }
            const waiting = entry;
            entry.timer = timers.set(() => start(waiting), waits);
        },
        pending: (projectRoot) => drain.pending(projectRoot),
        settle: () => drain.settle(),
        async close() {
            isClosed = true;
            for (const entry of held.values())
                if (entry.timer !== undefined) timers.clear(entry.timer);
            held.clear();
            await drain.close();
        },
    };
}

/**
 * The wait of {@link gatherTurnDrains} in milliseconds, which the prototype reads from `EIDNARA_CAPTURE_GATHER_MS`:
 * a whole number of at most one hour. Any other value, and no value, is zero, under which nothing is gathered.
 */
export function captureGatherMs(env: NodeJS.ProcessEnv = process.env): number {
    const stated = env.EIDNARA_CAPTURE_GATHER_MS;
    if (stated === undefined || !/^[0-9]{1,7}$/.test(stated)) return 0;
    const waitMs = Number(stated);
    return waitMs <= 3_600_000 ? waitMs : 0;
}
