/**
 * A host restart or crash mid-session must not degrade the transform permanently:
 * once the host is back, passes are served from `transform` again.
 */

import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { driveToSteadyState, rustPrereqs } from "../src/rust-scenario-support";

describe.skipIf(!rustPrereqs.ok)("rust incident regression: host restart self-heal", () => {
    let h: RustTestHarness;

    beforeEach(async () => {
        h = await RustTestHarness.create({
            modelContextLimit: 100_000,
            eidnaraConfig: { execute_threshold_percentage: 40, protected_tags: 1 },
        });
    });

    afterEach(async () => {
        await h?.dispose();
    });

    it("recovers after a mid-session module restart without permanent degradation", async () => {
        const sessionId = await h.createSession();
        await driveToSteadyState(h, sessionId, 3);

        const before = h.readRustPasses();
        expect(before.some((p) => p.servedFrom === "transform")).toBe(true);
        const beforeCount = before.length;

        // The fault itself: another process serves behind the restart than before it.
        const served = h.host.hostPid();
        await h.host.restartHost();
        expect(served).toBeNumber();
        expect(h.host.hostPid()).not.toBe(served);
        await Bun.sleep(500);

        // At least one post-restart pass must be served from "transform".
        for (let i = 4; i <= 7; i += 1) {
            h.mock.setDefault({
                text: `post-restart assistant ${i}`,
                usage: {
                    input_tokens: 2_000 * i,
                    output_tokens: 20,
                    cache_creation_input_tokens: 1_000,
                },
            });
            await h.sendPrompt(sessionId, `post-restart turn ${i}: ${h.ballast(400)}`);
            await Bun.sleep(300);
        }

        const all = await h.waitForRustPasses(beforeCount + 4);
        const after = all.slice(beforeCount);

        expect(after.some((p) => p.servedFrom === "transform")).toBe(true);
    }, 300_000);

    it("resumes serving transforms after the host recovers from a prolonged outage", async () => {
        const sessionId = await h.createSession();
        await driveToSteadyState(h, sessionId, 3);
        const beforeCount = h.readRustPasses().length;

        await h.host.crashHost();
        // The fault itself: no host runs through the outage's turns.
        expect(h.host.hostPid()).toBeUndefined();
        for (let i = 4; i <= 8; i += 1) {
            h.mock.setDefault({
                text: `outage assistant ${i}`,
                usage: {
                    input_tokens: 2_000 * i,
                    output_tokens: 20,
                    cache_creation_input_tokens: 1_000,
                },
            });
            await h.sendPrompt(sessionId, `outage turn ${i}: ${h.ballast(400)}`);
            await Bun.sleep(300);
        }

        await h.host.restartHost();
        await Bun.sleep(500);
        for (let i = 9; i <= 18; i += 1) {
            h.mock.setDefault({
                text: `recovery assistant ${i}`,
                usage: {
                    input_tokens: 2_000 * i,
                    output_tokens: 20,
                    cache_creation_input_tokens: 1_000,
                },
            });
            await h.sendPrompt(sessionId, `recovery turn ${i}: ${h.ballast(400)}`);
            await Bun.sleep(300);
        }

        const all = await h.waitForRustPasses(beforeCount + 15);
        const recovery = all.slice(beforeCount + 5);

        expect(recovery.some((p) => p.servedFrom === "transform")).toBe(true);
    }, 300_000);
});
