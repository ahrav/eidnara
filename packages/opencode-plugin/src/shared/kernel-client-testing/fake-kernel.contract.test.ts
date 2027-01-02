import { describe, expect, test } from "bun:test";
import commitAvailableCreate from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-available-create.json";
import commitAvailableDispositionDenied from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-available-disposition-denied.json";
import commitAvailableDispositionPreview from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-available-disposition-preview.json";
import commitAvailableDispositionQuarantine from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-available-disposition-quarantine.json";
import commitAvailableInsertPreview from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-available-insert-preview.json";
import commitAvailableMerge from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-available-merge.json";
import commitConflictAdvanced from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-conflict-known-as-of-advanced.json";
import commitInvalidAdmissionPolicy from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-invalid-admission-policy.json";
import commitInvalidAlreadyExists from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-invalid-already-exists.json";
import commitInvalidNotFound from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-invalid-not-found.json";
import commitInvalidProjectMismatch from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-invalid-project-mismatch.json";
import commitInvalidRevision from "../../../../../crates/daemon/tests/fixtures/kernel-routes/commit-invalid-revision-not-advanced.json";
import readAutoInjectEmpty from "../../../../../crates/daemon/tests/fixtures/kernel-routes/read-auto-inject-empty.json";
import readCrossProjectEmpty from "../../../../../crates/daemon/tests/fixtures/kernel-routes/read-cross-project-empty.json";
import readExplicitAfterCursor from "../../../../../crates/daemon/tests/fixtures/kernel-routes/read-explicit-search-after-cursor.json";
import readExplicitLabeled from "../../../../../crates/daemon/tests/fixtures/kernel-routes/read-explicit-search-labeled.json";
import {
    type DispositionEvent,
    KernelClient,
    type KernelTransportCall,
    type SourceKind,
} from "../kernel-client";
import { FakeKernel, FakeKernelTransport, fakeProjectScopeId } from "./fake-kernel";

/**
 * Every fixture is a reply the `recorded_*` tests in
 * `crates/daemon/tests/kernel_routes.rs` captured from the daemon after the
 * same steps this file drives against the fake. The daemon's store holds one
 * seeded domain commit before the plugin writes, so the fake starts at tip 1.
 */

const SEEDED_TIP = 1;
const PROJECT = "/tmp/contract-project";
const OTHER_PROJECT = "/tmp/contract-project-b";
const SESSION = "session-a";
/** The route test's `decision_spec(index)`. */
function decisionSpec(index: number) {
    return {
        decision_id: `decision-${index}`,
        object_id: `decision-object-${index}`,
        domain_id: "domain",
        decision_kind: "memory",
        payload: { summary: `decision ${index}`, rationale: `because ${index}` },
        source_id: "memory-lineage",
        source_revision: index,
    };
}
/** The route test's `wire_intent(key, ..)`: the key is the operation identity, the cause is audit text. */
function intent(operationId: string) {
    return { actor: "assistant", operationId, cause: "eidnara_memory" };
}

/** Keeps the raw reply of every call so a test can compare it with the recorded daemon bytes. */
class RecordingTransport extends FakeKernelTransport {
    readonly replies: unknown[] = [];

    override async call(args: KernelTransportCall): Promise<unknown> {
        const reply = await super.call(args);
        this.replies.push(reply);
        return reply;
    }

    lastReply(): unknown {
        return this.replies[this.replies.length - 1];
    }
}

function harness() {
    const kernel = new FakeKernel();
    kernel.tip = SEEDED_TIP;
    const transport = new RecordingTransport(kernel);
    const client = (projectRoot = PROJECT, sessionId = SESSION) =>
        new KernelClient({ transport, enabled: true, sessionId, projectRoot });
    return { kernel, transport, client };
}

/** The daemon embeds the digest of a temporary root in `scope_id`; the fixture carries a placeholder. */
function withScopePlaceholder(reply: unknown): unknown {
    const body = reply as { rows: { scope_id: string }[] };
    return {
        ...body,
        rows: body.rows.map((row) => {
            expect(row.scope_id).toBe(fakeProjectScopeId(PROJECT));
            return { ...row, scope_id: "project:<digest>" };
        }),
    };
}

async function createDecisionOne(h: ReturnType<typeof harness>): Promise<void> {
    const created = await h.client().create(decisionSpec(1), intent("create"));
    expect(created.state).toEqual({ kind: "available" });
}

describe("FakeKernel matches the daemon replies recorded in kernel_routes.rs", () => {
    test("a create answers the receipt, its token, and an empty merged list", async () => {
        const h = harness();
        await createDecisionOne(h);
        expect(h.transport.lastReply()).toEqual(commitAvailableCreate);
    });

    test("a plugin write is labeled on explicit_search", async () => {
        const h = harness();
        await createDecisionOne(h);
        const read = await h.client().read({ surface: "explicit_search" });
        expect(read.state).toEqual({ kind: "available" });
        expect(withScopePlaceholder(h.transport.lastReply())).toEqual(readExplicitLabeled);
    });

    test("the same write is absent from auto_inject", async () => {
        const h = harness();
        await createDecisionOne(h);
        await h.client().read({ surface: "auto_inject" });
        expect(h.transport.lastReply()).toEqual(readAutoInjectEmpty);
    });

    test("another project reads an empty explicit_search", async () => {
        const h = harness();
        await createDecisionOne(h);
        await h.client(OTHER_PROJECT, "session-b").read({ surface: "explicit_search" });
        expect(h.transport.lastReply()).toEqual(readCrossProjectEmpty);
    });

    test("a read after a cursor serves the older rows", async () => {
        const h = harness();
        // Decisions 3 and 4 share one commit, so the page after decision 3 starts inside that commit.
        for (const [key, indices] of [
            ["create-1", [1]],
            ["create-2", [2]],
            ["create-pair", [3, 4]],
        ] as const) {
            const created = await h.client().commit({
                ...intent(key),
                operations: indices.map((index) => ({
                    op: "insert_decision" as const,
                    spec: decisionSpec(index),
                })),
                tokens: [],
            });
            expect(created.state).toEqual({ kind: "available" });
        }
        const newest = await h.client().read({ surface: "explicit_search" });
        if (newest.state.kind !== "available") throw new Error("read unavailable");
        const cursor = (
            newest as { rows: { object: { created_commit_seq: number; object_id: string } }[] }
        ).rows[0]?.object;
        expect(cursor?.object_id).toBe("decision-object-3");
        await h.client().read({
            surface: "explicit_search",
            before: {
                createdCommitSeq: cursor?.created_commit_seq ?? 0,
                objectId: cursor?.object_id ?? "",
            },
        });
        // The request names the cursor with the field names the route test sends the daemon.
        expect((h.transport.calls.at(-1)?.body as { before?: unknown }).before).toEqual({
            created_commit_seq: 4,
            object_id: "decision-object-3",
        });
        expect(withScopePlaceholder(h.transport.lastReply())).toEqual(readExplicitAfterCursor);
    });

    test("refused commits answer with the state alone", async () => {
        const h = harness();
        await createDecisionOne(h);
        const n = h.kernel.tip;
        const changed = await h
            .client()
            .revise("decision-object-1", decisionSpec(2), intent("change"));
        expect(changed.state).toEqual({ kind: "available" });

        const stale = await h.client().commit({
            ...intent("stale"),
            operations: [{ op: "retire_decision", object_id: "decision-object-2" }],
            tokens: [{ object_id: "decision-object-2", known_as_of: n }],
        });
        expect(stale).toEqual(commitConflictAdvanced);

        const missing = await h.client().commit({
            ...intent("supersede-missing"),
            operations: [
                {
                    op: "supersede_decision",
                    replaced_object_id: "never-written",
                    spec: decisionSpec(3),
                },
            ],
            tokens: [],
        });
        expect(missing).toEqual(commitInvalidNotFound);

        const notAdvanced = await h.client().commit({
            ...intent("supersede-same-revision"),
            operations: [
                {
                    op: "supersede_decision",
                    replaced_object_id: "decision-object-2",
                    spec: { ...decisionSpec(3), source_revision: 2 },
                },
            ],
            tokens: [],
        });
        expect(notAdvanced).toEqual(commitInvalidRevision);
    });

    test("a client-shaped merge names the survivor once in merged", async () => {
        const h = harness();
        const created = await h.client().commit({
            ...intent("create"),
            operations: [1, 2, 3].map((index) => ({
                op: "insert_decision" as const,
                spec: decisionSpec(index),
            })),
            tokens: [],
        });
        expect(created.state).toEqual({ kind: "available" });
        const merged = await h
            .client()
            .merge(
                ["decision-object-1", "decision-object-2", "decision-object-3"],
                decisionSpec(4),
                intent("merge"),
            );
        expect(merged.state).toEqual({ kind: "available" });
        expect(h.transport.lastReply()).toEqual(commitAvailableMerge);
        // The receipt replays with the same merged list; explicit empty tokens skip the client's refresh read of the now-superseded targets.
        await h.client().commit({
            ...intent("merge"),
            operations: ["decision-object-1", "decision-object-2", "decision-object-3"].map(
                (objectId) => ({
                    op: "supersede_decision" as const,
                    replaced_object_id: objectId,
                    spec: decisionSpec(4),
                }),
            ),
            tokens: [],
        });
        expect(h.transport.lastReply()).toEqual({
            ...commitAvailableMerge,
            receipt: { ...commitAvailableMerge.receipt, replayed: true },
        });
        expect(h.kernel.liveRows().map((row) => row.object_id)).toEqual(["decision-object-4"]);
        for (const predecessor of ["decision-object-1", "decision-object-2", "decision-object-3"]) {
            expect(h.kernel.objects.get(predecessor)?.superseded_by).toBe("decision-object-4");
        }
    });

    test("a fold into a survivor below the sensitivity floor is admission_policy", async () => {
        const h = harness();
        const created = await h.client().commit({
            ...intent("create"),
            operations: [
                {
                    op: "insert_decision",
                    spec: { ...decisionSpec(1), sensitivity: "sensitive" },
                },
                { op: "insert_decision", spec: decisionSpec(2) },
            ],
            tokens: [],
        });
        expect(created.state).toEqual({ kind: "available" });
        const tip = h.kernel.tip;
        const laundered = await h
            .client()
            .revise("decision-object-1", decisionSpec(2), intent("fold-down"));
        expect(laundered).toEqual(commitInvalidAdmissionPolicy);
        expect(h.kernel.tip).toBe(tip);
    });

    test("a supersede into a retired in-project id is already_exists", async () => {
        const h = harness();
        const created = await h.client().commit({
            ...intent("create"),
            operations: [
                { op: "insert_decision", spec: decisionSpec(1) },
                { op: "insert_decision", spec: decisionSpec(2) },
            ],
            tokens: [],
        });
        expect(created.state).toEqual({ kind: "available" });
        const retired = await h.client().archive("decision-object-2", intent("retire"));
        expect(retired.state).toEqual({ kind: "available" });
        const tip = h.kernel.tip;
        const duplicate = await h
            .client()
            .revise("decision-object-1", decisionSpec(2), intent("supersede-retired"));
        expect(duplicate).toEqual(commitInvalidAlreadyExists);
        expect(h.kernel.tip).toBe(tip);
    });

    /** The route test's table: each event's outcome and resulting disposition. */
    const EVENT_TABLE = [
        ["mark_stale", "deny", "stale"],
        ["mark_disputed", "deny", "disputed"],
        ["explicit_reject", "reject", "rejected"],
        ["contradict", "deny", "contradicted"],
        ["quarantine", "quarantine", "quarantined"],
    ] as const;

    /** The route test's `disposition(..)`: a dispute cites a repository file. */
    function citation(event: DispositionEvent) {
        return event === "mark_disputed" || event === "contradict"
            ? {
                  evidence_ref: {
                      path: "src/lib.rs",
                      git_object_id: "0123456789abcdef0123456789abcdef01234567",
                  },
              }
            : {};
    }

    function dispose(
        h: ReturnType<typeof harness>,
        objectId: string,
        event: DispositionEvent,
        key: string,
        sourceKind?: SourceKind,
    ) {
        return h.client().commit({
            ...intent(key),
            ...(sourceKind === undefined ? {} : { sourceKind }),
            operations: [{ op: "disposition", object_id: objectId, event, ...citation(event) }],
        });
    }

    test("disposition events apply the fixed table and the object becomes a token", async () => {
        const h = harness();
        for (const [offset, [event, outcome, disposition]] of EVENT_TABLE.entries()) {
            const index = offset + 1;
            const objectId = `decision-object-${index}`;
            const created = await h.client().create(decisionSpec(index), intent(`create-${index}`));
            expect(created.state).toEqual({ kind: "available" });
            const disposed = await dispose(h, objectId, event, `dispose-${index}`);
            expect(disposed).toEqual({
                state: { kind: "available" },
                receipt: { commit_seq: h.kernel.tip, replayed: false },
                known_as_of: h.kernel.tip,
                tokens: [{ object_id: objectId, known_as_of: h.kernel.tip }],
                merged: [],
                dispositions: [
                    {
                        object_id: objectId,
                        event,
                        outcome,
                        previous_disposition: "active",
                        disposition,
                        denied: false,
                    },
                ],
            });
            expect(h.kernel.objects.get(objectId)?.disposition).toBe(disposition);
        }
        expect(h.transport.lastReply()).toEqual(commitAvailableDispositionQuarantine);
        // The receipt replays with the same disposition list.
        await dispose(h, "decision-object-5", "quarantine", "dispose-5");
        expect(h.transport.lastReply()).toEqual({
            ...commitAvailableDispositionQuarantine,
            receipt: { ...commitAvailableDispositionQuarantine.receipt, replayed: true },
        });
    });

    test("a relaxation without an approval is recorded as denied", async () => {
        const h = harness();
        await createDecisionOne(h);
        const quarantined = await dispose(h, "decision-object-1", "quarantine", "quarantine");
        expect(quarantined.state).toEqual({ kind: "available" });
        const denied = await dispose(h, "decision-object-1", "mark_stale", "relax-unapproved");
        expect(denied.state).toEqual({ kind: "available" });
        expect(h.transport.lastReply()).toEqual(commitAvailableDispositionDenied);
        expect(h.kernel.objects.get("decision-object-1")?.disposition).toBe("quarantined");
    });

    test("a relaxation is permitted only by a seeded approval, not by any live object", async () => {
        const h = harness();
        await createDecisionOne(h);
        await dispose(h, "decision-object-1", "quarantine", "quarantine");
        const created = await h.client().create(decisionSpec(2), intent("create-2"));
        expect(created.state).toEqual({ kind: "available" });
        const relax = (approval: string, key: string) =>
            h.client().commit({
                ...intent(key),
                operations: [
                    {
                        op: "disposition",
                        object_id: "decision-object-1",
                        event: "mark_stale",
                        approval_object_id: approval,
                    },
                ],
            });
        const powerless = await relax("decision-object-2", "relax-powerless");
        expect(powerless).toMatchObject({
            dispositions: [{ denied: true, disposition: "quarantined" }],
        });
        const unknown = await relax("no-such-approval", "relax-unknown");
        expect(unknown.state).toEqual({ kind: "invalid", reason: "not_found" });
        h.kernel.seedApproval("approval-1", PROJECT);
        const relaxed = await relax("approval-1", "relax-approved");
        expect(relaxed).toMatchObject({
            dispositions: [{ denied: false, disposition: "stale" }],
        });
        expect(h.kernel.objects.get("decision-object-1")?.disposition).toBe("stale");
        // A disposition's citation is not stored as the decision's approval, so the model is still judged.
        const repeated = await dispose(h, "decision-object-1", "mark_stale", "mark-stale-again");
        expect(repeated).toMatchObject({
            dispositions: [{ denied: false, disposition: "stale" }],
        });
    });

    test("a seeded approval stops granting once its own disposition leaves active", async () => {
        const h = harness();
        await createDecisionOne(h);
        await dispose(h, "decision-object-1", "quarantine", "quarantine");
        h.kernel.seedApproval("approval-1", PROJECT);
        const revoked = await dispose(h, "approval-1", "quarantine", "quarantine-approval", "user");
        expect(revoked).toMatchObject({
            dispositions: [{ denied: false, disposition: "quarantined" }],
        });
        expect(h.kernel.approvals.has("approval-1")).toBe(true);
        const relaxed = await h.client().commit({
            ...intent("relax-revoked"),
            operations: [
                {
                    op: "disposition",
                    object_id: "decision-object-1",
                    event: "mark_stale",
                    approval_object_id: "approval-1",
                },
            ],
        });
        expect(relaxed).toMatchObject({
            dispositions: [{ denied: true, disposition: "quarantined" }],
        });
        expect(h.kernel.objects.get("decision-object-1")?.disposition).toBe("quarantined");
    });

    test("a relaxation that names no approval inherits the one the target's last decision rested on", async () => {
        const h = harness();
        await createDecisionOne(h);
        h.kernel.seedApproval("approval-1", PROJECT);
        // The route test stores the approval through a `Verify` that cites it; the fake's row takes it directly.
        const held = h.kernel.objects.get("decision-object-1");
        if (!held) throw new Error("the created decision is stored");
        held.approval_object_id = "approval-1";
        await dispose(h, "decision-object-1", "quarantine", "quarantine", "user");
        // The command surface never names an approval; the stored one carries the user's relaxation.
        const inherited = await dispose(
            h,
            "decision-object-1",
            "mark_stale",
            "relax-inherited",
            "user",
        );
        expect(inherited).toMatchObject({
            dispositions: [{ denied: false, disposition: "stale" }],
        });
        // Revoking the stored approval takes the inherited authority with it.
        await dispose(h, "approval-1", "quarantine", "quarantine-approval", "user");
        await dispose(h, "decision-object-1", "quarantine", "quarantine-again", "user");
        const revoked = await dispose(
            h,
            "decision-object-1",
            "mark_stale",
            "relax-revoked",
            "user",
        );
        expect(revoked).toMatchObject({
            dispositions: [{ denied: true, disposition: "quarantined" }],
        });
    });

    test("a disposition under a model's class is refused on an approval and on a decision that rests on one", async () => {
        const h = harness();
        h.kernel.seedApproval("approval-1", PROJECT);
        await createDecisionOne(h);
        const backed = h.kernel.objects.get("decision-object-1");
        if (!backed) throw new Error("the created decision is stored");
        backed.approval_object_id = "approval-1";
        const tip = h.kernel.tip;
        const receipts = h.kernel.receipts.size;
        const reporters = [
            { sourceKind: "assistant" },
            { sourceKind: "model" },
            { sourceKind: "memory_classifier" },
            { sourceKind: "user", assertedTaintClass: "assistant_inference" },
            { sourceKind: "user", assertedTaintClass: "personal" },
        ] as const;
        const refused = commitInvalidAdmissionPolicy.state;
        for (const [index, reporter] of reporters.entries()) {
            for (const objectId of ["approval-1", "decision-object-1"]) {
                // The refusal stands with no approval named, with the approval named, and ahead of the lookup that answers an unknown one `not_found`.
                const named = index % 2 === 0 ? "approval-1" : "no-such-approval";
                const cited = objectId === "approval-1" ? {} : { approval_object_id: named };
                for (const [event] of EVENT_TABLE) {
                    const request = {
                        ...intent(`refused-${index}-${objectId}-${event}`),
                        ...reporter,
                        operations: [
                            {
                                op: "disposition" as const,
                                object_id: objectId,
                                event,
                                ...cited,
                                ...citation(event),
                            },
                        ],
                    };
                    const previewed = await h.client().previewDispositions(request);
                    expect(previewed.state).toEqual(refused);
                    expect(h.transport.lastReply()).toEqual(commitInvalidAdmissionPolicy);
                    const committed = await h.client().commit(request);
                    expect(committed.state).toEqual(refused);
                    expect(h.transport.lastReply()).toEqual(commitInvalidAdmissionPolicy);
                }
            }
        }
        expect(h.kernel.tip).toBe(tip);
        expect(h.kernel.receipts.size).toBe(receipts);
        expect(h.kernel.objects.get("approval-1")?.disposition).toBe("active");
        expect(h.kernel.objects.get("decision-object-1")?.disposition).toBe("active");

        // Another project's approval answers as an unknown id does, ahead of the refusal.
        await h.client(OTHER_PROJECT, "session-b").commit({
            ...intent("foreign"),
            operations: [{ op: "disposition", object_id: "approval-1", event: "quarantine" }],
        });
        expect(h.transport.lastReply()).toEqual(commitInvalidNotFound);

        // The user's own event applies on both subjects, also where the request asserts the class `user` derives.
        const asserting = await h.client().commit({
            ...intent("user-asserting"),
            sourceKind: "user",
            assertedTaintClass: "user_inferred",
            operations: [
                { op: "disposition", object_id: "decision-object-1", event: "quarantine" },
            ],
        });
        expect(asserting).toMatchObject({
            dispositions: [{ denied: false, disposition: "quarantined" }],
        });
        const applied = await dispose(h, "approval-1", "quarantine", "user-approval", "user");
        expect(applied).toMatchObject({
            dispositions: [{ denied: false, disposition: "quarantined" }],
        });
    });

    test("a preview reports every surface's verdict and writes nothing", async () => {
        const h = harness();
        await createDecisionOne(h);
        // The route test's store-direct verified decision: unlabeled, so visible on every surface.
        h.kernel.seedDecision({
            object_id: "store-decision-object-1",
            decision_kind: "memory",
            summary: "verified",
            labeled: false,
            domain_id: "domain",
            projectRoot: PROJECT,
        });
        const tip = h.kernel.tip;
        const previewed = await h.client().previewDispositions({
            ...intent("preview"),
            operations: [
                { op: "disposition", object_id: "decision-object-1", event: "mark_stale" },
                { op: "disposition", object_id: "store-decision-object-1", event: "mark_stale" },
                { op: "disposition", object_id: "store-decision-object-1", event: "quarantine" },
            ],
        });
        expect(previewed.state).toEqual({ kind: "available" });
        expect(h.transport.lastReply()).toEqual(commitAvailableDispositionPreview);
        expect(h.kernel.tip).toBe(tip);
        expect(h.kernel.receipts.size).toBe(1);
        expect(h.kernel.objects.get("store-decision-object-1")?.disposition).toBe("active");

        // The route test's tail: the previewed key is still free, and a later preview under it answers the receipt.
        const applied = await dispose(h, "store-decision-object-1", "mark_stale", "preview");
        expect(applied).toMatchObject({ receipt: { replayed: false } });
        const replayed = await h.client().previewDispositions({
            ...intent("preview"),
            operations: [
                { op: "disposition", object_id: "store-decision-object-1", event: "mark_stale" },
            ],
        });
        expect(h.transport.lastReply()).toEqual({
            state: { kind: "available" },
            known_as_of: h.kernel.tip,
            receipt: { commit_seq: h.kernel.tip, replayed: true },
            previews: [],
        });
        expect(replayed).toMatchObject({ receipt: { replayed: true }, previews: [] });
    });

    // Rejects a client that takes another member for the summary, and one that sends the insert itself.
    test("the preview of an insert answers the summary as it would be stored and writes nothing", async () => {
        const h = harness();
        const secret = ["DB_PASS", "WORD=q7RzKp2vX9mT"].join("");
        h.kernel.masked = (summary) =>
            summary.replace(secret, "DB_PASSWORD=<REDACTED:db_password>");
        const summary = `staging wants ${secret} in its file`;
        const spec = { ...decisionSpec(2), payload: { summary, rationale: "" } };
        const stored = await h.client().storedSummary(spec, intent("insert-2"));
        expect(h.transport.lastReply()).toEqual(commitAvailableInsertPreview);
        expect(stored).toEqual(commitAvailableInsertPreview as typeof stored);
        expect([h.kernel.tip, h.kernel.receipts.size]).toEqual([SEEDED_TIP, 0]);
    });

    test("a body project_root other than the bound root is project_mismatch", async () => {
        const h = harness();
        const tip = h.kernel.tip;
        // The client always mirrors its bound root into the body, so the mismatch is driven through the transport directly.
        const reply = await h.transport.call({
            sessionId: SESSION,
            projectRoot: PROJECT,
            method: "kernel.commit",
            body: {
                method: "kernel.commit",
                session_id: SESSION,
                project_root: OTHER_PROJECT,
                intent: {
                    producer: "plugin",
                    operation_key: "foreign",
                    request_digest: "foreign",
                    actor: "assistant",
                    cause: "eidnara_memory",
                },
                tokens: [],
                operations: [{ op: "insert_decision", spec: decisionSpec(1) }],
                source_kind: "assistant",
            },
        });
        expect(reply).toEqual(commitInvalidProjectMismatch);
        expect(h.kernel.tip).toBe(tip);
        expect(h.kernel.objects.size).toBe(0);
    });
});
