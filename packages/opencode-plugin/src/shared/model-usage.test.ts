import { describe, expect, it } from "bun:test";
import { modelUsageLines } from "./model-usage";

const SUMMARIES = {
    kind: "summary",
    calls: 14,
    unreported: 0,
    refused: 3,
    input: 32_000,
    output: 9_100,
    cache_read: 180_000,
    cache_write: 0,
};
const none = { input: 0, output: 0, cache_read: 0, cache_write: 0 };
const linesOf = (usage: unknown) => modelUsageLines({ model_usage: usage }, true).slice(1, -1);

describe("the model calls of Eidnara's daemon", () => {
    it("stand by kind, with what was refused and what nobody counted", () => {
        const review = { kind: "review", calls: 22, unreported: 2, refused: 0, ...none };
        const sorting = { kind: "sorting", calls: 1, unreported: 1, refused: 0 };
        expect(
            linesOf({
                since_ms: 1_766_880_000_000,
                session: [SUMMARIES],
                project: [sorting, { ...review, input: 60_990, cache_write: 10, output: 2_300 }],
            }),
        ).toEqual([
            "- Summaries of this session: 14 calls, 212,000 tokens read (180,000 of them from the cache), 9,100 output tokens, with the model's reasoning.",
            "  - Answers among them that Eidnara could not use: 3.",
            "- Sorting of memories, for the whole project: 1 call, usage not reported.",
            "- Review of memories, for the whole project: 22 calls, 61,000 tokens read, 2,300 output tokens, with the model's reasoning. 2 of them reported no usage.",
        ]);
    });

    it("begin with the daemon's start and end with what is not counted", () => {
        const model_usage = { since_ms: 1_766_880_000_000, session: [SUMMARIES] };
        const lines = modelUsageLines({ model_usage }, true);
        expect(lines[0]).toMatch(/^### Model calls of Eidnara's daemon since it started, .*20\d\d/);
        expect(lines.at(-1)).toContain("to read your messages for memory and for /eidnara-aug");
        expect(lines.at(-1)).toContain("this is no bill");
        expect(modelUsageLines({ model_usage: { session: [SUMMARIES] } }, true)[0]).toBe(
            "### Model calls of Eidnara's daemon since it started",
        );
    });

    // A daemon that counts the harness's reading of messages gives it a row of the project. The line must not go on
    // to say that this reading is not counted, and must still say it where the daemon gives no such row.
    it("name the harness's reading where the daemon counts it, and take it out of what is not counted", () => {
        const reading = { kind: "extraction", calls: 38, unreported: 1, refused: 0, ...none };
        const model_usage = {
            since_ms: 1_766_880_000_000,
            project: [{ ...reading, input: 138_000, cache_read: 747, output: 3_234 }],
        };
        const lines = modelUsageLines({ model_usage }, true);
        expect(lines.slice(1)).toEqual([
            "- Reading of your messages for memory, by your harness, for the whole project: 38 calls, 138,747 tokens read (747 of them from the cache), 3,234 output tokens, with the model's reasoning. 1 of them reported no usage.",
            "- Not counted: what your harness calls itself for /eidnara-aug. A call or a report can be missing, so this is no bill.",
        ]);
        // Where the project's rows are left out, the reading is not shown, so it stays named as not counted.
        const elsewhere = modelUsageLines(
            { model_usage: { ...model_usage, session: [SUMMARIES] } },
            false,
        );
        expect(elsewhere).toHaveLength(4);
        expect(elsewhere.at(-1)).toContain("to read your messages for memory and for /eidnara-aug");
    });

    it("say of a row that began later when it did, on a line of its own", () => {
        const since_ms = 1_766_880_000_000;
        const linesFrom = (own: unknown) =>
            linesOf({ since_ms, session: [{ ...SUMMARIES, refused: 0, since_ms: own }] });
        const [first, ...more] = linesFrom(since_ms + 86_400_000);
        expect(first).toStartWith("- Summaries of this session: 14 calls, ");
        expect(more).toHaveLength(1);
        expect(more[0]).toMatch(/^ {2}- Counted since .*20\d\d.* alone\.$/);
        for (const own of [since_ms, undefined, 0, "x"]) expect(linesFrom(own)).toHaveLength(1);
    });

    it("are not spoken of where the daemon gives none or has made no call", () => {
        for (const status of [undefined, null, {}, { model_usage: null }, { model_usage: [] }])
            expect(modelUsageLines(status, true)).toEqual([]);
        for (const session of [
            undefined,
            "x",
            [],
            [null],
            [{ kind: "summary", calls: 0 }],
            [{ calls: 3 }],
        ])
            expect(modelUsageLines({ model_usage: { since_ms: 1, session } }, true)).toEqual([]);
    });

    // Rejects "usage not reported" of calls of which some told theirs, where the daemon could not add them up exactly.
    it("tell counts that are gone from counts that nobody reported", () => {
        const row = { kind: "summary", calls: 2, refused: 0 };
        const said = [0, 1, 2].map((unreported) => linesOf({ session: [{ ...row, unreported }] }));
        expect(said).toEqual([
            ["- Summaries of this session: 2 calls, token counts not available."],
            [
                "- Summaries of this session: 2 calls, token counts not available. 1 of them reported no usage.",
            ],
            ["- Summaries of this session: 2 calls, usage not reported."],
        ]);
    });

    // Rejects "0 tokens read" where a harness had no count of the prompt, and an answer without a token.
    it("take a count of zero on one side for no report", () => {
        const row = { ...SUMMARIES, calls: 2, unreported: 1, refused: 0 };
        for (const filled of [none, { ...none, output: 7 }, { ...none, input: 12, cache_read: 4 }])
            expect(linesOf({ session: [{ ...row, ...filled }] })).toEqual([
                "- Summaries of this session: 2 calls, usage not reported.",
            ]);
        // The cache alone can have the whole prompt.
        expect(linesOf({ session: [{ ...row, ...none, cache_write: 5, output: 1 }] })).toEqual([
            "- Summaries of this session: 2 calls, 5 tokens read, 1 output token, with the model's reasoning. 1 of them reported no usage.",
        ]);
    });

    it("leave the project's rows out where its folder is not known to be the session's", () => {
        const project = [{ ...SUMMARIES, kind: "sorting" }];
        const said = (session: unknown[], isProjectKnown: boolean) =>
            modelUsageLines({ model_usage: { session, project } }, isProjectKnown).join("\n");
        expect(said([SUMMARIES], true)).toContain("- Sorting of memories, for the whole project: ");
        expect(said([SUMMARIES], false)).toContain("- Summaries of this session: ");
        expect(said([SUMMARIES], false)).not.toContain("project");
        expect(said([], false)).toBe("");
    });

    // Rejects a row or a zero for a review that nobody has seen, and silence of what the numbers leave out.
    it("say that a review under the recorded approval is not counted, with rows and without", () => {
        const word = "- Reviews under the recorded approval are not counted.";
        const recorded_review_usage_excluded = true;
        expect(modelUsageLines({ recorded_review_usage_excluded }, false)).toEqual([
            "### Model calls of Eidnara's daemon",
            word,
        ]);
        const model_usage = { since_ms: 1, project: [{ ...SUMMARIES, kind: "review" }] };
        const lines = modelUsageLines({ model_usage, recorded_review_usage_excluded }, true);
        expect(lines.filter((line) => line === word)).toHaveLength(1);
        expect(lines).toHaveLength(5);
        for (const other of [false, undefined, "true", 1])
            expect(
                modelUsageLines(
                    { model_usage, recorded_review_usage_excluded: other },
                    true,
                ).join(),
            ).not.toContain("recorded approval");
    });

    it("show no zero for a number that is none, and no line of the daemon's own", () => {
        const { cache_write: _, ...lacksOne } = SUMMARIES;
        for (const odd of [
            { ...SUMMARIES, input: "x" },
            { ...SUMMARIES, output: -4 },
            { ...SUMMARIES, cache_read: 1.5 },
            { ...SUMMARIES, input: Number.MAX_SAFE_INTEGER },
            lacksOne,
        ])
            expect(linesOf({ session: [{ ...odd, calls: 1, refused: 9 }] })).toEqual([
                "- Summaries of this session: 1 call, token counts not available.",
                "  - Answers among them that Eidnara could not use: 1.",
            ]);
        const kinds = ["prompt_check", "constructor", "a\n- b", ""].map((kind) => ({
            ...SUMMARIES,
            kind,
            refused: 0,
        }));
        expect(linesOf({ session: kinds }).map((line) => line.split(":")[0])).toEqual([
            "- prompt check of this session",
            "- constructor of this session",
            "- Other of this session",
            "- Other of this session",
        ]);
    });
});
