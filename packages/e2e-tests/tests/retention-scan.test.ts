/**
 * A value that a tool returned and the model's first answer repeated, and no later text, stands in no byte that the daemon
 * or a plugin wrote below the session's directory, in the forms that the run lists, where the user's own file lists the
 * tool, behind one turn, a fold, and a stop and a start of the daemon, and at the session's end: see
 * `src/retention-sessions.ts`. `scripts/run-retention-scan.ts` runs the same sessions by one command.
 */

import { describe, expect, it } from "bun:test";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { REQUIRED } from "../src/bedrock-peer/scenario";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { itKeepsNothingOfAListedTool } from "../src/retention-cases";
import { roomFault } from "../src/retention-sessions";
import { rustPrereqs } from "../src/rust-scenario-support";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const room = roomFault();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok && room === undefined;
const cause = [rustPrereqs.skipReason, piPrereqs.skipReason, sources.ok ? "" : sources.reason, room]
    .filter(Boolean)
    .join("; ");

describe.skipIf(!active)("the search of all that a session wrote", () => {
    itKeepsNothingOfAListedTool();
});

describe.skipIf(active || !REQUIRED)("the search of a session: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, cause).toBe(true);
    });
});

describe.skipIf(active || REQUIRED)("the search of a session: skip visibility", () => {
    it("prints why it skips", () => {
        console.log(`[retention-scan] SKIPPED: ${cause}`);
    });
});
