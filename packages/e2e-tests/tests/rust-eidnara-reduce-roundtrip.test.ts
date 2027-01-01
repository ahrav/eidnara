/**
 * A eidnara_reduce drop completes when the next cache-busting pass consumes its ledger entry; a
 * history head may replace its `[dropped §N§]` sentinel. `session.status` exposes the ledger
 * as `pending_drop_count`.
 */

import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { RustPassCursor } from "../src/rust-pass-cursor";
import { rustPrereqs } from "../src/rust-scenario-support";

interface ModuleStatus {
    history_segment_count?: number;
    pending_drop_count?: number;
}

describe.skipIf(!rustPrereqs.ok)("rust invariant: eidnara_reduce round-trip", () => {
    let h: RustTestHarness;

    beforeEach(async () => {
        h = await RustTestHarness.create({
            modelContextLimit: 30_000,
            eidnaraConfig: {
                execute_threshold_percentage: 25,
                protected_tags: 1,
                // A summarizer chain turns compaction on, which registers `eidnara_reduce` and
                // makes the busts below producer-backed.
                history_summarizer: { model: "fixture/deterministic" },
            },
        });
    });

    afterEach(async () => {
        await h?.dispose();
    });

    it("consumes an agent eidnara_reduce drop on the next producer-backed bust", async () => {
        const sessionId = await h.createSession();

        for (let i = 1; i <= 3; i += 1) {
            h.mock.setDefault({
                text: `assistant reply ${i}`,
                usage: {
                    input_tokens: 2_000 * i,
                    output_tokens: 20,
                    cache_creation_input_tokens: 1_000,
                },
            });
            await h.sendPrompt(sessionId, `eidnara_reduce turn ${i}: ${h.ballast(1_500)}`);
        }
        await Bun.sleep(500);

        const wire = h.lastMainWireSerialized();
        // The daemon refuses a drop of a user's text, so the target is the oldest assistant reply.
        const dropTag = Number(/§(\d+)§ assistant reply 1\b/.exec(wire)?.[1]);
        expect(dropTag).toBeGreaterThan(0);

        let dropEmitted = false;
        h.mock.addMatcher((body) => {
            if (dropEmitted || !JSON.stringify(body.system ?? "").includes("## Eidnara")) {
                return null;
            }
            const tools = body.tools;
            if (!Array.isArray(tools)) return null;
            const name = (
                tools.find((t) =>
                    /eidnara_reduce/.test(String((t as { name?: unknown })?.name ?? "")),
                ) as { name?: string } | undefined
            )?.name;
            if (!name) return null;
            dropEmitted = true;
            return {
                content: [
                    {
                        type: "tool_use",
                        id: `toolu_reduce_${Date.now()}`,
                        name,
                        input: { drop: String(dropTag) },
                    },
                ],
                stop_reason: "tool_use",
                usage: {
                    input_tokens: 8_000,
                    output_tokens: 20,
                    cache_creation_input_tokens: 1_000,
                },
            };
        });
        await h.sendPrompt(sessionId, `eidnara_reduce turn 4: reduce tag ${dropTag}`);
        const queued = (await h.host.primaryStatus(
            sessionId,
            h.env.workdir,
            "session.status",
        )) as ModuleStatus;
        // The mutation runner matches this message in Bun's `error:` line, so it names this assertion alone.
        expect(
            queued.pending_drop_count ?? 0,
            "queued eidnara_reduce drop must be pending before the bust",
        ).toBeGreaterThan(0);

        const passCursor = await RustPassCursor.settle(h);
        let drainedOnBust = false;
        for (let i = 5; i <= 10; i += 1) {
            h.mock.setDefault({
                text: `pressure ${i}`,
                usage: {
                    input_tokens: 3_000 * i,
                    output_tokens: 20,
                    cache_creation_input_tokens: 2_000,
                },
            });
            await h.sendPrompt(sessionId, `eidnara_reduce pressure turn ${i}: ${h.ballast(2_500)}`);
            const passes = await passCursor.next();
            const busted = passes.slice(passCursor.start).some((pass) => pass.decision === "HARD");
            if (drainedOnBust) continue;
            if (!busted) {
                const status = (await h.host.primaryStatus(
                    sessionId,
                    h.env.workdir,
                    "session.status",
                )) as ModuleStatus;
                expect(
                    status.pending_drop_count ?? 0,
                    "the drop stays pending through deferred passes",
                ).toBeGreaterThan(0);
                continue;
            }
            // The first producer-backed bust must consume the drop; a later pressure turn draining
            // it would hide a stalled ledger.
            const deadline = Date.now() + 10_000;
            let pending = -1;
            while (Date.now() < deadline) {
                const status = (await h.host.primaryStatus(
                    sessionId,
                    h.env.workdir,
                    "session.status",
                )) as ModuleStatus;
                pending = status.pending_drop_count ?? -1;
                if (pending === 0) break;
                await Bun.sleep(100);
            }
            expect(pending).toBe(0);
            drainedOnBust = true;
        }
        expect(drainedOnBust, "a pressure turn reached a producer-backed bust").toBe(true);
        await Bun.sleep(800);

        // The producer may fold the dropped history entry before the final provider request.
        // The producer may replace the transient drop sentinel with m0 before the final provider request.
        // The pending-drop ledger entry proves that the queued command completed.
        expect(dropEmitted).toBe(true);
        const finalStatus = (await h.host.primaryStatus(
            sessionId,
            h.env.workdir,
            "session.status",
        )) as ModuleStatus;
        expect(finalStatus.pending_drop_count ?? -1).toBe(0);
        expect(finalStatus.history_segment_count ?? 0).toBeGreaterThan(0);
        expect(await h.host.backendRequestCount()).toBeGreaterThan(0);
        const finalWire = h.lastMainWireSerialized();
        // The deterministic fixture summarizer publishes a segment headed by the ordinals it
        // covers, behind the line on whose words the history holds. A line that names the messages without
        // a summary can stand between. The wire is JSON-serialized, so `\\n` matches its escaped newline.
        expect(finalWire).toMatch(
            /<session-history>\\nA model made [^\\]+\\n(?:Messages [^\\]+ have no summary here\.\\n\\n)?## \d+-\d+ · /,
        );
    }, 300_000);
});
