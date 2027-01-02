import { describe, expect, it } from "bun:test";
import { KernelClient } from "../../shared/kernel-client";
import {
    ANTI_MEMORY_CATEGORY,
    renderAntiMemoryContent,
} from "../../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { estimateTokens } from "../../shared/token-estimator";
import { EIDNARA_MEMORY_ACTOR, executeEidnaraMemory } from "../eidnara-memory/execute";
import { boundDynamicField, MAX_RENDER_FIELD_BYTES, MAX_RENDERED_RESULT_TOKENS } from "./bounds";
import {
    type AntiMemorySearchResult,
    type KernelMemorySearchResult,
    type MemorySearchResult,
    searchKernelMemoryRows,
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

/** A text over the bound, and its cut as it is shown, with the indent of a line behind the pad outside the bound. Behind one letter, byte 1,024 is the first of a two-byte character: the cut holds 1,023 bytes, and a bound one byte over shows. Behind a letter and a pad, the cut holds 1,024 bytes, the bound itself, and a bound one byte short shows. */
const tooLong = (letter: string, pad = "") => `${letter}${pad}${"é".repeat(1000)}`;
const cut = (letter: string, pad = "") => `${letter}${pad.replace("\n", "\n  ")}${"é".repeat(511)}`;

const MARKER = "… [truncated]";
/** The ruled end of a stored text that was cut. */
const endFor = (id: string) => `${MARKER} (eidnara_memory get ${id} reads more of it)`;
/** The cut of a stored text, whose end stands inside the bound. */
const cutStored = (id: string, letter: string, pad: string) => {
    const room = 1024 - Buffer.byteLength(endFor(id)) - letter.length - pad.length;
    return `${letter}${pad.replace("\n", "\n  ")}${"é".repeat(Math.floor(room / 2))}${endFor(id)}`;
};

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
                "  always use bd for tracking",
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
        const body = text.split("\n")[3]?.slice("  ".length) ?? "";
        expect(Buffer.byteLength(body, "utf8")).toBeLessThanOrEqual(MAX_RENDER_FIELD_BYTES);
    });

    it("renders a finding's evidence once, bounded, on a line of its own behind the bounded text", () => {
        const finding = {
            ...memoryResult(1, "The nightly import stops at the staging queue."),
            category: "FINDING",
            rationale: "src/queue.rs:41 returns AttemptsExhausted",
            changedBy: { effect: "moot" as const },
        };
        const header = `[1] [memory] score=0.90 id=${finding.objectId} category=FINDING match=exact`;
        expect(formatSearchResults("import", [finding]).split("\n").slice(2)).toEqual([
            header,
            "  The nightly import stops at the staging queue.",
            "Evidence: src/queue.rs:41 returns AttemptsExhausted",
            "Changed (moot)",
        ]);
        for (const pad of ["", "x", "\n"]) {
            const long = { ...finding, content: tooLong("c", pad), rationale: tooLong("e", pad) };
            expect(formatSearchResults("import", [long]).split("\n").slice(2, -1).join("\n")).toBe(
                [
                    header,
                    `  ${cutStored(finding.objectId, "c", pad)}`,
                    `Evidence: ${cutStored(finding.objectId, "e", pad)}`,
                ].join("\n"),
            );
        }
    });

    it("cuts each part of a rejected approach and its rationale as a field of its own", () => {
        for (const pad of ["", "x", "\n"]) {
            const rejected = {
                ...antiMemoryResult(tooLong("r", pad)),
                rejectedStrategy: tooLong("s", pad),
                rejectionReason: tooLong("w", pad),
                saferAlternative: tooLong("a", pad),
                trigger: tooLong("t", pad),
            };
            expect(formatSearchResults("q", [rejected]).split("\n").slice(3).join("\n")).toBe(
                [
                    `⚠ Previously rejected: ${cut("s", pad)}. Reason: ${cut("w", pad)}. Safer alternative: ${cut("a", pad)}. Verify before proceeding: confirm the rejection no longer applies to ${cut("t", pad)}. (see ${rejected.objectId})`,
                    `Rationale: ${cutStored(rejected.objectId, "r", pad)}`,
                ].join("\n"),
            );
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

describe("a stored text that is longer than its field", () => {
    const ID = `mem_${"5".repeat(32)}`;
    /** 3,000 ASCII characters, of which only the last word is "zebrafish". */
    const LONG = `${"staging import ".repeat(200).slice(0, 2_990)} zebrafish`;

    function searched(kernel: FakeKernel, query: string): string {
        const { rows } = kernel.snapshot();
        return formatSearchResults(query, searchKernelMemoryRows({ rows, query, limit: 10 }) ?? []);
    }

    /** The memory that the memory tool returns for `id`. */
    async function readById(kernel: FakeKernel, id: string) {
        const answer = await executeEidnaraMemory({
            client: new KernelClient({
                transport: new FakeKernelTransport(kernel),
                enabled: true,
                sessionId: "ses-render",
                projectRoot: "/repo",
            }),
            args: { action: "get", objectIds: [id] },
            action: "get",
            identity: { sessionId: "ses-render", toolCallId: "call-get" },
            actor: EIDNARA_MEMORY_ACTOR,
            disputeAdmitted: false,
        });
        const { memories } = JSON.parse(answer) as { memories: Record<string, unknown>[] };
        return memories[0];
    }

    /** The memory that it returns for the id that the words in `text` name. */
    const namedRead = (kernel: FakeKernel, text: string) =>
        readById(kernel, /\(eidnara_memory get (\S+) reads /.exec(text)?.[1] ?? "");

    // Rejects a cut with no sign of it, and words that name another id.
    it("a cut memory names the read that returns all of it", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: ID,
            decision_kind: "PROJECT_RULES",
            summary: LONG,
            rationale: "stated in a review",
        });
        const text = searched(kernel, "zebrafish");
        const field = text.split("\n")[3] ?? "";
        // What the line says of the writer stands outside of the field and its bound.
        const kept = LONG.slice(0, 1024 - Buffer.byteLength(endFor(ID)));
        expect(field).toBe(`  (as a caller wrote it) ${kept}${endFor(ID)}`);
        expect(text).toEndWith(field);
        expect(await namedRead(kernel, text)).toMatchObject({ objectId: ID, content: LONG });
    });

    // Rejects words that name the contesting memory.
    it("a cut memory that another one contests names itself", () => {
        const contested = {
            ...memoryResult(5, LONG),
            contestedBy: { memory: ID, excerpt: '"The import runs by day."' },
        };
        expect(formatSearchResults("q", [contested])).toEndWith(
            `${endFor(contested.objectId)}\nContested by ${ID}: "The import runs by day."`,
        );
    });

    it("a cut rationale of a rejected approach names the read that returns all of it", async () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: ID,
            decision_kind: ANTI_MEMORY_CATEGORY,
            summary: renderAntiMemoryContent({
                trigger: "session caching",
                rejectedStrategy: "Redis",
                rejectionReason: "it creates split ownership",
            }),
            rationale: LONG,
        });
        const text = searched(kernel, "zebrafish");
        const kept = LONG.slice(0, 1024 - Buffer.byteLength(endFor(ID)));
        expect(text).toEndWith(`\nRationale: ${kept}${endFor(ID)}`);
        expect(await namedRead(kernel, text)).toMatchObject({ objectId: ID, rationale: LONG });
    });

    // Rejects words with an id that the header folds or cuts, one that `get` trims, and one that stands otherwise than in the header.
    it("names the read for each id that the header shows whole and get leaves as it is", () => {
        const kept = (end: string) => LONG.slice(0, 1024 - Buffer.byteLength(end)).trimEnd() + end;
        const named = endFor('"legacy memory"');
        for (const [id, end] of [
            ["legacy memory", named],
            // The header folds these two to the literal above, and cuts one of more than 240 characters.
            ["legacy  memory", MARKER],
            ["legacy memory\u0085", MARKER],
            ["i".repeat(240), endFor(`"${"i".repeat(240)}"`)],
            ["i".repeat(241), MARKER],
            ["i".repeat(2_000), MARKER],
            ["legacy\uFEFF", MARKER],
        ] as const) {
            const memory = { ...memoryResult(5, LONG), objectId: id };
            const [, , header, field] = formatSearchResults("q", [memory]).split("\n");
            expect(field).toBe(`  ${kept(end)}`);
            if (end === named) expect(header).toContain(' id="legacy memory" ');
        }
    });

    // Rejects a spelling in the words that does not read as the id, and one whose quotation marks belong to it.
    it("spells an id that is not plain as a JSON string, which get takes as it reads", async () => {
        const kernel = new FakeKernel();
        const id = "legacy memory";
        kernel.seedDecision({ object_id: id, decision_kind: "PROJECT_RULES", summary: LONG });
        const text = searched(kernel, "zebrafish");
        const spelled = /\(eidnara_memory get (.+) reads more of it\)$/.exec(text)?.[1] ?? "";
        const read = await readById(kernel, JSON.parse(spelled) as string);
        expect(read).toMatchObject({ objectId: id, content: LONG });
        expect(await readById(kernel, spelled)).toBeUndefined();
    });

    // Rejects a mark on the stored text of a rejected approach, which stands in for its strategy.
    it("marks no rejected approach whose stored text has no labels", () => {
        const kernel = new FakeKernel();
        const summary = LONG.slice(0, 1_500);
        kernel.seedDecision({ object_id: ID, decision_kind: ANTI_MEMORY_CATEGORY, summary });
        const text = searched(kernel, "staging");
        expect(text).toContain(`Previously rejected: ${summary.slice(0, 1_024)}. Reason: `);
        expect(text).not.toContain(MARKER);
        expect(text).not.toContain("eidnara_memory get");
    });

    // Rejects a mark that goes by the finding's text alone, which fits here.
    it("a finding's cut evidence names the read that returns all of it", async () => {
        const kernel = new FakeKernel();
        const summary = "The nightly import stops at the staging queue.";
        kernel.seedDecision({
            object_id: ID,
            decision_kind: "FINDING",
            summary,
            rationale: LONG,
        });
        const text = searched(kernel, "zebrafish");
        const kept = LONG.slice(0, 1024 - Buffer.byteLength(endFor(ID)));
        expect(text).toEndWith(
            `\n  (as a caller wrote it) ${summary}\nEvidence: ${kept}${endFor(ID)}`,
        );
        expect(await namedRead(kernel, text)).toMatchObject({ objectId: ID, rationale: LONG });
    });

    // `get` trims an id. Rejects words whose read finds the memory with the trimmed id, and a mark without words behind that one.
    it("names no read for an id that begins or ends with white space", async () => {
        const kernel = new FakeKernel();
        for (const object_id of [ID, `${ID} `, ` ${ID}`]) {
            const summary = `${object_id}|${LONG}`;
            kernel.seedDecision({ object_id, decision_kind: "PROJECT_RULES", summary });
        }
        const text = searched(kernel, "zebrafish");
        const field = (id: string, end: string) =>
            `\n  (as a caller wrote it) ${`${id}|${LONG}`.slice(0, 1024 - Buffer.byteLength(end))}${end}`;
        expect(text).toContain(field(`${ID} `, MARKER));
        expect(text).toContain(field(` ${ID}`, MARKER));
        expect(text).toContain(field(ID, endFor(ID)));
        expect(text.split("eidnara_memory get")).toHaveLength(2);
        expect(await namedRead(kernel, text)).toMatchObject({ content: `${ID}|${LONG}` });
    });

    // Rejects a marker behind 1,024 bytes of text, a length counted in UTF-16 units, and a rationale in the bytes that the last whole character leaves.
    it("cuts between two characters, and the marker stands inside the bound", () => {
        const memory = { ...memoryResult(5, "か".repeat(700)), rationale: "stated in a review" };
        const end = endFor(memory.objectId);
        const room = 1024 - Buffer.byteLength(end);
        expect(formatSearchResults("q", [memory])).toEndWith(
            `\n  ${"か".repeat(Math.floor(room / 3))}${end}`,
        );
    });

    // Rejects a marker on a line of its own, and a cut that closes the writer's quotation.
    it("stands behind the last line of the cut text, also inside an open quotation", () => {
        const end = endFor(memoryResult(5, "").objectId);
        const room = 1024 - Buffer.byteLength(end);
        const lines = `${"a".repeat(room - 6)}\n\n    ${"b".repeat(500)}`;
        expect(formatSearchResults("q", [memoryResult(5, lines)])).toEndWith(
            `\n  ${"a".repeat(room - 6)}${end}`,
        );
        // U+0085 is a line end that takes two bytes and that `trimEnd` leaves.
        const nextLine = `${"a".repeat(room - 3)}\n\u0085${"b".repeat(500)}`;
        expect(formatSearchResults("q", [memoryResult(5, nextLine)])).toEndWith(
            `\n  ${"a".repeat(room - 3)}${end}`,
        );
        const quoting = `The review said: "${"keep this rule. ".repeat(100)}"`;
        expect(formatSearchResults("q", [memoryResult(5, quoting)])).toEndWith(
            `\n  ${quoting.slice(0, room)}${end}`,
        );
    });

    // Rejects a field that a long id takes past its bound, counted as the literal is written.
    it("leaves the words out where the id leaves no room for them", () => {
        const fieldFor = (objectId: string) =>
            formatSearchResults("q", [{ ...memoryResult(5, LONG), objectId }]).split("\n")[3];
        const marked = `  ${LONG.slice(0, 1024 - Buffer.byteLength(MARKER))}${MARKER}`;
        const room = 1024 - Buffer.byteLength(endFor('""'));
        const widest = `${"\u0001".repeat(Math.floor(room / 6))}${"i".repeat(room % 6)}`;
        const end = endFor(`"${"\\u0001".repeat(Math.floor(room / 6))}${"i".repeat(room % 6)}"`);
        expect(Buffer.byteLength(end)).toBe(1024);
        expect(fieldFor(widest)).toBe(`  ${end}`);
        expect(fieldFor(`${widest}i`)).toBe(marked);
    });

    // Rejects a marker in the function that bounds every field.
    it("marks no field that is not a memory's stored text", () => {
        const long = (letter: string) => letter.repeat(1_500);
        const kept = (letter: string) => letter.repeat(1_024);
        const memory = { ...memoryResult(5, "short"), category: long("c") };
        const text = formatSearchResults(long("q"), [memory]);
        expect(text).toStartWith(`Found 1 result for "${kept("q")}":\n`);
        expect(text).toContain(` category="${"c".repeat(240)}…" match=exact\n  short`);
        // Rejects a mark behind a cut rationale, and one that is cut short of the field's end.
        const reasoned = { ...memoryResult(5, "short"), rationale: long("w") };
        expect(formatSearchResults("q", [reasoned])).toEndWith(`\n  short\n  ${"w".repeat(1_018)}`);
        const rejected = {
            ...antiMemoryResult(),
            trigger: long("t"),
            rejectedStrategy: long("s"),
            rejectionReason: long("r"),
            saferAlternative: long("a"),
        };
        expect(formatSearchResults("q", [rejected])).toEndWith(
            `\n⚠ Previously rejected: ${kept("s")}. Reason: ${kept("r")}. Safer alternative: ${kept("a")}. Verify before proceeding: confirm the rejection no longer applies to ${kept("t")}. (see ${rejected.objectId})`,
        );
    });
});
