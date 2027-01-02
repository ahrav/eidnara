/** The table of two invented runs, with figures worked by hand. `tests/compare-record.test.ts` lays two lived runs beside each other. */
import { describe, expect, it } from "bun:test";
import { type ScoredRun, spreadText } from "./eval-compare-spread";

type Arm = ScoredRun["scores"]["scores"][number];

const arm = (means: string, change: Partial<Arm> = {}): Arm => ({
    ...{ harness: "invented", age: "fresh", means },
    ...{ correctness: { numerator: 1 }, cannot_tell_in_time: 0 },
    ...{ stale_answers: { numerator: 0 }, cannot_tell: 0 },
    ...{ missed_evidence: { numerator: 1 }, unseen_inputs: 0, background_inputs: 0 },
    leftover_inputs: 0,
    latency: { percentiles: [{ p: 50, value: 60, bound: "point" }] },
    calls: { model_calls: 2, tool_calls: 1 },
    tokens: { tokens_in: 1_200, tokens_out: 82, lower_bound: false },
    index_upkeep: "none",
    ...change,
});
const run = (order: string, scores: Arm[], answers: string[]): ScoredRun => ({
    ...{ order, end: "whole" },
    scores: { scores, verdicts: { quality: {}, cost: {} } },
    answers: Object.fromEntries(
        scores.map(({ means }) => [`invented, fresh, ${means}`, { a: answers[0], b: answers[1] }]),
    ) as ScoredRun["answers"],
});
/** The row of an arm behind its name. */
const rowOf = (text: string, means: string) =>
    text
        .split("\n")
        .find((line) => line.startsWith(`| invented, fresh, ${means} |`))
        ?.split(" | ")
        .slice(1)
        .join(" | ");

describe("eval:compare:spread", () => {
    it("prints a figure that is known as a range or as a least alone as that, and no distance that it hides", () => {
        const unsure = arm("eidnara", {
            ...{ cannot_tell_in_time: 1, cannot_tell: 2, background_inputs: 2 },
            ...{ missed_evidence: { numerator: 2 }, unseen_inputs: 1, leftover_inputs: 1 },
            latency: { percentiles: [{ p: 50, value: 300, bound: "lower" }] },
            tokens: { tokens_in: 1_200, tokens_out: 82, lower_bound: true },
            index_upkeep: { index: { size: 4_096 } },
        });
        const sure = arm("eidnara", { index_upkeep: { index: {} } });
        const text = spreadText([
            run("as_written", [unsure], ["1", "2"]),
            run("turned", [sure], ["1", "2"]),
        ]);
        expect(rowOf(text, "eidnara")).toBe(
            [
                "1 to 2, 1 (apart at most 1)",
                "0 of 2",
                "0 to 2, 0 (apart at most 2)",
                "0 to 4, 1 (apart at most 3)",
                "at least 300, 60 (apart not known)",
                "3, 3 (apart 0)",
                "at least 1282, 1282 (apart not known)",
                "4096, not stated (apart not known) |",
            ].join(" | "),
        );
    });

    it("names an arm that left no record in one of the runs, and says none where a means keeps nothing", () => {
        const text = spreadText([
            run("as_written", [arm("none")], ["1", "x"]),
            run("turned", [arm("none"), arm("keyed")], ["x", "2"]),
        ]);
        // Another task is right in each run, so the count of right answers stands still.
        expect(rowOf(text, "none")).toStartWith("1, 1 (apart 0) | 2 of 2 | ");
        expect(rowOf(text, "none")).toEndWith(" | none |");
        expect(rowOf(text, "keyed")).toStartWith("no record, 1 (apart not known) | not known | ");
    });
});
