import { describe, expect, setSystemTime, test } from "bun:test";
import vector from "../../../../../crates/daemon/tests/fixtures/memory-tool-ids.json";
import { HostCallError } from "../../shared/host-client/errors";
import { KernelClient } from "../../shared/kernel-client";
import { MemoryInputError, renderAntiMemoryContent } from "../../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES } from "./constants";
import {
    EIDNARA_MEMORY_ACTOR,
    type EidnaraMemoryWriteIdentity,
    executeEidnaraMemory,
} from "./execute";
import type { EidnaraMemoryAction, EidnaraMemoryArgs } from "./types";

const SESSION = "ses-exec";
const PROJECT = "/tmp/exec";
const CONTENT = "Use the daemon";
const ANTI_MEMORY = {
    trigger: "session caching",
    rejectedStrategy: "Redis",
    rejectionReason: "it creates split ownership",
};

interface Commit {
    intent: { operation_key: string };
    operations: { spec: object }[];
}

interface CommitReply {
    outcome: string;
    objectId: string;
    objects: string[];
}

function harness(kernel = new FakeKernel(), projectRoot = PROJECT, sessionId = SESSION) {
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({ transport, enabled: true, sessionId, projectRoot });
    return { kernel, transport, client };
}

/** The wrappers pass raw arguments through when schema parsing fails, so the executor can receive `null` where the type says `string | undefined`. */
function rawArgs(value: Record<string, unknown>): EidnaraMemoryArgs {
    return value as unknown as EidnaraMemoryArgs;
}

function run(
    client: KernelClient,
    action: EidnaraMemoryAction,
    args: EidnaraMemoryArgs,
    toolCallId: string,
    sessionId = SESSION,
): Promise<string> {
    return executeEidnaraMemory({
        client,
        args: { ...args, action },
        action,
        identity: { sessionId, toolCallId },
        actor: EIDNARA_MEMORY_ACTOR,
        disputeAdmitted: false,
    });
}

async function createOne(client: KernelClient): Promise<string> {
    const text = await run(
        client,
        "create",
        { category: "ARCHITECTURE", content: CONTENT },
        "call-create-1",
    );
    const reply = JSON.parse(text) as { outcome: string; objectId: string };
    expect(reply.outcome).toBe("applied");
    expect(reply.objectId.startsWith("mem_")).toBe(true);
    return reply.objectId;
}

/** A client of the shared vector's session at `projectRoot`, and one call of the tool on it under the vector's call id. */
function vectorTool(kernel: FakeKernel, projectRoot: string) {
    const { transport, client } = harness(kernel, projectRoot, vector.session);
    const call = (action: EidnaraMemoryAction, args: EidnaraMemoryArgs) =>
        run(client, action, args, vector.call, vector.session);
    return { transport, client, call };
}

/** The spec that a build whose ids hold no root wrote for the vector's call, with `summary` at `sourceRevision`. */
function earlierSpec(summary: string, sourceRevision: number) {
    return {
        ...vector.earlier,
        domain_id: "memory",
        decision_kind: "NAMING",
        payload: { summary, rationale: "" },
        source_id: "eidnara_memory",
        source_revision: sourceRevision,
    };
}

const EARLIER_CALL = {
    actor: EIDNARA_MEMORY_ACTOR,
    operationId: `${vector.session}\u001f${vector.call}`,
    cause: vector.call,
};

/** The operation key of that call, for an earlier build and for this one:
 * `printf 'plugin\x1fagent:opencode\x1fses-1\x1fcall-1' | sha256sum`. */
const CALL_KEY = "0d1f0127c2cf97267a4643227fd55e2ab27eeb5e5fd18e33bc3ec5b0424e0719";

describe("the ids of a write", () => {
    test("one session id and call id give two ids in two projects, and both records stand", async () => {
        const kernel = new FakeKernel();
        const args: EidnaraMemoryArgs = { category: "NAMING", content: CONTENT };
        for (const { root, ...ids } of vector.projects) {
            const { transport, call } = vectorTool(kernel, root);
            const reply = JSON.parse(await call("create", args)) as CommitReply;
            expect(reply.outcome).toBe("applied");
            const commit = transport.calls[0]?.body as Commit;
            expect(commit.operations[0]?.spec).toMatchObject(ids);
        }
        expect(kernel.liveRows()).toHaveLength(2);
        // An identity may hold its two fields as getters of its class.
        const identity = Object.create({
            get sessionId() {
                return vector.session;
            },
            get toolCallId() {
                return vector.call;
            },
        }) as EidnaraMemoryWriteIdentity;
        const [first] = vector.projects;
        const { client, transport } = harness(undefined, first?.root, vector.session);
        const input = { client, args, identity, actor: EIDNARA_MEMORY_ACTOR };
        await executeEidnaraMemory({ ...input, action: "create", disputeAdmitted: false });
        const { root: _, ...ids } = first ?? { root: "" };
        const sent = transport.calls[0]?.body as Commit;
        expect(sent.intent.operation_key).toBe(CALL_KEY);
        expect(sent.operations[0]?.spec).toMatchObject(ids);
        // A path may hold the separator of the digest's fields.
        const { call } = vectorTool(kernel, "/srv/a\u001fb");
        expect(JSON.parse(await call("create", args))).toMatchObject({ outcome: "applied" });
    });

    test("a create that an earlier build delivered answers operation_key_reused and its record keeps its id", async () => {
        const kernel = new FakeKernel();
        const { transport, client, call } = vectorTool(kernel, "/srv/acme/app");
        await client.create(earlierSpec(CONTENT, 1), EARLIER_CALL);
        const again = await call("create", { category: "NAMING", content: CONTENT });
        expect(again).toStartWith("Error: The operation key was reused");
        const keys = transport.calls.map(({ body }) => (body as Commit).intent.operation_key);
        expect(keys).toEqual([CALL_KEY, CALL_KEY]);
        const { object_id: objectId } = vector.earlier;
        const got = await call("get", { objectIds: [objectId] });
        expect(JSON.parse(got)).toMatchObject({ memories: [{ objectId, content: CONTENT }] });
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("a revise and a merge that an earlier build delivered send no commit and find their targets gone", async () => {
        const targets = ["mem_a", "mem_b"];
        const revised = { objectId: "mem_a", content: "Both." };
        const merged = { objectIds: targets, category: "NAMING", content: "Both." };
        for (const [action, count, args] of [
            ["revise", 1, revised],
            ["merge", 2, merged],
        ] as const) {
            const kernel = new FakeKernel();
            const { transport, client, call } = vectorTool(kernel, "/srv/acme/app");
            const named = targets.slice(0, count);
            for (const objectId of named) {
                kernel.seedDecision({ object_id: objectId, decision_kind: "NAMING", summary: "." });
            }
            const spec = earlierSpec("Both.", 2);
            const first = await client.commit({
                ...EARLIER_CALL,
                tokens: named.map((id) => ({ object_id: id, known_as_of: kernel.tip })),
                operations: named.map((id) => ({
                    op: "supersede_decision" as const,
                    replaced_object_id: id,
                    spec,
                })),
            });
            expect(first.state.kind).toBe("available");
            const sent = transport.calls.length;
            await expect(call(action, args as EidnaraMemoryArgs)).rejects.toThrow(
                `memory not found or not visible from this project: ${named.join(", ")}`,
            );
            const later = transport.calls.slice(sent).map(({ method }) => method);
            expect(later).not.toContain("kernel.commit");
            expect(kernel.liveRows().map((row) => row.object_id)).toEqual([spec.object_id]);
        }
    });
});

describe("executeEidnaraMemory", () => {
    test("get by explicit id returns the created content", async () => {
        const { client } = harness();
        const objectId = await createOne(client);
        const text = await run(client, "get", { objectIds: [objectId] }, "call-get-1");
        const reply = JSON.parse(text) as {
            memories: { objectId: string; content: string }[];
            missingObjectIds: string[];
        };
        expect(reply.memories).toHaveLength(1);
        expect(reply.memories[0]?.objectId).toBe(objectId);
        expect(reply.memories[0]?.content).toBe(CONTENT);
        expect(reply.missingObjectIds).toEqual([]);
    });

    test("a redelivered revise lists the retired predecessor alongside the successor", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const args: EidnaraMemoryArgs = {
            objectId: "mem_a",
            category: "ARCHITECTURE",
            content: "A, revised.",
            reason: "clarified",
        };
        const first = JSON.parse(
            await run(client, "revise", args, "call-revise-replay"),
        ) as CommitReply;
        const second = JSON.parse(
            await run(client, "revise", args, "call-revise-replay"),
        ) as CommitReply;
        expect(first.outcome).toBe("applied");
        expect(first.objects).toEqual(["mem_a", first.objectId].sort());
        expect(second).toMatchObject({
            outcome: "already applied",
            objectId: first.objectId,
            objects: first.objects,
        });
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("a redelivered archive whose receipt check is refused does not call the memory missing", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: "A." });
        const archive = (objectId: string, call: string) =>
            run(client, "archive", { objectId }, call);
        expect(JSON.parse(await archive("mem_a", "call-archive"))).toMatchObject({
            outcome: "applied",
        });
        // A route whose memory is off serves no row and refuses the commit ahead of the receipt lookup. Where the
        // check's first send is lost, the client gives that refusal of its reissue as an unknown outcome. Neither
        // answer tells of the target.
        const send = transport.call.bind(transport);
        let lose = false;
        transport.call = async (args) => {
            if (lose && args.method === "kernel.commit") {
                lose = false;
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            }
            return send(args);
        };
        for (const [lost, key] of [
            [false, "invalid:admission_policy"],
            [true, "unavailable:outcome_unknown"],
        ] as const) {
            lose = lost;
            kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            expect(await archive("mem_a", "call-archive")).toBe(
                `Error: The daemon did not answer whether mem_a is there or was archived by an earlier delivery of this call (${key}).`,
            );
            expect<unknown>([lose, kernel.nextCommitState]).toEqual([false, null]);
        }
        // With the check answered the same delivery replays, and a memory that never was is missing.
        expect(JSON.parse(await archive("mem_a", "call-archive"))).toMatchObject({
            outcome: "already applied",
        });
        await expect(archive("mem_never", "call-other")).rejects.toThrow(
            "memory not found or not visible from this project: mem_never",
        );
    });

    test("a redelivered merge lists every retired target alongside the survivor", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "NAMING", summary: "B." });
        const args: EidnaraMemoryArgs = {
            objectIds: ["mem_a", "mem_b"],
            category: "NAMING",
            content: "A and B.",
            reason: "folded",
        };
        const first = JSON.parse(
            await run(client, "merge", args, "call-merge-replay"),
        ) as CommitReply;
        const second = JSON.parse(
            await run(client, "merge", args, "call-merge-replay"),
        ) as CommitReply;
        expect(first.outcome).toBe("applied");
        expect(first.objects).toEqual(["mem_a", "mem_b", first.objectId].sort());
        expect(second).toMatchObject({
            outcome: "already applied",
            objectId: first.objectId,
            objects: first.objects,
        });
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("a redelivered write whose stored text is masked names the memory that it wrote", async () => {
        const secret = ["passphrase", ": ", "'blue horse nine'"].join("");
        const masked = ["passphrase", ": ", "<PASSPHRASE_REDACTED>"].join("");
        const cases: {
            action: "revise" | "merge";
            targets: string[];
            args: EidnaraMemoryArgs;
        }[] = [
            // The request states the text, so the comparison with the stored row declines.
            {
                action: "revise",
                targets: ["mem_a"],
                args: { objectId: "mem_a", content: secret },
            },
            // The request inherits the masked text, so the digest of the rebuilt request declines.
            {
                action: "revise",
                targets: ["mem_a"],
                args: { objectId: "mem_a", reason: "clarified" },
            },
            {
                action: "merge",
                targets: ["mem_a", "mem_b"],
                args: { objectIds: ["mem_a", "mem_b"], category: "NAMING", content: secret },
            },
        ];
        for (const { action, targets, args } of cases) {
            const { kernel, client } = harness();
            for (const objectId of targets) {
                kernel.seedDecision({
                    object_id: objectId,
                    decision_kind: "NAMING",
                    summary: secret,
                });
            }
            const first = JSON.parse(await run(client, action, args, "call-masked")) as CommitReply;
            expect(first.outcome).toBe("applied");
            const stored = kernel.objects.get(first.objectId)?.decision;
            if (!stored) throw new Error("the write stored no decision");
            stored.payload = { ...stored.payload, summary: masked };
            await expect(run(client, action, args, "call-masked")).rejects.toThrow(
                `memory not found or not visible from this project: ${targets.join(", ")}. A call with this tool-call id has already written ${first.objectId}.`,
            );
            expect(kernel.liveRows()).toHaveLength(1);
        }
    });

    test("a refusal names no earlier write where a target is still served", async () => {
        const { kernel, client } = harness();
        for (const objectId of ["mem_a", "mem_b"]) {
            kernel.seedDecision({
                object_id: objectId,
                decision_kind: "NAMING",
                summary: objectId,
            });
        }
        await run(client, "revise", { objectId: "mem_a", content: "A2." }, "call-spent");
        const merge = { objectIds: ["mem_a", "mem_b"], category: "NAMING", content: "A and B." };
        const refused = await run(client, "merge", merge, "call-spent").catch(
            (error: Error) => error.message,
        );
        expect(refused).toBe("memory not found or not visible from this project: mem_a");
    });

    test("a first row whose bounded view still overflows is bounded until it fits the response budget", async () => {
        const { client } = harness();
        // Each control character serializes as six bytes, so a raw 1,024-byte field cap still lets ten anti-memory fields plus the duplicated summary exceed the budget.
        const heavy = "\u0001".repeat(3_000);
        const antiMemory = {
            trigger: heavy,
            rejectedStrategy: heavy,
            rejectionReason: heavy,
            saferAlternative: heavy,
            preconditions: heavy,
            attemptedApproach: heavy,
            observedFailure: heavy,
            rootCause: heavy,
            recovery: heavy,
            nonApplicableWhen: heavy,
        };
        const created = JSON.parse(
            await run(
                client,
                "create",
                { category: "REJECTED_APPROACH", antiMemory, reason: heavy },
                "call-heavy-create",
            ),
        ) as CommitReply;
        const text = await run(client, "get", { objectIds: [created.objectId] }, "call-heavy-get");
        const reply = JSON.parse(text) as {
            memories: Record<string, unknown>[];
            elidedObjectIds?: string[];
        };
        expect(reply.memories).toHaveLength(1);
        expect(reply.elidedObjectIds).toBeUndefined();
        const view = reply.memories[0] as Record<string, unknown>;
        expect(Buffer.byteLength(JSON.stringify(view), "utf8")).toBeLessThanOrEqual(
            EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES,
        );
        expect(String(view.content).endsWith("… [truncated]")).toBe(true);
    });

    test("create rejects an anti-memory payload under a positive category", async () => {
        const { kernel, client } = harness();
        await expect(
            run(
                client,
                "create",
                {
                    category: "ARCHITECTURE",
                    content: CONTENT,
                    antiMemory: {
                        trigger: "caching",
                        rejectedStrategy: "Redis",
                        rejectionReason: "split ownership",
                    },
                },
                "call-create-mixed",
            ),
        ).rejects.toBeInstanceOf(MemoryInputError);
        expect(kernel.liveRows()).toHaveLength(0);
    });

    test("create rejects a category outside the writable taxonomy", async () => {
        const { kernel, client } = harness();
        await expect(
            run(
                client,
                "create",
                { category: "NOT_A_CATEGORY", content: CONTENT },
                "call-create-bogus",
            ),
        ).rejects.toBeInstanceOf(MemoryInputError);
        expect(kernel.liveRows()).toHaveLength(0);
    });

    test("a create replay recovered from the row reports the creating commit as knownAsOf", async () => {
        const { kernel, client } = harness();
        const args: EidnaraMemoryArgs = { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY };
        try {
            setSystemTime(new Date("2026-01-01T12:00:00Z"));
            const first = JSON.parse(await run(client, "create", args, "call-anti-replay")) as {
                commitSeq: number;
                objects: string[];
            };
            await run(
                client,
                "create",
                { category: "ARCHITECTURE", content: "unrelated one" },
                "call-unrelated-1",
            );
            await run(
                client,
                "create",
                { category: "ARCHITECTURE", content: "unrelated two" },
                "call-unrelated-2",
            );
            // The generated expiry re-renders two days later, so the daemon answers `operation_key_reused` and the executor recovers the replay from the stored row instead of a receipt.
            setSystemTime(new Date("2026-01-03T12:00:00Z"));
            const second = JSON.parse(await run(client, "create", args, "call-anti-replay")) as {
                outcome: string;
                commitSeq: number;
                knownAsOf: number;
                objects: string[];
            };
            expect(second.outcome).toBe("already applied");
            expect(second.commitSeq).toBe(first.commitSeq);
            expect(second.knownAsOf).toBe(first.commitSeq);
            expect(second.objects).toEqual(first.objects);
            expect(kernel.liveRows()).toHaveLength(3);
        } finally {
            setSystemTime();
        }
    });

    test("a create with a generated expiry whose stored text is masked names the memory that it wrote", async () => {
        const { kernel, client } = harness();
        const args: EidnaraMemoryArgs = { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY };
        try {
            setSystemTime(new Date("2026-01-01T12:00:00Z"));
            const first = JSON.parse(
                await run(client, "create", args, "call-anti-masked"),
            ) as CommitReply;
            const stored = kernel.objects.get(first.objectId)?.decision;
            if (!stored) throw new Error("the write stored no decision");
            stored.payload = {
                ...stored.payload,
                summary: stored.payload.summary.replace("Redis", "<PASSPHRASE_REDACTED>"),
            };
            setSystemTime(new Date("2026-01-03T12:00:00Z"));
            expect(await run(client, "create", args, "call-anti-masked")).toStartWith(
                `Error: The operation key was reused with a different request digest. A call with this tool-call id has already written ${first.objectId}.`,
            );
            expect(kernel.liveRows()).toHaveLength(1);
        } finally {
            setSystemTime();
        }
    });

    test("a null reason on revise inherits the predecessor's rationale", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({
            object_id: "mem_a",
            decision_kind: "ARCHITECTURE",
            summary: "A.",
            rationale: "keep me",
        });
        const text = await run(
            client,
            "revise",
            rawArgs({ objectId: "mem_a", content: "A, revised.", reason: null }),
            "call-revise-null-reason",
        );
        expect((JSON.parse(text) as CommitReply).outcome).toBe("applied");
        expect(kernel.liveRows()[0]?.decision?.payload.rationale).toBe("keep me");
    });

    test("a redelivered revise carrying null fields replays as already applied, not a TypeError", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        const first = JSON.parse(
            await run(
                client,
                "revise",
                { objectId: "mem_a", category: "ARCHITECTURE", content: "A2.", reason: "r" },
                "call-revise-null-probe",
            ),
        ) as CommitReply;
        expect(first.outcome).toBe("applied");
        // A null field counts as omitted: the probe skips its comparison instead of calling `.trim()` on it, and the stated fields match the successor.
        for (const nulled of [{ reason: null }, { content: null }]) {
            const replay = JSON.parse(
                await run(
                    client,
                    "revise",
                    rawArgs({
                        objectId: "mem_a",
                        category: "ARCHITECTURE",
                        content: "A2.",
                        reason: "r",
                        ...nulled,
                    }),
                    "call-revise-null-probe",
                ),
            ) as CommitReply;
            expect(replay).toMatchObject({ outcome: "already applied", objectId: first.objectId });
        }
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("a create under an identity already spent on a revise surfaces the daemon's rejection", async () => {
        const { kernel, client } = harness();
        const seeded = JSON.parse(
            await run(
                client,
                "create",
                { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY, reason: "seed" },
                "call-seed",
            ),
        ) as CommitReply;
        const revised = JSON.parse(
            await run(
                client,
                "revise",
                {
                    objectId: seeded.objectId,
                    category: "REJECTED_APPROACH",
                    antiMemory: ANTI_MEMORY,
                    reason: "same",
                },
                "call-shared-identity",
            ),
        ) as CommitReply;
        expect(revised.outcome).toBe("applied");
        // The successor carries the object id a create under this identity derives, with the same category, rationale, and payload, but its stored operation was a supersede at revision 2, so the create must not report it as already applied.
        const text = await run(
            client,
            "create",
            { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY, reason: "same" },
            "call-shared-identity",
        );
        expect(text).toStartWith(
            `Error: The operation key was reused with a different request digest. A call with this tool-call id has already written ${revised.objectId}.`,
        );
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("get bounds the ids it echoes back as missing", async () => {
        const { client } = harness();
        const bogus = ["x".repeat(50_000), "y".repeat(50_000)];
        const text = await run(client, "get", { objectIds: bogus }, "call-get-bogus");
        const reply = JSON.parse(text) as { memories: unknown[]; missingObjectIds: string[] };
        expect(reply.memories).toEqual([]);
        expect(reply.missingObjectIds).toHaveLength(2);
        for (const id of reply.missingObjectIds) {
            expect(id.endsWith("… [truncated]")).toBe(true);
            expect(Buffer.byteLength(id, "utf8")).toBeLessThan(1_100);
        }
        expect(Buffer.byteLength(text, "utf8")).toBeLessThan(4_096);
    });

    test("archive rejects a non-string reason as an input error, not a TypeError", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "ARCHITECTURE", summary: "A." });
        await expect(
            run(client, "archive", rawArgs({ objectId: "mem_a", reason: 5 }), "call-archive-num"),
        ).rejects.toBeInstanceOf(MemoryInputError);
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("an anti-memory create carrying null content commits as a valid anti-memory", async () => {
        const { kernel, client } = harness();
        const text = await run(
            client,
            "create",
            rawArgs({ category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY, content: null }),
            "call-create-anti-null-content",
        );
        expect((JSON.parse(text) as CommitReply).outcome).toBe("applied");
        expect(kernel.liveRows()[0]?.decision?.decision_kind).toBe("REJECTED_APPROACH");
    });

    test("merge counts blank entries toward the raw list cap", async () => {
        const { client } = harness();
        const objectIds = [...Array.from({ length: 20 }, (_, index) => `mem_over_${index}`), " "];
        await expect(run(client, "merge", { objectIds }, "call-merge-over")).rejects.toThrow(
            "merge accepts at most 20 objectIds; 21 were given. Merge in smaller batches.",
        );
    });

    test("get bounds the echoed missing ids to the response budget", async () => {
        const { client } = harness();
        const longIds = Array.from(
            { length: 20 },
            (_, index) => `mem_${index}_${"x".repeat(2_000)}`,
        );
        const text = await run(client, "get", { objectIds: longIds }, "call-get-long-missing");
        const reply = JSON.parse(text) as {
            memories: unknown[];
            missingObjectIds: string[];
            elidedRequestedIdCount?: number;
        };
        expect(Buffer.byteLength(text, "utf8")).toBeLessThan(
            EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES + 512,
        );
        expect(reply.memories).toEqual([]);
        expect(reply.missingObjectIds.length).toBeGreaterThan(0);
        expect(reply.missingObjectIds.length + (reply.elidedRequestedIdCount ?? 0)).toBe(20);
        expect(reply.elidedRequestedIdCount).toBeGreaterThan(0);
    });
});

describe("executeEidnaraMemory get expiry", () => {
    test("get reads an expired anti-memory as missing, like list and search do", async () => {
        const { kernel, client } = harness();
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            const expired = renderAntiMemoryContent({
                ...ANTI_MEMORY,
                expiresAt: Date.parse("2026-02-01T00:00:00Z"),
            });
            const live = renderAntiMemoryContent({
                ...ANTI_MEMORY,
                expiresAt: Date.parse("2026-04-01T00:00:00Z"),
            });
            kernel.seedDecision({
                object_id: "mem_expired",
                decision_kind: "REJECTED_APPROACH",
                summary: expired,
            });
            kernel.seedDecision({
                object_id: "mem_live",
                decision_kind: "REJECTED_APPROACH",
                summary: live,
            });
            const text = await run(
                client,
                "get",
                { objectIds: ["mem_expired", "mem_live"] },
                "call-get-expired",
            );
            const reply = JSON.parse(text) as {
                memories: Array<{ objectId: string }>;
                missingObjectIds: string[];
            };
            expect(reply.memories.map((view) => view.objectId)).toEqual(["mem_live"]);
            expect(reply.missingObjectIds).toEqual(["mem_expired"]);
        } finally {
            setSystemTime();
        }
    });
});

describe("executeEidnaraMemory get on a truncated read", () => {
    test("an expired anti-memory the daemon returned reads as missing, not unresolved", async () => {
        const { kernel, client } = harness();
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            kernel.seedDecision({
                object_id: "mem_expired",
                decision_kind: "REJECTED_APPROACH",
                summary: renderAntiMemoryContent({
                    ...ANTI_MEMORY,
                    expiresAt: Date.parse("2026-02-01T00:00:00Z"),
                }),
            });
            kernel.seedDecision({ object_id: "mem_live", decision_kind: "NAMING", summary: "A." });
            kernel.readTruncated = true;
            const text = await run(
                client,
                "get",
                { objectIds: ["mem_expired", "mem_live", "mem_absent"] },
                "call-get-truncated-expired",
            );
            const reply = JSON.parse(text) as {
                truncated?: boolean;
                memories: Array<{ objectId: string }>;
                missingObjectIds: string[];
                unresolvedObjectIds: string[];
            };
            expect(reply.truncated).toBe(true);
            expect(reply.memories.map((view) => view.objectId)).toEqual(["mem_live"]);
            expect(reply.missingObjectIds).toEqual(["mem_expired"]);
            expect(reply.unresolvedObjectIds).toEqual(["mem_absent"]);
        } finally {
            setSystemTime();
        }
    });
});
