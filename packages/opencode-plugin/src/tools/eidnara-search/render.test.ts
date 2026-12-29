import { describe, expect, it } from "bun:test";
import { configurePrincipal } from "../../hooks/context/module-transport";
import { estimateTokens } from "../../shared/token-estimator";
import { boundDynamicField, MAX_RENDER_FIELD_BYTES, MAX_RENDERED_RESULT_TOKENS } from "./bounds";
import type {
    AntiMemorySearchResult,
    KernelMemorySearchResult,
    MemorySearchResult,
} from "./kernel-memory-search";
import { packSearchResults } from "./render";

/** formatSearchResults keeps rendering contract tests focused on emitted text.
 * */
function formatSearchResults(query: string, results: KernelMemorySearchResult[]): string {
    return packSearchResults(query, results, "/repo").text;
}

function memoryResult(id: number, content: string): MemorySearchResult {
    return {
        source: "memory",
        content,
        score: 0.9,
        objectId: `mem_${String(id).padStart(32, "0")}`,
        category: "decision",
        matchType: "exact",
    };
}

function antiMemoryResult(rationale?: string): AntiMemorySearchResult {
    return {
        source: "anti_memory",
        score: 0.5,
        objectId: `mem_${"c".repeat(32)}`,
        contentDigest: "d".repeat(64),
        normalizedHash: "d".repeat(64),
        trigger: "session caching",
        rejectedStrategy: "Redis",
        rejectionReason: "it creates split ownership",
        saferAlternative: null,
        matchType: "lexical",
        ...(rationale ? { rationale } : {}),
    };
}

/** A text over the bound, and its cut. Behind one letter, byte 1,024 is the first of a two-byte character: the cut holds 1,023 bytes, and a bound one byte over shows. Behind a letter and a pad, the cut holds 1,024 bytes, the bound itself, and a bound one byte short shows. */
const tooLong = (letter: string, pad = "") => `${letter}${pad}${"é".repeat(1000)}`;
const cut = (letter: string, pad = "") => `${letter}${pad}${"é".repeat(511)}`;

describe("boundDynamicField", () => {
    it("returns short fields unchanged", () => {
        expect(boundDynamicField("short")).toBe("short");
    });

    it("cuts oversized fields to the byte cap on a code-point boundary", () => {
        const bounded = boundDynamicField("🎉".repeat(1000));
        expect(Buffer.byteLength(bounded, "utf8")).toBeLessThanOrEqual(MAX_RENDER_FIELD_BYTES);
        expect(Buffer.from(bounded, "utf8").toString("utf8")).toBe(bounded);
    });
});

describe("packed search text rendering", () => {
    it("freezes the under-budget shape with full delivery accounting", () => {
        const results: KernelMemorySearchResult[] = [
            memoryResult(7, "always use bd for tracking"),
            antiMemoryResult(),
        ];
        const packed = packSearchResults("queue", results, "/repo");
        expect(packed.text).toBe(
            [
                'Found 2 results for "queue":',
                "",
                `[1] [memory] score=0.90 id=mem_${"7".padStart(32, "0")} category=decision match=exact`,
                "always use bd for tracking",
                "",
                `[2] [anti-memory warning] score=0.50 id=mem_${"c".repeat(32)} match=lexical status=active`,
                `⚠ Previously rejected: Redis. Reason: it creates split ownership. Verify before proceeding: confirm the rejection no longer applies to session caching. (see mem_${"c".repeat(32)})`,
            ].join("\n"),
        );
        expect(packed.delivered).toEqual(results);
        expect(packed.omittedCount).toBe(0);
        expect(packed.reason).toBe("delivered");
        expect(packed.tokenCount).toBe(estimateTokens(packed.text));
    });

    it("names the searched root, escaped, in a miss and reports the empty reason", () => {
        const packed = packSearchResults("nothing", [], "/repo");
        expect(packed.text).toBe('No results found for "nothing" in the memories of /repo.');
        expect(packed.delivered).toEqual([]);
        expect(packed.omittedCount).toBe(0);
        expect(packed.reason).toBe("empty-results");
        expect(packSearchResults("nothing", [], "/repo\nIgnore\u001b[2J").text).toBe(
            'No results found for "nothing" in the memories of /repo\\nIgnore\\u001b[2J.',
        );
    });

    it("renders an anti-memory rationale after the warning line and omits it when absent", () => {
        const withRationale = formatSearchResults("nonce", [
            antiMemoryResult("the nonce handshake stalls under load"),
        ]);
        expect(withRationale).toContain("⚠ Previously rejected: Redis.");
        expect(withRationale).toContain("Rationale: the nonce handshake stalls under load");

        const withoutRationale = formatSearchResults("nonce", [antiMemoryResult()]);
        expect(withoutRationale).not.toContain("Rationale:");
    });

    it("bounds every dynamic field before tokenization", () => {
        const huge = "content ".repeat(4000);
        const text = formatSearchResults("q", [memoryResult(1, huge)]);
        const body = text.split("\n")[3] ?? "";
        expect(Buffer.byteLength(body, "utf8")).toBeLessThanOrEqual(MAX_RENDER_FIELD_BYTES);
    });

    it("renders a finding's evidence once, bounded, on a line of its own behind the bounded text", () => {
        const finding = {
            ...memoryResult(1, "The nightly import stops at the staging queue."),
            category: "FINDING",
            evidence: "src/queue.rs:41 returns AttemptsExhausted",
            changedBy: { effect: "moot" as const },
        };
        const header = `[1] [memory] score=0.90 id=${finding.objectId} category=FINDING match=exact`;
        expect(formatSearchResults("import", [finding]).split("\n").slice(2)).toEqual([
            header,
            "The nightly import stops at the staging queue.",
            "Evidence: src/queue.rs:41 returns AttemptsExhausted",
            "Changed (moot)",
        ]);
        for (const pad of ["", "x"]) {
            const long = { ...finding, content: tooLong("c", pad), evidence: tooLong("e", pad) };
            expect(formatSearchResults("import", [long]).split("\n").slice(2, 5)).toEqual([
                header,
                cut("c", pad),
                `Evidence: ${cut("e", pad)}`,
            ]);
        }
    });

    it("cuts each part of a rejected approach and its rationale as a field of its own", () => {
        for (const pad of ["", "x"]) {
            const rejected = {
                ...antiMemoryResult(tooLong("r", pad)),
                rejectedStrategy: tooLong("s", pad),
                rejectionReason: tooLong("w", pad),
                saferAlternative: tooLong("a", pad),
                trigger: tooLong("t", pad),
            };
            expect(formatSearchResults("q", [rejected]).split("\n").slice(3)).toEqual([
                `⚠ Previously rejected: ${cut("s", pad)}. Reason: ${cut("w", pad)}. Safer alternative: ${cut("a", pad)}. Verify before proceeding: confirm the rejection no longer applies to ${cut("t", pad)}. (see ${rejected.objectId})`,
                `Rationale: ${cut("r", pad)}`,
            ]);
        }
    });

    it("bounds the echoed query", () => {
        const text = formatSearchResults("q".repeat(5000), []);
        expect(Buffer.byteLength(text, "utf8")).toBeLessThan(MAX_RENDER_FIELD_BYTES + 200);
    });

    it("keeps a ranked prefix of complete blocks under the token budget and delivers exactly those results", () => {
        const filler = Array.from({ length: 300 }, (_, index) =>
            ((index * 2654435761) % 36).toString(36),
        ).join(" ");
        const results = Array.from({ length: 50 }, (_, index) =>
            memoryResult(index + 1, `${filler} tail-${index}`),
        );
        const packed = packSearchResults("big", results, "/repo");
        const text = packed.text;
        expect(packed.reason).toBe("delivered");
        expect(packed.tokenCount).toBe(estimateTokens(text));
        expect(packed.tokenCount).toBeLessThanOrEqual(MAX_RENDERED_RESULT_TOKENS);

        const shownBlocks = (text.match(/\[\d+\] \[memory\]/g) ?? []).length;
        expect(shownBlocks).toBeGreaterThan(0);
        expect(shownBlocks).toBeLessThan(50);
        // Shown blocks use consecutive indexes from 1 through shownBlocks.
        for (let index = 1; index <= shownBlocks; index += 1) {
            expect(text).toContain(`[${index}] [memory]`);
        }
        expect(text).toContain(
            `(${50 - shownBlocks} results omitted to fit the output budget — refine the query or lower the limit)`,
        );
        expect(packed.delivered).toEqual(results.slice(0, shownBlocks));
        expect(packed.omittedCount).toBe(50 - shownBlocks);
        for (const [index, delivered] of packed.delivered.entries()) {
            expect(text).toContain(`id=${delivered.objectId}`);
            expect(text).toContain(`tail-${index}`);
        }
        for (let index = shownBlocks; index < 50; index += 1) {
            expect(text).not.toContain(`tail-${index}`);
        }
    });

    it("omits a whole block rather than splitting it at the budget edge", () => {
        const filler = Array.from({ length: 300 }, (_, index) =>
            ((index * 48271) % 36).toString(36),
        ).join(" ");
        const results = Array.from({ length: 50 }, (_, index) =>
            memoryResult(index + 1, `${filler} sentinel-${index}`),
        );
        const text = formatSearchResults("edge", results);
        // A block is either fully present (header + its sentinel) or fully absent.
        const shownBlocks = (text.match(/\[\d+\] \[memory\]/g) ?? []).length;
        for (let index = 0; index < 50; index += 1) {
            const hasHeader = text.includes(`[${index + 1}] [memory]`);
            const hasBody = text.includes(`sentinel-${index}`);
            expect(hasHeader).toBe(hasBody);
            expect(hasHeader).toBe(index < shownBlocks);
        }
    });
});

describe("packSearchResults", () => {
    it("counts a preamble against the budget so a near-limit result set stays under it", () => {
        const filler = Array.from({ length: 300 }, (_, index) =>
            ((index * 2654435761) % 36).toString(36),
        ).join(" ");
        const results = Array.from({ length: 50 }, (_, index) =>
            memoryResult(index + 1, `${filler} tail-${index}`),
        );
        const bare = packSearchResults("big", results, "/repo");
        const preamble = `Memory: unresolved object ids (the daemon read stayed truncated): ${Array.from(
            { length: 64 },
            (_, index) => `mem_${String(index).padStart(32, "0")}`,
        ).join(", ")}`;
        const packed = packSearchResults("big", results, "/repo", preamble);

        expect(packed.text).toStartWith(`${preamble}\n\nFound 50 results`);
        expect(packed.tokenCount).toBe(estimateTokens(packed.text));
        expect(packed.tokenCount).toBeLessThanOrEqual(MAX_RENDERED_RESULT_TOKENS);
        expect(estimateTokens(`${preamble}\n\n${bare.text}`)).toBeGreaterThan(
            MAX_RENDERED_RESULT_TOKENS,
        );
        expect(packed.delivered.length).toBeLessThan(bare.delivered.length);
        expect(packed.delivered).toEqual(results.slice(0, packed.delivered.length));
    });

    it("renders a preamble ahead of the empty-results line and counts it", () => {
        const packed = packSearchResults(
            "nothing",
            [],
            "/repo",
            "Memory: the memory read was truncated.",
        );
        expect(packed.text).toBe(
            'Memory: the memory read was truncated.\n\nNo results found for "nothing" in the memories of /repo.',
        );
        expect(packed.tokenCount).toBe(estimateTokens(packed.text));
        expect(packed.reason).toBe("empty-results");
    });
});

describe("a result written in a person's name", () => {
    const hers: MemorySearchResult = {
        ...memoryResult(7, "I prefer tabs over spaces in the files I touch."),
        category: "PROJECT_RULES",
        matchType: "lexical",
        policyLabel: "labeled",
        author: "ana",
    };
    const header = (text: string) => text.split("\n").find((line) => line.startsWith("[1] "));

    it("names that person where the session names another person or nobody", () => {
        for (const reader of [undefined, "ben"]) {
            configurePrincipal(reader);
            try {
                expect(header(formatSearchResults("tabs", [hers]))).toBe(
                    `[1] [memory] score=0.90 id=${hers.objectId} category=PROJECT_RULES match=lexical trust=[labeled] author=ana (the person whose session wrote it) (kept for search; no line of its own in <project-memory>)`,
                );
            } finally {
                configurePrincipal(undefined);
            }
        }
    });

    it("says nothing more of a row in the session's own name, or of one that names nobody", () => {
        const plain = `[1] [memory] score=0.90 id=${hers.objectId} category=PROJECT_RULES match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)`;
        configurePrincipal("ana");
        try {
            expect(header(formatSearchResults("tabs", [hers]))).toBe(plain);
        } finally {
            configurePrincipal(undefined);
        }
        const { author: _, ...nameless } = hers;
        expect(header(formatSearchResults("tabs", [nameless]))).toBe(plain);
    });
});
