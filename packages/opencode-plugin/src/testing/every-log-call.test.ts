import { describe, expect, spyOn, test } from "bun:test";
import * as logger from "../shared/logger";
import { everyLogCall } from "./every-log-call";

describe("everyLogCall", () => {
    // The tests that hold a log to no word of a person's sentence judge what the taker kept. This is their control: a
    // taker that leaves one writer out, keeps a chunk of bytes as numbers, or gives a writer not back fails here.
    test("takes what each writer of the log, the console and the two standard streams is given, and gives each back", () => {
        const streams = ["debug", "info", "log", "warn", "error"] as const;
        const writers = () => [
            logger.log,
            logger.sessionLog,
            logger.logFact,
            ...streams.map((stream) => console[stream]),
            process.stderr.write,
            process.stdout.write,
        ];
        const before = writers();
        const logged = everyLogCall(spyOn);
        try {
            logger.log("lantern of the plain writer");
            logger.log.warn("lantern of a warning");
            logger.sessionLog("session", "lantern of a session's line");
            (logger.logFact as (...call: unknown[]) => void)("lantern of a fact");
            for (const stream of streams) console[stream](`lantern of console.${stream}`);
            process.stdout.write("lantern of the standard output\n");
            process.stderr.write(
                new TextEncoder().encode("lantern of the standard error, as bytes\n"),
            );
        } finally {
            logged.restore();
        }
        const text = logged.text();
        for (const said of [
            "lantern of the plain writer",
            "lantern of a warning",
            "lantern of a session's line",
            "lantern of a fact",
            ...streams.map((stream) => `lantern of console.${stream}`),
            "lantern of the standard output",
            "lantern of the standard error, as bytes",
        ])
            expect(text).toContain(said);
        expect(logged.calls).toHaveLength(11);
        expect(logged.warned).toEqual([["lantern of a warning"]]);
        const after = writers();
        for (const [at, writer] of before.entries()) expect(after[at]).toBe(writer);
    });
});
