/**
 * A tool's result and the model's first answer to it, in Pi and in OpenCode, behind a turn, a fold, a stop and a start of
 * the daemon. With the tool listed as transient, or under a list that Eidnara cannot read, the planted value stands in
 * nothing that the daemon or the plugin wrote. With it unlisted the same scan finds it in the tag rows, the capture queue,
 * the captured sources and the summary.
 * `scripts/run-retention-scan.ts` runs these sessions outside the test runner and prints every place.
 */

import { beforeAll, describe, expect, it } from "bun:test";
import { faultsOf, HARNESSES, LISTS, runSession } from "../scripts/retention-sessions";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rustPrereqs.ok && pi.ok;

describe.skipIf(!active)("a planted value of a tool's result", () => {
    let fixtureBin: string;
    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    for (const harness of HARNESSES)
        for (const list of LISTS)
            it(`is ${list === "unlisted" ? "found" : "in no place"} behind a session of ${harness} whose tool is ${list}`, async () => {
                const report = await runSession({ harness, list, fixtureBin });
                const repeat = report.later.found["later answer"]?.places.length;
                const summed = report.harnessSummary?.found["result-only value"]?.places.length;
                console.log(
                    `[retention] ${harness}, ${list}: ${report.seconds} s, answers ${JSON.stringify(report.answers)}, places of the later answer ${repeat}, behind the harness's own summary ${summed ?? "none asked for"}`,
                );
                expect(faultsOf(report)).toEqual([]);
            }, 600_000);
});

describe.skipIf(active || !PI_REQUIRED)("a planted value of a tool's result: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rustPrereqs.skipReason ?? ""} ${pi.skipReason ?? ""}`).toBe(true);
    });
});
