import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { antiMemoryExpired } from "../../shared/kernel-client/anti-memory";
import type { ReadRow } from "../../shared/kernel-client/wire";
import fixture from "./__fixtures__/plugin-parity.json";
import { splitQueryOperands } from "./bounds";
import { antiMemoryPayloadOfRow, searchKernelMemoryRows } from "./kernel-memory-search";

/**
 * The plugin's side of the vectors that the contract crate runs in `crates/portable-contract/tests/plugin_parity.rs`.
 * A vector with one expected value holds the plugin and the crate together; a vector with `plugin` and `crate`
 * holds a named difference in place. The plugin reads its own copy of the vectors, and each side checks that the
 * two copies are equal, so a change of one copy alone fails on the side whose checks the change runs.
 */

interface Difference {
    plugin?: unknown;
    crate?: unknown;
    why?: string;
}

/** The plugin's expected value of a vector: `agreed` where both sides give one answer, else `plugin`. */
function expected<T>(vector: Difference, agreed: T | undefined): T {
    if (agreed !== undefined) {
        expect(vector.plugin).toBeUndefined();
        expect(vector.crate).toBeUndefined();
        return agreed;
    }
    expect(typeof vector.why).toBe("string");
    expect(vector.crate).toBeDefined();
    expect(vector.plugin).not.toEqual(vector.crate);
    return vector.plugin as T;
}

function row(
    category: string,
    summary: string,
    rationale: string,
    id: string,
    seq: number,
): ReadRow {
    return {
        object: {
            object_id: id,
            object_kind: "decision",
            domain_id: "memory",
            source_kind: "agent",
            source_id: "agent:pi",
            source_revision: 1,
            created_commit_seq: seq,
            invalidated_commit_seq: null,
            superseded_by: null,
            sensitivity: "normal",
        },
        visibility: "visible",
        labeled: false,
        scope_id: null,
        token: { object_id: id, known_as_of: seq },
        decision: { decision_kind: category, payload: { summary, rationale } },
    };
}

describe("the contract crate's vectors", () => {
    test("the plugin's copy of the vectors is the crate's, byte for byte", () => {
        const plugin = readFileSync(join(import.meta.dir, "__fixtures__", "plugin-parity.json"));
        const crate = readFileSync(
            join(
                import.meta.dir,
                "../../../../../crates/portable-contract/tests/fixtures/plugin-parity.json",
            ),
        );
        expect(plugin.equals(crate)).toBe(true);
    });

    // The search's own expiry test is private; these are the two exported functions it is made of.
    for (const vector of fixture.expiry as Array<
        {
            name: string;
            category: string;
            summary: string;
            now_ms: number;
            expired?: boolean;
        } & Difference
    >) {
        test(`expiry: ${vector.name}`, () => {
            const payload = antiMemoryPayloadOfRow(
                row(vector.category, vector.summary, "", "mem_00000000000000000000000000000000", 1),
            );
            const got = payload != null && antiMemoryExpired(payload, vector.now_ms);
            expect(got).toBe(expected(vector, vector.expired));
        });
    }

    // The search's own term function is private; this is the exported splitter it calls, with its two filters.
    for (const vector of fixture.terms as Array<
        { name: string; query: string; terms?: string[] } & Difference
    >) {
        test(`terms: ${vector.name}`, () => {
            const got = [
                ...new Set(
                    splitQueryOperands(vector.query.toLowerCase()).filter(
                        (term) => term.length >= 2,
                    ),
                ),
            ];
            expect(got).toEqual(expected(vector, vector.terms));
        });
    }

    // The documented class, code point by code point: the plugin's pattern splits a word at each of them, where
    // the crate's side of the file shows the crate keeping the word whole.
    test("terms: every code point of the documented class splits a word", () => {
        let count = 0;
        for (const range of fixture.term_class.ranges) {
            const [from, to = from] = range
                .split("..")
                .map((point) => Number.parseInt(point.slice(2), 16));
            for (let point = from as number; point <= (to as number); point += 1) {
                expect(splitQueryOperands(`a${String.fromCodePoint(point)}b`)).toEqual(["a", "b"]);
                count += 1;
            }
        }
        expect(count).toBe(fixture.term_class.count);
    });

    for (const vector of fixture.search as Array<
        {
            name: string;
            query: string;
            limit: number;
            now_ms: number;
            rows: Array<{
                id: string;
                seq: number;
                category: string;
                summary: string;
                rationale: string;
            }>;
            ids?: string[];
        } & Difference
    >) {
        test(`search: ${vector.name}`, () => {
            const rows = vector.rows.map((r) =>
                row(r.category, r.summary, r.rationale, r.id, r.seq),
            );
            const hits = searchKernelMemoryRows({
                rows,
                query: vector.query,
                limit: vector.limit,
                nowMs: vector.now_ms,
            });
            expect((hits ?? []).map((hit) => hit.objectId)).toEqual(expected(vector, vector.ids));
        });
    }
});
