/** The sessions of `retention-sessions.ts` as tests, for the file of each part of CI that runs them. */

import { afterAll, beforeAll, expect, it } from "bun:test";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { faultsOf, HARNESSES, linesOf, PREAMBLE } from "./retention-report";
import { ARMS, runSession } from "./retention-sessions";
import { noteFixtureRoot, removeFixtureRoot } from "./rust-runner/fixture-root";
import { buildDirectHostFixture } from "./rust-runner/hermetic-host";

/**
 * In each harness a control session, one with the tool listed and one whose list holds to the session's end, over a
 * built payload where its manifest is given.
 */
export function itKeepsNothingOfAListedTool(payloadManifest?: string): void {
    let fixtureBin = "";
    // The caller's own log, which no session may write in place of one that is searched.
    let outside = "";
    let callersLog = "";
    const { EIDNARA_LOG_PATH } = process.env;
    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
        outside = noteFixtureRoot(mkdtempSync(join(tmpdir(), "retention-log-")));
        callersLog = join(outside, "eidnara.log");
        writeFileSync(callersLog, "the caller's");
        process.env.EIDNARA_LOG_PATH = callersLog;
        console.log(PREAMBLE.join("\n"));
    }, 1_500_000);
    afterAll(() => {
        if (EIDNARA_LOG_PATH === undefined) delete process.env.EIDNARA_LOG_PATH;
        else process.env.EIDNARA_LOG_PATH = EIDNARA_LOG_PATH;
        if (outside) removeFixtureRoot(outside);
    });

    /** What each of `ARMS` shows. */
    const finds = [
        "finds the value of an unlisted tool in each store",
        "finds the value of a listed tool in none",
        "finds no later text either where the list holds to the session's end",
    ];
    it.each(
        HARNESSES.flatMap((harness) => ARMS.map((arm, n) => [harness, finds[n], arm] as const)),
    )(
        "in %s %s",
        async (harness, _what, arm) => {
            // It ends the session itself ahead of the test's limit, which would leave it open.
            const stop = AbortSignal.timeout(600_000);
            const shown = await runSession({
                harness,
                ...arm,
                fixtureBin,
                payloadManifest,
                stop,
            });
            console.log(linesOf(shown).join("\n"));
            expect(faultsOf(shown)).toEqual([]);
            expect(readFileSync(callersLog, "utf8")).toBe("the caller's");
        },
        1_200_000,
    );
}
