import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import path from "node:path";
import { parseExactJson } from "@eidnara/opencode/shared/host-client";
import {
    CANDIDATE_ITEM_KEYS,
    CANDIDATE_TERMINALS,
} from "@eidnara/opencode/shared/kernel-client/wire";
import {
    ABSTAIN_REASONS,
    ACTIVATION_STATES,
    decodeUseOutcome,
    LIST_TERMINALS,
    MEMORY_REVIEWER_STATES,
    OUTCOMES,
    READ_TERMINALS,
    STATUS_COUNTERS,
} from "./review-wire";

const WIRE_DOC = path.join(
    import.meta.dir,
    "..",
    "..",
    "..",
    "..",
    "docs",
    "host-wire-protocol.md",
);
const wire = readFileSync(WIRE_DOC, "utf8");
const lines = wire.split("\n");

function paragraphStarting(prefix: string): string {
    const line = lines.find((entry) => entry.startsWith(prefix));
    if (line === undefined) throw new Error(`no paragraph starts with ${prefix}`);
    return line;
}

/** Every `` `word` `` in `text`, in order. */
function backticked(text: string): string[] {
    return [...text.matchAll(/`([a-z_]+)`/g)].map((match) => match[1]);
}

/** Every `"word"` in a table type cell such as `` `"ready" \| "starting"` ``. */
function quotedAlternatives(text: string): string[] {
    return [...text.matchAll(/"([a-z_]+)"/g)].map((match) => match[1]);
}

/** `from` through the end of its sentence, where a sentence ends at the first `. ` after `from`. */
function sentence(text: string, from: string): string {
    const start = text.indexOf(from);
    if (start < 0) throw new Error(`no sentence contains ${from}`);
    const end = text.indexOf(". ", start);
    return text.slice(start, end < 0 ? text.length : end);
}

/** The `metrics.memory_reviewer` table rows: first-cell names, in the table's order. */
function memoryReviewerTable(): { names: string[]; types: Map<string, string> } {
    const first = lines.findIndex((line) => line.startsWith("| `memory_reviewer_state` |"));
    if (first < 0) throw new Error("no memory_reviewer table");
    const names: string[] = [];
    const types = new Map<string, string>();
    for (let index = first; index < lines.length && lines[index].startsWith("|"); index++) {
        const cells = lines[index].split(" | ");
        const rowNames = backticked(cells[0]);
        names.push(...rowNames);
        for (const name of rowNames) types.set(name, cells[1] ?? "");
    }
    return { names, types };
}

describe("review vocabularies are pinned to docs/host-wire-protocol.md", () => {
    test("review.list outcomes and abstention reasons match the item vocabulary exactly", () => {
        const paragraph = paragraphStarting("`review.list` carries");
        const outcomesText = sentence(paragraph, '"outcome": ');
        const outcomes = quotedAlternatives(
            outcomesText.slice(0, outcomesText.indexOf('"selected"')),
        );
        expect(outcomes.slice(1)).toEqual([...OUTCOMES]);
        const reasons = backticked(sentence(paragraph, "one of `"));
        expect(reasons).toEqual([...ABSTAIN_REASONS]);
    });

    test("review.read terminals are exactly the documented set plus the shared disabled terminal", () => {
        const read = backticked(
            sentence(paragraphStarting("`review.read` carries"), "with `t` one of"),
        );
        const shared = paragraphStarting("**Review operations.**");
        const listTerminals = [...shared.matchAll(/"terminal":"([a-z_]+)"/g)].map((m) => m[1]);
        expect(listTerminals).toEqual([...LIST_TERMINALS]);
        expect(new Set(READ_TERMINALS)).toEqual(
            new Set([...read.filter((t) => t !== "t"), ...listTerminals]),
        );
    });

    test("status states and counters match the metrics.memory_reviewer table in its order", () => {
        const { names, types } = memoryReviewerTable();
        expect(names.slice(0, 4)).toEqual([
            "memory_reviewer_state",
            "activation_state",
            "sampled_at_ms",
            "session_given_up_at_ms",
        ]);
        expect(names.slice(4)).toEqual([...STATUS_COUNTERS]);
        expect(quotedAlternatives(types.get("memory_reviewer_state") ?? "")).toEqual([
            ...MEMORY_REVIEWER_STATES,
        ]);
        expect(quotedAlternatives(types.get("activation_state") ?? "")).toEqual([
            ...ACTIVATION_STATES,
        ]);
    });

    test("review.use_outcome is a listed method whose answer carries exactly the fields the decoder reads", () => {
        expect(paragraphStarting("Methods: ")).toContain("`review.use_outcome`");
        const paragraph = paragraphStarting("`review.use_outcome` carries");
        expect(paragraph).toContain(
            '`{"kind":"counts","object_id": string,"served_sessions": u64,"disputed_after_serve": u64}`',
        );
        expect(paragraph).toContain("no greater than 2^53");
    });

    test("review.candidates is a listed method whose items and terminals are the ones the parser admits", () => {
        expect(paragraphStarting("Methods: ")).toContain("`review.candidates`");
        const paragraph = paragraphStarting("`review.candidates` lists");
        const item = sentence(paragraph, 'Each item is `{"evidence_id"');
        expect([...item.matchAll(/"([a-z_]+)": /g)].map((match) => match[1])).toEqual([
            ...CANDIDATE_ITEM_KEYS,
        ]);
        expect(
            [...paragraph.matchAll(/"terminal":"([a-z_]+)"/g)].map((match) => match[1]).sort(),
        ).toEqual([...CANDIDATE_TERMINALS].sort());
    });
});

describe("review.use_outcome counts are exact through 2^53", () => {
    const answer = (served: unknown) => ({
        kind: "counts",
        object_id: "mem-1",
        served_sessions: served,
        disputed_after_serve: 0,
    });

    test("9007199254740992 decodes exactly and 9007199254740993 is unavailable", () => {
        expect(decodeUseOutcome(answer(9007199254740992n), "mem-1")).toEqual({
            kind: "body",
            body: {
                object_id: "mem-1",
                served_sessions: 9007199254740992,
                disputed_after_serve: 0,
            },
        });
        expect(decodeUseOutcome(answer(9007199254740993n), "mem-1").kind).toBe("malformed");
    });

    test("the exact-JSON lexemes reach the decoder unrounded", () => {
        const decoded = (served: string) =>
            decodeUseOutcome(
                parseExactJson(
                    `{"kind":"counts","object_id":"mem-1","served_sessions":${served},"disputed_after_serve":0}`,
                ),
                "mem-1",
            );
        expect(decoded("9007199254740992")).toEqual({
            kind: "body",
            body: {
                object_id: "mem-1",
                served_sessions: 9007199254740992,
                disputed_after_serve: 0,
            },
        });
        expect(decoded("9007199254740993").kind).toBe("malformed");
    });
});
