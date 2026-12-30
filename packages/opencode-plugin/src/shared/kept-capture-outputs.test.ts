import { describe, expect, it } from "bun:test";
import { captureKeepsOutputs, keptCaptureOutputs } from "./kept-capture-outputs";
import { flushMemoryCapture, type KeptCaptureOutputs } from "./memory-capture";

const scope = { sessionId: "s", projectRoot: "/project", model: "custom/model" };
const work = (lease: string, prompt = "A fact.") => ({
    state: "work",
    lease: lease.repeat(32),
    model: "custom/model",
    system: "Extract facts.",
    prompt,
    max_output_tokens: 8192,
    max_output_bytes: 131072,
    max_duration_ms: 90000,
});

/** Runs a flush for each list of the daemon's answers, and returns the model's calls and what was handed in. */
async function flushes(answers: unknown[][], kept?: KeptCaptureOutputs) {
    let executed = 0;
    const submitted: Array<[unknown, unknown]> = [];
    const results: string[] = [];
    for (const replies of answers) {
        const result = await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const sent = body as Record<string, unknown>;
                    if (sent.method === "memory.capture.submit")
                        submitted.push([sent.lease, sent.output]);
                    return replies.shift();
                },
            },
            scope,
            async (request) => {
                executed += 1;
                return { model: request.model, text: `{"version":1,"call":${executed}}` };
            },
            undefined,
            undefined,
            undefined,
            undefined,
            kept,
        );
        results.push(result);
    }
    return { executed, submitted, results };
}

describe("keptCaptureOutputs", () => {
    // The daemon is started again while the model runs: the answer is stale, and the next drain is leased the same bytes.
    const lapsed = () => [
        [work("a"), { state: "stale" }],
        [work("b"), { state: "processed" }, { state: "ready" }],
    ];

    it("hands a lease of the same bytes the output that a stale answer left, and calls the model once", async () => {
        const { executed, submitted, results } = await flushes(lapsed(), keptCaptureOutputs());
        expect(results).toEqual(["pending", "ready"]);
        expect(executed).toBe(1);
        expect(submitted).toEqual([
            ["a".repeat(32), '{"version":1,"call":1}'],
            ["b".repeat(32), '{"version":1,"call":1}'],
        ]);
    });

    it("calls the model twice for the two leases without the table, as the tip does", async () => {
        const { executed, submitted } = await flushes(lapsed());
        expect(executed).toBe(2);
        expect(submitted.map(([, output]) => output)).toEqual([
            '{"version":1,"call":1}',
            '{"version":1,"call":2}',
        ]);
    });

    it("asks the model again behind an answer that the daemon read, and for other bytes", async () => {
        // An output that the daemon read and refused is told `processed`, and its source can come again with the
        // same bytes: a table that handed the refused output out again would spend the source's second try.
        const read = await flushes(
            [
                [
                    work("a"),
                    { state: "processed" },
                    work("b"),
                    { state: "processed" },
                    { state: "ready" },
                ],
            ],
            keptCaptureOutputs(),
        );
        expect(read.executed).toBe(2);
        const other = await flushes(
            [
                [work("a"), { state: "stale" }],
                [work("b", "Another fact."), { state: "processed" }, { state: "ready" }],
            ],
            keptCaptureOutputs(),
        );
        expect(other.executed).toBe(2);
    });

    it("hands an output out once, holds eight, and is off without its switch", () => {
        const kept = keptCaptureOutputs();
        const asked = (prompt: string) => ({
            model: "custom/model",
            system: "Extract facts.",
            prompt,
            maxOutputTokens: 8192,
            maxOutputBytes: 131072,
            maxDurationMs: 90000,
        });
        for (let i = 0; i < 9; i++)
            kept.keep(asked(`fact ${i}`), { model: "custom/model", text: `${i}` });
        expect(kept.take(asked("fact 0"))).toBeUndefined();
        expect(kept.take(asked("fact 1"))?.text).toBe("1");
        expect(kept.take(asked("fact 1"))).toBeUndefined();
        expect(kept.take(asked("fact 8"))?.text).toBe("8");
        expect(captureKeepsOutputs({})).toBe(false);
        expect(captureKeepsOutputs({ EIDNARA_CAPTURE_KEEP_OUTPUTS: "1" })).toBe(true);
    });
});
