import { describe, expect, test } from "bun:test";
import chainReply from "../../../../../crates/daemon/tests/fixtures/kernel-routes/chain-available-three-states.json";
import {
    isMemoryDecisionRow,
    parseChainEnds,
    parseChainHeads,
    parseCommitResponse,
    parseContestMarks,
    parseKernelResponse,
    parsePreviewResponse,
    parseQueryResponse,
    parseReadResponse,
    parseReplacement,
    parseStaleMarks,
} from "./wire";

const UNRECOGNIZED = { kind: "invalid", reason: "unrecognized_state" };

function readRow(objectId: string, knownAsOf: number, extra: Record<string, unknown> = {}) {
    return {
        object: {
            object_id: objectId,
            object_kind: "decision",
            domain_id: "memory",
            source_kind: "assistant",
            source_id: "memory-lineage",
            source_revision: 1,
            created_commit_seq: 1,
            invalidated_commit_seq: null,
            superseded_by: null,
            sensitivity: "normal",
            ...extra,
        },
        visibility: "labeled",
        labeled: true,
        scope_id: "project:x",
        token: { object_id: objectId, known_as_of: knownAsOf },
        decision: { decision_kind: "memory", payload: { summary: objectId, rationale: "" } },
    };
}

describe("parseKernelResponse", () => {
    test.each([
        ["null", null],
        ["string", "available"],
        ["array", [{ kind: "available" }]],
        ["missing state", { known_as_of: 1 }],
        ["state not an object", { state: "available" }],
        ["unknown kind", { state: { kind: "degraded" } }],
        ["unknown unavailable reason", { state: { kind: "unavailable", reason: "rebooting" } }],
        // A state of the client's own, which no daemon may send.
        ["client-only unavailable reason", { state: { kind: "unavailable", reason: "lane_full" } }],
        ["unknown conflict reason", { state: { kind: "conflict", reason: "locked" } }],
        ["unknown invalid reason", { state: { kind: "invalid", reason: "nope" } }],
        ["reason of wrong type", { state: { kind: "unavailable", reason: 7 } }],
        ["stale without lag", { state: { kind: "stale" } }],
        [
            "stale with negative lag",
            { state: { kind: "stale", lag_positions: -1, oldest_unconsumed_age_ms: 0 } },
        ],
        [
            "stale with fractional age",
            { state: { kind: "stale", lag_positions: 1, oldest_unconsumed_age_ms: 1.5 } },
        ],
        [
            "stale with infinite lag",
            {
                state: {
                    kind: "stale",
                    lag_positions: Number.POSITIVE_INFINITY,
                    oldest_unconsumed_age_ms: 0,
                },
            },
        ],
    ])("%s parses to unrecognized_state without throwing", (_label, raw) => {
        expect(parseKernelResponse(raw).state).toEqual(UNRECOGNIZED);
    });

    test("extra fields on the state are ignored", () => {
        expect(parseKernelResponse({ state: { kind: "available", extra: 1 } }).state).toEqual({
            kind: "available",
        });
    });

    test("an available response splits state from payload", () => {
        const parsed = parseKernelResponse({ state: { kind: "available" }, known_as_of: 4 });
        expect(parsed.state).toEqual({ kind: "available" });
        expect(parsed.payload).toEqual({ known_as_of: 4 });
    });

    test("a result-wrapped body is unwrapped", () => {
        const parsed = parseKernelResponse({ result: { state: { kind: "available" }, tip: 2 } });
        expect(parsed.payload).toEqual({ tip: 2 });
    });

    test("a non-available response carries no payload fields", () => {
        const parsed = parseKernelResponse({
            state: { kind: "unavailable", reason: "store_busy" },
            known_as_of: 4,
        });
        expect(parsed.state).toEqual({ kind: "unavailable", reason: "store_busy" });
        expect(parsed.payload).toEqual({});
    });
});

describe("parseReadResponse", () => {
    const good = {
        state: { kind: "available" },
        known_as_of: 7,
        tip: 7,
        gated: false,
        rows: [readRow("o1", 7)],
    };

    test("a well-formed read yields typed rows and carries the truncated flag, absent as false", () => {
        const parsed = parseReadResponse(good);
        expect(parsed.state.kind).toBe("available");
        expect(parsed.payload?.rows[0]?.token).toEqual({ object_id: "o1", known_as_of: 7 });
        expect(parsed.payload?.truncated).toBe(false);
        expect(parseReadResponse({ ...good, truncated: true }).payload?.truncated).toBe(true);
        expect(parsed.payload).not.toHaveProperty("block_left_out");
        for (const block_left_out of [[], ["a"]])
            expect(parseReadResponse({ ...good, block_left_out }).payload).toMatchObject({
                block_left_out,
            });
    });

    test("a page that names one object twice is refused whole", () => {
        const twice = (id: string) =>
            parseReadResponse({
                ...good,
                rows: [
                    { ...readRow("o1", 7), labeled: true },
                    { ...readRow(id, 7), labeled: false, visibility: "visible" },
                ],
            });
        expect(twice("o2").payload?.rows.map((row) => row.labeled)).toEqual([true, false]);
        expect(twice("o1").payload).toBeNull();
        expect(twice("o1").state.kind).not.toBe("available");
    });

    test("a decision row is typed and a non-decision object carries no decision", () => {
        const decision = {
            decision_kind: "memory",
            payload: { summary: "s", rationale: "r" },
        };
        const parsed = parseReadResponse({
            ...good,
            rows: [
                { ...readRow("o1", 7), decision },
                { ...readRow("o2", 7, { object_kind: "observation" }), decision: null },
            ],
        });
        expect(parsed.payload?.rows[0]?.decision).toEqual(decision);
        expect(parsed.payload?.rows[1]).not.toHaveProperty("decision");
    });

    test("a decision's stored author and applies_to are carried, and one that is present and no string fails the reply", () => {
        const texts = { summary: "s", rationale: "r" };
        const read = (names: object) => {
            const decision = { decision_kind: "memory", payload: { ...texts, ...names } };
            return parseReadResponse({ ...good, rows: [{ ...readRow("o1", 7), decision }] });
        };
        for (const names of [
            { author: "alice", applies_to: "bob" },
            { author: "alice" },
            { applies_to: "bob" },
        ]) {
            const payload = read(names).payload?.rows[0]?.decision?.payload;
            expect(payload).toStrictEqual({ ...texts, ...names });
        }
        for (const names of [
            { author: null },
            { applies_to: null },
            { author: 7 },
            { applies_to: ["bob"] },
        ]) {
            expect(read(names).state).toEqual(UNRECOGNIZED);
        }
    });

    test("a non-available state carries no payload", () => {
        const parsed = parseReadResponse({
            state: { kind: "abstained", lag_positions: 9, oldest_unconsumed_age_ms: 1 },
        });
        expect(parsed.state).toEqual({
            kind: "abstained",
            lag_positions: 9,
            oldest_unconsumed_age_ms: 1,
        });
        expect(parsed.payload).toBeNull();
    });

    test("isMemoryDecisionRow selects decision rows by domain and narrows the decision", () => {
        const parsed = parseReadResponse({
            ...good,
            rows: [
                {
                    ...readRow("o1", 7),
                    decision: {
                        decision_kind: "REJECTED_APPROACH",
                        payload: { summary: "s", rationale: "r" },
                    },
                },
                readRow("o2", 7, { domain_id: "other" }),
                { ...readRow("o3", 7, { object_kind: "observation" }), decision: null },
            ],
        });
        const rows = parsed.payload?.rows ?? [];
        const memory = rows.filter(isMemoryDecisionRow);
        expect(memory.map((row) => row.decision.decision_kind)).toEqual(["REJECTED_APPROACH"]);
    });

    test.each([
        ["known_as_of as string", { ...good, known_as_of: "7" }],
        ["negative tip", { ...good, tip: -1 }],
        ["rows not an array", { ...good, rows: {} }],
        ["truncated as string", { ...good, truncated: "yes" }],
        ["block_left_out as a number", { ...good, block_left_out: 1 }],
        ["block_left_out of numbers", { ...good, block_left_out: [1] }],
        ["row token disagrees with known_as_of", { ...good, rows: [readRow("o1", 6)] }],
        [
            "row with unknown sensitivity",
            { ...good, rows: [readRow("o1", 7, { sensitivity: "x" })] },
        ],
        ["row missing object field", { ...good, rows: [readRow("o1", 7, { domain_id: 3 })] }],
        [
            "row with a negative source_revision",
            { ...good, rows: [readRow("o1", 7, { source_revision: -1 })] },
        ],
        [
            "row invalidated at its creation sequence",
            {
                ...good,
                rows: [readRow("o1", 7, { created_commit_seq: 3, invalidated_commit_seq: 3 })],
            },
        ],
        [
            "row invalidated before its creation sequence",
            {
                ...good,
                rows: [readRow("o1", 7, { created_commit_seq: 3, invalidated_commit_seq: 2 })],
            },
        ],
        [
            "row with bad visibility",
            { ...good, rows: [{ ...readRow("o1", 7), visibility: "shown" }] },
        ],
        [
            "row that says it is hidden",
            { ...good, rows: [{ ...readRow("o1", 7), visibility: "hidden", labeled: false }] },
        ],
        [
            "row that says it is secret",
            { ...good, rows: [readRow("o1", 7, { sensitivity: "secret" })] },
        ],
        [
            "labeled row whose flag says otherwise",
            { ...good, rows: [{ ...readRow("o1", 7), labeled: false }] },
        ],
        [
            "visible row with the flag of a labeled one",
            { ...good, rows: [{ ...readRow("o1", 7), visibility: "visible" }] },
        ],
        [
            "decision object without its decision row",
            { ...good, rows: [{ ...readRow("o1", 7), decision: undefined }] },
        ],
        [
            "row with a decision missing its rationale",
            {
                ...good,
                rows: [
                    {
                        ...readRow("o1", 7),
                        decision: { decision_kind: "memory", payload: { summary: "s" } },
                    },
                ],
            },
        ],
    ])("%s parses to unrecognized_state", (_label, raw) => {
        const parsed = parseReadResponse(raw);
        expect(parsed.state).toEqual(UNRECOGNIZED);
        expect(parsed.payload).toBeNull();
    });
});

describe("parseStaleMarks", () => {
    test("names the ids whose own head is outdated and those whose own head is disputed, and refuses an answer that does not stand beside the ids", () => {
        const resolved = (head_id: string, caution?: string) => ({
            state: "resolved",
            head_id,
            ...(caution === undefined ? {} : { caution }),
        });
        const chains = [
            resolved("disputed", "disputed"),
            resolved("stale", "outdated"),
            resolved("inferred", "inferred"),
            // The caution is the one of the memory that replaced this one.
            resolved("successor", "outdated"),
            resolved("successor", "disputed"),
            resolved("plain"),
            // An id that is absent has no caution, whatever stands beside it.
            { state: "absent", head_id: "gone", caution: "outdated" },
            { state: "absent", head_id: "away", caution: "disputed" },
        ];
        const ids = [
            "disputed",
            "stale",
            "inferred",
            "replaced",
            "redone",
            "plain",
            "gone",
            "away",
        ];
        const state = { kind: "available" };
        expect(parseStaleMarks({ state, chains }, ids)).toEqual({
            state: { kind: "available" },
            payload: { stale: ["stale"], disputed: ["disputed"] },
        });
        for (const wrong of [
            undefined,
            chains.slice(1),
            [...chains, { state: "absent" }],
            [...chains.slice(1), null],
            // The daemon ran out of a bound, and says nothing of this one.
            [...chains.slice(1), { state: "unresolved" }],
            [...chains.slice(1), {}],
            [...chains.slice(1), { state: "later", head_id: "gone" }],
            [...chains.slice(1), { state: "resolved" }],
            [...chains.slice(1), resolved("gone", "loud")],
        ]) {
            expect(parseStaleMarks({ state, chains: wrong }, ids)).toEqual({
                state: UNRECOGNIZED,
                payload: null,
            });
        }
    });
});

test("only the same live head answers the contest-mark check", () => {
    const resolved = (head_id: string, caution?: string, head_live = true) => ({
        state: "resolved",
        head_id,
        head_live,
        caution,
    });
    const ids = [
        "stale",
        "disputed",
        "active",
        "visible",
        "moved",
        "retired",
        "absent",
        "unread",
        "unknown",
    ];
    const chains = [
        resolved("stale", "outdated"),
        resolved("disputed", "disputed"),
        resolved("active", "inferred"),
        resolved("visible"),
        resolved("successor"),
        resolved("retired", undefined, false),
        { state: "absent" },
        { state: "unresolved" },
        resolved("unknown", "another-caution"),
    ];
    expect(parseContestMarks({ state: { kind: "available" }, chains }, ids)).toStrictEqual({
        state: { kind: "available" },
        payload: {
            marked: ["stale", "disputed"],
            unread: ["moved", "retired", "absent", "unread", "unknown"],
        },
    });
});

describe("parseCommitResponse", () => {
    test("a receipt is typed", () => {
        const parsed = parseCommitResponse({
            state: { kind: "available" },
            receipt: { commit_seq: 3, replayed: true },
            known_as_of: 3,
            tokens: [{ object_id: "o1", known_as_of: 3 }],
            merged: ["o1"],
        });
        expect(parsed.payload).toEqual({
            receipt: { commit_seq: 3, replayed: true },
            known_as_of: 3,
            tokens: [{ object_id: "o1", known_as_of: 3 }],
            merged: ["o1"],
            dispositions: [],
        });
    });

    test("dispositions are typed and a malformed entry fails the whole reply", () => {
        const disposition = {
            object_id: "o1",
            event: "quarantine",
            outcome: "quarantine",
            previous_disposition: "active",
            disposition: "quarantined",
            denied: false,
        };
        const parsed = parseCommitResponse({
            state: { kind: "available" },
            receipt: { commit_seq: 3, replayed: false },
            known_as_of: 3,
            tokens: [{ object_id: "o1", known_as_of: 3 }],
            merged: [],
            dispositions: [disposition],
        });
        expect(parsed.payload?.dispositions).toEqual([disposition]);
        const malformed = parseCommitResponse({
            state: { kind: "available" },
            receipt: { commit_seq: 3, replayed: false },
            known_as_of: 3,
            tokens: [],
            merged: [],
            dispositions: [{ ...disposition, event: "approve" }],
        });
        expect(malformed.state).toEqual(UNRECOGNIZED);
        expect(malformed.payload).toBeNull();
    });

    test("a daemon that omits merged reports no merges", () => {
        const parsed = parseCommitResponse({
            state: { kind: "available" },
            receipt: { commit_seq: 3, replayed: false },
            known_as_of: 3,
            tokens: [],
        });
        expect(parsed.payload?.merged).toEqual([]);
    });

    test.each([
        ["fractional commit_seq", { commit_seq: 1.5, replayed: false }],
        ["replayed not boolean", { commit_seq: 1, replayed: "no" }],
        ["receipt missing", undefined],
    ])("%s parses to unrecognized_state", (_label, receipt) => {
        const parsed = parseCommitResponse({
            state: { kind: "available" },
            receipt,
            known_as_of: 1,
            tokens: [],
        });
        expect(parsed.state).toEqual(UNRECOGNIZED);
    });

    test.each([
        ["known_as_of behind the receipt", { known_as_of: 2 }],
        ["known_as_of ahead of the receipt", { known_as_of: 4 }],
        ["known_as_of missing", { known_as_of: undefined }],
        ["a token behind the receipt", { tokens: [{ object_id: "o1", known_as_of: 2 }] }],
        ["a token ahead of the receipt", { tokens: [{ object_id: "o1", known_as_of: 4 }] }],
        ["merged not an array", { merged: "o1" }],
        ["merged with a non-string", { merged: ["o1", 7] }],
    ])("%s parses to unrecognized_state", (_label, override) => {
        const parsed = parseCommitResponse({
            state: { kind: "available" },
            receipt: { commit_seq: 3, replayed: false },
            known_as_of: 3,
            tokens: [{ object_id: "o1", known_as_of: 3 }],
            merged: [],
            ...override,
        });
        expect(parsed.state).toEqual(UNRECOGNIZED);
        expect(parsed.payload).toBeNull();
    });

    test("a conflict passes through untouched", () => {
        const parsed = parseCommitResponse({ state: { kind: "conflict", reason: "retracted" } });
        expect(parsed.state).toEqual({ kind: "conflict", reason: "retracted" });
        expect(parsed.payload).toBeNull();
    });
});

describe("parsePreviewResponse", () => {
    const preview = {
        object_id: "o1",
        event: "mark_stale",
        outcome: "deny",
        previous_disposition: "active",
        disposition: "stale",
        denied: false,
        current: { auto_inject: "visible", auto_search: "visible", explicit_search: "visible" },
        projected: { auto_inject: "hidden", auto_search: "hidden", explicit_search: "labeled" },
        visibility_changes: true,
    };

    test("previews are typed with both surface verdicts", () => {
        const parsed = parsePreviewResponse({
            state: { kind: "available" },
            known_as_of: 7,
            previews: [preview],
        });
        expect(parsed.payload).toEqual({ known_as_of: 7, previews: [preview] });
    });

    test("an unknown surface verdict, a missing flag, or a flag that contradicts the verdicts fails the reply", () => {
        for (const broken of [
            { ...preview, current: { ...preview.current, auto_inject: "shown" } },
            { ...preview, projected: undefined },
            { ...preview, visibility_changes: "yes" },
            // Served surfaces would hide, so the flag must be true; a false flag would skip the confirmation.
            { ...preview, visibility_changes: false },
            // A hidden object becoming labeled changes nothing served, so the flag must be false.
            {
                ...preview,
                current: {
                    auto_inject: "hidden",
                    auto_search: "hidden",
                    explicit_search: "hidden",
                },
                visibility_changes: true,
            },
        ]) {
            const parsed = parsePreviewResponse({
                state: { kind: "available" },
                known_as_of: 7,
                previews: [broken],
            });
            expect(parsed.state).toEqual(UNRECOGNIZED);
            expect(parsed.payload).toBeNull();
        }
    });

    test("a replayed identity carries the receipt and no previews", () => {
        const replayed = parsePreviewResponse({
            state: { kind: "available" },
            known_as_of: 7,
            receipt: { commit_seq: 5, replayed: true },
            previews: [],
        });
        expect(replayed.payload).toEqual({
            known_as_of: 7,
            previews: [],
            receipt: { commit_seq: 5, replayed: true },
        });
        const contradictory = parsePreviewResponse({
            state: { kind: "available" },
            known_as_of: 7,
            receipt: { commit_seq: 5, replayed: true },
            previews: [preview],
        });
        expect(contradictory.state).toEqual(UNRECOGNIZED);
    });

    test("a non-available state carries no payload", () => {
        const parsed = parsePreviewResponse({ state: { kind: "invalid", reason: "not_found" } });
        expect(parsed.state).toEqual({ kind: "invalid", reason: "not_found" });
        expect(parsed.payload).toBeNull();
    });
});

describe("parseQueryResponse", () => {
    const lanes = {
        exact: { status: "complete" },
        lexical: { status: "complete" },
        dense: { status: "complete" },
    };
    function ranking(positions: number[]) {
        return {
            kind: "fused",
            degraded: false,
            truncated: false,
            lanes,
            entries: positions.map((position, index) => ({
                occurrence_id: `occ-${index}`,
                position,
                score: 0.5,
                lanes: { dense: { position, raw: 0.5 } },
            })),
        };
    }

    test("keeps the fused positions of survivors the daemon filtered around", () => {
        const parsed = parseQueryResponse(ranking([2, 4, 5]));
        expect(parsed.state).toEqual({ kind: "available" });
        if (parsed.payload?.kind !== "fused") throw new Error("expected a fused ranking");
        expect(parsed.payload.entries.map((entry) => entry.position)).toEqual([2, 4, 5]);
    });

    test("keeps every further bound a lane names beside its deciding reason", () => {
        const lexical = { status: "incomplete", reason: "common_terms", also: ["rank_budget"] };
        const parsed = parseQueryResponse({ ...ranking([1]), lanes: { ...lanes, lexical } });
        if (parsed.payload?.kind !== "fused") throw new Error("expected a fused ranking");
        expect(parsed.payload.lanes.lexical).toEqual(lexical);
        expect(parsed.payload.lanes.exact).toEqual({ status: "complete", reason: null, also: [] });
        for (const also of ["rank_budget", [1], ["rank_budget", null]]) {
            const lanes = { ...ranking([1]).lanes, lexical: { ...lexical, also } };
            expect(parseQueryResponse({ ...ranking([1]), lanes })).toEqual({
                state: UNRECOGNIZED,
                payload: null,
            });
        }
    });

    test("refuses positions that repeat, go backwards, or start below one", () => {
        for (const positions of [[1, 1], [3, 2], [0]]) {
            expect(parseQueryResponse(ranking(positions))).toEqual({
                state: UNRECOGNIZED,
                payload: null,
            });
        }
    });

    test("keeps a daemon state-only envelope's typed state", () => {
        for (const state of [
            { kind: "unavailable", reason: "store_starting" },
            { kind: "unavailable", reason: "store_unsupported" },
            { kind: "invalid", reason: "project_mismatch" },
        ]) {
            expect(parseQueryResponse({ state })).toEqual({ state, payload: null });
        }
    });

    test("refuses an envelope whose state is malformed or claims availability without a ranking", () => {
        expect(parseQueryResponse({ state: { kind: "unavailable", reason: "made_up" } })).toEqual({
            state: UNRECOGNIZED,
            payload: null,
        });
        expect(parseQueryResponse({ state: { kind: "available" } })).toEqual({
            state: UNRECOGNIZED,
            payload: null,
        });
    });
});

describe("parseChainHeads", () => {
    const state = { kind: "available" };

    test("reads each entry apart, and gives a head for a live one alone", () => {
        const resolved = { state: "resolved", head_id: "newest", head_live: true };
        const chains = [
            { state: "absent" },
            resolved,
            { state: "unresolved" },
            { ...resolved, head_id: "itself" },
            { ...resolved, head_live: false },
            { ...resolved, head_live: "true" },
            { ...resolved, head_id: 7 },
            { ...resolved, state: "moved" },
        ];
        const ids = ["gone", "first", "bound", "itself", "retired", "text", "number", "word"];
        const { payload } = parseChainHeads({ state, chains }, ids);
        expect([...(payload?.heads ?? [])]).toEqual([
            ["first", "newest"],
            ["itself", "itself"],
        ]);
    });

    test("reads the reply that the daemon's own tests hold", () => {
        const head = "chain-l-1025";
        const ids = [head, head, "never-written", "decision-object-1"];
        const { payload } = parseChainHeads(chainReply, ids);
        expect([...(payload?.heads ?? [])]).toEqual([[head, head]]);
    });

    test("refuses an answer that does not stand beside the ids, and keeps the daemon's state", () => {
        for (const chains of [undefined, [], [{ state: "absent" }, { state: "absent" }], [null]]) {
            expect(parseChainHeads({ state, chains }, ["one"])).toEqual({
                state: UNRECOGNIZED,
                payload: null,
            });
        }
        const starting = { kind: "unavailable", reason: "store_starting" } as const;
        expect(parseChainHeads({ state: starting }, ["one"])).toEqual({
            state: starting,
            payload: null,
        });
    });
});

describe("parseChainEnds", () => {
    const state = { kind: "available" };

    test("gives each resolved id its head and whether it lives, and no other entry", () => {
        const resolved = { state: "resolved", head_id: "newest", head_live: true };
        const chains = [
            { state: "absent" },
            resolved,
            { state: "unresolved" },
            { ...resolved, head_id: "retired", head_live: false },
            { ...resolved, head_live: false },
            { ...resolved, head_live: "false" },
            { ...resolved, head_live: undefined },
            { ...resolved, head_id: 7 },
            { ...resolved, state: "moved" },
        ];
        const ids = [
            "gone",
            "first",
            "bound",
            "retired",
            "older",
            "text",
            "none",
            "number",
            "word",
        ];
        const { payload } = parseChainEnds({ state, chains }, ids);
        expect([...(payload?.ends ?? [])]).toEqual([
            ["first", { head: "newest", live: true }],
            ["retired", { head: "retired", live: false }],
            ["older", { head: "newest", live: false }],
        ]);
    });
});

describe("parseReplacement", () => {
    const state = { kind: "available" };
    const chains = [{ state: "resolved", head_id: "newest", head_live: true }];
    const read = (answer: object, id = "first") =>
        parseReplacement({ state, chains, ...answer }, [id]).payload;

    test("gives the commit that replaced the id, and whether the id ends its chain", () => {
        const replaced = [{ seq: 7, at_ms: 1_000 }];
        expect(read({ replaced })).toEqual({ replaced: { seq: 7, atMs: 1_000, isLast: false } });
        expect(read({ replaced }, "newest")?.replaced?.isLast).toBe(true);
    });

    test("gives none where the answer names none in the documented form", () => {
        for (const replaced of [
            undefined,
            {},
            [],
            [null],
            [{ seq: 7 }],
            [{ seq: "7", at_ms: 1_000 }],
            [{ seq: 7, at_ms: -1 }],
        ])
            expect(read({ replaced })).toEqual({});
        expect(read({ chains: [], replaced: [{ seq: 7, at_ms: 1_000 }] })).toBeNull();
    });
});
