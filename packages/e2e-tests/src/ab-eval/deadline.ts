export type Settled<T> = { timedOut: false; value: T } | { timedOut: true };

export class StillRunningError extends Error {}

/** A turn's abort gets this long to be answered, and the turn this long again to stop. */
export const DRAIN_MS = 60_000;

/**
 * Longer than an arm waits for anything of one turn: a deadline, an abort and a drain, all three once more for the
 * harness to settle, and a drain to spare for each. A wait of this length never ends ahead of `settleWithin`.
 */
export const longestWaitMs = (deadlineMs: number): number => 2 * (deadlineMs + 3 * DRAIN_MS);

/** The longest deadline whose `longestWaitMs` a timer holds: a delay over 2^31 - 1 ms fires at once. */
export const DEADLINE_LIMIT_MS = Math.floor((2 ** 31 - 1) / 2) - 3 * DRAIN_MS;

/** `within` clears its timer when the race settles, releasing the timer's hold on the process. */
export function within<T>(
    work: Promise<T>,
    ms: number,
): Promise<{ done: true; value: T } | { done: false }> {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const expiry = new Promise<{ done: false }>((resolve) => {
        timer = setTimeout(() => resolve({ done: false }), ms);
    });
    return Promise.race([work.then((value) => ({ done: true as const, value })), expiry]).finally(
        () => clearTimeout(timer),
    );
}

/** After timeout, `settleWithin` stops `work` by `stopWithin`. */
export async function settleWithin<T>(
    work: Promise<T>,
    timeoutMs: number,
    stop: { abort: () => Promise<unknown>; drainMs: number },
): Promise<Settled<T>> {
    const first = await within(work, timeoutMs);
    if (first.done) return { timedOut: false, value: first.value };
    await stopWithin(work, stop);
    return { timedOut: true };
}

/**
 * Calls `stop.abort()` and waits for `work` to settle. If the drain window expires first, it throws
 * `StillRunningError` while `work` may still be running.
 */
export async function stopWithin(
    work: Promise<unknown>,
    stop: { abort: () => Promise<unknown>; drainMs: number },
): Promise<void> {
    // `work` can fail while the abort is waited for, and the wait below comes too late to hear that.
    work.catch(() => undefined);
    await within(
        stop.abort().catch(() => undefined),
        stop.drainMs,
    );
    const drained = await within(
        work.then(
            () => undefined,
            () => undefined,
        ),
        stop.drainMs,
    );
    if (!drained.done) {
        throw new StillRunningError(`work still running ${stop.drainMs}ms after its abort`);
    }
}
