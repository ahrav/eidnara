import { describe, expect, it } from "bun:test";
import type { FieldForm } from "@eidnara/opencode/tools/eidnara-search/bounds";
import type { KernelMemorySearchResult } from "@eidnara/opencode/tools/eidnara-search/kernel-memory-search";
import { packSearchResults } from "@eidnara/opencode/tools/eidnara-search/render";
import { renderSummaries } from "@eidnara/opencode/tools/eidnara-search/session-summaries";
import { readSearchAnswer, rowFor } from "./memory-tool-results";

const memory = (id: string, content: string, more: object = {}): KernelMemorySearchResult => ({
    source: "memory",
    content,
    score: 1,
    objectId: id,
    category: "PROJECT_RULES",
    matchType: "lexical",
    ...more,
});
const rejected = (id: string, part: string): KernelMemorySearchResult => ({
    source: "anti_memory",
    score: 1,
    objectId: id,
    contentDigest: "d",
    normalizedHash: "d",
    trigger: `t ${part}`,
    rejectedStrategy: `s ${part}`,
    rejectionReason: `r ${part}`,
    saferAlternative: `a ${part}`,
    rationale: `\nw ${part}`,
    matchType: "lexical",
});
/** What the product's own renderer answers. */
const answered = (query: string, ...results: KernelMemorySearchResult[]) =>
    packSearchResults(query, results, "/work", "Memory: a note.").text;
const summaries = (...texts: [title: string, snippet: string][]) =>
    renderSummaries(
        texts.map(
            ([title, snippet]) =>
                (form: FieldForm) =>
                    `[messages 1-2] ${form.within(title)}\n${form.lines(snippet)}`,
        ),
        1_024,
        3,
    );
/** Each result by its id and its texts, one that the search cut with an ellipsis behind it. */
const read = (answer: string) =>
    readSearchAnswer(answer).results.map(({ id, texts }) => [
        id,
        ...texts.map(({ text, isCut }) => text + (isCut ? "…" : "")),
    ]);

/** An answer of an earlier search, as a memory can quote it. */
const QUOTED = `${answered("gate", memory("mem_9", "Skip it."))}\nContested by mem_8: "It is moot."`;

describe("the one reader of an answer of eidnara_search", () => {
    // Rejects a reader of the first pair alone, one that takes a head within a text, and one that ends a text at a mark it holds.
    it.each<[string, string, (string | undefined)[][]]>([
        ["a plain one", answered("q", memory("mem_1", "One.")), [["mem_1", "One."]]],
        [
            "one of several lines, and its evidence",
            answered(
                "q",
                memory("mem_1", "\r\nOne.\n", { category: "FINDING", rationale: "\na:4" }),
            ),
            [["mem_1", "\r\nOne.\n", "\na:4"]],
        ],
        [
            "numbered marks",
            answered("q", memory("mem_1", "One."), memory("mem_2", "Two </stored>\n<stored>\nx")),
            [
                ["mem_1", "One."],
                ["mem_2", "Two </stored>\n<stored>\nx"],
            ],
        ],
        [
            "a note that quotes an earlier search",
            answered("q", memory("mem_1", QUOTED), memory("mem_2", "Two.")),
            [
                ["mem_1", QUOTED],
                ["mem_2", "Two."],
            ],
        ],
        [
            "a rejected approach that quotes one in each part",
            answered("q", rejected("mem_1", QUOTED), memory("mem_2", "Two.")),
            [
                ["mem_1", ...["s ", "r ", "a ", "t ", "\nw "].map((part) => part + QUOTED)],
                ["mem_2", "Two."],
            ],
        ],
        [
            "a cut text",
            answered("q", memory("mem_1", "a".repeat(1_025)), memory("mem_2", "… [truncated]")),
            [
                ["mem_1", `${"a".repeat(1_024)}…`],
                ["mem_2", "… [truncated]"],
            ],
        ],
        [
            "an id that is not plain",
            answered("q", memory('a "legacy" id=mem_7 memory', "One.")),
            [['a "legacy" id=mem_7 memory', "One."]],
        ],
        [
            "summaries behind a memory, each part with marks of its own",
            `${answered("q", memory("mem_1", "One."))}\n\n${summaries(["T </stored>", QUOTED], ["U", "Two."])}`,
            [
                ["mem_1", "One."],
                [undefined, "T </stored>", QUOTED, "U", "Two."],
            ],
        ],
        ["nothing, for a query that holds a field", answered("<stored>blue</stored>"), []],
        [
            "a memory alone, for such a query",
            answered("<stored>blue</stored>", memory("mem_1", "One.")),
            [["mem_1", "One."]],
        ],
        [
            "a bare row of the release",
            'Found 1 result for "q":\n\n[1] [memory] score=1.00 id=mem_1 category=NAMING match=lexical\nOne.\nContested by mem_2: "Two."',
            [["mem_1", "One."]],
        ],
        [
            "a bare row of it that opens with the word of a mark",
            'Found 1 result for "q":\n\n[1] [memory] score=1.00 id=mem_1 category=NAMING match=lexical\n<stored> opens an element.',
            [["mem_1", "<stored> opens an element."]],
        ],
        [
            "a summary with no title",
            `${answered("q")}\n\n${summaries(["", "The tide is high."])}`,
            [[undefined, "The tide is high."]],
        ],
        [
            "no text of a summary that it shows bare, though one opens with the word of a mark",
            `${answered("q")}\n\nA model wrote these summaries. A later one holds.\n\n[messages 1-2] Harbor\n<stored> denotes an element.`,
            [[undefined]],
        ],
        [
            "rows that stand two spaces in, of the build behind it",
            'Found 2 results for "q":\n\n[1] [memory] score=1.00 id=mem_1 category=NAMING match=lexical\n  One.\n    in\n\n[2] [memory] score=0.90 id=mem_2 category=NAMING match=lexical\n  Two.',
            [
                ["mem_1", "One.\n  in"],
                ["mem_2", "Two."],
            ],
        ],
    ])("reads %s", (_what, answer, expected) => {
        expect(read(answer)).toEqual(expected);
    });

    it("gives the words outside the texts, and of them what contests a memory", () => {
        const excerpt = '"The limit is 500."';
        const contested = (by: string) =>
            memory("mem_1", QUOTED, { contestedBy: { memory: by, excerpt } });
        for (const by of ["mem_2", "legacy observation"]) {
            const { results, outside } = readSearchAnswer(answered("q", contested(by)));
            expect(results.map(({ contest }) => contest)).toEqual([excerpt]);
            expect(outside).not.toContain("Skip it.");
            expect(outside).toStartWith(
                'Memory: a note.\n\nFound 1 result for "q":\n\n[1] [memory] ',
            );
        }
        expect(
            readSearchAnswer(answered("q", memory("mem_1", QUOTED))).results[0],
        ).not.toHaveProperty("contest");
    });

    it("throws where no mark ends a text, and finds a row by the id of a result alone", () => {
        const answer = answered("q", memory("mem_1", QUOTED));
        expect(() => readSearchAnswer(answer.slice(0, -"</stored-2>".length))).toThrow(
            "no mark ends",
        );
        expect(rowFor(answer, "mem_9")).toBeNull();
        expect(rowFor(answer, "mem_1")?.body).toBe("Memory: a note.");
    });
});
