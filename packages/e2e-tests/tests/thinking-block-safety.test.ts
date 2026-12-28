/**
 * Anthropic rejects requests that modify a `thinking` or `redacted_thinking` block in the latest
 * assistant message. The case drives the transform through a situation that can touch such a block and
 * verifies the wire through the incident-pool verifiers. What a drop of a user's text leaves is held in
 * `a_users_turn_keeps_its_place_and_its_picture_where_an_earlier_release_dropped_its_text` of the daemon.
 * The drivers of the two cases that asked for it here (`driveThinkingDroppedShell` and
 * `driveThinkingImageSurvival`) have no caller. They go with the next change of their file that brings a
 * baseline of its own, since the incident pool binds each byte of it.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    driveThinkingNudgeAnchor,
    failedCheckIds,
    THINKING_BLOCK_HARNESS_OPTIONS,
    verifyThinkingNudgeAnchor,
} from "../src/incident-pool/scenarios/source-linked-regressions";
import { RustTestHarness } from "../src/rust-harness";
import { rustPrereqs } from "../src/rust-scenario-support";

describe.skipIf(!rustPrereqs.ok)("thinking-block safety (Anthropic 400 regression)", () => {
    let h: RustTestHarness;

    beforeAll(async () => {
        h = await RustTestHarness.create(THINKING_BLOCK_HARNESS_OPTIONS);
    });

    afterAll(async () => {
        await h?.dispose();
    });

    describe("Bug A: nudge anchor on a thinking-bearing assistant", () => {
        it("does not inject nudge <instruction> text into an assistant that has a thinking block", async () => {
            const observation = await driveThinkingNudgeAnchor(h);
            const result = verifyThinkingNudgeAnchor(observation);
            expect(failedCheckIds(result)).toEqual([]);
            expect(result.verdict).toBe("pass");
        }, 90_000);
    });
});
