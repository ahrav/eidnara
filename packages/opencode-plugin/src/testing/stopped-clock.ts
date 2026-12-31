/** Runs `body` with the clock and the timers held still but for its `advance`, so that a busy host spends no budget. The test hands in its `jest` and `spyOn`. */
export async function onStoppedClock(
    { jest, spyOn }: Pick<typeof import("bun:test"), "jest" | "spyOn">,
    body: (advance: (ms: number) => void) => Promise<void>,
): Promise<void> {
    let at = Math.ceil(performance.now());
    const clock = spyOn(performance, "now").mockImplementation(() => at);
    jest.useFakeTimers();
    try {
        await body((ms) => {
            at += ms;
            jest.advanceTimersByTime(ms);
        });
    } finally {
        jest.useRealTimers();
        clock.mockRestore();
    }
}
