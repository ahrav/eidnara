/** The sessions of `retention-sessions.ts` as tests, for the file of each part of CI that runs them. */

import { beforeAll, expect, it } from "bun:test";
import { faultsOf, HARNESSES, linesOf } from "./retention-report";
import { runSession } from "./retention-sessions";
import { buildDirectHostFixture } from "./rust-runner/hermetic-host";

/** In each harness a control session and one with the tool listed, over a built payload where its manifest is given. */
export function itKeepsNothingOfAListedTool(payloadManifest?: string): void {
    let fixtureBin = "";
    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 1_500_000);

    it.each(
        HARNESSES.flatMap((harness) => [
            [harness, "finds the value of an unlisted tool in each store", false] as const,
            [harness, "finds the value of a listed tool in none", true] as const,
        ]),
    )(
        "in %s %s",
        async (harness, _what, isListed) => {
            const shown = await runSession({ harness, isListed, fixtureBin, payloadManifest });
            console.log(linesOf(shown).join("\n"));
            expect(faultsOf(shown)).toEqual([]);
        },
        900_000,
    );
}
