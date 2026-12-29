import { describe, expect, it } from "bun:test";
import { estimateTokens } from "../../shared/token-estimator";
import {
    countQueryAtoms,
    DEFAULT_SEARCH_RESULT_LIMIT,
    describeQueryBoundsViolation,
    MAX_QUERY_ATOMS,
    MAX_QUERY_BYTES,
    MAX_QUERY_TOKENS,
    MAX_SEARCH_RESULT_LIMIT,
    normalizeSearchResultLimit,
    prepareExplicitQuery,
    QueryBoundsError,
    renderAntiMemoryWarningLine,
    truncateUtf8Bytes,
} from "./bounds";

function rejection(raw: string) {
    const outcome = prepareExplicitQuery(raw);
    if (outcome.ok) throw new Error("expected rejection");
    return outcome;
}

/** No lone surrogate anywhere — a round-trip through UTF-8 is lossless. */
function isValidUnicode(text: string): boolean {
    return Buffer.from(text, "utf8").toString("utf8") === text;
}

describe("countQueryAtoms", () => {
    it("counts whitespace-delimited operands including duplicates", () => {
        expect(countQueryAtoms("")).toBe(0);
        expect(countQueryAtoms("   ")).toBe(0);
        expect(countQueryAtoms("one")).toBe(1);
        expect(countQueryAtoms("dup dup dup")).toBe(3);
        expect(countQueryAtoms("  spaced\tout\nwords  ")).toBe(3);
    });

    it("counts punctuation-delimited operands the way the memory ranker splits them", () => {
        expect(countQueryAtoms("aa,bb,cc")).toBe(3);
        expect(countQueryAtoms("a.b-c/d")).toBe(4);
        expect(countQueryAtoms("snake_case keeps_underscores")).toBe(2);
        expect(countQueryAtoms("naïve café 東京")).toBe(3);
        expect(countQueryAtoms("?!,.")).toBe(0);
    });
});

describe("prepareExplicitQuery", () => {
    it("admits punctuation-joined prose over the raw atom boundary on the snapshot path", () => {
        const raw = Array.from({ length: MAX_QUERY_ATOMS + 1 }, (_, index) =>
            index.toString(36).padStart(2, "0"),
        ).join(",");
        expect(prepareExplicitQuery(raw)).toEqual({
            ok: true,
            query: raw,
            ids: null,
            snapshotOnly: true,
        });
    });

    it("admits a query at exactly the byte cap through byte preflight", () => {
        expect(MAX_QUERY_BYTES).toBe(4096);
        expect(MAX_QUERY_ATOMS).toBe(16);
        expect(MAX_SEARCH_RESULT_LIMIT).toBe(32);
        const raw = "a".repeat(MAX_QUERY_BYTES);
        const outcome = prepareExplicitQuery(raw);
        if (!outcome.ok) {
            expect(outcome.violation).not.toBe("bytes");
        }
    });

    it("rejects one byte over the cap on bytes, before token or atom checks", () => {
        const outcome = rejection("a".repeat(MAX_QUERY_BYTES + 1));
        expect(outcome.violation).toBe("bytes");
        expect(outcome.limit).toBe(MAX_QUERY_BYTES);
        expect(outcome.actual).toBe(MAX_QUERY_BYTES + 1);
    });

    it("measures bytes of UTF-8, not characters", () => {
        // Each 🎉 uses 4 UTF-8 bytes, so MAX_QUERY_BYTES / 4 + 1 emojis exceed the cap.
        const outcome = rejection("🎉".repeat(MAX_QUERY_BYTES / 4 + 1));
        expect(outcome.violation).toBe("bytes");
    });

    it("rejects a huge whitespace-only query on raw bytes instead of trimming it empty", () => {
        const outcome = rejection(" ".repeat(MAX_QUERY_BYTES + 1));
        expect(outcome.violation).toBe("bytes");
    });

    it("keeps duplicate operands in the legacy routing boundary", () => {
        const atCap = Array.from({ length: MAX_QUERY_ATOMS }, () => "word").join(" ");
        expect(prepareExplicitQuery(atCap)).toMatchObject({ ok: true, snapshotOnly: false });
        expect(prepareExplicitQuery(`${atCap} word`)).toMatchObject({
            ok: true,
            snapshotOnly: true,
        });
    });

    it("counts repeats and legacy commit suffixes toward the pure ID boundary", () => {
        const id = `mem_${"a".repeat(32)}`;
        const atCap = Array.from({ length: MAX_QUERY_ATOMS / 2 }, () => `${id}@3`).join(",");
        expect(prepareExplicitQuery(atCap)).toMatchObject({
            ok: true,
            ids: [id],
            snapshotOnly: false,
        });
        expect(rejection(`${atCap},${id}`)).toMatchObject({
            violation: "atoms",
            actual: MAX_QUERY_ATOMS + 1,
        });
    });

    it("takes the id that an accepted proposal of the memory reviewer writes for a whole id, five of them at most", () => {
        const digest = "0123456789abcdef".repeat(4);
        const reviewed = `memreview-decision-${digest}`;
        expect(prepareExplicitQuery(reviewed)).toMatchObject({ ok: true, ids: [reviewed] });
        const others = [digest.slice(1), `${digest}0`, digest.toUpperCase(), `g${digest.slice(1)}`];
        for (const other of others) {
            const query = `memreview-decision-${other}`;
            expect(prepareExplicitQuery(query)).toMatchObject({ ok: true, ids: null });
        }
        // Each `-` ends an operand, so one such id counts as three of the 16.
        const several = (count: number) =>
            Array.from({ length: count }, (_, at) => `${reviewed.slice(0, -1)}${at}`).join(" ");
        expect(prepareExplicitQuery(several(5))).toMatchObject({ ok: true, snapshotOnly: false });
        expect(rejection(several(6))).toMatchObject({ violation: "atoms", actual: 18 });
    });

    it("rejects a whole list of quoted selectors separated by commas and semicolons", () => {
        const id = `mem_${"a".repeat(32)}`;
        const query = Array.from({ length: 9 }, () => `id:"${id}"`).join(",;");
        expect(rejection(query)).toMatchObject({ violation: "atoms", limit: 16, actual: 18 });
    });

    it("admits long prose that mentions an ID selector", () => {
        const id = `mem_${"b".repeat(32)}`;
        const query = `id:${id} ${"memory ".repeat(17).trim()}`;
        expect(prepareExplicitQuery(query)).toMatchObject({
            ok: true,
            query,
            ids: null,
            snapshotOnly: true,
        });
    });

    it("rejects over-byte prose even with many search words", () => {
        const raw = "cat ".repeat(MAX_QUERY_BYTES / 4 + 1).trim();
        expect(Buffer.byteLength(raw, "utf8")).toBeGreaterThan(MAX_QUERY_BYTES);
        expect(countQueryAtoms(raw)).toBeGreaterThan(MAX_QUERY_ATOMS);
        expect(rejection(raw)).toMatchObject({ violation: "bytes", limit: MAX_QUERY_BYTES });
    });

    it("rejects over-token prose on the newly admitted long-query path", () => {
        const raw = Array.from({ length: 400 }, (_, i) => `term${String(i).padStart(4, "0")}`).join(
            " ",
        );
        expect(Buffer.byteLength(raw, "utf8")).toBeLessThan(MAX_QUERY_BYTES);
        expect(countQueryAtoms(raw)).toBeGreaterThan(MAX_QUERY_ATOMS);
        expect(estimateTokens(raw)).toBeGreaterThan(MAX_QUERY_TOKENS);
        expect(rejection(raw)).toMatchObject({ violation: "tokens", limit: MAX_QUERY_TOKENS });
    });

    it("rejects a token-cap overflow for a query under the byte and atom caps", () => {
        const raw = Array.from({ length: MAX_QUERY_BYTES }, (_, index) =>
            ((index * 2654435761) % 36).toString(36),
        ).join("");
        expect(Buffer.byteLength(raw, "utf8")).toBeLessThanOrEqual(MAX_QUERY_BYTES);
        expect(countQueryAtoms(raw)).toBe(1);
        expect(estimateTokens(raw)).toBeGreaterThan(MAX_QUERY_TOKENS);
        const outcome = rejection(raw);
        expect(outcome.violation).toBe("tokens");
        expect(outcome.limit).toBe(MAX_QUERY_TOKENS);
    });

    it("admits an ordinary query trimmed", () => {
        expect(prepareExplicitQuery("  hello bounded world  ")).toEqual({
            ok: true,
            query: "hello bounded world",
            ids: null,
            snapshotOnly: false,
        });
    });

    it("admits an empty query so the existing empty-query path still applies", () => {
        const empty = { ok: true, query: "", ids: null, snapshotOnly: false };
        expect(prepareExplicitQuery("")).toEqual(empty);
        expect(prepareExplicitQuery("   ")).toEqual(empty);
    });
});

describe("normalizeSearchResultLimit", () => {
    it("uses the default for missing and non-finite limits", () => {
        expect(normalizeSearchResultLimit(undefined)).toBe(DEFAULT_SEARCH_RESULT_LIMIT);
        expect(normalizeSearchResultLimit(Number.NaN)).toBe(DEFAULT_SEARCH_RESULT_LIMIT);
        expect(normalizeSearchResultLimit(Number.POSITIVE_INFINITY)).toBe(
            DEFAULT_SEARCH_RESULT_LIMIT,
        );
        expect(normalizeSearchResultLimit(Number.NEGATIVE_INFINITY)).toBe(
            DEFAULT_SEARCH_RESULT_LIMIT,
        );
    });

    it("floors fractional limits and clamps to the minimum", () => {
        expect(normalizeSearchResultLimit(3.9)).toBe(3);
        expect(normalizeSearchResultLimit(0.5)).toBe(1);
        expect(normalizeSearchResultLimit(0)).toBe(1);
        expect(normalizeSearchResultLimit(-25)).toBe(1);
    });

    it("clamps values above the ceiling to the ceiling", () => {
        expect(normalizeSearchResultLimit(MAX_SEARCH_RESULT_LIMIT)).toBe(MAX_SEARCH_RESULT_LIMIT);
        expect(normalizeSearchResultLimit(MAX_SEARCH_RESULT_LIMIT + 1)).toBe(
            MAX_SEARCH_RESULT_LIMIT,
        );
        expect(normalizeSearchResultLimit(10_000)).toBe(MAX_SEARCH_RESULT_LIMIT);
    });
});

describe("truncateUtf8Bytes", () => {
    it("returns short text unchanged", () => {
        expect(truncateUtf8Bytes("short", 100)).toBe("short");
    });

    it("cuts to the byte budget without splitting a surrogate pair", () => {
        const cut = truncateUtf8Bytes("🎉🎉🎉", 6);
        expect(cut).toBe("🎉");
        expect(isValidUnicode(cut)).toBe(true);
    });

    it("keeps every code point that fits at each 1-, 2-, 3-, and 4-byte boundary", () => {
        const text = "aé漢🎉";
        const expected = ["", "a", "a", "aé", "aé", "aé", "aé漢", "aé漢", "aé漢", "aé漢", text];
        expect(expected.map((_, bytes) => truncateUtf8Bytes(text, bytes))).toEqual(expected);
    });

    it("counts a lone surrogate as its 3-byte replacement encoding", () => {
        expect(truncateUtf8Bytes("\uD800x", 3)).toBe("\uD800");
        expect(truncateUtf8Bytes("\uD800x", 2)).toBe("");
    });

    it("cuts long text before a 2-, 3-, or 4-byte code point that straddles the budget", () => {
        for (const wide of ["é", "漢", "🎉"]) {
            for (let lead = 1016; lead <= 1024; lead += 1) {
                const text = `${"a".repeat(lead)}${wide.repeat(8)}`;
                expect(truncateUtf8Bytes(text, 1024)).toBe(codePointCut(text, 1024));
            }
        }
        for (const text of ["🎉".repeat(10), `a${"🎉".repeat(10)}`, `漢${"🎉".repeat(10)}`]) {
            for (let budget = 0; budget <= 12; budget += 1) {
                expect(truncateUtf8Bytes(text, budget)).toBe(codePointCut(text, budget));
            }
        }
    });

    it("matches a code-point walk on long text, with and without lone surrogates", () => {
        const units = [
            "a",
            " ",
            "é",
            "ß",
            "߿",
            "ࠀ",
            "漢",
            "\uFFFF",
            "🎉",
            "\u{10FFFF}",
            "\uD800",
            "\uDC00",
        ];
        let seed = 894;
        const next = () => {
            seed = (seed * 1103515245 + 12345) >>> 0;
            return seed / 2 ** 32;
        };
        for (let round = 0; round < 400; round += 1) {
            const pool = round % 2 === 0 ? units.slice(0, 10) : units;
            let text = "";
            const length = 300 + Math.floor(next() * 1500);
            while (text.length < length) text += pool[Math.floor(next() * pool.length)];
            const budget = round % 3 === 0 ? 1024 : 1 + Math.floor(next() * 400);
            if (text.length <= budget) continue;
            expect(truncateUtf8Bytes(text, budget)).toBe(codePointCut(text, budget));
        }
    });
});

/** The longest prefix of whole code points within `maxBytes`, with a surrogate pair as 4 bytes and a lone surrogate as 3. */
function codePointCut(text: string, maxBytes: number): string {
    let bytes = 0;
    let end = 0;
    while (end < text.length) {
        const unit = text.charCodeAt(end);
        const pair =
            unit >= 0xd800 && unit <= 0xdbff && (text.charCodeAt(end + 1) & 0xfc00) === 0xdc00;
        const size = pair ? 4 : unit < 0x80 ? 1 : unit < 0x800 ? 2 : 3;
        if (bytes + size > maxBytes) break;
        bytes += size;
        end += pair ? 2 : 1;
    }
    return text.slice(0, end);
}

describe("QueryBoundsError", () => {
    it("carries the violation detail and shared message", () => {
        const detail = { violation: "atoms" as const, limit: 64, actual: 65 };
        const error = new QueryBoundsError(detail);
        expect(error.violation).toBe("atoms");
        expect(error.limit).toBe(64);
        expect(error.actual).toBe(65);
        expect(error.message).toBe(describeQueryBoundsViolation(detail));
    });
});

describe("renderAntiMemoryWarningLine", () => {
    const fields = {
        trigger: "session caching",
        rejectedStrategy: "Redis",
        rejectionReason: "it creates split ownership",
    };

    it("renders the safer-alternative clause when bounding keeps content", () => {
        expect(
            renderAntiMemoryWarningLine({
                ...fields,
                saferAlternative: "use SQLite",
                boundField: (text) => text,
            }),
        ).toContain(" Safer alternative: use SQLite.");
    });

    it("drops the clause when the caller's bounding empties the field", () => {
        const line = renderAntiMemoryWarningLine({
            ...fields,
            saferAlternative: "   ",
            boundField: (text) => text.trim(),
        });
        expect(line).not.toContain("Safer alternative");
        expect(line).not.toContain(": .");
    });
});
