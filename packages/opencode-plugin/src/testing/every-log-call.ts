import * as logger from "../shared/logger";

/** Takes what every writer of the log is given, at any level, until `restore`. `text` has the message of an error too. */
export function everyLogCall(spyOn: typeof import("bun:test").spyOn): {
    calls: unknown[][];
    text(): string;
    restore(): void;
} {
    const calls: unknown[][] = [];
    const keep = (...call: unknown[]): void => void calls.push(call);
    const levels = { debug: keep, info: keep, warn: keep, error: keep };
    const taken = Object.assign((...call: unknown[]) => keep(...call), levels);
    const spies = [spyOn(logger, "log"), spyOn(logger, "sessionLog"), spyOn(logger, "logFact")];
    // A spy has none of the levels that stand on the function it takes the place of.
    for (const spy of spies) Object.assign(spy.mockImplementation(taken), levels);
    return {
        calls,
        text: () => Bun.inspect(calls, { depth: 9 }),
        restore: () => {
            for (const spy of spies) spy.mockRestore();
        },
    };
}
