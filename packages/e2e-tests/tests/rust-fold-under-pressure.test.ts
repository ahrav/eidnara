/**
 * Sessions past the execute threshold must materialize a fold:
 * the served wire shrinks and a materialized m0 leads the messages array.
 */

import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import {
    FOLD_SKIP_REASON,
    foldInfraEnabled,
    printSkip,
    rustPrereqs,
} from "../src/rust-scenario-support";

const active = rustPrereqs.ok && foldInfraEnabled();

describe.skipIf(!rustPrereqs.ok)("rust invariant: fold under pressure", () => {
    it.skipIf(active)("is gated on a history_summarizer-capable qualification runner", () => {
        printSkip("fold-under-pressure", FOLD_SKIP_REASON);
        expect(foldInfraEnabled()).toBe(false);
    });

    let h: RustTestHarness;

    beforeEach(async () => {
        if (!active) return;
        // A 30,000-token context limit and 25% execute threshold force the test session past the execute threshold.
        h = await RustTestHarness.create({
            modelContextLimit: 30_000,
            eidnaraConfig: {
                history_summarizer: { model: "fixture/deterministic" },
                execute_threshold_percentage: 25,
                protected_tags: 1,
            },
        });
    });

    afterEach(async () => {
        await h?.dispose();
    });

    it.skipIf(!active)(
        "lands a fold when the session grows past the execute threshold (wire shrinks, m0 present)",
        async () => {
            const sessionId = await h.createSession();

            let peakWireBytes = 0;
            for (let i = 1; i <= 10; i += 1) {
                h.mock.setDefault({
                    text: `assistant ${i}`,
                    usage: {
                        input_tokens: 3_000 * i,
                        output_tokens: 20,
                        cache_creation_input_tokens: 2_000,
                    },
                });
                await h.sendPrompt(sessionId, `fold-under-pressure turn ${i}: ${h.ballast(2_500)}`);
                peakWireBytes = Math.max(peakWireBytes, h.lastMainWireBytes());
                await Bun.sleep(200);
            }

            // The daemon reports every fold plan as `HARD` on the wire.
            const passes = await h.waitForRustPasses(5);
            const foldPass = passes.find((p) => p.decision.toUpperCase() === "HARD");
            expect(foldPass).toBeDefined();

            for (let i = 11; i <= 13; i += 1) {
                h.mock.setDefault({
                    text: `post-fold ${i}`,
                    usage: {
                        input_tokens: 8_000,
                        output_tokens: 20,
                        cache_creation_input_tokens: 2_000,
                    },
                });
                await h.sendPrompt(sessionId, `fold-under-pressure turn ${i}: ${h.ballast(300)}`);
                await Bun.sleep(200);
            }
            await Bun.sleep(500);

            const foldedWireBytes = h.lastMainWireBytes();

            expect(foldedWireBytes).toBeLessThan(peakWireBytes);

            const firstMessage = JSON.stringify(h.lastMainMessages()[0]);
            expect(firstMessage).toContain("<session-history>");
            expect(firstMessage).not.toContain("<session-history></session-history>");
        },
        300_000,
    );
});

describe.skipIf(!rustPrereqs.ok)("rust invariant: a limit that the user corrects", () => {
    it("folds a session that the provider refuses once OpenCode starts with the right limit", async () => {
        const window = 32_000;
        const eidnaraConfig = {
            execute_threshold_percentage: 65,
            history_summarizer: { model: "fixture/deterministic" },
        };
        const corrected = await RustTestHarness.create({
            modelContextLimit: 128_000,
            eidnaraConfig,
        });
        try {
            /** Whether the provider refused each request of the conversation as too long. */
            const refused: boolean[] = [];
            corrected.mock.addMatcher(({ system, tools, messages }) => {
                if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
                const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
                const tokens = Math.ceil(bytes / 4);
                refused.push(tokens > window);
                return tokens > window
                    ? {
                          error: {
                              status: 400,
                              type: "invalid_request_error",
                              message: `This model's maximum context length is ${window} tokens. However, you requested ${tokens} tokens.`,
                          },
                      }
                    : { text: "ok", usage: { input_tokens: tokens, output_tokens: 10 } };
            });
            const sessionId = await corrected.createSession();
            for (let turn = 1; turn <= 40 && refused.at(-1) !== true; turn += 1)
                await corrected.sendPrompt(sessionId, `turn ${turn}: ${corrected.ballast(1_000)}`);
            expect(refused.filter(Boolean)).toHaveLength(1);
            expect(refused.length).toBeGreaterThan(2);
            // By the wrong limit the window is a quarter full.
            await corrected.sendPrompt(sessionId, "Go on, in short.");
            expect(refused.at(-1)).toBe(true);

            await corrected.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            await corrected.restart({ eidnaraConfig, modelContextLimit: window });
            await corrected.waitForSavedLimit(sessionId, window);
            const before = refused.length;
            await corrected.sendPrompt(sessionId, "Go on, in short, please.");
            expect(refused.slice(before)).toEqual([false]);
            expect(JSON.stringify(corrected.lastMainMessages()[0])).toContain("Fixture-authored");
        } finally {
            await corrected.dispose();
        }
    }, 300_000);
});

describe.skipIf(!rustPrereqs.ok)(
    "rust invariant: a request that would pass the model's limit",
    () => {
        it("waits for the summary that makes room, and the provider refuses none", async () => {
            const modelContextLimit = 60_000;
            // What the model's context holds beside the answer that OpenCode asks for.
            const window = modelContextLimit - 8_192;
            // Longer than the daemon holds a pass for a run by itself.
            const latencyMs = 6_000;
            const h = await RustTestHarness.create({
                modelContextLimit,
                eidnaraConfig: {
                    execute_threshold_percentage: 65,
                    history_summarizer: { model: "fixture/deterministic" },
                },
                daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS: String(latencyMs) },
            });
            try {
                /** The size of each request of the conversation, as the provider counts it. */
                const sizes: number[] = [];
                h.mock.addMatcher(({ system, tools, messages }) => {
                    if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
                    const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
                    const tokens = Math.ceil(bytes / 4);
                    sizes.push(tokens);
                    if (tokens <= window)
                        return { text: "ok", usage: { input_tokens: tokens, output_tokens: 10 } };
                    const message = `prompt is too long: ${tokens} tokens > ${window} maximum`;
                    return { error: { status: 400, type: "invalid_request_error", message } };
                });
                await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
                const sessionId = await h.createSession();
                const size = () => sizes.at(-1) ?? 0;
                for (let turn = 1; turn <= 40 && size() < window * 0.5; turn += 1)
                    await h.sendPrompt(sessionId, `turn ${turn}: ${h.ballast(2_000)}`);
                const { length } = sizes;
                // Below the threshold, so no summary was begun, and one step from the end of the window.
                expect(size()).toBeGreaterThanOrEqual(window * 0.5);
                expect(size()).toBeLessThan(window * 0.6);
                expect(JSON.stringify(h.lastMainMessages()[0])).not.toContain("Fixture-authored");

                const startedAt = performance.now();
                // As much as is left by the count of the provider, and 2,000 tokens more.
                const step = h.ballast(window).slice(0, (window - size() + 2_000) * 4);
                await h.sendPrompt(sessionId, `Go on: ${step}`);
                expect(sizes.slice(length).every((tokens) => tokens <= window)).toBe(true);
                expect(sizes).toHaveLength(length + 1);
                expect(performance.now() - startedAt).toBeGreaterThan(latencyMs);
                expect(JSON.stringify(h.lastMainMessages()[0])).toContain("Fixture-authored");
            } finally {
                await h.dispose();
            }
        }, 300_000);
    },
);
