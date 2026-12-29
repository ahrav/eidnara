import { describe, expect, setSystemTime, spyOn, test } from "bun:test";
import vector from "../../../../../crates/daemon/tests/fixtures/memory-tool-ids.json";
import { HostCallError } from "../../shared/host-client/errors";
import { KernelClient, LaneFullError } from "../../shared/kernel-client";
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
    signal?: AbortSignal,
    sessionId = SESSION,
): Promise<string> {
    return executeEidnaraMemory({
        client,
        ...(signal ? { signal } : {}),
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
        run(client, action, args, vector.call, undefined, vector.session);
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
        expect(again).toStartWith("Error: The operation key was already used");
        const keys = transport.calls.map(({ body }) => (body as Commit).intent.operation_key);
        expect(keys).toEqual([CALL_KEY, CALL_KEY]);
        const { object_id: objectId } = vector.earlier;
        const got = await call("get", { objectIds: [objectId] });
        expect(JSON.parse(got)).toMatchObject({ memories: [{ objectId, content: CONTENT }] });
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test.each([
        [["mem_a", "mem_b"], false],
        // Ids of the form that the lookup takes: the change of the earlier build is told to stand.
        [[`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`], true],
    ])("a revise and a merge of %p that an earlier build delivered send no commit and find their targets gone", async (targets, isLookedUp) => {
        const revised = { objectId: targets[0], content: "Both." };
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
            const told = named.map(
                (id) =>
                    `${id} is an earlier version of ${spec.object_id}, which already reads as this call asks: the change stands, and nothing was written.`,
            );
            const refusal = isLookedUp
                ? told.join(" ")
                : `memory not found or not visible from this project: ${named.join(", ")}`;
            await expect(call(action, args as EidnaraMemoryArgs)).rejects.toThrow(
                new MemoryInputError(refusal),
            );
            const later = transport.calls.slice(sent).map(({ method }) => method);
            expect(later).not.toContain("kernel.commit");
            expect(later.includes("kernel.chain")).toBe(isLookedUp);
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

    test("a redelivered archive whose receipt check finds the lane full says that nothing answered it, and does not ask for a new one", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: "A." });
        const archive = () => run(client, "archive", { objectId: "mem_a" }, "call-archive");
        expect(JSON.parse(await archive())).toMatchObject({ outcome: "applied" });
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (call.method !== "kernel.commit") return send(call);
            throw new LaneFullError();
        };
        expect(await archive()).toBe(
            "Error: The daemon did not answer whether mem_a is there or was archived by an earlier delivery of this call (unavailable:lane_full).",
        );
        transport.call = send;
        expect(JSON.parse(await archive())).toMatchObject({ outcome: "already applied" });
    });

    test("the busy answer of a create alone names the memory that an earlier delivery would have stored", async () => {
        const busy =
            "Error: Memory is busy with other calls. Nothing is wrong: send this call again by itself.";
        const text = { category: "NAMING", content: "Made up.", reason: "made up" };
        const { kernel, transport, client } = harness();
        for (const object_id of ["mem_a", "mem_b"])
            kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (call.method === "kernel.commit") throw new LaneFullError();
            return send(call);
        };
        for (const [action, args] of [
            ["revise", { ...text, objectId: "mem_a" }],
            ["merge", { ...text, objectIds: ["mem_a", "mem_b"] }],
            ["archive", { objectId: "mem_a" }],
        ] as const) {
            const answer = await run(client, action, args as EidnaraMemoryArgs, "call-busy");
            expect([action, answer]).toEqual([action, busy]);
        }
        const create = () => run(client, "create", text, "call-create");
        const refused = await create();
        transport.call = send;
        const { objectId } = JSON.parse(await create()) as CommitReply;
        expect(refused).toBe(
            `${busy} If an earlier delivery of this call was stored, its memory is \`${objectId}\`: read it before you send the call again.`,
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
        // Ids of the form that a lookup of newest versions takes: the row of the call itself stands ahead of one.
        const [a, b] = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
        const cases: {
            action: "revise" | "merge";
            targets: string[];
            args: EidnaraMemoryArgs;
        }[] = [
            // The request states the text, so the comparison with the stored row declines.
            {
                action: "revise",
                targets: [a],
                args: { objectId: a, content: secret },
            },
            // The request inherits the masked text, so the digest of the rebuilt request declines.
            {
                action: "revise",
                targets: [a],
                args: { objectId: a, reason: "clarified" },
            },
            {
                action: "merge",
                targets: [a, b],
                args: { objectIds: [a, b], category: "NAMING", content: secret },
            },
        ];
        for (const { action, targets, args } of cases) {
            const { kernel, transport, client } = harness();
            for (const objectId of targets) {
                kernel.seedDecision({
                    object_id: objectId,
                    decision_kind: "NAMING",
                    summary: `Old: ${secret}`,
                });
            }
            const first = JSON.parse(await run(client, action, args, "call-masked")) as CommitReply;
            expect(first.outcome).toBe("applied");
            const stored = kernel.objects.get(first.objectId)?.decision;
            if (!stored) throw new Error("the write stored no decision");
            stored.payload = { ...stored.payload, summary: masked };
            await expect(run(client, action, args, "call-masked")).rejects.toThrow(
                new MemoryInputError(
                    `memory not found or not visible from this project: ${targets.join(", ")}. A call with this tool-call id has already written ${first.objectId}. That write could not be matched with this request; a secret that is masked in the stored text is one cause. Read ${first.objectId} with eidnara_memory get before you write again.`,
                ),
            );
            expect(transport.methods()).not.toContain("kernel.chain");
            expect(kernel.liveRows()).toHaveLength(1);
        }
    });

    test("a refusal names no earlier write where a target is still served", async () => {
        const { kernel, transport, client } = harness();
        const [a, b] = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
        for (const objectId of [a, b]) {
            kernel.seedDecision({
                object_id: objectId,
                decision_kind: "NAMING",
                summary: objectId,
            });
        }
        await run(client, "revise", { objectId: a, content: "A2." }, "call-spent");
        const merge = { objectIds: [a, b], category: "NAMING", content: "A and B." };
        const refused = await run(client, "merge", merge, "call-spent").catch(
            (error: Error) => error.message,
        );
        expect(refused).toBe(`memory not found or not visible from this project: ${a}`);
        expect(transport.methods()).not.toContain("kernel.chain");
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
        const { kernel, transport, client } = harness();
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
            // The answer to this delivery's own first send is lost too, so the client's second send meets the used key.
            const send = transport.call.bind(transport);
            transport.call = async (args) => {
                transport.call = send;
                await send(args);
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            };
            const third = await run(client, "create", args, "call-anti-replay");
            expect(JSON.parse(third)).toEqual(second);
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
                `Error: The operation key was already used. A call with this tool-call id has already written ${first.objectId}.`,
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
            `Error: The operation key was already used. A call with this tool-call id has already written ${revised.objectId}.`,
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

describe("executeEidnaraMemory evidence", () => {
    const NEEDS_EVIDENCE =
        "a FINDING needs 'evidence'. Say what showed it: a command and its output, a file and its line, or a test.";
    const MERGE_NEEDS_EVIDENCE =
        "merge of findings that each hold evidence requires 'evidence': state what shows the merged memory; the targets' evidence is not combined automatically";
    const write = async (
        { client, kernel, transport }: ReturnType<typeof harness>,
        action: EidnaraMemoryAction,
        args: EidnaraMemoryArgs,
        call: string,
    ) => {
        const before = transport.calls.length;
        const reply = JSON.parse(await run(client, action, args, call)) as CommitReply;
        expect(reply.outcome).toBe("applied");
        // A write sends its evidence, stated or kept from the finding it replaces, as the rationale and nowhere else: not behind the summary, not in the commit's cause.
        const stored = kernel.objects.get(reply.objectId)?.decision;
        const kept = stored?.decision_kind === "FINDING" ? stored.payload.rationale : "";
        const evidence = args.evidence?.trim() || kept;
        if (evidence) {
            const text = JSON.stringify(evidence).slice(1, -1);
            const sent = transport.calls.slice(before).map((made) => made.body);
            expect(JSON.stringify(sent)).toContain(text);
            const withoutRationale = (key: string, value: unknown) =>
                key === "rationale" ? undefined : value;
            expect(JSON.stringify(sent, withoutRationale)).not.toContain(text);
        }
        // A redelivery is answered from the first write, whichever text that one stored.
        const live = kernel.liveRows();
        expect(JSON.parse(await run(client, action, args, call))).toMatchObject({
            outcome: "already applied",
            objectId: reply.objectId,
        });
        expect(kernel.liveRows()).toEqual(live);
        return {
            objectId: reply.objectId,
            rationale: kernel.objects.get(reply.objectId)?.decision?.payload.rationale,
        };
    };

    test.each([
        undefined,
        null,
        " \n",
    ])("a finding whose evidence is %p is refused before any request", async (evidence) => {
        const { client, transport } = harness();
        const args = rawArgs({ category: "FINDING", content: CONTENT, reason: "kept", evidence });
        await expect(run(client, "create", args, "call-bare")).rejects.toThrow(
            new MemoryInputError(NEEDS_EVIDENCE),
        );
        expect(transport.calls).toHaveLength(0);
    });

    test("evidence stands ahead of a reason in a category that stands, which stores a reason alone as before", async () => {
        const h = harness();
        const create = { category: "CONSTRAINTS", content: CONTENT, reason: "asked for" };
        expect((await write(h, "create", create, "call-1")).rationale).toBe("asked for");
        const both = { ...create, evidence: " a test " };
        const { objectId, rationale } = await write(h, "create", both, "call-2");
        expect(rationale).toBe("a test");
        const revise = { objectId, content: "Use it twice", reason: "clarified" };
        const revised = await write(h, "revise", revise, "call-3");
        expect(revised.rationale).toBe("clarified");
        await expect(
            run(h.client, "revise", { ...revise, reason: "another" }, "call-3"),
        ).rejects.toThrow("That write could not be matched with this request");
        const shown = { objectId: revised.objectId, evidence: "a second test" };
        expect((await write(h, "revise", shown, "call-4")).rationale).toBe("a second test");
        for (const [call, evidence] of [
            ["blank", " "],
            ["null", null],
        ]) {
            const unshown = rawArgs({ ...create, evidence });
            const made = await write(h, "create", unshown, `call-${call}-1`);
            expect(made.rationale).toBe("asked for");
            const again = rawArgs({ objectId: made.objectId, reason: "clarified", evidence });
            const redone = await write(h, "revise", again, `call-${call}-2`);
            expect(redone.rationale).toBe("clarified");
        }
    });

    test("a finding keeps its evidence through a revise that gives a reason, and new evidence replaces it", async () => {
        const h = harness();
        // A command and its output: the evidence is kept whole.
        const firstRun = "first run\nits output";
        const finding = { category: "FINDING", content: CONTENT, evidence: firstRun };
        const first = await write(h, "create", finding, "call-1");
        const reason = "clarified";
        const kept = await write(
            h,
            "revise",
            rawArgs({ objectId: first.objectId, content: "Use it.", reason, evidence: " " }),
            "call-2",
        );
        expect(kept.rationale).toBe(firstRun);
        const shown = { objectId: kept.objectId, reason, evidence: "second run" };
        const revised = await write(h, "revise", shown, "call-3");
        expect(revised.rationale).toBe("second run");
        await expect(
            run(h.client, "revise", { ...shown, evidence: "third run" }, "call-3"),
        ).rejects.toThrow("That write could not be matched with this request");
        // A restated category beside a blank and a null evidence, as a call that fell back to its raw arguments sends them: with a reason alone it changes nothing, and with other words the revise is applied and keeps the evidence.
        const restated = {
            objectId: revised.objectId,
            category: " FINDING ",
            reason,
            evidence: null,
        };
        const alone = await run(h.client, "revise", rawArgs(restated), "call-reason-alone");
        expect(JSON.parse(alone)).toMatchObject({
            outcome: "unchanged",
            objectId: revised.objectId,
        });
        const reworded = rawArgs({ ...restated, content: "Use it once." });
        const still = await write(h, "revise", reworded, "call-restated");
        expect(still.rationale).toBe("second run");
        const archive = { objectId: still.objectId, reason: "fixed", evidence: "a run" };
        await run(h.client, "archive", archive, "call-4");
        const commit = h.transport.calls.at(-1)?.body as { intent: { cause: string } };
        expect(commit.intent.cause).toBe("call-4 reason: fixed");
    });

    test("a merge keeps the evidence of its first target where no other holds any, and asks for evidence where more than one holds some", async () => {
        const h = harness();
        const finding = { category: "FINDING", content: CONTENT, evidence: "first run" };
        const first = await write(h, "create", finding, "call-1");
        const other = await write(h, "create", { ...finding, evidence: "other run" }, "call-2");
        // The second target is a finding that another writer left without evidence.
        const bare = `mem_${"b".repeat(32)}`;
        h.kernel.seedDecision({ object_id: bare, decision_kind: "FINDING", summary: "Bare." });
        const one = { category: "FINDING", content: "One.", reason: "clarified" };
        const merged = await write(
            h,
            "merge",
            { ...one, objectIds: [first.objectId, bare] },
            "call-3",
        );
        expect(merged.rationale).toBe("first run");
        // The targets' evidence would leave without a word of the caller's, so the merge is refused as an input error and sends no commit: where it names no category, where its evidence is blank or null, where it states a reason alone, and where the survivor takes another category.
        const both = { content: "One.", objectIds: [merged.objectId, other.objectId] };
        const live = h.kernel.liveRows();
        const commits = () => h.transport.methods().filter((method) => method === "kernel.commit");
        const sent = commits();
        expect(sent.length).toBeGreaterThan(0);
        for (const without of [
            {},
            { evidence: " \n" },
            { evidence: null },
            { category: "FINDING", reason: "clarified" },
            { category: "CONSTRAINTS", reason: "settled" },
        ]) {
            const refused = run(h.client, "merge", rawArgs({ ...both, ...without }), "call-4");
            const refusal = await refused.catch((error: unknown) => error);
            expect(refusal).toBeInstanceOf(MemoryInputError);
            expect((refusal as Error).message).toBe(MERGE_NEEDS_EVIDENCE);
        }
        expect(h.kernel.liveRows()).toEqual(live);
        expect(commits()).toEqual(sent);
        const shownTwice = await write(h, "merge", { ...both, evidence: "both runs" }, "call-4");
        expect(shownTwice.rationale).toBe("both runs");
    });

    test("a finding that becomes a memory of another category stores a reason as that category does", async () => {
        const h = harness();
        const finding = { category: "FINDING", content: CONTENT, evidence: "a run" };
        const { objectId } = await write(h, "create", finding, "call-1");
        const category = "CONSTRAINTS";
        const turned = await write(h, "revise", { objectId, category }, "call-2");
        expect(turned.rationale).toBe("a run");
        const other = await write(h, "create", finding, "call-3");
        const settled = { objectId: other.objectId, category, reason: "settled" };
        expect((await write(h, "revise", settled, "call-4")).rationale).toBe("settled");
        const last = await write(h, "create", finding, "call-5");
        const emptied = { objectId: last.objectId, category, reason: " " };
        expect((await write(h, "revise", emptied, "call-6")).rationale).toBe("");
    });

    test("a memory of another category becomes a finding with evidence alone", async () => {
        const h = harness();
        const seeded = { category: "CONSTRAINTS", content: CONTENT, reason: "asked for" };
        const { objectId } = await write(h, "create", seeded, "call-1");
        const turned = { objectId, category: "FINDING" };
        await expect(run(h.client, "revise", turned, "call-2")).rejects.toThrow(
            new MemoryInputError(NEEDS_EVIDENCE),
        );
        expect(h.kernel.objects.get(objectId)?.invalidated_commit_seq).toBeNull();
        const shown = { ...turned, evidence: "a test" };
        expect((await write(h, "revise", shown, "call-3")).rationale).toBe("a test");
    });

    test("a create replay recovered from the row compares the evidence that the row stores", async () => {
        const h = harness();
        const args = {
            category: "REJECTED_APPROACH",
            antiMemory: ANTI_MEMORY,
            reason: "asked for",
            evidence: "a test",
        };
        const { objectId, rationale } = await write(h, "create", args, "call-1");
        expect(rationale).toBe("a test");
        // As the daemon answers once the generated expiry has moved on: the row, and no receipt, answers the call.
        const redelivered = async (again: EidnaraMemoryArgs) => {
            h.kernel.nextCommitState = { kind: "invalid", reason: "operation_key_reused" };
            const text = await run(h.client, "create", again, "call-1");
            expect(h.kernel.nextCommitState).toBeNull();
            return text;
        };
        expect(JSON.parse(await redelivered(args))).toMatchObject({
            outcome: "already applied",
            objectId,
        });
        expect(await redelivered({ ...args, evidence: "another test" })).toContain(
            "That write could not be matched with this request",
        );
        expect(h.kernel.liveRows()).toHaveLength(1);
    });
});

describe("executeEidnaraMemory get of an earlier version", () => {
    const id = (digit: string) => `mem_${digit.repeat(32)}`;
    const note = (earlier: string, newest: string) =>
        `${id(earlier)} is an earlier version of ${id(newest)}; this answer is for the newest.`;
    const seed = (digit: string) => ({
        object_id: id(digit),
        decision_kind: "ARCHITECTURE",
        summary: `Version ${digit}.`,
    });
    const get = async (client: KernelClient, ...digits: string[]) =>
        JSON.parse(await run(client, "get", { objectIds: digits.map(id) }, "call-get-newest"));
    const idsOf = (reply: { memories: { objectId: string }[] }) =>
        reply.memories.map((memory) => memory.objectId);
    const beforeEachLookup = (kernel: FakeKernel, act: () => void) => {
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            if (call.method === "kernel.chain") act();
            return reply(call);
        };
    };

    test("newest versions that one page cannot hold are read page by page", async () => {
        const { kernel, client } = harness();
        for (const [first, newest] of [
            ["1", "2"],
            ["4", "5"],
        ] as const) {
            kernel.seedDecision(seed(first));
            kernel.seedCorrection(id(first), seed(newest));
        }
        kernel.filteredReadRowCap = 1;
        const reply = await get(client, "1", "4");
        expect(idsOf(reply).sort()).toEqual([id("2"), id("5")]);
        expect(reply.notes).toEqual([note("1", "2"), note("4", "5")]);
        expect(reply.missingObjectIds).toEqual([]);
    });

    test("a newest version that a cut first read left out is not called unresolved once it is read", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        kernel.seedDecision(seed("3"));
        kernel.filteredReadRowCap = 1;
        const reply = await get(client, "1", "2", "3", "9");
        expect(idsOf(reply)).toEqual([id("3"), id("2")]);
        expect(reply.missingObjectIds).toEqual([]);
        expect(reply.unresolvedObjectIds).toEqual([id("9")]);
    });

    test("a newest version that no page serves is unresolved", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        kernel.filteredReadRowCap = 0;
        const reply = await get(client, "1");
        expect(reply.missingObjectIds).toEqual([]);
        expect(reply.unresolvedObjectIds).toEqual([id("1")]);
    });

    test("an expired newest version that the second read returns is missing behind a cut first read", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), {
            object_id: id("2"),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1_000 }),
        });
        kernel.seedDecision(seed("3"));
        kernel.filteredReadRowCap = 1;
        const reply = await get(client, "1", "2", "3");
        expect(idsOf(reply)).toEqual([id("3")]);
        expect(reply.missingObjectIds).toEqual([id("2")]);
        expect(reply.unresolvedObjectIds).toEqual([id("1")]);
    });

    test("a correction that lands behind the first read is left to the next get", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        beforeEachLookup(kernel, () => kernel.seedCorrection(id("2"), seed("3")));
        const reply = await get(client, "1", "2");
        expect(idsOf(reply)).toEqual([id("2")]);
        expect(reply.memories[0].knownAsOf).toBe(reply.knownAsOf);
        expect(reply.notes).toBeUndefined();
        expect(reply.missingObjectIds).toEqual([id("1")]);
    });

    test("a newest version that expires behind the first read is missing", async () => {
        const { kernel, client } = harness();
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            const expiresAt = Date.now() + 1_000;
            kernel.seedDecision(seed("1"));
            kernel.seedCorrection(id("1"), {
                object_id: id("2"),
                decision_kind: "REJECTED_APPROACH",
                summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt }),
            });
            expect((await get(client, "1")).notes).toEqual([note("1", "2")]);
            beforeEachLookup(kernel, () => setSystemTime(expiresAt));
            const reply = await get(client, "1");
            expect(reply.memories).toEqual([]);
            expect(reply.missingObjectIds).toEqual([id("1")]);
        } finally {
            setSystemTime();
        }
    });

    test("a memory of the first read that expires behind it is missing", async () => {
        const { kernel, client } = harness();
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            const expiresAt = Date.now() + 1_000;
            kernel.seedDecision({
                object_id: id("3"),
                decision_kind: "REJECTED_APPROACH",
                summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt }),
            });
            expect(idsOf(await get(client, "3", "9"))).toEqual([id("3")]);
            beforeEachLookup(kernel, () => setSystemTime(expiresAt));
            const reply = await get(client, "3", "9");
            expect(reply.memories).toEqual([]);
            expect(reply.missingObjectIds).toEqual([id("3"), id("9")]);
        } finally {
            setSystemTime();
        }
    });

    test.each([
        [1, [note("1", "2")], []],
        // The lookup went to another daemon than the one that served the head.
        [2, undefined, [id("1")]],
    ])("a connection that changes with reply %i decides whether a lookup counts", async (changesAt, notes, missing) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        const connectionIdentity = () => String(transport.calls.length >= changesAt);
        Object.assign(transport, { connectionIdentity });
        const reply = await get(client, "1", "2");
        expect(idsOf(reply)).toEqual([id("2")]);
        expect(reply.notes).toEqual(notes);
        expect(reply.missingObjectIds).toEqual(missing);
    });

    test("a caller that cancels behind a read that served every id still gets the memory", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision(seed("1"));
        const controller = new AbortController();
        const reply = transport.call.bind(transport);
        transport.call = async (args) => reply(args).finally(() => controller.abort());
        const args = { objectIds: [id("1")] };
        const text = await run(client, "get", args, "call-get-served", controller.signal);
        expect(idsOf(JSON.parse(text))).toEqual([id("1")]);
    });

    test.each([2, 3])("a caller that cancels at reply %i is told so", async (endsAt) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        const controller = new AbortController();
        const reply = transport.call.bind(transport);
        transport.call = async (args) => {
            const answer = await reply(args);
            if (transport.calls.length === endsAt) controller.abort();
            return answer;
        };
        const args = { objectIds: [id("1")] };
        const text = await run(client, "get", args, "call-get-cancel", controller.signal);
        expect(text).toBe("Error: The memory request was cancelled before it completed.");
        expect(transport.calls).toHaveLength(endsAt);
    });

    test("one lookup and one read answer for every id, and what stays unserved is missing", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        kernel.seedCorrection(id("2"), seed("3"));
        kernel.seedDecision(seed("4"));
        kernel.seedCorrection(id("4"), { ...seed("5"), disposition: "rejected" });
        kernel.seedDecision(seed("6"));
        kernel.seedCorrection(id("6"), seed("7"));

        // The newest version of 6 is asked for beside it, and so is a memory that nothing corrected.
        const objectIds = ["1", "2", "4", "6", "7", "9"].map(id);
        const reply = JSON.parse(await run(client, "get", { objectIds }, "call-get-earlier"));
        expect(reply.memories.map((memory: { objectId: string }) => memory.objectId)).toEqual([
            id("7"),
            id("3"),
        ]);
        expect(reply.notes).toEqual([note("1", "3"), note("2", "3"), note("6", "7")]);
        expect(reply.missingObjectIds).toEqual([id("4"), id("9")]);
        expect(transport.methods()).toEqual(["kernel.read", "kernel.chain", "kernel.read"]);
        expect(transport.calls[1]?.body).toMatchObject({ ids: ["1", "2", "4", "6", "9"].map(id) });
        expect(transport.calls[2]?.body).toMatchObject({ object_ids: [id("3"), id("5")] });
    });

    test("the notes of twenty earlier ids stay inside the response budget", async () => {
        const { kernel, client } = harness();
        const seed = (prefix: string, n: number) => ({
            object_id: `mem_${prefix.repeat(30)}${n + 10}`,
            decision_kind: "ARCHITECTURE",
            summary: "x".repeat(700),
        });
        const objectIds = Array.from({ length: 20 }, (_, n) => {
            const { object_id } = kernel.seedDecision(seed("a", n));
            kernel.seedCorrection(object_id, seed("b", n));
            return object_id;
        });
        const text = await run(client, "get", { objectIds }, "call-get-twenty");
        const reply = JSON.parse(text);
        expect(reply.notes).toHaveLength(20);
        expect(reply.memories.length + reply.elidedObjectIds.length).toBe(20);
        expect(reply.missingObjectIds).toEqual([]);
        // The slack is the one that the test of the echoed ids gives the keys around them, and the ids elided by name.
        const elided = Buffer.byteLength(JSON.stringify(reply.elidedObjectIds), "utf8");
        expect(Buffer.byteLength(text, "utf8")).toBeLessThan(
            EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES + 512 + elided,
        );
    });
});

describe("executeEidnaraMemory under an id that the read does not serve", () => {
    const id = (digit: string) => `mem_${digit.repeat(32)}`;
    const seed = (digit: string, summary = `Version ${digit}`) => ({
        object_id: id(digit),
        decision_kind: "ARCHITECTURE",
        summary,
    });
    const stands = (earlier: string, newestId: string) =>
        `${id(earlier)} is an earlier version of ${newestId}, which already reads as this call asks: the change stands, and nothing was written.`;
    const reads = (earlier: string, newestId: string, words: string) =>
        `${id(earlier)} is an earlier version of ${newestId}, which now reads: ${words}. Nothing was written. To change it, revise ${newestId}.`;
    const takenOut = (digit: string) =>
        `${id(digit)} was taken out, as an archive or an erase does, and no version replaced it; nothing was written.`;
    const notFound = (...digits: string[]) =>
        `memory not found or not visible from this project: ${digits.map(id).join(", ")}`;
    const retire = (kernel: FakeKernel, digit: string) => {
        const object = kernel.objects.get(id(digit));
        if (!object) throw new Error("no such object");
        kernel.touch(id(digit));
        object.invalidated_commit_seq = kernel.tip;
    };
    /** The refusal of one call, behind the check that the store is as before it and that no commit but an archive's receipt probe went out. */
    const refusal = async (
        { kernel, transport, client }: ReturnType<typeof harness>,
        action: EidnaraMemoryAction,
        args: EidnaraMemoryArgs,
        call = `call-${action}-again`,
    ) => {
        const stored = JSON.stringify([...kernel.objects]);
        const from = transport.calls.length;
        const error = await run(client, action, args, call).catch((thrown: unknown) => thrown);
        expect(error).toBeInstanceOf(MemoryInputError);
        expect(JSON.stringify([...kernel.objects])).toBe(stored);
        const commits = transport.calls
            .slice(from)
            .filter(({ method }) => method === "kernel.commit")
            .map(({ body }) => (body as { tokens: unknown }).tokens);
        const probe = [{ object_id: args.objectId, known_as_of: 0 }];
        expect(commits).toEqual(action === "archive" ? [probe] : []);
        return (error as Error).message;
    };

    const FINDING = { decision_kind: "FINDING", rationale: "a run" };
    const REJECTED = {
        decision_kind: "REJECTED_APPROACH",
        summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: Date.now() + 86_400_000 }),
    };
    test.each<[string, object, EidnaraMemoryArgs]>([
        ["words", {}, { content: " Reworded " }],
        ["every field", {}, { category: "NAMING", content: "Reworded", reason: "asked" }],
        ["a reason alone", {}, { reason: "asked" }],
        ["evidence beside a reason", FINDING, { reason: "asked", evidence: "a second run" }],
        // The finding keeps its evidence, so the reason is stored nowhere and does not tell the two apart.
        ["words and a reason of a finding", FINDING, { content: "Reworded", reason: "asked" }],
        [
            "a rejected approach",
            REJECTED,
            {
                category: "REJECTED_APPROACH",
                antiMemory: { ...ANTI_MEMORY, trigger: "a cache" },
            },
        ],
    ])("a revise that states %s is told that its change stands", async (_states, first, stated) => {
        const h = harness();
        h.kernel.seedDecision({ ...seed("1"), ...first });
        const args = { objectId: id("1"), ...stated };
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            // The answer is lost, so only the store holds the id of the successor.
            await run(h.client, "revise", args, "call-revise");
            // The expiry that the tool gives a rejected approach has moved on by then.
            setSystemTime(new Date("2026-03-03T12:00:00Z"));
            const newestId = h.kernel.liveRows()[0]?.object_id as string;
            expect(await refusal(h, "revise", args)).toBe(stands("1", newestId));
        } finally {
            setSystemTime();
        }
    });

    test("a merge asked again is told for each target that its change stands", async () => {
        const h = harness();
        h.kernel.seedDecision(seed("1"));
        h.kernel.seedDecision(seed("4"));
        const args = { objectIds: [id("4"), id("1")], content: "Both" };
        await run(h.client, "merge", args, "call-merge");
        const newestId = h.kernel.liveRows()[0]?.object_id as string;
        expect(await refusal(h, "merge", args)).toBe(
            `${stands("4", newestId)} ${stands("1", newestId)}`,
        );
        // Both targets lead to one version, which is read once.
        expect(h.transport.calls.at(-1)?.body).toMatchObject({ object_ids: [newestId] });
        const other = { ...args, content: "Both of them" };
        expect(await refusal(h, "merge", other, "call-merge-other")).toBe(
            `${reads("4", newestId, "Both")} ${reads("1", newestId, "Both")}`,
        );
    });

    test("a merge whose targets lead to two memories of the words that it asks for does not stand", async () => {
        const h = harness();
        for (const [earlier, newest] of [
            ["1", "2"],
            ["4", "5"],
        ] as const) {
            h.kernel.seedDecision(seed(earlier));
            h.kernel.seedCorrection(id(earlier), seed(newest, "Both"));
        }
        expect(await refusal(h, "merge", { objectIds: [id("1"), id("4")], content: "Both" })).toBe(
            `${reads("1", id("2"), "Both")} ${reads("4", id("5"), "Both")}`,
        );
        // A third target beside two that lead to one memory.
        h.kernel.seedDecision(seed("6"));
        h.kernel.seedCorrection(id("6"), seed("2", "Both"));
        const three = { objectIds: [id("1"), id("6"), id("4")], content: "Both" };
        expect(await refusal(h, "merge", three, "call-three")).toBe(
            `${reads("1", id("2"), "Both")} ${reads("6", id("2"), "Both")} ${reads("4", id("5"), "Both")}`,
        );
    });

    test("an archive asked again is told that the memory was taken out, behind its receipt probe", async () => {
        const h = harness();
        h.kernel.seedDecision(seed("1"));
        const args = { objectId: id("1") };
        await run(h.client, "archive", args, "call-archive");
        const from = h.transport.calls.length;
        expect(await refusal(h, "archive", args)).toBe(takenOut("1"));
        expect(h.transport.methods().slice(from)).toEqual([
            "kernel.read",
            "kernel.commit",
            "kernel.chain",
        ]);
        expect(await refusal(h, "revise", { ...args, content: "Back" })).toBe(takenOut("1"));
    });

    const writes: [EidnaraMemoryAction, EidnaraMemoryArgs][] = [
        // The words are the newest version's, and the category or the reason that the call states is not.
        ["revise", { objectId: id("1"), category: "NAMING", content: "Version 2" }],
        ["revise", { objectId: id("1"), content: "Version 2", reason: "asked" }],
        ["revise", { objectId: id("1"), content: "version 2" }],
        ["archive", { objectId: id("1") }],
        // The newest version reads as the merge asks, and the other target still stands beside it.
        ["merge", { objectIds: [id("1"), id("4")], content: "Version 2" }],
    ];
    test.each(
        writes,
    )("%s under an earlier id is refused with the newest version and its words, and changes no memory", async (action, args) => {
        const h = harness();
        h.kernel.seedDecision(seed("1"));
        h.kernel.seedCorrection(id("1"), seed("2"));
        h.kernel.seedDecision(seed("4"));
        expect(await refusal(h, action, args)).toBe(reads("1", id("2"), "Version 2"));
        const lookups = h.transport.calls.filter(({ method }) => method === "kernel.chain");
        expect(lookups.map(({ body }) => (body as { ids: string[] }).ids)).toEqual([[id("1")]]);
    });

    test("a rejected approach stands only where every part that the call states is the newest version's", async () => {
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            const expiresAt = Date.parse("2026-03-10T00:00:00Z");
            const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt });
            const other = { ...ANTI_MEMORY, rejectedStrategy: "Memcached" };
            const same = stands("1", id("2"));
            const differs = reads("1", id("2"), summary);
            for (const [stated, told] of [
                [{ antiMemory: ANTI_MEMORY }, same],
                [{ antiMemory: { ...ANTI_MEMORY, expiresAt } }, same],
                [{ antiMemory: other }, differs],
                [{ antiMemory: { ...other, expiresAt } }, differs],
                // A payload that no memory could hold, and a call that states two texts.
                [{ antiMemory: { ...ANTI_MEMORY, trigger: " ", expiresAt } }, differs],
                [{ antiMemory: ANTI_MEMORY, content: "Another text" }, differs],
                // The stored text as a positive memory's, which no write of this chain could hold.
                [{ category: null, content: summary }, differs],
            ] as [Record<string, unknown>, string][]) {
                const h = harness();
                h.kernel.seedDecision(seed("1"));
                h.kernel.seedCorrection(id("1"), {
                    object_id: id("2"),
                    decision_kind: "REJECTED_APPROACH",
                    summary,
                });
                const args = rawArgs({
                    objectId: id("1"),
                    category: "REJECTED_APPROACH",
                    ...stated,
                });
                expect(await refusal(h, "revise", args)).toBe(told);
            }
        } finally {
            setSystemTime();
        }
    });

    test("a merge that states two texts, and a rejected approach asked of a positive memory, do not stand", async () => {
        const antiMemory = { ...ANTI_MEMORY, expiresAt: Date.now() + 86_400_000 };
        const summary = renderAntiMemoryContent(antiMemory);
        const newest = (decision_kind: string) => {
            const h = harness();
            for (const earlier of ["1", "4"]) {
                h.kernel.seedDecision(seed(earlier));
                h.kernel.seedCorrection(id(earlier), { ...seed("2", summary), decision_kind });
            }
            return h;
        };
        const merge = { objectIds: [id("1"), id("4")], antiMemory };
        const differs = `${reads("1", id("2"), summary)} ${reads("4", id("2"), summary)}`;
        const rejected = newest("REJECTED_APPROACH");
        const same = `${stands("1", id("2"))} ${stands("4", id("2"))}`;
        expect(await refusal(rejected, "merge", merge)).toBe(same);
        const mixed = { ...merge, content: "Another text" };
        expect(await refusal(rejected, "merge", mixed)).toBe(differs);
        expect(await refusal(newest("ARCHITECTURE"), "merge", merge)).toBe(differs);
    });

    test("a newest version's words are bounded as a get bounds a field", async () => {
        const h = harness();
        h.kernel.seedDecision(seed("1"));
        h.kernel.seedCorrection(id("1"), seed("2", `${"é".repeat(512)}w`));
        expect(await refusal(h, "archive", { objectId: id("1") })).toBe(
            reads("1", id("2"), `${"é".repeat(512)}… [truncated]`),
        );
    });

    test("a newest version that capture recorded and keeps for search is not to be revised", async () => {
        const cure =
            "To correct it, create a memory of your own, unless one with those words stands already.";
        const args = { objectId: id("1"), content: "Version 9" };
        for (const [source_id, labeled, last] of [
            ["memory_capture", true, cure],
            // A rule of the user's that capture had approved is served with no label.
            ["memory_capture", false, `To change it, revise ${id("2")}.`],
        ] as const) {
            const h = harness();
            h.kernel.seedDecision({ ...seed("1"), source_id });
            h.kernel.seedCorrection(id("1"), { ...seed("2"), labeled });
            for (const action of ["revise", "archive"] as const) {
                expect(await refusal(h, action, args)).toBe(
                    `${id("1")} is an earlier version of ${id("2")}, which now reads: Version 2. Nothing was written. ${last}`,
                );
            }
        }
    });

    test("a newest version that capture recorded for one principal alone is named with no way to store it for the project", async () => {
        const h = harness();
        h.kernel.seedDecision({ ...seed("1"), source_id: "memory_capture" });
        const { decision } = h.kernel.seedCorrection(id("1"), seed("2"));
        if (!decision) throw new Error("the seed stored no decision");
        Object.assign(decision.payload, { author: "ana", applies_to: "ana" });
        expect(await refusal(h, "revise", { objectId: id("1"), content: "Version 9" })).toBe(
            `${id("1")} is an earlier version of ${id("2")}, which now reads: Version 2. Nothing was written.`,
        );
    });

    const corrected = (newest: object) => (kernel: FakeKernel) => {
        kernel.seedDecision({ ...seed("1"), projectRoot: PROJECT });
        kernel.seedCorrection(id("1"), { ...seed("2"), ...newest });
    };
    /** The harness of an earlier id whose newest version is served, with `kernel.chain` answered by `lookup`. */
    const lookupAnswers = (lookup: (h: ReturnType<typeof harness>) => unknown, newest = {}) => {
        const h = harness();
        corrected(newest)(h.kernel);
        const send = h.transport.call.bind(h.transport);
        h.transport.call = async (call) => {
            const answer = await send(call);
            return call.method === "kernel.chain" ? lookup(h) : answer;
        };
        return h;
    };
    const seeded = (act: (kernel: FakeKernel) => void) => {
        const h = harness();
        act(h.kernel);
        return h;
    };
    /** The harness of an earlier id whose newest version is served, or of the store that `act` makes, with another daemon behind each call of `method`. */
    const daemonChangesWith = (method: string, act = corrected({})) => {
        const h = seeded(act);
        const connectionIdentity = () =>
            String(h.transport.methods().filter((sent) => sent === method).length);
        Object.assign(h.transport, { connectionIdentity });
        return h;
    };
    const takenOutOne = (kernel: FakeKernel) => {
        kernel.seedDecision(seed("1"));
        retire(kernel, "1");
    };
    const chains = (...entries: object[]) => ({ state: { kind: "available" }, chains: entries });
    const head = { state: "resolved", head_id: id("2"), head_live: true };
    test.each<[string, () => ReturnType<typeof harness>]>([
        ["that was never written", () => harness()],
        [
            "of another project",
            () => seeded((kernel) => kernel.seedDecision({ ...seed("1"), projectRoot: "/tmp/b" })),
        ],
        [
            "that lives and that no read serves",
            () =>
                seeded((kernel) => kernel.seedDecision({ ...seed("1"), disposition: "rejected" })),
        ],
        [
            "whose newest version was taken out",
            () =>
                seeded((kernel) => {
                    corrected({})(kernel);
                    retire(kernel, "2");
                }),
        ],
        [
            "whose newest version no read serves",
            () => seeded(corrected({ disposition: "quarantined" })),
        ],
        [
            // The tool trims the id that it is given, so advice to revise this one would reach another memory.
            "whose newest version has an id with a blank at its end",
            () =>
                seeded((kernel) => {
                    corrected({ object_id: `${id("2")} ` })(kernel);
                    kernel.seedDecision(seed("2", "An unrelated memory"));
                }),
        ],
        [
            "whose newest version has expired",
            () =>
                seeded(
                    corrected({
                        decision_kind: "REJECTED_APPROACH",
                        summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1_000 }),
                    }),
                ),
        ],
        ["whose lookup is unresolved", () => lookupAnswers(() => chains({ state: "unresolved" }))],
        [
            "whose lookup got no answer",
            () =>
                lookupAnswers(() => {
                    throw new HostCallError("terminal", "the lookup went", "internal");
                }),
        ],
        [
            "whose lookup the daemon answered with a state",
            () =>
                lookupAnswers(() => ({ state: { kind: "unavailable", reason: "store_starting" } })),
        ],
        [
            "whose newest version no read could be had of",
            () =>
                lookupAnswers(({ kernel }) => {
                    kernel.surfaceStates.set("explicit_search", {
                        kind: "unavailable",
                        reason: "store_unavailable",
                    });
                    return chains(head);
                }),
        ],
        [
            "whose lookup another daemon answered than the one before it",
            () => daemonChangesWith("kernel.chain"),
        ],
        [
            "that was taken out, where another daemon answered the lookup",
            () => daemonChangesWith("kernel.chain", takenOutOne),
        ],
        [
            "whose newest version another daemon served than the one that named it",
            () => daemonChangesWith("kernel.read"),
        ],
    ])("an id %s is told as one that never was", async (_kind, open) => {
        for (const action of ["revise", "archive"] as const) {
            const h = open();
            const args = { objectId: id("1"), content: "Version 9" };
            expect(await refusal(h, action, args)).toBe(notFound("1"));
            expect(h.transport.methods()).toContain("kernel.chain");
        }
    });

    test.each([
        ["an earlier version", corrected({})],
        ["taken out", takenOutOne],
    ])("an archive whose receipt probe went to another daemon does not say that its id is %s", async (_kind, act) => {
        const h = daemonChangesWith("kernel.commit", act);
        expect(await refusal(h, "archive", { objectId: id("1") })).toBe(notFound("1"));
        expect(h.transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
    });

    test("a merge behind whose first read another daemon answers tells nothing of any target, and one that stays with its daemon tells of each", async () => {
        const store = (kernel: FakeKernel) => {
            corrected({})(kernel);
            kernel.seedDecision(seed("3"));
            retire(kernel, "3");
        };
        const args = { objectIds: [id("3"), id("1")], content: "Version 9" };
        expect(await refusal(daemonChangesWith("kernel.read", store), "merge", args)).toBe(
            notFound("3", "1"),
        );
        const changed = daemonChangesWith("kernel.chain", store);
        expect(await refusal(changed, "merge", args)).toBe(notFound("3", "1"));
        expect(changed.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
        expect(await refusal(daemonChangesWith("no method", store), "merge", args)).toBe(
            `${takenOut("3")} ${reads("1", id("2"), "Version 2")}`,
        );
    });

    test("an archive under a call id that holds the separator is applied, and answers as applied when it is delivered again", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision(seed("1"));
        const archive = () => run(client, "archive", { objectId: id("1") }, "call\u001fone");
        expect(JSON.parse(await archive())).toMatchObject({ outcome: "applied" });
        expect(JSON.parse(await archive())).toMatchObject({ outcome: "already applied" });
    });

    test("a newest version that expires behind its read is told as one that never was, and at one instant for every id", async () => {
        const clock = spyOn(Date, "now");
        try {
            const expiresAt = Date.parse("2026-03-01T12:00:00Z");
            setSystemTime(expiresAt - 1_000);
            const newest = {
                decision_kind: "REJECTED_APPROACH",
                summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt }),
            };
            const args = { objectId: id("1") };
            /** `act` runs behind the reply to the read of the newest version. */
            const behindHeadRead = (act: () => void) => {
                const h = seeded(corrected(newest));
                const send = h.transport.call.bind(h.transport);
                h.transport.call = async (call) => {
                    const answer = await send(call);
                    const { object_ids: ids } = call.body as { object_ids?: string[] };
                    if (ids?.includes(id("2"))) act();
                    return answer;
                };
                return h;
            };
            const told = (earlier: string) => reads(earlier, id("2"), newest.summary);
            const still = behindHeadRead(() => {});
            expect(await refusal(still, "archive", args)).toBe(told("1"));
            const h = behindHeadRead(() => setSystemTime(expiresAt));
            expect(await refusal(h, "archive", args)).toBe(notFound("1"));
            // The clock passes the expiry behind its first reading.
            setSystemTime(expiresAt - 1_000);
            const two = behindHeadRead(() => {
                clock.mockReturnValue(expiresAt).mockReturnValueOnce(expiresAt - 1);
            });
            two.kernel.seedDecision(seed("4"));
            two.kernel.seedCorrection(id("4"), { ...seed("2"), ...newest });
            const both = { objectIds: [id("1"), id("4")], content: "Both" };
            expect(await refusal(two, "merge", both)).toBe(`${told("1")} ${told("4")}`);
        } finally {
            clock.mockRestore();
            setSystemTime();
        }
    });

    test("a merge tells each target apart, and names those it tells nothing of in one last sentence", async () => {
        const h = harness();
        h.kernel.seedDecision(seed("1"));
        h.kernel.seedCorrection(id("1"), seed("2"));
        h.kernel.seedDecision(seed("3"));
        retire(h.kernel, "3");
        h.kernel.seedDecision({ ...seed("5"), projectRoot: "/tmp/b" });
        h.kernel.seedDecision(seed("6"));
        h.kernel.seedCorrection(id("6"), seed("7"));
        h.kernel.seedDecision({ ...seed("8"), disposition: "rejected" });
        const args = { objectIds: ["9", "6", "3", "5", "1", "8"].map(id), content: "Version 2" };
        expect(await refusal(h, "merge", args)).toBe(
            `${reads("6", id("7"), "Version 7")} ${takenOut("3")} ${reads("1", id("2"), "Version 2")} ${notFound("9", "5", "8")}`,
        );
        expect(h.transport.methods()).toEqual(["kernel.read", "kernel.chain", "kernel.read"]);
        expect(h.transport.calls[2]?.body).toMatchObject({ object_ids: [id("7"), id("2")] });
    });

    test.each([
        [1, ["kernel.read"]],
        [2, ["kernel.read", "kernel.chain"]],
    ])("a caller that cancels at reply %i asks nothing more", async (endsAt, sent) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        const controller = new AbortController();
        const send = transport.call.bind(transport);
        transport.call = async (args) => {
            const answer = await send(args);
            if (transport.calls.length === endsAt) controller.abort();
            return answer;
        };
        const args = { objectId: id("1"), content: "Version 9" };
        await expect(
            run(client, "revise", args, "call-cancelled", controller.signal),
        ).rejects.toThrow(new MemoryInputError(notFound("1")));
        expect(transport.methods()).toEqual(sent);
    });
});

describe("executeEidnaraMemory revise that changes nothing", () => {
    const seed = { object_id: "mem_a", decision_kind: "NAMING", summary: "A", rationale: "why" };
    const finding = { ...seed, decision_kind: "FINDING", rationale: "first run" };
    const bare = { ...finding, rationale: "" };
    const padded = { ...seed, summary: " A\n", rationale: "why\n" };
    const antiMemory = { ...ANTI_MEMORY, expiresAt: Date.now() + 86_400_000 };
    const summary = renderAntiMemoryContent(antiMemory);
    const rejected = { ...seed, decision_kind: "REJECTED_APPROACH", summary };
    // An expiry at a day's start, as the tool gives one, and nearer than the one that it would give now.
    const nextDay = (Math.floor(Date.now() / 86_400_000) + 2) * 86_400_000;
    const dated = {
        ...rejected,
        summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: nextDay }),
    };
    const revise = async (stored: typeof seed, stated: Record<string, unknown>) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision(stored);
        const args = rawArgs({ objectId: "mem_a", ...stated });
        const reply = JSON.parse(await run(client, "revise", args, "call-revise"));
        const isSent = transport.methods().includes("kernel.commit");
        const live = kernel.liveRows();
        const kept = live[0]?.decision?.payload;
        return { reply, isSent, live, kept };
    };

    test.each<[string, typeof seed, Record<string, unknown>]>([
        ["the stored category and words", seed, { category: "NAMING", content: " A " }],
        ["the stored rationale as well", seed, { content: "A", reason: "why" }],
        ["null alone", seed, { category: null, content: null, reason: null }],
        ["a reason alone for a finding", finding, { reason: "another reason" }],
        ["a finding's own evidence", finding, { reason: "another", evidence: "first run" }],
        ["the words of a finding that holds no evidence", bare, { content: "A", reason: "since" }],
        ["the category of a text with blanks around it", padded, { category: "NAMING" }],
        [
            "a reason for a finding whose evidence ends a line",
            { ...finding, rationale: "first run\n" },
            { reason: "since" },
        ],
        [
            "a rejected approach as it stands",
            rejected,
            { category: "REJECTED_APPROACH", antiMemory },
        ],
    ])("one that states %s sends no commit and says so", async (_states, stored, stated) => {
        const { reply, isSent, live, kept } = await revise(stored, stated);
        expect(kept).toEqual({ summary: stored.summary, rationale: stored.rationale });
        expect(reply).toEqual({
            action: "revise",
            outcome: "unchanged",
            objectId: "mem_a",
            note: "mem_a already reads as this call asks; nothing was written.",
        });
        expect(isSent).toBe(false);
        expect(live.map((row) => row.object_id)).toEqual(["mem_a"]);
    });

    test.each([
        "stale",
        "disputed",
    ] as const)("one that states the stored words of a memory marked %s leaves the mark on", async (disposition) => {
        const marked = { ...seed, disposition };
        const { reply, isSent, live } = await revise(marked, { category: "NAMING", content: "A" });
        expect(reply).toMatchObject({ outcome: "unchanged", objectId: "mem_a" });
        expect(isSent).toBe(false);
        expect(live).toMatchObject([{ object_id: "mem_a", disposition }]);
    });

    test.each<[string, typeof seed, Record<string, unknown>, string]>([
        ["the stored words in another case", seed, { content: "a" }, "why"],
        ["an empty reason", seed, { content: "A", reason: "" }, ""],
        // The tool trims a text that a call states, so these words are others than the stored ones.
        [
            "the words of a text with blanks around it, without them,",
            padded,
            { content: "A" },
            "why",
        ],
        ["new evidence alone for a finding", finding, { evidence: "second run" }, "second run"],
        [
            "a rejected approach with no expiry, which renews it,",
            dated,
            { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY },
            "why",
        ],
    ])("one that states %s is applied", async (_states, stored, stated, rationale) => {
        const { reply, isSent, live } = await revise(stored, stated);
        expect(reply.outcome).toBe("applied");
        expect(isSent).toBe(true);
        expect(live.map((row) => row.object_id)).toEqual([reply.objectId]);
        expect(live[0]?.decision?.payload.rationale).toBe(rationale);
    });
});

describe("executeEidnaraMemory conflict", () => {
    test.each([
        [
            "superseded",
            "The object was superseded; read again and target its replacement.",
            "eidnara_memory get.",
        ],
        [
            "retracted",
            "The object was retracted; read again and choose a live object.",
            "eidnara_memory get.",
        ],
        [
            "known_as_of_advanced",
            "The object changed since it was read; read it again before writing.",
            "eidnara_memory get, then retry.",
        ],
    ] as const)("%s names the ids to read again, and asks for a retry only where they still stand", async (reason, text, end) => {
        const { kernel, transport, client } = harness();
        const objectIds = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
        for (const object_id of objectIds)
            kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
        kernel.nextCommitState = { kind: "conflict", reason };
        expect(await run(client, "merge", { objectIds, content: "B" }, "call-merge")).toBe(
            `Error: ${text} Re-read ${objectIds.join(", ")} with ${end}`,
        );
        expect(transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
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
