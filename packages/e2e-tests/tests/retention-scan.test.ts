/**
 * A value that a tool returned and the model's first answer repeated, and no later text, stands in no byte that the daemon
 * or a plugin wrote where the user's own file lists the tool, behind one turn, a fold, and a stop and a start of the daemon,
 * and at the session's end: see `src/retention-sessions.ts`. `scripts/run-retention-scan.ts` runs the same sessions by one
 * command.
 */

import { describe, expect, it } from "bun:test";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { REQUIRED } from "../src/bedrock-peer/scenario";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { itKeepsNothingOfAListedTool } from "../src/retention-cases";
import { rustPrereqs } from "../src/rust-scenario-support";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok;

describe.skipIf(!active)("the search of all that a session wrote", () => {
    itKeepsNothingOfAListedTool();
});

describe.skipIf(active || !REQUIRED)("the search of a session: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(
            active,
            `${rustPrereqs.skipReason ?? ""} ${piPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`,
        ).toBe(true);
    });
});
