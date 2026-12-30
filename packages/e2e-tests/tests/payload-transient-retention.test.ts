/**
 * The sessions of `transient-retention` on a daemon that ranks its search by a built payload's model, with search
 * admission installed. It indexes each captured source, so a listed tool's result has to be in no projection either.
 */

import { beforeAll, describe, expect, it } from "bun:test";
import { join } from "node:path";
import { faultsOf, HARNESSES, runSession } from "../scripts/retention-sessions";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { missingPayloadFiles, PAYLOAD_DIR_ENV } from "../src/rust-runner/payload-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];

describe.skipIf(!PAYLOAD_DIR)(
    "a planted value of a tool's result, with search admission installed",
    () => {
        let fixtureBin: string;
        beforeAll(async () => {
            const payload = PAYLOAD_DIR as string;
            expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
            expect(rustPrereqs.skipReason ?? "present").toBe("present");
            expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
            fixtureBin = await buildDirectHostFixture();
        }, 600_000);

        for (const harness of HARNESSES)
            for (const list of ["listed", "unlisted"] as const)
                it(`is ${list === "unlisted" ? "found" : "in no place"} behind a session of ${harness} whose tool is ${list}`, async () => {
                    const searchManifest = join(PAYLOAD_DIR as string, "payload-manifest.json");
                    const report = await runSession({ harness, list, fixtureBin, searchManifest });
                    console.log(`[retention] ${harness}, ${list}, admitted: ${report.seconds} s`);
                    expect(faultsOf(report)).toEqual([]);
                }, 900_000);
    },
);

describe.skipIf(Boolean(PAYLOAD_DIR))("the admitted sessions skip visibility", () => {
    it("prints why they skip", () => {
        console.log(`[payload-e2e] SKIPPED: ${PAYLOAD_DIR_ENV} names no built payload package`);
    });
});
