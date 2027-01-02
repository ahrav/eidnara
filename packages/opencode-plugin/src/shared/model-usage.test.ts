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
const NOT_COUNTED =
    "- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.";
const linesOf = (usage: unknown) => modelUsageLines({ model_usage: usage }, true).slice(1, -1);

describe("the model calls of Eidnara", () => {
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

    // 116,243 bytes are 29,061 tokens at four bytes a token, rounded up; two rows of 4,000 and 6,001 bytes are 2,501.
    // Rejects an estimate on a row whose calls all reported, one that takes the bytes for tokens, and a sum of one row.
    it("say as an estimate what the calls without a report were sent, where the daemon says their bytes", () => {
        const cut = {
            kind: "summary",
            calls: 1,
            unreported: 1,
            refused: 0,
            unreported_sent_bytes: 116_243,
        };
        expect(linesOf({ session: [cut] })).toEqual([
            "- Summaries of this session: 1 call, usage not reported. Estimated: the call without a report sent about 29,061 tokens, by the size of what Eidnara wrote; a provider can have charged for them.",
        ]);
        const first = {
            ...SUMMARIES,
            model: "a/first",
            unreported: 1,
            unreported_sent_bytes: 4_000,
        };
        const second = {
            ...SUMMARIES,
            model: "b/second",
            unreported: 1,
            unreported_sent_bytes: 6_001,
        };
        expect(linesOf({ session: [first, second] })[0]).toBe(
            "- Summaries of this session: 28 calls, 424,000 tokens read (360,000 of them from the cache), 18,200 output tokens, with the model's reasoning. 2 of them reported no usage. Estimated: the calls without a report sent about 2,501 tokens, by the size of what Eidnara wrote; a provider can have charged for them.",
        );
        expect(linesOf({ session: [{ ...SUMMARIES, unreported_sent_bytes: 4_000 }] })[0]).toBe(
            "- Summaries of this session: 14 calls, 212,000 tokens read (180,000 of them from the cache), 9,100 output tokens, with the model's reasoning.",
        );
    });

    it("begin with the daemon's start and end with what is not counted", () => {
        const model_usage = { since_ms: 1_766_880_000_000, session: [SUMMARIES] };
        const lines = modelUsageLines({ model_usage }, true);
        expect(lines[0]).toMatch(/^### Model calls of Eidnara since its daemon started, .*20\d\d/);
        expect(lines.at(-1)).toBe(NOT_COUNTED);
        expect(modelUsageLines({ model_usage: { session: [SUMMARIES] } }, true)[0]).toBe(
            "### Model calls of Eidnara since its daemon started",
        );
    });

    // Rejects a row under the wire's own word, and a last line that goes by whether the row is there.
    it("name the harness's reading of messages in a row of its own, and end alike with it and without it", () => {
        const row = { kind: "extraction", calls: 34, unreported: 0, refused: 0 };
        const tokens = { input: 128_229, output: 2_520, cache_read: 0, cache_write: 0 };
        const named =
            "- Reading of messages for memory, as reported by harnesses, for the whole project";
        const project = [{ ...row, ...tokens }];
        const lines = modelUsageLines({ model_usage: { session: [SUMMARIES], project } }, true);
        expect(lines.slice(-2)).toEqual([
            `${named}: 34 calls, 128,229 tokens read, 2,520 output tokens, with the model's reasoning.`,
            NOT_COUNTED,
        ]);
        expect(linesOf({ project: [{ ...row, unreported: 34 }] })).toEqual([
            `${named}: 34 calls, usage not reported.`,
        ]);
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

    // Rejects a line for each row, a sum without the counts that one model reported beside one that reported none, and
    // counts of a sum where those of one model are gone.
    it("say one sum of the session's summaries, which the daemon counts by model", () => {
        const by = (model: string, more: object) => ({
            kind: "summary",
            model,
            refused: 0,
            ...more,
        });
        const tokens = { input: 1_000, output: 40, cache_read: 200, cache_write: 30 };
        const reached = by("a/one", { calls: 2, unreported: 0, refused: 1, ...tokens });
        const rest = { calls: 3, unreported: 1, refused: 2 };
        const other = by("b/two", { ...rest, ...none, input: 500, output: 60 });
        const refusedThrice = "  - Answers among them that Eidnara could not use: 3.";
        expect(
            linesOf({ session: [reached, by("c/three", { calls: 1, unreported: 1 }), other] }),
        ).toEqual([
            "- Summaries of this session: 6 calls, 1,730 tokens read (200 of them from the cache), 100 output tokens, with the model's reasoning. 2 of them reported no usage.",
            refusedThrice,
        ]);
        expect(
            linesOf({ session: [reached, by("d/four", { calls: 2, unreported: 1 }), other] }),
        ).toEqual([
            "- Summaries of this session: 7 calls, token counts not available. 2 of them reported no usage.",
            refusedThrice,
        ]);
        const since_ms = 1_766_880_000_000;
        // The rows of a session began together, and the line says so once.
        const [first, later] = [reached, other].map((row) => ({
            ...row,
            since_ms: since_ms + 86_400_000,
        }));
        const lines = linesOf({ since_ms, session: [first, later] });
        expect(lines.filter((line) => line.includes("Counted since "))).toHaveLength(1);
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
            "### Model calls of Eidnara",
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
