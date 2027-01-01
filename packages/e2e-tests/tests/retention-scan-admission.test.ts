/**
 * The sessions of `retention-scan.test.ts` with search admission installed: the daemon builds its search index over a
 * built payload's embedding model, and the value stands in no byte of that index either where the tool is listed.
 */

import { beforeAll, describe, expect, it } from "bun:test";
import { join, resolve } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { itKeepsNothingOfAListedTool } from "../src/retention-cases";
import { roomFault } from "../src/retention-sessions";
import { missingPayloadFiles, PAYLOAD_DIR_ENV } from "../src/rust-runner/payload-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];

describe.skipIf(!PAYLOAD_DIR)("the search of all that a session with an index wrote", () => {
    beforeAll(() => {
        const payload = PAYLOAD_DIR as string;
        expect(missingPayloadFiles(payload), `${PAYLOAD_DIR_ENV}=${payload}`).toEqual([]);
        expect(rustPrereqs.skipReason ?? "present").toBe("present");
        expect(detectPiPrereqs().skipReason ?? "present").toBe("present");
        expect(detectHarnessRuntimeSources()).toMatchObject({ ok: true });
        expect(roomFault() ?? "a directory for a session").toBe("a directory for a session");
    });
    itKeepsNothingOfAListedTool(join(resolve(PAYLOAD_DIR ?? ""), "payload-manifest.json"));
});

describe.skipIf(Boolean(PAYLOAD_DIR))(
    "the search of a session with an index: skip visibility",
    () => {
        it("prints why it skips", () => {
            console.log(
                `[retention-scan-admission] SKIPPED: ${PAYLOAD_DIR_ENV} names no built payload package`,
            );
        });
    },
);
