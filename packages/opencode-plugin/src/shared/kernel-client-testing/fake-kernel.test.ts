import { describe, expect, it } from "bun:test";
import {
    KernelClient,
    type KernelTransportCall,
    MAX_COMMIT_OPERATIONS,
    MAX_COMMIT_TOKENS,
} from "../kernel-client";
import { FakeKernel, FakeKernelTransport } from "./fake-kernel";

function commitCall(operations: unknown[]): KernelTransportCall {
    return {
        sessionId: "session",
        projectRoot: "/repo",
        method: "kernel.commit",
        body: {
            intent: { operation_key: "op-key", request_digest: "digest" },
            tokens: [],
            operations,
            source_kind: "assistant",
        },
    };
}

function decisionSpec(objectId: string): Record<string, unknown> {
    return {
        object_id: objectId,
        domain_id: "memory",
        source_id: "eidnara_memory",
        source_revision: 2,
        decision_kind: "ARCHITECTURE",
        payload: { summary: "summary", rationale: "rationale" },
    };
}

describe("FakeKernel disposition tokens", () => {
    it("advances the token for an object inserted and disposed in one envelope, not for a disposition alone", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_old",
            decision_kind: "ARCHITECTURE",
            summary: "old",
        });
        const before = kernel.tip;
        const reply = kernel.reply(
            commitCall([
                { op: "insert_decision", spec: decisionSpec("mem_new") },
                { op: "disposition", object_id: "mem_new", event: "mark_stale" },
                { op: "disposition", object_id: "mem_old", event: "mark_stale" },
            ]),
        );
        expect(reply).toMatchObject({ state: { kind: "available" } });
        expect(kernel.lastChange.get("mem_new")).toBe(kernel.tip);
        expect(kernel.lastChange.get("mem_old")).toBe(before);
        expect(kernel.objects.get("mem_new")?.disposition).toBe("stale");
        expect(kernel.objects.get("mem_old")?.disposition).toBe("stale");
    });

    it("serves a read at an earlier as_of with the disposition held then, not the tip's", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_v",
            decision_kind: "ARCHITECTURE",
            summary: "verified",
            labeled: false,
        });
        const before = kernel.tip;
        kernel.reply(commitCall([{ op: "disposition", object_id: "mem_v", event: "quarantine" }]));
        expect(kernel.objects.get("mem_v")?.disposition).toBe("quarantined");
        const historical = kernel.reply(
            readCall({ surface: "auto_inject", as_of: before }),
        ) as ReadReply & { rows: { visibility: string }[] };
        expect(historical.rows.map((row) => row.object.object_id)).toEqual(["mem_v"]);
        expect(historical.rows[0]?.visibility).toBe("visible");
        const current = kernel.reply(readCall({ surface: "auto_inject" })) as ReadReply;
        expect(current.rows).toEqual([]);
    });
});

describe("FakeKernel commit prevalidation", () => {
    it("rejects two inserts of one id in a single envelope and applies nothing", () => {
        const kernel = new FakeKernel();
        const reply = kernel.reply(
            commitCall([
                { op: "insert_decision", spec: decisionSpec("mem_dup") },
                { op: "insert_decision", spec: decisionSpec("mem_dup") },
            ]),
        );
        expect(reply).toEqual({ state: { kind: "invalid", reason: "already_exists" } });
        expect(kernel.objects.size).toBe(0);
        expect(kernel.tip).toBe(0);
    });

    it("accepts several supersessions sharing one survivor id", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "ARCHITECTURE",
            summary: "first",
        });
        kernel.seedDecision({
            object_id: "mem_b",
            decision_kind: "ARCHITECTURE",
            summary: "second",
        });
        const reply = kernel.reply(
            commitCall([
                {
                    op: "supersede_decision",
                    replaced_object_id: "mem_a",
                    spec: decisionSpec("mem_survivor"),
                },
                {
                    op: "supersede_decision",
                    replaced_object_id: "mem_b",
                    spec: decisionSpec("mem_survivor"),
                },
            ]),
        ) as { state: { kind: string } };
        expect(reply.state).toEqual({ kind: "available" });
        expect(kernel.objects.get("mem_a")?.superseded_by).toBe("mem_survivor");
        expect(kernel.objects.get("mem_b")?.superseded_by).toBe("mem_survivor");
        expect(kernel.objects.get("mem_survivor")?.invalidated_commit_seq).toBeNull();
    });

    it("answers not_found for a replacement id another project holds", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "ARCHITECTURE",
            summary: "ours",
            projectRoot: "/repo",
        });
        kernel.seedDecision({
            object_id: "mem_theirs",
            decision_kind: "ARCHITECTURE",
            summary: "theirs",
            projectRoot: "/elsewhere",
        });
        const reply = kernel.reply(
            commitCall([
                {
                    op: "supersede_decision",
                    replaced_object_id: "mem_a",
                    spec: decisionSpec("mem_theirs"),
                },
            ]),
        );
        expect(reply).toEqual({ state: { kind: "invalid", reason: "not_found" } });
        expect(kernel.objects.get("mem_a")?.invalidated_commit_seq).toBeNull();
    });

    it("floors a non-fold successor's sensitivity at its predecessor's", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "ARCHITECTURE",
            summary: "guarded",
            sensitivity: "sensitive",
        });
        const reply = kernel.reply(
            commitCall([
                {
                    op: "supersede_decision",
                    replaced_object_id: "mem_a",
                    spec: { ...decisionSpec("mem_b"), sensitivity: "normal" },
                },
            ]),
        ) as { state: { kind: string }; merged: string[] };
        expect(reply.state).toEqual({ kind: "available" });
        expect(reply.merged).toEqual([]);
        expect(kernel.objects.get("mem_b")?.sensitivity).toBe("sensitive");
    });
});

function readCall(body: Record<string, unknown>): KernelTransportCall {
    return {
        sessionId: "session",
        projectRoot: "/repo",
        method: "kernel.read",
        body: { surface: "explicit_search", gated: false, ...body },
    };
}

interface ReadReply {
    truncated: boolean;
    rows: { object: { object_id: string } }[];
}

function seedThree(kernel: FakeKernel): void {
    kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "oldest" });
    kernel.seedDecision({ object_id: "mem_b", decision_kind: "ARCHITECTURE", summary: "middle" });
    kernel.seedDecision({ object_id: "mem_c", decision_kind: "ARCHITECTURE", summary: "newest" });
}

describe("FakeKernel read filtering and row cap", () => {
    it("refuses each member of a matching page, which it does not serve, with invalid_params, and reads a null member as absent", () => {
        const kernel = new FakeKernel();
        seedThree(kernel);
        for (const members of [
            { matching: "oldest" },
            { matching: "" },
            { decisions_of: "memory" },
            { max_rows: 2 },
            { max_rows: 0 },
            { max_rows: "2" },
            { decisions_of: false },
            { matching: "oldest", decisions_of: "memory", max_rows: 2 },
            { top: 10 },
            { top: 0 },
            { room: 0 },
        ]) {
            expect(() => kernel.reply(readCall(members))).toThrow(
                expect.objectContaining({ kind: "terminal", code: "invalid_params" }),
            );
        }
        const plain = kernel.reply(readCall({})) as ReadReply;
        expect(plain.rows.map((row) => row.object.object_id)).toEqual(["mem_c", "mem_b", "mem_a"]);
        const nulls = { matching: null, decisions_of: null, max_rows: null, top: null, room: null };
        expect(kernel.reply(readCall(nulls))).toEqual(plain);
        expect(kernel.reply(readCall({ matching: undefined }))).toEqual(plain);
    });

    it("scopes rows to the object_ids filter", () => {
        const kernel = new FakeKernel();
        seedThree(kernel);
        const reply = kernel.reply(readCall({ object_ids: ["mem_b"] })) as ReadReply;
        expect(reply.rows.map((row) => row.object.object_id)).toEqual(["mem_b"]);
        expect(reply.truncated).toBe(false);
    });

    it("caps unfiltered reads to the newest rows and flags truncation", () => {
        const kernel = new FakeKernel();
        seedThree(kernel);
        kernel.readRowCap = 2;
        const reply = kernel.reply(readCall({})) as ReadReply;
        expect(reply.rows.map((row) => row.object.object_id)).toEqual(["mem_c", "mem_b"]);
        expect(reply.truncated).toBe(true);
    });

    it("serves rows newest first, then by object id within one commit", () => {
        // The daemon's serving order, which its row cap and byte budget truncate as a prefix; a lexicographic order would rank an old `mem_a` above a newer `mem_z` and change which rows a cap keeps.
        const kernel = new FakeKernel();
        kernel.seedDecision({ object_id: "mem_z", decision_kind: "ARCHITECTURE", summary: "old" });
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "new" });
        const sameCommit = kernel.reply(
            commitCall([
                { op: "insert_decision", spec: decisionSpec("mem_m") },
                { op: "insert_decision", spec: decisionSpec("mem_k") },
            ]),
        ) as { state: { kind: string } };
        expect(sameCommit.state).toEqual({ kind: "available" });
        const reply = kernel.reply(readCall({})) as ReadReply;
        expect(reply.rows.map((row) => row.object.object_id)).toEqual([
            "mem_k",
            "mem_m",
            "mem_a",
            "mem_z",
        ]);
    });

    it("leaves a filtered read uncapped by the unfiltered row cap", () => {
        // A filter names at most `MAX_READ_OBJECT_IDS` rows, far under the daemon's newest-rows cap, so only the byte budget can truncate it.
        const kernel = new FakeKernel();
        seedThree(kernel);
        kernel.readRowCap = 1;
        const reply = kernel.reply(
            readCall({ object_ids: ["mem_a", "mem_b", "mem_c"] }),
        ) as ReadReply;
        expect(reply.rows.map((row) => row.object.object_id)).toEqual(["mem_c", "mem_b", "mem_a"]);
        expect(reply.truncated).toBe(false);
    });

    it("truncates a filtered read to the newest prefix under the filtered cap alone", () => {
        const kernel = new FakeKernel();
        seedThree(kernel);
        kernel.filteredReadRowCap = 2;
        const reply = kernel.reply(
            readCall({ object_ids: ["mem_a", "mem_b", "mem_c"] }),
        ) as ReadReply;
        expect(reply.rows.map((row) => row.object.object_id)).toEqual(["mem_c", "mem_b"]);
        expect(reply.truncated).toBe(true);
    });

    it("applies the id filter before the row cap, so a filtered read reaches a dropped row", () => {
        const kernel = new FakeKernel();
        seedThree(kernel);
        kernel.readRowCap = 2;
        const reply = kernel.reply(readCall({ object_ids: ["mem_a"] })) as ReadReply;
        expect(reply.rows.map((row) => row.object.object_id)).toEqual(["mem_a"]);
        expect(reply.truncated).toBe(false);
    });
});

function commitCallWith(
    operations: unknown[],
    fields: Record<string, unknown>,
    operationKey = "op-key",
): KernelTransportCall {
    const call = commitCall(operations);
    const body = call.body as Record<string, unknown>;
    const intent = body.intent as Record<string, unknown>;
    return {
        ...call,
        body: { ...body, intent: { ...intent, operation_key: operationKey }, ...fields },
    };
}

describe("FakeKernel admission classes", () => {
    const insert = [{ op: "insert_decision", spec: decisionSpec("mem_new") }];

    it("refuses a source or taint class above the derived one as class_over_declared and applies nothing", () => {
        for (const fields of [
            { asserted_source_class: "explicit_user" },
            { asserted_taint_class: "current_code" },
        ]) {
            const kernel = new FakeKernel();
            const reply = kernel.reply(commitCallWith(insert, fields));
            expect(reply).toEqual({ state: { kind: "invalid", reason: "class_over_declared" } });
            expect(kernel.objects.size).toBe(0);
            expect(kernel.tip).toBe(0);
        }
    });

    it("answers invalid_input to an operation it does not serve, an erase among them", () => {
        for (const operation of [
            { op: "erase_decision", object_id: "mem_old", operator_id: "operator" },
            { op: "refer_reference", key: "key", revision: 1, order: 1, fields: ["field"] },
            { op: "retire_reference", key: "key", revision: 1, order: 1 },
            { op: "no_such_operation" },
        ]) {
            const kernel = new FakeKernel();
            const reply = kernel.reply(commitCall([operation]));
            expect(reply).toEqual({ state: { kind: "invalid", reason: "invalid_input" } });
            expect(kernel.tip).toBe(0);
        }
    });

    it("refuses an unknown source_kind or class name as invalid_input", () => {
        const kernel = new FakeKernel();
        for (const fields of [
            { source_kind: "oracle" },
            { asserted_source_class: "oracle" },
            { asserted_taint_class: "oracle" },
            { asserted_source_class: 7 },
        ]) {
            const reply = kernel.reply(commitCallWith(insert, fields));
            expect(reply).toEqual({ state: { kind: "invalid", reason: "invalid_input" } });
        }
        expect(kernel.tip).toBe(0);
    });

    it("refuses a taint the derived source does not admit as invalid_input", () => {
        // A `user` write derives `user_inferred`; `repo_untrusted_text` ranks below it but is not a taint `model_inference` admits.
        const kernel = new FakeKernel();
        const reply = kernel.reply(
            commitCallWith(insert, {
                source_kind: "user",
                asserted_taint_class: "repo_untrusted_text",
            }),
        );
        expect(reply).toEqual({ state: { kind: "invalid", reason: "invalid_input" } });
        expect(kernel.tip).toBe(0);
    });

    it("admits the derived pair asserted explicitly and a taint at or below it", () => {
        const kernel = new FakeKernel();
        const derived = kernel.reply(
            commitCallWith(
                insert,
                {
                    asserted_source_class: "model_inference",
                    asserted_taint_class: "assistant_inference",
                },
                "derived",
            ),
        ) as { state: { kind: string } };
        expect(derived.state).toEqual({ kind: "available" });
        const lowered = kernel.reply(
            commitCallWith(
                [{ op: "insert_decision", spec: decisionSpec("mem_personal") }],
                { source_kind: "user", asserted_taint_class: "personal" },
                "lowered",
            ),
        ) as { state: { kind: string } };
        expect(lowered.state).toEqual({ kind: "available" });
        expect(kernel.objects.get("mem_personal")?.source_kind).toBe("user");
        expect(kernel.tip).toBe(2);
    });

    it("refuses an over-declared class before consulting the receipt for a replayed key", () => {
        const kernel = new FakeKernel();
        const first = kernel.reply(commitCall(insert)) as { state: { kind: string } };
        expect(first.state).toEqual({ kind: "available" });
        const replay = kernel.reply(
            commitCallWith(insert, { asserted_source_class: "explicit_user" }),
        );
        expect(replay).toEqual({ state: { kind: "invalid", reason: "class_over_declared" } });
    });
});

describe("FakeKernel decision identity", () => {
    const withDecisionId = (objectId: string, decisionId: string) => ({
        ...decisionSpec(objectId),
        decision_id: decisionId,
    });

    it("refuses a second insert under a held decision_id even with a fresh object_id", () => {
        const kernel = new FakeKernel();
        const first = kernel.reply(
            commitCallWith(
                [{ op: "insert_decision", spec: withDecisionId("mem_a", "d1") }],
                {},
                "a",
            ),
        ) as { state: { kind: string } };
        expect(first.state).toEqual({ kind: "available" });
        const reply = kernel.reply(
            commitCallWith(
                [{ op: "insert_decision", spec: withDecisionId("mem_b", "d1") }],
                {},
                "b",
            ),
        );
        expect(reply).toEqual({ state: { kind: "invalid", reason: "already_exists" } });
        expect(kernel.objects.has("mem_b")).toBe(false);
        expect(kernel.tip).toBe(1);
    });

    it("refuses two inserts sharing a decision_id inside one envelope and applies nothing", () => {
        const kernel = new FakeKernel();
        const reply = kernel.reply(
            commitCall([
                { op: "insert_decision", spec: withDecisionId("mem_a", "d1") },
                { op: "insert_decision", spec: withDecisionId("mem_b", "d1") },
            ]),
        );
        expect(reply).toEqual({ state: { kind: "invalid", reason: "already_exists" } });
        expect(kernel.objects.size).toBe(0);
        expect(kernel.tip).toBe(0);
    });

    it("keeps a retired row's decision_id held", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_id: "d1",
            decision_kind: "ARCHITECTURE",
            summary: "first",
        });
        const retired = kernel.reply(
            commitCallWith([{ op: "retire_decision", object_id: "mem_a" }], {}, "retire"),
        ) as { state: { kind: string } };
        expect(retired.state).toEqual({ kind: "available" });
        const reply = kernel.reply(
            commitCallWith(
                [{ op: "insert_decision", spec: withDecisionId("mem_b", "d1") }],
                {},
                "reuse",
            ),
        );
        expect(reply).toEqual({ state: { kind: "invalid", reason: "already_exists" } });
    });

    it("lets a non-fold supersede carry a new decision_id and refuses a held one", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_id: "d1",
            decision_kind: "ARCHITECTURE",
            summary: "first",
        });
        const held = kernel.reply(
            commitCallWith(
                [
                    {
                        op: "supersede_decision",
                        replaced_object_id: "mem_a",
                        spec: withDecisionId("mem_b", "d1"),
                    },
                ],
                {},
                "held",
            ),
        );
        expect(held).toEqual({ state: { kind: "invalid", reason: "already_exists" } });
        expect(kernel.objects.get("mem_a")?.invalidated_commit_seq).toBeNull();
        const fresh = kernel.reply(
            commitCallWith(
                [
                    {
                        op: "supersede_decision",
                        replaced_object_id: "mem_a",
                        spec: withDecisionId("mem_b", "d2"),
                    },
                ],
                {},
                "fresh",
            ),
        ) as { state: { kind: string } };
        expect(fresh.state).toEqual({ kind: "available" });
        expect(kernel.objects.get("mem_a")?.superseded_by).toBe("mem_b");
    });
});

describe("FakeKernel envelope limits", () => {
    it("refuses more operations or tokens than the daemon carries, or a missing source_kind, with the invalid_params transport error", () => {
        const insert = [{ op: "insert_decision", spec: decisionSpec("mem_new") }];
        const overLimitOperations = Array.from({ length: MAX_COMMIT_OPERATIONS + 1 }, (_, i) => ({
            op: "insert_decision",
            spec: decisionSpec(`mem_${i}`),
        }));
        const overLimitTokens = Array.from({ length: MAX_COMMIT_TOKENS + 1 }, (_, i) => ({
            object_id: `mem_${i}`,
            known_as_of: 0,
        }));
        for (const call of [
            commitCall(overLimitOperations),
            commitCallWith(insert, { tokens: overLimitTokens }),
            commitCallWith(insert, { source_kind: undefined }),
        ]) {
            const kernel = new FakeKernel();
            expect(() => kernel.reply(call)).toThrow(
                expect.objectContaining({ kind: "terminal", code: "invalid_params" }),
            );
            expect(kernel.tip).toBe(0);
            expect(kernel.objects.size).toBe(0);
        }
    });

    it("surfaces the transport refusal through the client as invalid_input", async () => {
        const transport = new FakeKernelTransport();
        const client = new KernelClient({
            transport,
            enabled: true,
            sessionId: "session",
            projectRoot: "/repo",
        });
        const tokens = Array.from({ length: MAX_COMMIT_TOKENS + 1 }, (_, i) => ({
            object_id: `mem_${i}`,
            known_as_of: 0,
        }));
        // The client refuses the envelope itself before any transport call; a transport-driven reply exercises the fake's own refusal.
        const refusedByClient = await client.commit({
            actor: "assistant",
            operationId: "op-1",
            cause: "eidnara_memory",
            operations: [{ op: "insert_decision", spec: decisionSpec("mem_new") as never }],
            tokens,
        });
        expect(refusedByClient.state).toEqual({ kind: "invalid", reason: "invalid_input" });
        expect(transport.calls).toHaveLength(0);
        await expect(
            transport.call(
                commitCallWith([{ op: "insert_decision", spec: decisionSpec("mem_new") }], {
                    tokens,
                }),
            ),
        ).rejects.toMatchObject({ kind: "terminal", code: "invalid_params" });
    });
});

describe("FakeKernel on a route whose memory is off", () => {
    it("serves the user's list and marks, and answers every other call as the wire document says", () => {
        const kernel = new FakeKernel();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "PROJECT_RULES",
            summary: "a",
            labeled: false,
        });
        kernel.memoryOff = true;
        const call = (method: string, body: Record<string, unknown>) =>
            kernel.reply({ sessionId: "session", projectRoot: "/repo", method, body });
        const read = { surface: "explicit_search", gated: false };
        const empty = {
            state: { kind: "available" },
            known_as_of: 0,
            tip: 0,
            gated: false,
            truncated: false,
            rows: [],
        };
        expect(call("kernel.read", read)).toEqual(empty);
        expect(call("kernel.read", { ...read, user_list: false })).toEqual(empty);
        const listed = call("kernel.read", { ...read, user_list: true });
        expect((listed.rows as unknown[]).length).toBe(1);
        for (const refused of [{ surface: "none" }, { ...read, as_of: -1 }]) {
            expect(call("kernel.read", refused).state).toEqual({
                kind: "invalid",
                reason: "invalid_input",
            });
        }
        expect(call("kernel.chain", { ids: ["mem_a"] })).toEqual({
            state: { kind: "available" },
            chains: [{ state: "absent" }],
        });
        const mark = { op: "disposition", object_id: "mem_a", event: "mark_stale" };
        for (const operations of [
            [],
            [null],
            [{ op: "insert_decision", spec: decisionSpec("mem_new") }],
            [{ ...mark, approval_object_id: "approval-1" }],
            [mark, { op: "retire_decision", object_id: "mem_a" }],
        ]) {
            expect(kernel.reply(commitCall(operations)).state).toEqual({
                kind: "invalid",
                reason: "admission_policy",
            });
        }
        expect([kernel.tip, kernel.receipts.size]).toEqual([1, 0]);
        const marked = kernel.reply(commitCall([{ ...mark, approval_object_id: null }]));
        expect(marked.state).toEqual({ kind: "available" });
        expect(kernel.objects.get("mem_a")?.disposition).toBe("stale");
    });
});

describe("FakeKernel chain lookups", () => {
    it("names a live head that explicit search hides, and no served, labeled or retired one, as section 7.12 says", () => {
        const kernel = new FakeKernel();
        const seed = (object_id: string, labeled: boolean, disposition: "active" | "rejected") =>
            kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: object_id,
                labeled,
                disposition,
            });
        seed("mem_served", false, "active");
        seed("mem_labeled", true, "active");
        seed("mem_rejected", false, "rejected");
        seed("mem_gone", false, "rejected");
        const retire = [{ op: "retire_decision", object_id: "mem_gone" }];
        expect(kernel.reply(commitCall(retire)).state).toEqual({ kind: "available" });
        const ids = ["mem_served", "mem_labeled", "mem_rejected", "mem_gone"];
        const call = { sessionId: "session", projectRoot: "/repo", method: "kernel.chain" };
        expect(kernel.reply({ ...call, body: { ids } }).chains).toEqual([
            { state: "resolved", head_id: "mem_served", head_live: true },
            { state: "resolved", head_id: "mem_labeled", head_live: true, caution: "inferred" },
            { state: "resolved", head_id: "mem_rejected", head_live: true, head_hidden: true },
            { state: "resolved", head_id: "mem_gone", head_live: false },
        ]);
    });
});
