import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { RustTestHarness } from "../src/rust-harness";
import { rustPrereqs } from "../src/rust-scenario-support";

interface HistorySummarizerStatus {
    last_failure?: string | null;
    failure_backoff_at_ms?: number | null;
}

describe.skipIf(!rustPrereqs.ok)("rust history_summarizer: direct ModelExecution backend", () => {
    let h: RustTestHarness;

    beforeAll(async () => {
        h = await RustTestHarness.create({
            modelContextLimit: 30_000,
            eidnaraConfig: {
                execute_threshold_percentage: 25,
                protected_tags: 1,
                history_summarizer: { model: "fixture/deterministic" },
            },
        });
    });

    afterAll(async () => {
        await h?.dispose();
    });

    async function status(sessionId: string): Promise<HistorySummarizerStatus> {
        const response = await h.host.primaryStatus(sessionId, h.env.workdir);
        const history_summarizer = response.history_summarizer;
        return history_summarizer && typeof history_summarizer === "object"
            ? (history_summarizer as HistorySummarizerStatus)
            : {};
    }

    async function driveHistorySummarizer(sessionId: string): Promise<void> {
        for (let i = 1; i <= 10; i += 1) {
            h.mock.setDefault({
                text: `history_summarizer backend assistant ${i}`,
                usage: {
                    input_tokens: 3_000 * i,
                    output_tokens: 20,
                    cache_creation_input_tokens: 1_000,
                },
            });
            await h.sendPrompt(sessionId, `history_summarizer turn ${i}: ${h.ballast(2_000)}`);
        }
        h.mock.setDefault({
            text: "history_summarizer trigger",
            usage: {
                input_tokens: 27_000,
                output_tokens: 20,
                cache_creation_input_tokens: 2_000,
            },
        });
        await h.sendPrompt(sessionId, `history_summarizer trigger: ${h.ballast(2_000)}`);
        h.mock.setDefault({
            text: "history_summarizer follow-up",
            usage: {
                input_tokens: 500,
                output_tokens: 20,
                cache_creation_input_tokens: 0,
            },
        });
        await h.sendPrompt(sessionId, "history_summarizer follow-up starts the ModelExecution run");
    }

    async function waitForBackend(
        predicate: (counters: Awaited<ReturnType<typeof h.host.backendCounters>>) => boolean,
    ): Promise<Awaited<ReturnType<typeof h.host.backendCounters>>> {
        const deadline = Date.now() + 120_000;
        while (Date.now() < deadline) {
            const counters = await h.host.backendCounters();
            if (predicate(counters)) return counters;
            await Bun.sleep(100);
        }
        throw new Error(
            `ModelExecution backend was not reached\n${h.host.hostLog().slice(-8_000)}`,
        );
    }

    it("reaches the real ModelExecution route through the controlled backend", async () => {
        await h.host.backendSuccess();
        const sessionId = await h.createSession();
        await driveHistorySummarizer(sessionId);

        const counters = await waitForBackend((value) => value.completed >= 1);
        expect(counters.started).toBeGreaterThanOrEqual(1);
        expect(counters.completed).toBeGreaterThanOrEqual(1);
    }, 300_000);

    it("records a typed backend failure without killing a provider process", async () => {
        const before = await h.host.backendCounters();
        await h.host.failNextBackendCall();
        const { started } = await h.host.backendCounters();
        const sessionId = await h.createSession();
        await driveHistorySummarizer(sessionId);

        // Once more runs have ended than had started before the failure was scheduled, a run that
        // began after it has ended. The wait ends there for a run of either result, and the
        // assertion names the result.
        const counters = await waitForBackend(
            ({ failed, completed, cancelled }) => failed + completed + cancelled > started,
        );
        expect(counters.failed).toBe(before.failed + 1);

        const deadline = Date.now() + 120_000;
        let failed: HistorySummarizerStatus = {};
        while (Date.now() < deadline) {
            failed = await status(sessionId);
            if (failed.last_failure) break;
            await Bun.sleep(100);
        }
        expect(failed.last_failure).toMatch(/backend|model_execution|fixture|terminal/i);
        expect(failed.failure_backoff_at_ms ?? 0).toBeGreaterThan(0);
    }, 300_000);
});
