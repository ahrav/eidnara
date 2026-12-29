import * as logger from "../shared/logger";

/** Takes what every writer of the log is given, at any level, until `restore`, and what the console and the two standard
 * streams are given: what a run without a terminal prints is its log. `warned` has the calls of the plain writer at the
 * level `warn` again. `text` has the message of an error too. */
export function everyLogCall(spyOn: typeof import("bun:test").spyOn): {
    calls: unknown[][];
    warned: unknown[][];
    text(): string;
    restore(): void;
} {
    const calls: unknown[][] = [];
    const keep = (...call: unknown[]): void => void calls.push(call);
    const levels = { debug: keep, info: keep, warn: keep, error: keep };
    const warned: unknown[][] = [];
    const taken = Object.assign((...call: unknown[]) => keep(...call), levels);
    const spies = [spyOn(logger, "log"), spyOn(logger, "sessionLog"), spyOn(logger, "logFact")];
    // A spy has none of the levels that stand on the function it takes the place of.
    for (const spy of spies) Object.assign(spy.mockImplementation(taken), levels);
    const warn = (...call: unknown[]): void => {
        warned.push(call);
        keep(...call);
    };
    Object.assign(logger.log, { warn });
    const streams = (["debug", "info", "log", "warn", "error"] as const).map((stream) =>
        spyOn(console, stream).mockImplementation(keep),
    );
    // A chunk of bytes is kept as its text, so that `text` shows the words in it.
    const written = (chunk: string | Uint8Array): boolean => {
        keep(typeof chunk === "string" ? chunk : new TextDecoder().decode(chunk));
        return true;
    };
    const writers = [process.stderr, process.stdout].map((stream) =>
        spyOn(stream, "write").mockImplementation(written),
    );
    return {
        calls,
        warned,
        // One by one: an array of more than 100 is cut.
        text: () => calls.map((call) => Bun.inspect(call, { depth: 9 })).join("\n"),
        restore: () => {
            for (const spy of [...spies, ...streams, ...writers]) spy.mockRestore();
        },
    };
}
