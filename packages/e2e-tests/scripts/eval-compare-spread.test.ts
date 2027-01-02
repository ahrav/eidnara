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
    ...{ duplicate_actions: 0, repeated_actions: 0 },
    tokens: { tokens_in: 1_200, tokens_out: 82, lower_bound: false },
    ...{ upkeep_tokens: null, history_upkeep: null },
    index_upkeep: "none",
    ...change,
});
const run = (order: string, scores: Arm[], answers: string[]): ScoredRun => ({
    ...{ order, end: "whole", isClean: order === "as_written" },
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
            upkeep_tokens: { tokens_in: 90, tokens_out: 15, lower_bound: false },
            history_upkeep: { tokens_in: 4, tokens_out: 1, lower_bound: false, estimated: true },
            index_upkeep: { index: { size: 4_096 } },
        });
        // The run behind has more of some figures and less of others.
        const sure = arm("eidnara", {
            ...{ correctness: { numerator: 5 }, duplicate_actions: 3, repeated_actions: 2 },
            upkeep_tokens: { tokens_in: 90, tokens_out: 15, lower_bound: false },
            history_upkeep: { tokens_in: 4, tokens_out: 1, lower_bound: false, estimated: false },
            index_upkeep: { index: {} },
        });
        const text = spreadText([
            run("as_written", [unsure], ["1", "2"]),
            run("turned", [sure], ["1", "2"]),
        ]);
        expect(rowOf(text, "eidnara")).toBe(
            [
                "1 to 2, 5 (apart at most 4)",
                "0 of 2",
                "0 to 2, 0 (apart at most 2)",
                "0 to 4, 1 (apart at most 3)",
                "at least 300, 60 (apart not known)",
                "3, 3 (apart 0)",
                "0, 3 (apart 3)",
                "0, 2 (apart 2)",
                "at least 1282, 1282 (apart not known)",
                "100 to 113, 105 (apart at most 8)",
                "4096, not stated (apart not known) |",
            ].join(" | "),
        );
    });

    it("says which run's checkout no commit tells whole", () => {
        const text = spreadText(["as_written", "turned"].map((order) => run(order, [], [])));
        expect(text).toContain(
            "as_written; its end: whole\n- run 2: turned; its end: whole; its checkout held",
        );
    });

    it("names an arm that left no record in one of the runs, and says none where a means keeps nothing", () => {
        const text = spreadText([
            run("as_written", [arm("none")], ["1", "x"]),
            run("turned", [arm("none"), arm("keyed")], ["x", "2"]),
        ]);
        // Another task is right in each run, so the count of right answers stands still.
        expect(rowOf(text, "none")).toStartWith("1, 1 (apart 0) | 2 of 2 | ");
        expect(rowOf(text, "none")).toEndWith(" | none | none |");
        expect(rowOf(text, "keyed")).toStartWith("no record, 1 (apart not known) | not known | ");
    });
});
