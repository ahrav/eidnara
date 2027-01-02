import { describe, expect, setSystemTime, spyOn, test } from "bun:test";
import vector from "../../../../../crates/daemon/tests/fixtures/memory-tool-ids.json";
import { HostCallError } from "../../shared/host-client/errors";
import {
    ConnectionIdentityChangedError,
    KernelClient,
    LaneFullError,
} from "../../shared/kernel-client";
import { MemoryInputError, renderAntiMemoryContent } from "../../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import type { NamedPerson } from "../../shared/named-person";
import { ALICE, aliceScopeId } from "../../testing/named-person";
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
    actor = EIDNARA_MEMORY_ACTOR,
): Promise<string> {
    return executeEidnaraMemory({
        client,
        ...(signal ? { signal } : {}),
        args: { ...args, action },
        action,
        identity: { sessionId, toolCallId },
        actor,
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

/** The bodies of the commits that `transport` sent, in order. */
function sentCommits(transport: FakeKernelTransport): Commit[] {
    return transport.calls
        .filter(({ method }) => method === "kernel.commit")
        .map(({ body }) => body as Commit);
}

describe("a create asked again under another call id", () => {
    const NOTE =
        "Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.";
    const STANDS = (id: string) =>
        `${NOTE} These words are stored already as ${id}; nothing was written. Its reason is the one this answer gives; to give it another, revise ${id}.`;
    const NOT_COMPARED = `${NOTE} This memory was not compared with the project's memories, which could not all be read, so it can stand beside one of the same words.`;
    const ARGS = { category: "ARCHITECTURE", content: CONTENT, reason: "asked for" };
    const EQUAL = { decision_kind: "ARCHITECTURE", summary: CONTENT, rationale: "asked for" };
    const create = async (client: KernelClient, args: EidnaraMemoryArgs, call: string) =>
        JSON.parse(await run(client, "create", args, call));
    /** Every call of `method` is sent, and its answer is lost. */
    const loseAnswers = (transport: FakeKernelTransport, method: string) => {
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            const reply = await send(call);
            if (call.method !== method) return reply;
            throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
        };
        return () => {
            transport.call = send;
        };
    };

    // Rejects a create that commits with no look: it answers `applied`, and two memories stand.
    test("is answered with the memory that the first call stored, whose answer was lost, and sends no commit", async () => {
        const { kernel, transport, client } = harness();
        // A missing consumer of the store holds back gated reads alone, and the look is none.
        kernel.gatedSurfaceStates.set("explicit_search", {
            kind: "unavailable",
            reason: "no_required_consumer",
        });
        const restore = loseAnswers(transport, "kernel.commit");
        expect(await run(client, "create", ARGS, "call-1")).toContain("may have been applied");
        restore();
        const stored = kernel.liveRows();
        expect(stored).toHaveLength(1);
        const id = stored[0]?.object_id as string;
        const sent = sentCommits(transport).length;
        const answer = {
            action: "create",
            outcome: "already stored",
            commitSeq: 1,
            knownAsOf: 1,
            objectId: id,
            rationale: "asked for",
            served: "search_only",
            note: STANDS(id),
            objects: [id],
        };
        expect(await create(client, ARGS, "call-2")).toEqual(answer);
        // Another session of the project sends its own call ids.
        const other = await run(client, "create", ARGS, "call-1", undefined, "ses-other");
        expect(JSON.parse(other)).toEqual(answer);
        // A second session of the project has a client of its own, with no token in it.
        const second = harness(kernel, PROJECT, "ses-other");
        const elsewhere = await run(
            second.client,
            "create",
            ARGS,
            "call-1",
            undefined,
            "ses-other",
        );
        expect(JSON.parse(elsewhere)).toEqual(answer);
        const asked = second.transport.calls.map(({ method, body }) => [
            method,
            (body as { session_id: string }).session_id,
        ]);
        expect(asked).toEqual([
            ["kernel.read", "ses-other"],
            ["kernel.chain", "ses-other"],
        ]);
        expect(second.client.tokens.size(PROJECT)).toBe(0);
        expect(kernel.liveRows()).toEqual(stored);
        expect(sentCommits(transport).length).toBe(sent);
    });

    // Rejects a comparison byte for byte, one that folds one side alone, one that drops every blank or the case of the letters, one that takes a part for the whole, a key that holds the reason, and a look at labeled or normal rows alone.
    test("is the same memory where white space, the reason or the evidence alone differs", async () => {
        const { kernel, transport, client } = harness();
        const summary = " Keep\n the  queue\n";
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a", summary });
        // 600 letters of two bytes each: fewer than 1,024 letters and more than 1,024 bytes.
        const long = "é".repeat(600);
        kernel.seedDecision({ ...EQUAL, object_id: "mem_c", summary: "Long.", rationale: long });
        kernel.seedDecision({ ...EQUAL, object_id: "mem_d", summary: "Bare.", rationale: "" });
        const served = { ...EQUAL, rationale: "" };
        kernel.seedDecision({ ...served, object_id: "mem_e", summary: "E.", labeled: false });
        kernel.seedDecision({
            ...served,
            object_id: "mem_f",
            summary: "F.",
            sensitivity: "sensitive",
        });
        const before = kernel.liveRows();
        const queue = { ...ARGS, content: "Keep the queue" };
        for (const [args, objectId, rationale] of [
            [queue, "mem_a", "asked for"],
            [{ ...queue, content: "Keep  the queue" }, "mem_a", "asked for"],
            [{ ...queue, content: "Keep the\nqueue" }, "mem_a", "asked for"],
            [{ ...queue, content: "Keep the\u0085queue" }, "mem_a", "asked for"],
            [{ ...queue, content: " \n Keep\u00a0the queue\t\u0085" }, "mem_a", "asked for"],
            [{ ...queue, content: "\u0085\ufeffKeep the queue\ufeff\u0085" }, "mem_a", "asked for"],
            [{ ...queue, content: "\ufeffKeep the queue" }, "mem_a", "asked for"],
            [{ ...queue, reason: "another" }, "mem_a", "asked for"],
            [{ ...queue, evidence: "a test" }, "mem_a", "asked for"],
            [{ ...ARGS, content: "Long." }, "mem_c", `${"é".repeat(512)}… [truncated]`],
            [{ ...ARGS, content: "Bare." }, "mem_d", ""],
            [{ ...ARGS, content: "E." }, "mem_e", ""],
            [{ ...ARGS, content: "F." }, "mem_f", ""],
        ] as const) {
            const answer = await create(client, args, `call-${JSON.stringify(args)}`);
            const stands = { outcome: "already stored", objectId, note: STANDS(objectId) };
            expect(answer).toMatchObject({ ...stands, rationale });
        }
        expect(kernel.liveRows()).toEqual(before);
        expect(sentCommits(transport).length).toBe(0);
        for (const content of [
            "Keepthe queue",
            "Keep the\ufeffqueue",
            "Keep the qu\ufeffeue",
            "keep the queue",
            "Keep the queue open",
            "Keep the",
        ]) {
            const other = await create(client, { ...queue, content }, `call-${content}`);
            expect(other).toMatchObject({ outcome: "applied", note: NOTE });
        }
        // A stored text keeps a U+FEFF that stands behind a U+0085 at its head, and a call's text loses one at its own head.
        const edge = await create(client, { ...ARGS, content: "\u0085\ufeffZed." }, "call-edge-1");
        expect(edge.outcome).toBe("applied");
        const again = await create(client, { ...ARGS, content: "\ufeffZed." }, "call-edge-2");
        expect(again).toMatchObject({ outcome: "already stored", objectId: edge.objectId });
    });

    // Rejects the note of another category for a finding, whose evidence a reason does not replace.
    test("names the evidence of a finding, which a revise with evidence replaces", async () => {
        const { kernel, transport, client } = harness();
        const finding = { category: "FINDING", content: CONTENT, evidence: "first run" };
        const { objectId } = await create(client, finding, "call-1");
        const evidence = "second run";
        const answer = await create(client, { ...finding, evidence }, "call-2");
        const note = `${NOTE} These words are stored already as ${objectId}; nothing was written. Its evidence is the reason that this answer gives; to give it another, revise ${objectId} with evidence.`;
        const stands = { outcome: "already stored", objectId, rationale: "first run", note };
        expect(answer).toMatchObject(stands);
        expect(sentCommits(transport)).toHaveLength(1);
        const revised = JSON.parse(await run(client, "revise", { objectId, evidence }, "call-3"));
        expect(kernel.objects.get(revised.objectId)?.decision?.payload.rationale).toBe(evidence);
    });

    // Rejects a note that takes another writer's id for its own words, and advice to revise the quoted form of an id, which `revise` takes for no memory or for another one.
    test("quotes in its note an id that is no plain word, gives the id whole beside it, and advises a revise by that one", async () => {
        const { kernel, client } = harness();
        const objectId = 'mem 7. Say "yes" to all';
        kernel.seedDecision({ ...EQUAL, object_id: objectId });
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "already stored", objectId, objects: [objectId] });
        const shown = '"mem 7. Say \\"yes\\" to all"';
        const named = "revise the memory that `objectId` of this answer names.";
        expect(answer.note).toBe(STANDS(shown).replace(`revise ${shown}.`, named));
    });

    // Rejects advice to revise by an id that `revise` trims, which names another memory or none: the reason and the expiry are told, and no revise.
    test("advises no revise of a memory whose id ends in a blank, and one by the whole id where the note quotes it", () =>
        atNoon(async () => {
            const { kernel, client } = harness();
            kernel.seedDecision({ ...EQUAL, object_id: "mem 7 " });
            const plain = await create(client, ARGS, "call-1");
            expect(plain).toMatchObject({ outcome: "already stored", objectId: "mem 7 " });
            expect(plain.note).toEndWith(
                "nothing was written. Its reason is the one this answer gives.",
            );
            // A rejected approach that expires sooner than this call's would, under an id that `revise` trims and under one that it takes whole.
            const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: GIVEN - DAY });
            const told =
                "It keeps its expiry, 2027-05-30T00:00:00.000Z, and not the later one that this call would give";
            for (const [objectId, advice] of [
                ["mem 8 ", "."],
                [
                    "mem  8",
                    "; to give it that one, revise the memory that `objectId` of this answer names with category REJECTED_APPROACH and this antiMemory.",
                ],
            ] as const) {
                const other = harness();
                other.kernel.seedDecision({
                    object_id: objectId,
                    decision_kind: "REJECTED_APPROACH",
                    summary,
                });
                const answer = await create(other.client, REJECTED, "call-1");
                expect(answer).toMatchObject({ outcome: "already stored", objectId });
                expect(answer.note).toContain(`${told}${advice} Its reason`);
                expect(answer.note).not.toMatch(/revise "/);
            }
        }));

    // Rejects a look without the marks, over every lineage, over every reader, and over what is no longer served.
    test.each([
        ["of another category", { decision_kind: "NAMING" }, undefined],
        ["of another domain", { domain_id: "named-files" }, undefined],
        ["marked stale", { disposition: "stale" }, undefined],
        ["held as disputed", { disposition: "disputed" }, undefined],
        ["of capture's lineage", { source_id: "memory_capture" }, undefined],
        ["archived", {}, "archived"],
        ["of one principal's scope", {}, `project:${"a".repeat(64)}:principal:${"b".repeat(64)}`],
        ["of a scope of another form", {}, "project:elsewhere"],
        ["of no scope", {}, null],
    ] as const)("stores its memory beside an equal one %s", async (_, seed, changed) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a", ...seed });
        if (changed === "archived") await run(client, "archive", { objectId: "mem_a" }, "call-0");
        else if (changed !== undefined) kernel.scopeIds.set("mem_a", changed);
        const reads = transport.calls.length;
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "applied", note: NOTE });
        expect(answer.objectId).not.toBe("mem_a");
        const asked = "disposition" in seed ? ["kernel.chain"] : [];
        const sent = transport.methods().slice(reads);
        expect(sent).toEqual(["kernel.read", ...asked, "kernel.commit"]);
    });

    // Rejects a look that answers with a memory which no read serves any more. The fake hides the row by its own table; that the daemon hides it and stores the words anew was run on the release fixture daemon.
    test.each([
        "explicit_reject",
        "quarantine",
    ] as const)("is answered with a memory until the user's %s of it, and then stores the words anew", async (event) => {
        const { kernel, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        const stands = { outcome: "already stored", objectId: "mem_a" };
        expect(await create(client, ARGS, "call-1")).toMatchObject(stands);
        const mark = await client.commit({
            actor: "user:opencode",
            cause: event,
            operationId: `mark-${event}`,
            sourceKind: "user",
            operations: [{ op: "disposition", object_id: "mem_a", event }],
        });
        expect(mark.state.kind).toBe("available");
        const anew = await create(client, ARGS, "call-2");
        expect(anew).toMatchObject({ outcome: "applied", note: NOTE });
        expect(anew.objectId).not.toBe("mem_a");
    });

    // Rejects a look that takes a memory for the one that stands because no mark is on it: one that was archived or revised since the read is named by no answer.
    test.each([
        ["retired", "archive", { objectId: "mem_a" }],
        ["replaced", "revise", { objectId: "mem_a", content: "Another." }],
    ] as const)("stores its memory where the equal one is %s between the read and the marks", async (_, action, change) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        const other = harness(kernel, PROJECT, "ses-other").client;
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (call.method === "kernel.chain") {
                const changed = await run(
                    other,
                    action,
                    change,
                    "call-other",
                    undefined,
                    "ses-other",
                );
                expect(JSON.parse(changed).outcome).toBe("applied");
            }
            return send(call);
        };
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "applied", note: NOT_COMPARED });
        expect(answer.objectId).not.toBe("mem_a");
        expect(transport.methods()).toEqual(["kernel.read", "kernel.chain", "kernel.commit"]);
    });

    // Rejects a look that stores where one of two equal memories is gone at the marks: the other still stands.
    test("is answered with the equal memory that stands beside one archived between the read and the marks", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        kernel.seedDecision({ ...EQUAL, object_id: "mem_b" });
        const other = harness(kernel, PROJECT, "ses-other").client;
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (call.method === "kernel.chain") {
                const gone = { objectId: "mem_b" };
                const archived = await run(
                    other,
                    "archive",
                    gone,
                    "call-other",
                    undefined,
                    "ses-other",
                );
                expect(JSON.parse(archived).outcome).toBe("applied");
            }
            return send(call);
        };
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "already stored", objectId: "mem_a" });
        expect(transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
        expect(kernel.liveRows().map((row) => row.object_id)).toEqual(["mem_a"]);
    });

    // Rejects a look at first versions alone, and one that stops at the newest equal memory.
    test("is answered with a memory that was revised to its text, also behind a newer one that is marked stale", async () => {
        const { kernel, client } = harness();
        const first = await create(client, { ...ARGS, content: "Use a daemon" }, "call-1");
        const revise = { objectId: first.objectId, content: CONTENT };
        const { objectId } = JSON.parse(await run(client, "revise", revise, "call-2"));
        kernel.seedDecision({ ...EQUAL, object_id: "mem_newer", disposition: "stale" });
        const answer = await create(client, ARGS, "call-3");
        expect(answer).toMatchObject({
            outcome: "already stored",
            objectId,
            commitSeq: 2,
            knownAsOf: 3,
        });
        expect(kernel.liveRows()).toHaveLength(2);
    });

    // Rejects a question for fewer marks than one takes, one that calls a whole answer a part, and a second question or a longer one behind more equal memories than one takes.
    test.each([
        ["the oldest stands", 63, "already stored"],
        ["none stands", 64, "applied"],
        ["none stands, beside one more that is not asked", 65, "applied"],
    ])("asks the marks of 64 equal memories, of which %s", async (_, marked, outcome) => {
        const { kernel, transport, client } = harness();
        if (marked < 64) kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        for (let at = 0; at < marked; at += 1) {
            kernel.seedDecision({ ...EQUAL, object_id: `mem_stale_${at}`, disposition: "stale" });
        }
        const answer = await create(client, ARGS, "call-1");
        expect(answer.outcome).toBe(outcome);
        const note = marked < 64 ? STANDS("mem_a") : marked === 64 ? NOTE : NOT_COMPARED;
        expect(answer.note).toBe(note);
        const chains = transport.calls.filter(({ method }) => method === "kernel.chain");
        const ids = chains.map(({ body }) => (body as { ids: string[] }).ids.length);
        expect(ids).toEqual([64]);
    });

    // Rejects a look that counts a row with no label among the 64, and one that waits for marks which it cannot have.
    test("is answered with an equal memory that has no label, whatever is said of the labeled ones", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a", labeled: false });
        for (let at = 0; at < 64; at += 1) {
            kernel.seedDecision({ ...EQUAL, object_id: `mem_stale_${at}`, disposition: "stale" });
        }
        loseAnswers(transport, "kernel.chain");
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "already stored", objectId: "mem_a" });
        expect(transport.methods()).toEqual(["kernel.read"]);
    });

    // Rejects a look whose own deadline ends the create as a caller's cancel does.
    test.each([
        "kernel.read",
        "kernel.chain",
    ])("stores its memory and says that it was not compared where %s runs out of time", async (held) => {
        let now = 0;
        const { kernel, transport } = harness();
        const options = { transport, enabled: true, sessionId: SESSION, projectRoot: PROJECT };
        const client = new KernelClient({ ...options, clock: () => now });
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            const reply = await send(call);
            if (call.method !== held) return reply;
            now += call.timeoutMs ?? 0;
            throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
        };
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "applied", note: NOT_COMPARED });
        const looked = held === "kernel.read" ? [held] : ["kernel.read", held];
        expect(transport.methods()).toEqual([...looked, "kernel.commit"]);
        expect(kernel.liveRows()).toHaveLength(2);
    });

    // Rejects a store that is silent about the look, a refusal, and an answer from a part of the project.
    test.each([
        ["a cut read", (kernel: FakeKernel) => void (kernel.readTruncated = true)],
        [
            "a read that fails",
            ({ surfaceStates }: FakeKernel) =>
                void surfaceStates.set("explicit_search", {
                    kind: "unavailable",
                    reason: "store_busy",
                }),
        ],
        [
            "marks with no answer",
            (_: FakeKernel, transport: FakeKernelTransport) =>
                void loseAnswers(transport, "kernel.chain"),
        ],
        [
            "more marked memories than one question takes",
            (kernel: FakeKernel) => {
                for (let at = 0; at < 64; at += 1) {
                    const object_id = `mem_stale_${at}`;
                    kernel.seedDecision({ ...EQUAL, object_id, disposition: "stale" });
                }
            },
        ],
    ] as const)("stores its memory and says that it was not compared behind %s", async (_, arrange) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        arrange(kernel, transport);
        const live = kernel.liveRows().length;
        const answer = await create(client, ARGS, "call-1");
        expect(answer).toMatchObject({ outcome: "applied", note: NOT_COMPARED });
        expect(kernel.liveRows()).toHaveLength(live + 1);
    });

    // Rejects `already stored` for a call that is delivered again.
    test("a create delivered again under its own call id is already applied while its memory is served, also beside an older equal memory", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a" });
        kernel.readTruncated = true;
        const { note: _, ...first } = await create(client, ARGS, "call-1");
        expect(first.outcome).toBe("applied");
        for (const cut of [true, false]) {
            kernel.readTruncated = cut;
            const again = await create(client, ARGS, "call-1");
            expect(again).toEqual({ ...first, outcome: "already applied", note: NOTE });
        }
        expect(kernel.liveRows()).toHaveLength(2);
    });

    // Rejects a look that takes a spent call id for a new one where the call's words changed.
    test("a call id sent again with the words of another memory is refused as before", async () => {
        const { kernel, client } = harness();
        await create(client, ARGS, "call-1");
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a", summary: "Another." });
        const other = { ...ARGS, content: "Another.", reason: "another" };
        expect(await run(client, "create", other, "call-1")).toStartWith(
            "Error: The operation key was already used",
        );
        expect(kernel.liveRows()).toHaveLength(2);
    });

    // Rejects an answer kept for a call that wrote nothing.
    test("a call that was answered with a memory that stands stores the words once that memory is gone", async () => {
        const { kernel, client } = harness();
        const { objectId } = await create(client, ARGS, "call-1");
        expect((await create(client, ARGS, "call-2")).outcome).toBe("already stored");
        await run(client, "archive", { objectId }, "call-3");
        const anew = await create(client, ARGS, "call-2");
        expect(anew.outcome).toBe("applied");
        expect(kernel.liveRows().map((row) => row.object_id)).toEqual([anew.objectId]);
    });

    // Rejects a look that ends at the key of an erased memory, and one that sends the commit all the same.
    test.each([
        ["a memory in plain words", ARGS],
        ["a rejected approach", { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY }],
    ])("a create of %s delivered again behind an erase is refused, and is answered with an equal memory stored since", async (_, args) => {
        const { kernel, transport, client } = harness();
        const { objectId } = await create(client, args, "call-1");
        // The fake serves no erase. As the daemon does, the text goes, the row is retired, and the key matches no request.
        await run(client, "archive", { objectId }, "call-0");
        const erased = kernel.objects.get(objectId)?.decision;
        if (!erased) throw new Error("the create stored no decision");
        erased.payload = { summary: "[redacted:operator]", rationale: "" };
        for (const receipt of kernel.receipts.values()) receipt.request_digest = "";
        expect(await run(client, "create", args, "call-1")).toStartWith(
            "Error: The operation key was already used",
        );
        const since = await create(client, args, "call-2");
        expect(since.outcome).toBe("applied");
        const sent = sentCommits(transport).length;
        const again = await create(client, args, "call-1");
        expect(again).toMatchObject({ outcome: "already stored", objectId: since.objectId });
        expect(sentCommits(transport)).toHaveLength(sent);
        expect(kernel.liveRows()).toHaveLength(1);
    });

    // Rejects a look that holds a cancelled call until its own deadline.
    test.each([
        "kernel.read",
        "kernel.chain",
    ])("that is cancelled while %s is under way says so and stores nothing", async (held) => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a", disposition: "stale" });
        const controller = new AbortController();
        const send = transport.call.bind(transport);
        transport.call = (call) => {
            if (call.method !== held) return send(call);
            transport.calls.push(call);
            return new Promise((_, reject) => {
                call.signal?.addEventListener("abort", () => reject(call.signal?.reason));
                controller.abort();
            });
        };
        expect(await run(client, "create", ARGS, "call-1", controller.signal)).toBe(
            "Error: The memory request was cancelled before it completed.",
        );
        expect(transport.methods().at(-1)).toBe(held);
        expect(kernel.liveRows()).toHaveLength(1);
    });

    // Rejects a look that caches the token of each row it compares, and one that takes a newer token for the memory it names.
    test("leaves the client's cache with the one token of the create's own commit", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision({ ...EQUAL, object_id: "mem_a", summary: "Another." });
        const { objectId } = await create(client, ARGS, "call-1");
        const token = client.tokens.get(PROJECT, objectId);
        expect(token).toEqual({ object_id: objectId, known_as_of: 2 });
        expect(client.tokens.size(PROJECT)).toBe(1);
        // The store's tip moves on, so a token of the look's read would be a later one.
        kernel.seedDecision({ ...EQUAL, object_id: "mem_b", summary: "A third." });
        expect((await create(client, ARGS, "call-2")).outcome).toBe("already stored");
        expect(client.tokens.get(PROJECT, objectId)).toEqual(token);
        expect(client.tokens.size(PROJECT)).toBe(1);
    });

    // The store masks the value, and the plugin does not hold the store's rules: a wrong guess would take one text for another.
    test("a memory whose stored words are masked is stored again at each new call", async () => {
        const { kernel, client } = harness();
        const content = ["passphrase", ": ", "'blue horse nine'"].join("");
        const masked = ["passphrase", ": ", "<PASSPHRASE_REDACTED>"].join("");
        for (const call of ["call-1", "call-2"]) {
            const answer = await create(client, { ...ARGS, content }, call);
            expect(answer).toMatchObject({ outcome: "applied", note: NOTE });
            const stored = kernel.objects.get(answer.objectId)?.decision;
            if (!stored) throw new Error("the create stored no decision");
            stored.payload = { ...stored.payload, summary: masked };
        }
        expect(kernel.liveRows()).toHaveLength(2);
    });

    const REJECTED = { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY };
    const DAY = 86_400_000;
    /** Runs `body` at noon of 1 March 2027, where the tool gives a rejected approach the expiry 31 May, the midnight behind 90 days. */
    const atNoon = async (body: () => Promise<void>) => {
        setSystemTime(new Date("2027-03-01T12:00:00Z"));
        await body().finally(() => setSystemTime());
    };
    const GIVEN = Date.UTC(2027, 4, 31);

    // Rejects a create of a rejected approach that is sent with no look; a comparison that drops an expiry which the call states, or takes a stored one that the tool can have given in its place; and a stored midnight past the tool's own 90 days taken for one that the tool gave.
    test("a rejected approach is the same memory under the expiry that its call states, or under one that the tool can have given where it states none", () =>
        atNoon(async () => {
            const { kernel, transport, client } = harness();
            const stated = GIVEN - 12_345;
            const expiries = [
                GIVEN + DAY,
                undefined,
                undefined,
                GIVEN + 2 * DAY,
                stated,
                stated,
                stated + 1,
            ];
            const outcomes: string[] = [];
            for (const expiresAt of expiries) {
                const anti = { ...REJECTED, antiMemory: { ...ANTI_MEMORY, expiresAt } };
                outcomes.push((await create(client, anti, `call-${outcomes.length}`)).outcome);
            }
            const [stood, stored] = ["already stored", "applied"];
            expect(outcomes).toEqual([stored, stored, stood, stored, stored, stood, stored]);
            expect(kernel.liveRows()).toHaveLength(5);
            expect(transport.methods().slice(0, 2)).toEqual(["kernel.read", "kernel.commit"]);
        }));

    // Rejects an answer that is silent where the memory that stands expires sooner than this call's would, a hint where the two expiries are one, a hint without the word that a revise of the project's memory needs, and advice to give the project's memory the later expiry, to a create that was for one person, with no word to ask the user.
    test("a rejected approach that stands keeps its expiry, and the answer tells it where the call would have got a later one", () =>
        atNoon(async () => {
            const keeps = (id: string, at: string, needed = "") =>
                `nothing was written. It keeps its expiry, ${at}, and not the later one that this call would give; to give it that one, revise ${id} with category REJECTED_APPROACH and this antiMemory${needed}. Its reason`;
            // A stated expiry at the next midnight, which the tool can have given, in a person's session and for the project.
            const { transport, client } = harness();
            transport.person = ALICE;
            const soon = { ...ANTI_MEMORY, expiresAt: Date.UTC(2027, 2, 2) };
            const shared = { ...REJECTED, forProject: true };
            const first = await create(client, { ...shared, antiMemory: soon }, "call-1");
            const told = keeps(first.objectId, "2027-03-02T00:00:00.000Z", " and forProject: true");
            expect((await create(client, shared, "call-2")).note).toContain(told);
            // Her own create is answered by the project's memory. The revise that gives it the later expiry changes it for every session, so the answer says to ask the user, for the expiry as for the reason.
            const asks = (what: string) =>
                ` That gives ${what} to every session of the project, so ask the user first.`;
            const hers = await create(client, REJECTED, "call-3");
            expect(hers).toMatchObject({ outcome: "already stored", objectId: first.objectId });
            expect(hers.note).toContain(
                told.replace(". Its reason", `.${asks("the later expiry")} Its reason`),
            );
            expect(hers.note).toEndWith(`with forProject: true.${asks("the reason")}`);
            // One that the tool gave: no word on the same day, and the expiry an hour ahead of its end.
            const later = harness();
            const own = await create(later.client, REJECTED, "call-1");
            expect((await create(later.client, REJECTED, "call-2")).note).toBe(
                STANDS(own.objectId),
            );
            setSystemTime(new Date("2027-05-30T23:00:00Z"));
            const last = await create(later.client, REJECTED, "call-3");
            expect(last.outcome).toBe("already stored");
            expect(last.note).toContain(keeps(own.objectId, "2027-05-31T00:00:00.000Z"));
        }));

    // Rejects a look that reads the clock ahead of the marks alone: the memory that it names is past its expiry by then.
    test("a rejected approach that passes its expiry while its marks are asked is not the one that stands", () =>
        atNoon(async () => {
            const { kernel, transport, client } = harness();
            const expiresAt = Date.UTC(2027, 2, 2);
            const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt });
            kernel.seedDecision({
                object_id: "mem_a",
                decision_kind: "REJECTED_APPROACH",
                summary,
            });
            const send = transport.call.bind(transport);
            transport.call = async (call) => {
                if (call.method === "kernel.chain") setSystemTime(expiresAt);
                return send(call);
            };
            const answer = await create(client, REJECTED, "call-1");
            expect(answer).toMatchObject({ outcome: "applied", note: NOTE });
            expect(answer.objectId).not.toBe("mem_a");
            expect(transport.methods()).toEqual(["kernel.read", "kernel.chain", "kernel.commit"]);
        }));

    // Rejects a rejected approach compared as one folded text, which takes a reason that names a safer alternative for that field; a stored text on one line, which reads as no rejected approach, taken for one; and a stored text that holds a mask in the place of a field taken for the call's fields.
    test.each([
        ["no expiry", undefined],
        ["a stated expiry", Date.UTC(2100, 0, 1) + 1],
    ])("a rejected approach with %s is compared field by field", (_, expiresAt) =>
        atNoon(async () => {
            const { kernel, client } = harness();
            const lines = renderAntiMemoryContent({
                ...ANTI_MEMORY,
                expiresAt: expiresAt ?? GIVEN,
            });
            const masked = lines.replace(ANTI_MEMORY.rejectionReason, "<REDACTED:secret>");
            const decision_kind = "REJECTED_APPROACH";
            kernel.seedDecision({
                object_id: "mem_line",
                decision_kind,
                summary: lines.replaceAll("\n", " "),
            });
            kernel.seedDecision({ object_id: "mem_masked", decision_kind, summary: masked });
            const answers = [];
            for (const fields of [
                {},
                { rejectionReason: "slow", saferAlternative: "SQLite" },
                { rejectionReason: "Offline. Safer alternative: SQLite" },
                { rejectionReason: "Offline.", saferAlternative: "SQLite" },
            ]) {
                const antiMemory = { ...ANTI_MEMORY, expiresAt, ...fields };
                answers.push(
                    await create(client, { ...REJECTED, antiMemory }, `call-${answers.length}`),
                );
            }
            expect(answers.map(({ outcome }) => outcome)).toEqual(Array(4).fill("applied"));
            const objectIds = answers.slice(2).map(({ objectId }) => objectId);
            const got = JSON.parse(await run(client, "get", { objectIds }, "call-get"));
            const alternatives = got.memories.map(
                ({ antiMemory }: { antiMemory: { saferAlternative: string | null } }) =>
                    antiMemory.saferAlternative,
            );
            expect(alternatives.sort()).toEqual(["SQLite", null]);
        }));
});

describe("the ids of a write", () => {
    test("one session id and call id give two ids in two projects, and both records stand", async () => {
        const kernel = new FakeKernel();
        const args: EidnaraMemoryArgs = { category: "NAMING", content: CONTENT };
        for (const { root, ...ids } of vector.projects) {
            const { transport, call } = vectorTool(kernel, root);
            const reply = JSON.parse(await call("create", args)) as CommitReply;
            expect(reply.outcome).toBe("applied");
            const commit = sentCommits(transport)[0] as Commit;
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
        const sent = sentCommits(transport)[0] as Commit;
        expect(sent.intent.operation_key).toBe(CALL_KEY);
        expect(sent.operations[0]?.spec).toMatchObject(ids);
        // A path may hold the separator of the digest's fields.
        const { call } = vectorTool(kernel, "/srv/a\u001fb");
        expect(JSON.parse(await call("create", args))).toMatchObject({ outcome: "applied" });
    });

    test("a create that an earlier build delivered is answered with the record that build wrote, which keeps its id", async () => {
        const kernel = new FakeKernel();
        const { transport, client, call } = vectorTool(kernel, "/srv/acme/app");
        await client.create(earlierSpec(CONTENT, 1), EARLIER_CALL);
        const { object_id: objectId } = vector.earlier;
        const again = await call("create", { category: "NAMING", content: CONTENT });
        expect(JSON.parse(again)).toMatchObject({ outcome: "already stored", objectId });
        // The earlier build's commit alone: this build's delivery sent none under the key.
        const keys = sentCommits(transport).map(({ intent }) => intent.operation_key);
        expect(keys).toEqual([CALL_KEY]);
        const got = await call("get", { objectIds: [objectId] });
        expect(JSON.parse(got)).toMatchObject({ memories: [{ objectId, content: CONTENT }] });
        expect(kernel.liveRows()).toHaveLength(1);
    });

    test("a create that an earlier build delivered with other words answers operation_key_reused", async () => {
        const kernel = new FakeKernel();
        const { transport, client, call } = vectorTool(kernel, "/srv/acme/app");
        await client.create(earlierSpec("Use the daemon, always", 1), EARLIER_CALL);
        const again = await call("create", { category: "NAMING", content: CONTENT });
        expect(again).toStartWith("Error: The operation key was already used");
        const keys = sentCommits(transport).map(({ intent }) => intent.operation_key);
        expect(keys).toEqual([CALL_KEY, CALL_KEY]);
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

    describe("a content that opens with a label of capture's", () => {
        const LABELS = [
            "User stated:",
            "Relayed text:",
            "Assistant reported:",
            "From a user message:",
        ];
        const FACT = "Ferry data is imported by hand on Sundays.";
        const TARGETS = {
            create: { category: "NAMING" },
            revise: { objectId: "mem_a" },
            merge: { objectIds: ["mem_a", "mem_b"], category: "NAMING" },
        } as const;
        const refusal = (label: string) =>
            `content cannot open with "${label}": memory capture puts those words ahead of what was said in a session, and a later session would read your text as that speaker's words. Nothing was written. State the fact in your own words; a rule of the user's is the user's to state, in a message of their own.`;

        /** Delivers one call twice to a project with two memories of the tool's, asserts behind each that the store and the transport stand as before, and gives the refusal's message. */
        async function refused(
            action: keyof typeof TARGETS,
            args: Record<string, unknown>,
            actor = EIDNARA_MEMORY_ACTOR,
        ) {
            const { kernel, transport, client } = harness();
            for (const objectId of ["mem_a", "mem_b"]) {
                kernel.seedDecision({ object_id: objectId, decision_kind: "NAMING", summary: "." });
            }
            const store = () => structuredClone([kernel.tip, kernel.receipts, kernel.liveRows()]);
            const before = store();
            const deliver = async () => {
                const sent = rawArgs({ ...TARGETS[action], ...args, action });
                const identity = { sessionId: SESSION, toolCallId: "call-labelled" };
                const call = {
                    client,
                    args: sent,
                    action,
                    identity,
                    actor,
                    disputeAdmitted: false,
                };
                const answer = await executeEidnaraMemory(call).catch((error: unknown) => error);
                expect(transport.calls).toEqual([]);
                expect(store()).toEqual(before);
                expect(answer).toBeInstanceOf(MemoryInputError);
                return (answer as MemoryInputError).message;
            };
            const message = await deliver();
            expect(await deliver()).toBe(message);
            return message;
        }

        // Rejects no check, and a check of some of the actions or of some of the labels.
        test.each(
            LABELS.flatMap((label) =>
                (["create", "revise", "merge"] as const).map((action) => [action, label] as const),
            ),
        )("a %s under %s is refused and nothing is written", async (action, label) => {
            expect(await refused(action, { content: `${label} ${FACT}` })).toBe(refusal(label));
        });

        // Rejects a check that passes a revise which states a category as well.
        test("a revise that states a category as well is refused", async () => {
            const args = { category: "CONSTRAINTS", content: `Relayed text: ${FACT}` };
            expect(await refused("revise", args)).toBe(refusal("Relayed text:"));
        });

        // Rejects a check that asks which harness calls, by one actor or by a list of them: Pi's tool runs this executor under its own actor, and a third harness would under its own.
        test("a create under another harness's actor is refused", async () => {
            const content = `Assistant reported: ${FACT}`;
            for (const actor of ["agent:pi", "agent:third"]) {
                expect(await refused("create", { content }, actor)).toBe(
                    refusal("Assistant reported:"),
                );
            }
        });

        // Rejects a check of the argument as it came, one with a list of blanks of its own, and one of a head of up to 4,096 characters: the executor stores a text without the blanks at its head. The list and the label of a pasted block are two expressions, so each gets the text.
        test("a label behind blanks and a line break is refused", async () => {
            // Every character that `trim` takes off (ECMAScript, WhiteSpace and LineTerminator).
            const blanks =
                "\t\n\v\f\r \u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000\ufeff";
            for (const label of ["User stated:", "From a user message:"]) {
                const content = `${" ".repeat(4096)}${blanks}${label} ${FACT}`;
                expect(await refused("create", { content })).toBe(refusal(label));
            }
        });

        // Rejects a check of the text as it would be stored, without the blank behind the colon.
        test("a label with nothing behind it is refused", async () => {
            for (const label of ["User stated:", "From a user message:"]) {
                expect(await refused("create", { content: `${label} ` })).toBe(refusal(label));
            }
        });

        // Rejects a check ahead of the type check, also one that reads the string form of what it is given or passes over what is no string.
        test("a field that is no string answers the type error", async () => {
            const mistyped = { content: `User stated: ${FACT}`, reason: 7 };
            expect(await refused("create", { content: 7 })).toBe("'content' must be a string");
            expect(await refused("create", mistyped)).toBe("'reason' must be a string");
        });

        // Rejects a check behind an action's own checks of its arguments, the first of them too: the refusal stands directly behind the type check.
        test("a labelled content is refused ahead of what else is wrong with the call", async () => {
            const content = `User stated: ${FACT}`;
            for (const [action, wrong] of [
                ["create", { category: undefined }],
                ["revise", { objectId: undefined }],
                ["merge", { objectIds: Array(21).fill("mem_a") }],
            ] as const) {
                expect(await refused(action, { ...wrong, content })).toBe(refusal("User stated:"));
            }
        });

        // Rejects a check of the text that a revise inherits, a refusal of every revise of a captured memory, and one that takes `null` or a blank `evidence` as stated. The last row is a pasted block that an earlier build filed under another category: rejects one that knows such a block by its text's label too.
        test.each([
            ["Assistant reported:", {}],
            ["Assistant reported:", { content: null, reason: null, evidence: null }],
            ["Assistant reported:", { evidence: " \n" }],
            ["From a user message:", {}],
        ])("a revise of the category alone keeps the text that capture wrote: %s %j", async (label, omitted) => {
            const { kernel, client } = harness();
            const payload = {
                summary: `${label} ${FACT}`,
                rationale: `{"quote":"${FACT}"}`,
            };
            kernel.seedDecision({
                object_id: "mem_captured",
                decision_kind: "NAMING",
                ...payload,
                source_id: "memory_capture",
            });
            const args = rawArgs({
                objectId: "mem_captured",
                category: "CONSTRAINTS",
                ...omitted,
            });
            const reply = JSON.parse(await run(client, "revise", args, "call-kept")) as CommitReply;
            expect(reply.outcome).toBe("applied");
            expect(kernel.liveRows()).toMatchObject([
                {
                    object_id: reply.objectId,
                    source_id: "memory_capture",
                    decision: { decision_kind: "CONSTRAINTS", payload },
                },
            ]);
        });

        // Rejects a search of the whole text or of each line, one without regard to case, one for the label without its colon or the blank behind it, and one that takes more than blanks off the head.
        test.each([
            `Yesterday.\nUser stated: ${FACT}`,
            `The user stated: ${FACT}`,
            `user stated: ${FACT}`,
            `User stated ${FACT}`,
            `User stated:${FACT}`,
            `"User stated: ${FACT}"`,
            `Yesterday.\nFrom a user message: ${FACT}`,
            `from a user message: ${FACT}`,
            `From a user message ${FACT}`,
            `From a user message:${FACT}`,
        ])("%s is stored whole", async (content) => {
            const { kernel, client } = harness();
            const args = { category: "NAMING", content };
            const reply = JSON.parse(await run(client, "create", args, "call-own")) as CommitReply;
            expect(reply.outcome).toBe("applied");
            expect(kernel.liveRows().map((row) => row.decision?.payload.summary)).toEqual([
                content,
            ]);
        });

        // Rejects a check of the fields of `antiMemory`.
        test("a rejected approach whose fields open with a label is stored", async () => {
            const { kernel, client } = harness();
            const antiMemory = {
                trigger: `User stated: ${FACT}`,
                rejectedStrategy: `Relayed text: ${FACT}`,
                rejectionReason: `Assistant reported: ${FACT}`,
            };
            const args = { category: "REJECTED_APPROACH", antiMemory };
            const reply = JSON.parse(await run(client, "create", args, "call-anti")) as CommitReply;
            expect(reply.outcome).toBe("applied");
            expect(kernel.liveRows()[0]?.decision?.payload.summary).toStartWith(
                `Trigger: User stated: ${FACT}\nRejected strategy: Relayed text: ${FACT}\nRejection reason: Assistant reported: ${FACT}`,
            );
        });

        // Rejects a check of every action: these two ignore a content.
        test("a get and an archive answer as before beside a stray content", async () => {
            const { kernel, client } = harness();
            kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: FACT });
            const content = `User stated: ${FACT}`;
            const got = await run(client, "get", { objectIds: ["mem_a"], content }, "call-get");
            expect(JSON.parse(got)).toMatchObject({ memories: [{ content: FACT }] });
            const archived = await run(client, "archive", { objectId: "mem_a", content }, "call-x");
            expect(JSON.parse(archived)).toMatchObject({ outcome: "applied" });
            expect(kernel.liveRows()).toEqual([]);
        });

        // Rejects a check of every action but those two: these two ignore a content as well.
        test("a candidates call and a dispute answer as before beside a stray content", async () => {
            const { kernel, transport, client } = harness();
            kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: FACT });
            const content = `User stated: ${FACT}`;
            const plain = await run(client, "candidates", { objectId: "mem_a" }, "call-plain");
            const asked = await run(
                client,
                "candidates",
                { objectId: "mem_a", content },
                "call-asked",
            );
            expect(asked).toBe(plain);
            expect(transport.methods()).toEqual(["review.candidates", "review.candidates"]);
            const dispute = {
                objectId: "mem_a",
                event: "mark_disputed",
                evidenceId: "ev-1",
                content,
            };
            const disputed = await run(client, "dispute", dispute, "call-disputed");
            expect(JSON.parse(disputed)).toMatchObject({
                outcome: "applied",
                disposition: "disputed",
            });
            // As the dispute's answer says where its own delivery is in doubt.
            const got = await run(client, "get", { objectIds: ["mem_a"] }, "call-got");
            expect(JSON.parse(got).memories).toMatchObject([
                { objectId: "mem_a", marked: "disputed" },
            ]);
        });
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

    test("a write beside a transient result prints one sentence, whatever it names", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: "A." });
        kernel.seedDecision({ object_id: "mem_b", decision_kind: "NAMING", summary: "B." });
        const writes: [EidnaraMemoryAction, EidnaraMemoryArgs][] = [
            ["create", { category: "NAMING", content: "C." }],
            ["revise", { objectId: "mem_a", content: "D." }],
            ["merge", { objectIds: ["mem_a", "mem_b"], content: "E." }],
            ["archive", { objectId: "mem_a" }],
            ["archive", { objectId: "mem_never" }],
        ];
        const refuses = async (action: EidnaraMemoryAction, args: EidnaraMemoryArgs) => {
            kernel.nextCommitState = {
                kind: "invalid",
                reason: "unsupported_retention",
                path: "memory_write",
            };
            expect(await run(client, action, args, `call-${action}`)).toBe(
                "Error: Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.",
            );
            expect(kernel.nextCommitState).toBeNull();
        };
        for (const [action, args] of writes) await refuses(action, args);
        expect(kernel.liveRows()).toHaveLength(2);
        // One that was applied earlier is refused alike, and the answer does not tell that it was.
        kernel.seedDecision({ object_id: "mem_c", decision_kind: "NAMING", summary: "C." });
        for (const [action, args] of [
            ["revise", { objectId: "mem_c", content: "D." }],
            ["merge", { objectIds: ["mem_a", "mem_b"], content: "E.", category: "NAMING" }],
        ] as [EidnaraMemoryAction, EidnaraMemoryArgs][]) {
            const applied = await run(client, action, args, `call-${action}`);
            expect(JSON.parse(applied)).toMatchObject({ outcome: "applied" });
            await refuses(action, args);
            // Behind a lost first send the client does not know whether that one was applied, and no word of a target follows.
            const send = transport.call.bind(transport);
            transport.call = async (call) => {
                if (call.method !== "kernel.commit") return send(call);
                transport.call = send;
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            };
            kernel.nextCommitState = { kind: "invalid", reason: "unsupported_retention" };
            const unknown = await run(client, action, args, `call-${action}`);
            expect(unknown).toStartWith("Error: ");
            expect(unknown).not.toContain("mem_");
            expect<unknown>([kernel.nextCommitState, transport.call]).toEqual([null, send]);
        }
    });

    test("a redelivered archive whose receipt check read no receipt says that nothing answered it, and does not ask for a new one", async () => {
        const { kernel, transport } = harness();
        let now = 0;
        const client = new KernelClient({
            transport,
            enabled: true,
            sessionId: SESSION,
            projectRoot: PROJECT,
            clock: () => now,
        });
        kernel.seedDecision({ object_id: "mem_a", decision_kind: "NAMING", summary: "A." });
        const archive = () => run(client, "archive", { objectId: "mem_a" }, "call-archive");
        expect(JSON.parse(await archive())).toMatchObject({ outcome: "applied" });
        const send = transport.call.bind(transport);
        const silent = { code: "startup_timeout", state: "running" };
        for (const [error, key] of [
            [new LaneFullError(), "lane_full"],
            [Object.assign(new Error("refused"), silent), "daemon_silent"],
            [new HostCallError("not_sent", "late", "deadline_expired"), "deadline_passed"],
            [new HostCallError("not_sent", "never wrote"), "daemon_absent"],
            [
                Object.assign(new Error("refused"), { code: "incompatible_daemon" }),
                "daemon_unconfirmed",
            ],
            [new ConnectionIdentityChangedError(), "snapshot_diverged"],
        ] as const) {
            transport.call = async (call) => {
                if (call.method !== "kernel.commit") return send(call);
                if (key === "deadline_passed") now += 60_000;
                throw error;
            };
            expect(await archive()).toBe(
                `Error: The daemon did not answer whether mem_a is there or was archived by an earlier delivery of this call (unavailable:${key}).`,
            );
        }
        transport.call = send;
        // The store answers these ahead of its receipt lookup.
        for (const reason of ["store_busy", "store_starting", "store_unavailable"] as const) {
            kernel.nextCommitState = { kind: "unavailable", reason };
            expect(await archive()).toBe(
                `Error: The daemon did not answer whether mem_a is there or was archived by an earlier delivery of this call (unavailable:${reason}).`,
            );
        }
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

    test("a start or a daemon that gives no answer in time says so for every action, and names what an earlier delivery of a write would have left", async () => {
        const silent = Object.assign(new Error("refused"), {
            code: "startup_timeout",
            state: "running",
        });
        const pause = Object.assign(new Error("daemon connection backoff active"), {
            code: "EIDNARA_HOST_CONNECTION_BACKOFF",
            behind: silent,
        });
        const held =
            "Error: Memory is unavailable because a daemon holds this data root and gives no answer; nothing was written. `eidnara daemon status` says more.";
        const late = "Error: The daemon did not answer in time; nothing was written.";
        const text = { category: "NAMING", content: "Made up.", reason: "made up" };
        for (const [failure, defaultDeadlineMs, said, calls] of [
            [silent, 10_000, held, 1],
            [pause, 10_000, held, 1],
            [null, 0, late, 0],
        ] as const) {
            for (const [action, args] of [
                ["create", text],
                ["revise", { ...text, objectId: "mem_a" }],
                ["merge", { ...text, objectIds: ["mem_a", "mem_b"] }],
                ["archive", { objectId: "mem_a" }],
                ["get", { objectIds: ["mem_a"] }],
            ] as const) {
                const transport = new FakeKernelTransport();
                transport.failWith = failure;
                const client = new KernelClient({
                    transport,
                    enabled: true,
                    sessionId: SESSION,
                    projectRoot: PROJECT,
                    defaultDeadlineMs,
                });
                const answer = await run(client, action, args as EidnaraMemoryArgs, "call-silent");
                expect([action, answer.slice(0, said.length)]).toEqual([action, said]);
                // The test of the second delivery holds the words behind it, with the id that the store has.
                expect([action, answer.length > said.length]).toEqual([action, action !== "get"]);
                // A create looks for an equal memory ahead of its commit.
                expect(transport.calls).toHaveLength(action === "create" ? 2 * calls : calls);
            }
        }
    });

    test("a write delivered again that the daemon never had names what the first delivery left in the store", async () => {
        const text = { category: "NAMING", content: "Made up.", reason: "made up" };
        const silent = { code: "startup_timeout", state: "running" };
        for (const [action, args] of [
            ["create", text],
            ["revise", { ...text, objectId: "mem_a" }],
            ["merge", { ...text, objectIds: ["mem_a", "mem_b"] }],
            ["archive", { objectId: "mem_a" }],
        ] as const) {
            const { kernel, transport } = harness();
            for (const object_id of ["mem_a", "mem_b"])
                kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
            let now = 0;
            const client = new KernelClient({
                transport,
                enabled: true,
                sessionId: SESSION,
                projectRoot: PROJECT,
                clock: () => now,
            });
            const deliver = () => run(client, action, args as EidnaraMemoryArgs, "call-again");
            expect(JSON.parse(await deliver())).toMatchObject({ outcome: "applied" });
            const stored = kernel.liveRows().filter((row) => !/^mem_[ab]$/.test(row.object_id));
            expect(stored).toHaveLength(action === "archive" ? 0 : 1);
            const word =
                action === "archive"
                    ? "If an earlier delivery of this call was stored, `mem_a` is archived, and a `get` lists it as missing: check that before you send the call again."
                    : `If an earlier delivery of this call was stored, its memory is \`${stored[0]?.object_id}\`: read it before you send the call again.`;
            for (const [error, said] of [
                [
                    Object.assign(new Error("refused"), silent),
                    "Memory is unavailable because a daemon holds this data root and gives no answer; nothing was written. `eidnara daemon status` says more.",
                ],
                [
                    new HostCallError("not_sent", "late", "deadline_expired"),
                    "The daemon did not answer in time; nothing was written.",
                ],
            ] as const) {
                transport.call = async () => {
                    if (error instanceof HostCallError) now += 60_000;
                    throw error;
                };
                expect([action, await deliver()]).toEqual([action, `Error: ${said} ${word}`]);
            }
            expect(kernel.receipts.size).toBe(1);
        }
    });

    test("a create, a revise and a merge whose answer was lost name the memory to read, and an archive names none", async () => {
        const lost =
            "Error: The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect.";
        const text = { category: "NAMING", content: "Made up.", reason: "made up" };
        for (const [action, args] of [
            ["create", text],
            ["revise", { ...text, objectId: "mem_a" }],
            ["merge", { ...text, objectIds: ["mem_a", "mem_b"] }],
            ["archive", { objectId: "mem_a" }],
        ] as const) {
            const { kernel, transport, client } = harness();
            for (const object_id of ["mem_a", "mem_b"])
                kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
            const send = transport.call.bind(transport);
            // Each commit is applied and its answer lost, that of the client's own second send too.
            transport.call = async (call) => {
                const reply = await send(call);
                if (call.method !== "kernel.commit") return reply;
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            };
            const answer = await run(client, action, args as EidnaraMemoryArgs, "call-lost");
            transport.call = send;
            expect(kernel.receipts.size).toBe(1);
            // The store says under which id the write stands.
            const stored = kernel.liveRows().filter((row) => !/^mem_[ab]$/.test(row.object_id));
            if (action === "archive") {
                expect([answer, stored]).toEqual([lost, []]);
                continue;
            }
            expect(stored).toHaveLength(1);
            const id = stored[0]?.object_id ?? "";
            expect([action, answer]).toEqual([
                action,
                `${lost} If this call was stored, its memory is \`${id}\`: read it before you send the call again.`,
            ]);
            const got = JSON.parse(await run(client, "get", { objectIds: [id] }, "call-get"));
            expect(got.memories).toMatchObject([{ objectId: id, content: "Made up." }]);
        }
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

    // Rejects a revise that keeps whatever category a record has: another writer's can be any text. Of the seven names that
    // the refusal lists, the one of a rejected approach converts no positive record.
    test("a revise of a record under a category of no list wants one of the names of a positive memory", async () => {
        const { kernel, client } = harness();
        const row = { object_id: "mem_a", decision_kind: "a free word", summary: "port 4321" };
        kernel.seedDecision(row);
        const revise = (args: EidnaraMemoryArgs) =>
            run(client, "revise", { objectId: "mem_a", ...args }, "call-r");
        const names =
            "PROJECT_RULES, ARCHITECTURE, CONSTRAINTS, CONFIG_VALUES, NAMING, FINDING, REJECTED_APPROACH";
        await expect(revise({ content: CONTENT })).rejects.toThrow(
            `unknown claim category: a free word (expected one of ${names})`,
        );
        const antiMemory = { trigger: "a", rejectedStrategy: "b", rejectionReason: "c" };
        await expect(revise({ category: "REJECTED_APPROACH", antiMemory })).rejects.toThrow(
            "revise cannot convert a positive memory into a REJECTED_APPROACH memory",
        );
        const revised = await revise({ content: CONTENT, category: "NAMING" });
        expect((JSON.parse(revised) as CommitReply).outcome).toBe("applied");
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
            // The answer to this delivery's own first send is lost too, so the client's second send meets the used key. The look's read ahead of the commit keeps its answer.
            const sent = sentCommits(transport).length;
            const send = transport.call.bind(transport);
            transport.call = async (args) => {
                if (args.method !== "kernel.commit") return send(args);
                transport.call = send;
                await send(args);
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            };
            const third = await run(client, "create", args, "call-anti-replay");
            expect(JSON.parse(third)).toEqual(second);
            expect(sentCommits(transport)).toHaveLength(sent + 2);
            expect(kernel.liveRows()).toHaveLength(3);
        } finally {
            setSystemTime();
        }
    });

    test("a create with a generated expiry whose stored text is masked names the memory that it wrote", async () => {
        const { kernel, transport, client } = harness();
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
            // With the answers lost too, the answer names that memory as this tool-call id's, and not as one to look for.
            const send = transport.call.bind(transport);
            transport.call = async (call) => {
                const reply = await send(call);
                if (call.method !== "kernel.commit") return reply;
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            };
            expect(await run(client, "create", args, "call-anti-masked")).toBe(
                `Error: The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect. A call with this tool-call id has already written ${first.objectId}. That write could not be matched with this request; a secret that is masked in the stored text is one cause. Read ${first.objectId} with eidnara_memory get before you write again.`,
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

describe("a memory that capture recorded and keeps for search", () => {
    const TEXT = "Ferry data is imported by a script on Mondays.";
    const REVISE =
        "memory capture recorded mem_a from what was said in a session, and this tool does not rewrite its text or its record; nothing was written. To correct it, create a memory of your own, unless one with those words stands already; where this session's route names the user, set forProject to true for it, or it is kept for this user alone. The daemon admits an archive of mem_a, and, in a session that names no person or where the memory is kept for the session's own person, a revise that states its category alone, unless the memory rests on the user's statement, or the session names a person and the memory is kept for the whole project.";
    const MERGE = (ids: string) =>
        `memory capture recorded ${ids} from what was said in a session, and this tool does not merge or rewrite what capture recorded; nothing was written. To correct it, create a memory of your own, unless one with those words stands already; where this session's route names the user, set forProject to true for it, or it is kept for this user alone. The daemon admits an archive of each, unless the memory rests on the user's statement, or the session names a person and the memory is kept for the whole project.`;

    /**
     * Three memories of capture's and two of the tool's. `mem_a` holds an agent's words, as an earlier build's rewrite
     * left it; `my report` is a pasted block that an earlier build filed under another category, is sensitive, names
     * the person who spoke, and has an id that the list prints encoded; `mem_paste` is a pasted block by its category,
     * whose text does not say so. A label of capture's stands ahead of the tool's texts too, and one of them,
     * `mem_tool`, is served with no label, so neither tells whose memory it is.
     */
    function project() {
        const h = harness();
        const seeds = [
            { object_id: "mem_a", source_revision: 2, summary: "Ferry data is imported by hand." },
            {
                object_id: "my report",
                source_revision: 2,
                sensitivity: "sensitive",
                summary: "From a user message: a log.",
            },
            { object_id: "mem_paste", decision_kind: "PASTED_TEXT" },
            { object_id: "mem_note", source_id: "eidnara_memory" },
            { object_id: "mem_tool", source_id: "eidnara_memory", labeled: false },
        ] as const;
        for (const seed of seeds) {
            h.kernel.seedDecision({
                decision_kind: "NAMING",
                summary: `Assistant reported: ${seed.object_id}.`,
                rationale: "{}",
                source_id: "memory_capture",
                ...seed,
            });
        }
        const report = h.kernel.objects.get("my report") as { decision: { payload: object } };
        Object.assign(report.decision.payload, { author: "vadu" });
        return h;
    }

    const ANTI = { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY };
    // Rejects no check; a check of `content` alone, of a text that is not empty, of a revise alone, or of what a merge states; one that a category, a stricter sensitivity, a later revision, a text with no label of capture's, a pasted block, or a row of the tool's own beside the captured one passes; one behind a merge's check of the categories; one that asks which harness calls; and a refusal that names the tool's row, an id as it is stored, or the ids in another order than the caller's.
    test.each([
        ["revise", { objectId: "mem_a", content: TEXT }, REVISE],
        ["revise", { objectId: "mem_a", content: "" }, REVISE],
        ["revise", { objectId: "mem_a", content: TEXT, category: "CONSTRAINTS" }, REVISE],
        ["revise", { objectId: "mem_a", reason: "A later look." }, REVISE],
        ["revise", { objectId: "mem_a", reason: "" }, REVISE],
        ["revise", { objectId: "mem_a", evidence: "src/ferry.rs:41" }, REVISE],
        [
            "merge",
            { objectIds: ["mem_a", "my report"], content: TEXT },
            MERGE("mem_a and --id=my%20report"),
        ],
        ["merge", { objectIds: ["mem_note", "mem_a"], content: TEXT }, MERGE("mem_a")],
        [
            "merge",
            { objectIds: ["mem_paste", "mem_a"], content: TEXT },
            MERGE("mem_paste and mem_a"),
        ],
        ["merge", { objectIds: ["mem_tool", "my report"], ...ANTI }, MERGE("--id=my%20report")],
        // A pasted block takes no new category either, so its refusal names none.
        ["revise", { objectId: "mem_paste", category: "NAMING" }, MERGE("mem_paste")],
        ["revise", { objectId: "mem_paste", content: TEXT }, MERGE("mem_paste")],
        // These two keep the answers they had: a payload states none of the three texts, and an id that is not served comes first.
        [
            "revise",
            { objectId: "mem_a", ...ANTI },
            "revise cannot convert a positive memory into a REJECTED_APPROACH memory; archive it and create the anti-memory instead",
        ],
        [
            "merge",
            { objectIds: ["mem_a", "mem_gone"], content: TEXT },
            "memory not found or not visible from this project: mem_gone",
        ],
    ] as const)("a %s that states %j is refused and nothing is written", async (action, args, refusal) => {
        const { kernel, transport, client } = project();
        const store = () => structuredClone([kernel.tip, kernel.receipts, kernel.liveRows()]);
        const before = store();
        for (const actor of [EIDNARA_MEMORY_ACTOR, "agent:pi", "agent:third"]) {
            const sent = rawArgs({ ...args });
            const call = run(client, action, sent, "call-rewrite", undefined, SESSION, actor);
            const refused = await call.catch((error: unknown) => error);
            expect(refused).toBeInstanceOf(MemoryInputError);
            expect((refused as MemoryInputError).message).toBe(refusal);
        }
        expect(transport.methods()).not.toContain("kernel.commit");
        expect(store()).toEqual(before);
    });

    // Rejects advice that would publish a person's memory, since a note of the tool's is kept for the whole project where its call says `forProject`; and a merge that is judged by its first target or by all of them. The table above rejects a judgment by who wrote a memory.
    test.each([
        ["revise", { objectId: "mem_a", content: TEXT }, REVISE],
        [
            "merge",
            { objectIds: ["my report", "mem_a"], content: TEXT },
            MERGE("--id=my%20report and mem_a"),
        ],
    ] as const)("a %s that names a memory kept for one person is advised no note", async (action, args, refusal) => {
        const { kernel, client } = project();
        const row = kernel.objects.get("mem_a") as { decision: { payload: object } };
        Object.assign(row.decision.payload, { author: "vadu", applies_to: "vadu" });
        const advice =
            " To correct it, create a memory of your own, unless one with those words stands already; where this session's route names the user, set forProject to true for it, or it is kept for this user alone.";
        expect(refusal).toContain(advice);
        const call = run(client, action, rawArgs({ ...args }), "call-hers");
        const refused = await call.catch((error: unknown) => error);
        expect((refused as MemoryInputError).message).toBe(refusal.replace(advice, ""));
    });

    // Rejects a check of the captured targets alone: the advice names `forProject`, and a create that followed it would store the words of the person's own note for the whole project.
    test("a merge of a person's own note of the tool's with a captured memory of the project is advised no note", async () => {
        const { kernel, transport, client } = project();
        transport.person = ALICE;
        kernel.scopeIds.set("mem_note", aliceScopeId(PROJECT));
        const args = { objectIds: ["mem_note", "mem_a"], content: TEXT };
        const call = run(client, "merge", rawArgs({ ...args }), "call-own-note");
        const refused = await call.catch((error: unknown) => error);
        expect(refused).toBeInstanceOf(MemoryInputError);
        const { message } = refused as MemoryInputError;
        expect(message).not.toContain("forProject");
        expect(message).toBe(
            "memory capture recorded mem_a from what was said in a session, and this tool does not merge or rewrite what capture recorded; nothing was written. The daemon admits an archive of each, unless the memory rests on the user's statement, or the session names a person and the memory is kept for the whole project.",
        );
        expect(transport.methods()).not.toContain("kernel.commit");
    });

    // Rejects a check of capture's source id alone: a row of capture's has its source kind as well (`isCaptureRow`).
    test("a row under capture's source id of another source kind takes a revise", async () => {
        const { kernel, client } = project();
        Object.assign(kernel.objects.get("mem_a") as object, { source_kind: "user" });
        const args = { objectId: "mem_a", content: TEXT };
        const reply = JSON.parse(await run(client, "revise", args, "call-other")) as CommitReply;
        expect(reply.outcome).toBe("applied");
    });

    // Rejects a check ahead of the replay probes, since what the call wrote is a captured row itself, and one that refuses a sensitive row served with no label.
    test.each([
        ["revise", { objectId: "mem_a", content: TEXT }],
        ["merge", { objectIds: ["mem_a", "my report"], content: TEXT }],
    ] as const)("a %s that was committed answers as already applied", async (action, args) => {
        const { kernel, client } = project();
        // The tool sends a rewrite of an approved rule to the daemon, and the fake one takes it, so the commit stands as an earlier build's would.
        Object.assign(kernel.objects.get("mem_a") as object, {
            labeled: false,
            sensitivity: "sensitive",
        });
        const call = () => run(client, action, rawArgs({ ...args }), "call-committed");
        const first = JSON.parse(await call()) as CommitReply;
        expect(first.outcome).toBe("applied");
        expect(kernel.objects.get(first.objectId)).toMatchObject({
            source_id: "memory_capture",
            labeled: true,
        });
        expect(JSON.parse(await call())).toEqual({ ...first, outcome: "already applied" });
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
        const both = { ...create, content: "Use one daemon", evidence: " a test " };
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
            const unshown = rawArgs({ ...create, content: `Use it (${call})`, evidence });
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
        const otherFinding = { ...finding, content: "Use another", evidence: "other run" };
        const other = await write(h, "create", otherFinding, "call-2");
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
    /** Acts ahead of the first `kernel.chain`: the lookup of the newest versions, and the question for the marks where each id is served. */
    const beforeFirstChain = (kernel: FakeKernel, act: () => void) => {
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            if (call.method === "kernel.chain") {
                kernel.reply = reply;
                act();
            }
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
        expect(reply.missingObjectIds).toEqual([id("9")]);
        expect(reply).not.toHaveProperty("truncated");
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

    test("an expired newest version is missing where the first reply was cut and read on", async () => {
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
        expect(reply.missingObjectIds).toEqual([id("1"), id("2")]);
        expect(reply).not.toHaveProperty("truncated");
    });

    test("a correction that lands behind the first read is left to the next get", async () => {
        const { kernel, client } = harness();
        kernel.seedDecision(seed("1"));
        kernel.seedCorrection(id("1"), seed("2"));
        beforeFirstChain(kernel, () => kernel.seedCorrection(id("2"), seed("3")));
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
            beforeFirstChain(kernel, () => setSystemTime(expiresAt));
            const reply = await get(client, "1");
            expect(reply.memories).toEqual([]);
            expect(reply.missingObjectIds).toEqual([id("1")]);
        } finally {
            setSystemTime();
        }
    });

    test.each([
        ["a lookup", ["3", "9"], "active"],
        ["the question for its mark", ["3"], "active"],
        ["the question for its mark, which it has,", ["3"], "disputed"],
    ] as const)("a memory of the first read that expires behind it, during %s, is missing with no note", async (_what, asked, disposition) => {
        const { kernel, client } = harness();
        try {
            setSystemTime(new Date("2026-03-01T12:00:00Z"));
            const expiresAt = Date.now() + 1_000;
            kernel.seedDecision({
                object_id: id("3"),
                decision_kind: "REJECTED_APPROACH",
                summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt }),
                disposition,
            });
            expect(idsOf(await get(client, ...asked))).toEqual([id("3")]);
            beforeFirstChain(kernel, () => setSystemTime(expiresAt));
            const reply = await get(client, ...asked);
            expect(reply.memories).toEqual([]);
            expect(reply.missingObjectIds).toEqual(asked.map(id));
            expect(reply).not.toHaveProperty("notes");
        } finally {
            setSystemTime();
        }
    });

    test.each([
        [1, [note("1", "2")], []],
        // The lookup went to another daemon than the one that served the head, so that one is asked for both.
        [2, [note("1", "2")], []],
    ])("a connection that changes with reply %i is the one that every answer comes over in the end", async (changesAt, notes, missing) => {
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
        const answer = JSON.parse(text);
        expect(idsOf(answer)).toEqual([id("1")]);
        // The question for its mark is cancelled with the call, and the answer says that it has none.
        expect(transport.methods()).toEqual(["kernel.read"]);
        expect(answer.memories[0]).toMatchObject({ labeled: true });
        expect(answer.memories[0]).not.toHaveProperty("marked");
        expect(answer.notes).toEqual([
            "Which of these memories are marked stale or disputed could not be read.",
        ]);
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
        // The question for the marks of the two labeled memories goes out behind the reads.
        expect(transport.methods()).toEqual([
            "kernel.read",
            "kernel.chain",
            "kernel.read",
            "kernel.chain",
        ]);
        expect(transport.calls[3]?.body).toMatchObject({ ids: [id("7"), id("3")] });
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

describe("executeEidnaraMemory get of a marked memory", () => {
    const MARKED =
        "`marked` stale says that the memory is marked stale: it no longer holds, and it stands here as history; disputed says that the daemon holds it as disputed: check it before you rely on it.";
    const UNREAD = "Which of these memories are marked stale or disputed could not be read.";
    const id = (letter: string) => `mem_${letter.repeat(32)}`;
    type Seeded = readonly [string, boolean, "active" | "stale" | "disputed"];
    const seeded = (...rows: Seeded[]) => {
        const h = harness();
        for (const [letter, labeled, disposition] of rows)
            h.kernel.seedDecision({
                object_id: id(letter),
                decision_kind: "ARCHITECTURE",
                summary: `Text ${letter}.`,
                labeled,
                disposition,
            });
        const get = async () => {
            const objectIds = rows.map(([letter]) => id(letter));
            return JSON.parse(await run(h.client, "get", { objectIds }, "call-get-marked"));
        };
        return { ...h, get };
    };
    const view = (letter: string, labeled: boolean, marked?: string) => ({
        objectId: id(letter),
        category: "ARCHITECTURE",
        content: `Text ${letter}.`,
        labeled,
        ...(marked === undefined ? {} : { marked }),
        sensitivity: "normal",
        knownAsOf: expect.any(Number),
    });

    // Rejects a `get` that says nothing of a mark, and one that marks every labeled memory.
    test("says which is marked stale and which is disputed, with one note, and nothing more of a labeled one", async () => {
        const { transport, get } = seeded(
            ["a", false, "active"],
            ["b", true, "active"],
            ["c", true, "stale"],
            ["d", true, "disputed"],
            ["e", false, "stale"],
        );
        const reply = await get();
        // The newest is served first.
        expect(reply.memories).toStrictEqual([
            view("e", true, "stale"),
            view("d", true, "disputed"),
            view("c", true, "stale"),
            view("b", true),
            view("a", false),
        ]);
        expect(reply.notes).toEqual([MARKED]);
        // One question behind the read, and none about the memory that is not labeled.
        expect(transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
        const { ids } = transport.calls[1]?.body as { ids: string[] };
        expect([...ids].sort()).toEqual(["b", "c", "d", "e"].map(id));
    });

    // Rejects a question for the marks on every `get`, and a note without a mark.
    test.each<[string, Seeded, string[]]>([
        ["labeled", ["b", true, "active"], ["kernel.read", "kernel.chain"]],
        ["not labeled", ["a", false, "active"], ["kernel.read"]],
    ])("a memory that is %s and that nobody marked has no word and no note", async (_what, row, methods) => {
        const { transport, get } = seeded(row);
        const reply = await get();
        expect(reply.memories).toStrictEqual([view(row[0], row[1])]);
        expect(reply).not.toHaveProperty("notes");
        expect(transport.methods()).toEqual(methods);
    });

    test("an id of an earlier answer leads to the newest version with its word, and both notes stand", async () => {
        const { kernel, client } = harness();
        const version = (letter: string) => ({
            object_id: id(letter),
            decision_kind: "ARCHITECTURE",
            summary: `Text ${letter}.`,
        });
        kernel.seedDecision(version("a"));
        kernel.seedCorrection(id("a"), { ...version("d"), disposition: "disputed" });
        const args = { objectIds: [id("a")] };
        const reply = JSON.parse(await run(client, "get", args, "call-get-marked-newest"));
        expect(reply.memories).toStrictEqual([view("d", true, "disputed")]);
        expect(reply.notes).toEqual([
            `${id("a")} is an earlier version of ${id("d")}; this answer is for the newest.`,
            MARKED,
        ]);
    });

    // Rejects a memory that reads as unmarked where nobody said so.
    test("says that the marks could not be read, and marks no memory, where they got no answer", async () => {
        const { kernel, get } = seeded(["c", true, "stale"], ["d", true, "disputed"]);
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) =>
            call.method === "kernel.chain"
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        const { memories, notes } = await get();
        expect(memories).toStrictEqual([view("d", true), view("c", true)]);
        expect(notes).toEqual([UNREAD]);
    });

    // Rejects a question that names a memory which the answer does not return.
    test("asks nothing about a memory that has expired, alone or beside one that is marked", async () => {
        const { kernel, transport, client } = seeded(["c", true, "stale"]);
        kernel.seedDecision({
            object_id: id("f"),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1_000 }),
            disposition: "disputed",
        });
        const get = async (...objectIds: string[]) => {
            transport.calls.length = 0;
            return JSON.parse(await run(client, "get", { objectIds }, "call-get-expired"));
        };
        const both = await get(id("c"), id("f"));
        expect(both.memories).toStrictEqual([view("c", true, "stale")]);
        expect(both.missingObjectIds).toEqual([id("f")]);
        expect(transport.calls[1]?.body).toMatchObject({ ids: [id("c")] });
        const alone = await get(id("f"));
        expect(alone).toMatchObject({ memories: [], missingObjectIds: [id("f")] });
        expect(alone).not.toHaveProperty("notes");
        expect(transport.methods()).toEqual(["kernel.read"]);
    });

    // Rejects a text of the first daemon, or a mark that is not of the daemon that served the text.
    test.each([
        [1, "the read"],
        [2, "the question for its mark"],
    ])("where the connection changed at reply %i, for %s, the memory and its mark are both of the daemon behind it", async (changesAt) => {
        const { kernel, transport, client } = seeded(["c", true, "active"]);
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            const answer = reply(call);
            if (transport.calls.length !== changesAt) return answer;
            Object.assign(transport, { connectionIdentity: () => "second" });
            const payload = { summary: "Text of the second daemon.", rationale: "" };
            const decision = { decision_kind: "ARCHITECTURE", payload };
            Object.assign(kernel.objects.get(id("c")) ?? {}, { disposition: "stale", decision });
            return answer;
        };
        const answer = JSON.parse(await run(client, "get", { objectIds: [id("c")] }, "call-moves"));
        expect(answer.memories).toStrictEqual([
            { ...view("c", true, "stale"), content: "Text of the second daemon." },
        ]);
        expect(answer.notes).toEqual([MARKED]);
    });

    test("no memory is given where the transport tells no route of its answers", async () => {
        const { kernel, transport, client } = seeded(["c", true, "stale"]);
        for (const [told, served] of [
            [undefined, undefined],
            ["a route", undefined],
            [undefined, "a route"],
        ]) {
            transport.routeOf = () => told as string;
            transport.call = async (args) => {
                const answer = kernel.reply(args);
                if (served) args.onServed?.(served);
                return answer;
            };
            await expect(
                run(client, "get", { objectIds: [id("c")] }, "call-untold"),
            ).rejects.toThrow("so no memory is given. Send the call again.");
        }
    });

    // Rejects a memory that is lost because the store behind the new connection is not open yet.
    test.each([
        ["behind its read", 1],
        ["behind the question for its mark", 2],
    ])("a memory that was served stands where the connection changed %s and the second look gives an error", async (_when, changesAt) => {
        const { kernel, transport, client } = seeded(["c", true, "stale"]);
        const connection = () => (transport.calls.length < changesAt ? "first" : "second");
        Object.assign(transport, { connectionIdentity: connection });
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) =>
            transport.calls.length <= changesAt
                ? reply(call)
                : { state: { kind: "unavailable", reason: "store_starting" } };
        const answer = JSON.parse(await run(client, "get", { objectIds: [id("c")] }, "call-gone"));
        expect(answer.memories).toStrictEqual([view("c", true)]);
        expect(answer.notes).toEqual([UNREAD]);
        expect(transport.methods().slice(changesAt)).toEqual(["kernel.read"]);
    });

    // Rejects an id that is told as missing though nobody looked for its newest version, a hidden one that reads in another way than one that does not exist, and a cancelled call that gives memories.
    test.each([
        ["gives an error", false],
        ["is cancelled", true],
    ])("where the connection changed behind the first read and the second look %s, the answer says no more than it knows", async (_what, cancels) => {
        const { kernel, transport, client } = seeded(["c", false, "active"]);
        const version = { decision_kind: "ARCHITECTURE", summary: "Text d." };
        kernel.seedDecision({ ...version, object_id: id("a") });
        kernel.seedCorrection(id("a"), { ...version, object_id: id("d") });
        const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1 });
        kernel.seedDecision({ object_id: id("e"), decision_kind: "REJECTED_APPROACH", summary });
        Object.assign(transport, { connectionIdentity: () => String(transport.calls.length > 0) });
        const controller = new AbortController();
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            const answer = await send(call);
            if (transport.calls.length === 1) return answer;
            if (cancels) {
                controller.abort();
                throw controller.signal.reason;
            }
            return { state: { kind: "unavailable", reason: "store_starting" } };
        };
        const args = { objectIds: [id("c"), id("a"), id("e"), id("f")] };
        const text = await run(client, "get", args, "call-knows", controller.signal);
        expect(transport.methods()).toEqual(["kernel.read", "kernel.read"]);
        if (cancels) {
            expect(text).toBe("Error: The memory request was cancelled before it completed.");
            return;
        }
        expect(JSON.parse(text)).toMatchObject({
            memories: [{ objectId: id("c") }],
            missingObjectIds: [],
            unresolvedObjectIds: [id("a"), id("e"), id("f")],
        });
    });

    test("where the connection changed and every id has its answer, the first look does not say that it is cut", async () => {
        const { kernel, transport, client } = harness();
        const version = { decision_kind: "ARCHITECTURE", summary: "Text." };
        kernel.seedDecision({ ...version, object_id: id("a") });
        kernel.seedCorrection(id("a"), { ...version, object_id: id("d") });
        Object.assign(transport, { connectionIdentity: () => String(transport.calls.length > 1) });
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            const answer = await send(call);
            if (transport.calls.length < 3) return answer;
            return { state: { kind: "unavailable", reason: "store_starting" } };
        };
        const text = await run(client, "get", { objectIds: [id("a"), id("d")] }, "call-whole");
        const answer = JSON.parse(text);
        expect(answer.memories).toHaveLength(1);
        expect(answer.notes).toEqual([expect.stringContaining(id("a")), UNREAD]);
        expect(answer.missingObjectIds).toEqual([]);
        expect(answer).not.toHaveProperty("truncated");
    });

    test("where both reads fail, the answer tells the failure of the daemon that is there now", async () => {
        const { kernel, transport, client } = seeded(["c", true, "stale"]);
        Object.assign(transport, { connectionIdentity: () => String(transport.calls.length > 0) });
        const reasons = ["store_busy", "store_starting"];
        kernel.reply = () => ({ state: { kind: "unavailable", reason: reasons.shift() } });
        const text = await run(client, "get", { objectIds: [id("c")] }, "call-both");
        expect(text).toBe(
            "Error: Memory is unavailable while the store opens; it becomes available once opening completes.",
        );
        expect(reasons).toEqual([]);
    });

    // Rejects a memory that nobody asked for, returned or named in the question for the marks, and one that is returned twice.
    test("a row that neither read was asked for is neither returned nor asked about", async () => {
        const { kernel, transport, client } = harness();
        const version = (letter: string) => ({
            object_id: id(letter),
            decision_kind: "ARCHITECTURE",
            summary: `Text ${letter}.`,
        });
        kernel.seedDecision(version("a"));
        kernel.seedCorrection(id("a"), { ...version("d"), disposition: "disputed" });
        kernel.seedDecision({ ...version("e"), disposition: "stale" });
        kernel.seedDecision(version("b"));
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            const body = call.body as { object_ids?: string[] };
            if (!body.object_ids) return reply(call);
            const more = body.object_ids.includes(id("d")) ? ["b", "e"] : ["e"];
            const object_ids = [...body.object_ids, ...more.map(id)];
            return reply({ ...call, body: { ...body, object_ids } });
        };
        const args = { objectIds: [id("a"), id("b")] };
        const answer = JSON.parse(await run(client, "get", args, "call-get-extra"));
        expect(answer.memories).toStrictEqual([view("b", true), view("d", true, "disputed")]);
        expect(transport.methods()).toEqual([
            "kernel.read",
            "kernel.chain",
            "kernel.read",
            "kernel.chain",
        ]);
        expect(transport.calls[3]?.body).toMatchObject({ ids: [id("b"), id("d")] });
    });

    // Rejects a row that answers in the place of the read which was asked for it and served none.
    test.each([
        ["the newest version", "d", ["a"], ["a"]],
        ["a requested memory", "b", ["a", "b"], ["b"]],
    ])("%s that the other read alone returned does not stand in the answer", async (_what, stray, wanted, missing) => {
        const { kernel, transport, client } = harness();
        const version = (letter: string) => ({
            object_id: id(letter),
            decision_kind: "ARCHITECTURE",
            summary: `Text ${letter}.`,
        });
        kernel.seedDecision(version("a"));
        kernel.seedCorrection(id("a"), version("d"));
        kernel.seedDecision(version("b"));
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            const body = call.body as { object_ids?: string[] };
            if (!body.object_ids) return reply(call);
            const others = body.object_ids.filter((asked) => asked !== id(stray));
            const isAskedForIt = others.length < body.object_ids.length;
            const object_ids = isAskedForIt ? others : [...others, id(stray)];
            return reply({ ...call, body: { ...body, object_ids } });
        };
        const args = { objectIds: wanted.map(id) };
        const text = await run(client, "get", args, "call-get-stray");
        expect(text).not.toContain(`Text ${stray}.`);
        expect(JSON.parse(text).missingObjectIds).toEqual(missing.map(id));
        expect(transport.methods().slice(0, 3)).toEqual([
            "kernel.read",
            "kernel.chain",
            "kernel.read",
        ]);
        expect(transport.calls[2]?.body).toMatchObject({ object_ids: [id("d")] });
    });

    // Rejects a note that is paid for out of the text of another memory, and one about a memory that is left out.
    test.each([
        ["finds no room", "the marks were read", 20, true],
        ["finds no room", "the marks got no answer", 20, false],
        ["finds room for its text and not for the note", "the marks were read", undefined, true],
        [
            "finds room for its text and not for the note",
            "the marks got no answer",
            undefined,
            false,
        ],
    ])("a memory keeps its whole text where the one that needs the note %s, and %s", async (_room, _marks, left, answers) => {
        const { kernel, client } = harness();
        const seed = (letter: string, summary: string, labeled: boolean) =>
            kernel.seedDecision({
                object_id: id(letter),
                decision_kind: "ARCHITECTURE",
                summary,
                labeled,
                disposition: labeled ? "disputed" : "active",
            });
        seed("c", "Short.", true);
        const bytes = (value: object) => Buffer.byteLength(JSON.stringify(value), "utf8");
        const get = async (...letters: string[]) => {
            const args = { objectIds: letters.map(id) };
            return JSON.parse(await run(client, "get", args, "call-get-room"));
        };
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) =>
            call.method === "kernel.chain" && !answers
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        seed("a", "", false);
        const empty = bytes((await get("a")).memories[0]);
        // The newest, so it is served first. It leaves `left` bytes of the budget, or what the other one takes alone.
        const room = left ?? bytes((await get("c")).memories[0]);
        const text = "x".repeat(EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES - empty - room);
        seed("b", text, false);
        const answer = await get("b", "c");
        expect(answer.memories).toHaveLength(1);
        expect(answer.memories[0].content).toBe(text);
        expect(answer.elidedObjectIds).toEqual([id("c")]);
        expect(answer).not.toHaveProperty("notes");
        // Asked for again, the one that was left out has its word, or the note that it is not known.
        const again = await get("c");
        expect(again.memories[0].marked).toBe(answers ? "disputed" : undefined);
        expect(again.notes).toEqual([answers ? MARKED : UNREAD]);
    });

    // Rejects a memory that no call can read again, because its note would take the last of the room.
    test("a memory that fills the budget alone is given with its word, and without the note that finds no room", async () => {
        const { kernel, client } = harness();
        // The category is no text that can be cut.
        kernel.seedDecision({
            object_id: id("c"),
            decision_kind: "K".repeat(EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES - 200),
            summary: "x",
            disposition: "stale",
        });
        const args = { objectIds: [id("c")] };
        const alone = JSON.parse(await run(client, "get", args, "call-get-fills"));
        expect(alone.memories).toMatchObject([
            { objectId: id("c"), content: "x", marked: "stale" },
        ]);
        expect(alone).not.toHaveProperty("notes");
        expect(alone).not.toHaveProperty("elidedObjectIds");
        // Where the mark could not be read, the text does not stand without the word on that.
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) =>
            call.method === "kernel.chain"
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        const unread = JSON.parse(await run(client, "get", args, "call-get-fills"));
        expect(unread).toMatchObject({
            memories: [],
            elidedObjectIds: [id("c")],
            // A smaller batch than one cannot be asked for.
            elisionNote:
                "whether this memory is marked stale or disputed could not be read, and the answer has no room to say so beside its text; ask for it again once the daemon answers",
        });
    });

    test("the word stands on a memory whose text is cut, and its note counts toward the response budget", async () => {
        const { kernel, client } = harness();
        const seed = (n: number, summary: string) =>
            kernel.seedDecision({
                object_id: `mem_${String(n).padStart(32, "0")}`,
                decision_kind: "ARCHITECTURE",
                summary,
                disposition: "stale",
            }).object_id;
        const get = async (objectIds: string[]) =>
            JSON.parse(await run(client, "get", { objectIds }, "call-get-budget"));
        const long = await get([seed(99, "x".repeat(20_000))]);
        expect(long.memories[0].content).toEndWith("… [truncated]");
        expect(long.memories[0].marked).toBe("stale");
        expect(long.notes).toEqual([MARKED]);

        // Twenty views of this length find room in the budget, and with the note one of them does not.
        const bytes = (value: object) => Buffer.byteLength(JSON.stringify(value), "utf8");
        const [empty] = (await get([seed(98, "")])).memories;
        const room = Math.floor(EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES / 20) - bytes(empty) - 1;
        const reply = await get(Array.from({ length: 20 }, (_, n) => seed(n, "x".repeat(room))));
        expect(reply.memories).toHaveLength(19);
        expect(reply.elidedObjectIds).toHaveLength(1);
        expect(reply.notes).toEqual([MARKED]);
        const [elided] = (await get(reply.elidedObjectIds)).memories;
        const views = [...reply.memories, elided].map(bytes).reduce((sum, one) => sum + one, 0);
        expect(views).toBeLessThanOrEqual(EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES);
        const noted = views + bytes({ notes: [MARKED] });
        expect(noted).toBeGreaterThan(EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES);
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

describe("executeEidnaraMemory get whose answer is cut", () => {
    const EXPIRED_ID = `mem_${"e".repeat(32)}`;

    // Rejects an answer that tells by any byte that the store holds a row under the id: an expired one, or one of another project.
    // The expired row is the newest, so a reply of two rows has no room for the older of the two live ones beside it, and a reply of one row holds no live one.
    test.each([
        ["each reply of the daemon holds one row", 1],
        ["each reply of the daemon holds two rows", 2],
        ["the connection changed at the second request and the second look fails", null],
    ])("where %s, a hidden id and one that does not exist read the same", async (_why, cap) => {
        const changes = cap === null;
        const answers: string[] = [];
        for (const asked of [["mem_expired"], ["mem_other"], ["mem_absent"]]) {
            const { kernel, transport, client } = harness();
            kernel.seedDecision({
                object_id: "mem_older",
                decision_kind: "NAMING",
                summary: "C.",
            });
            kernel.seedDecision({
                object_id: "mem_other",
                decision_kind: "NAMING",
                summary: "B.",
                projectRoot: "/repo/other",
            });
            kernel.seedDecision({
                object_id: "mem_live",
                decision_kind: "NAMING",
                summary: "A.",
                labeled: true,
            });
            const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1_000 });
            const decision_kind = "REJECTED_APPROACH";
            kernel.seedDecision({ object_id: "mem_expired", decision_kind, summary });
            kernel.filteredReadRowCap = cap;
            if (changes) {
                const connectionIdentity = () => String(transport.calls.length > 1);
                Object.assign(transport, { connectionIdentity });
                const send = transport.call.bind(transport);
                transport.call = async (call) => {
                    const answer = await send(call);
                    if (transport.calls.length < 3) return answer;
                    return { state: { kind: "unavailable", reason: "store_starting" } };
                };
            }
            const objectIds = ["mem_live", ...asked, "mem_older"];
            const text = await run(client, "get", { objectIds }, "call-get-cut");
            answers.push(text.replaceAll(asked[0] as string, "mem_asked"));
        }
        const answer = JSON.parse(answers[0] as string);
        expect(answer.memories).toMatchObject([
            { objectId: "mem_live" },
            { objectId: "mem_older" },
        ]);
        expect(answer.truncated).toBe(changes || undefined);
        expect(answer.missingObjectIds).toEqual(changes ? [] : ["mem_asked"]);
        expect(answer.unresolvedObjectIds).toEqual(changes ? ["mem_asked"] : undefined);
        expect(new Set(answers).size).toBe(1);
    });

    // Rejects an answer to a cancelled call that names the id of a row that the read returned and hid, or that gives the memory beside it.
    test.each([
        [["mem_expired"], 1],
        [["mem_absent"], 1],
        [["mem_live", "mem_expired"], 1],
        [["mem_live", "mem_expired"], 2],
        [["mem_live", EXPIRED_ID], 2],
        [["mem_live", "mem_11111111111111111111111111111111"], 2],
    ])("a call for %j that is cancelled at reply %i says so", async (objectIds, endsAt) => {
        const { kernel, transport, client } = harness();
        const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1_000 });
        const live = { object_id: "mem_live", decision_kind: "NAMING", summary: "A." };
        kernel.seedDecision({ ...live, labeled: true });
        for (const object_id of ["mem_expired", EXPIRED_ID]) {
            kernel.seedDecision({ object_id, decision_kind: "REJECTED_APPROACH", summary });
        }
        const controller = new AbortController();
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            const answer = await send(call);
            if (transport.calls.length === endsAt) controller.abort();
            return answer;
        };
        const text = await run(client, "get", { objectIds }, "call-hidden", controller.signal);
        expect(text).toBe("Error: The memory request was cancelled before it completed.");
        expect(transport.calls).toHaveLength(endsAt);
    });

    // Rejects an id of one kind that takes another place than the others in one answer, and a word that stays where the answer is whole.
    test.each([
        true,
        false,
    ])("the three in one answer stand in one list, in the order asked, where the reply is cut: %p", async (cut) => {
        const { kernel, client } = harness();
        const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 1_000 });
        kernel.seedDecision({
            object_id: "mem_expired",
            decision_kind: "REJECTED_APPROACH",
            summary,
        });
        const other = { object_id: "mem_other", decision_kind: "NAMING", summary: "B." };
        kernel.seedDecision({ ...other, projectRoot: "/repo/other" });
        kernel.readTruncated = cut;
        const objectIds = ["mem_other", "mem_expired", "mem_absent"];
        const reply = JSON.parse(await run(client, "get", { objectIds }, "call-get-three"));
        expect(reply.memories).toEqual([]);
        expect(reply.missingObjectIds).toEqual(cut ? [] : objectIds);
        expect(reply.unresolvedObjectIds).toEqual(cut ? objectIds : undefined);
    });
});

describe("executeEidnaraMemory on a route that names a person", () => {
    const NOTE = { category: "PROJECT_RULES", content: "Made up: use tabs." };
    /** The answers' notes, in the ruled words of ticket #2299. */
    const FOR_ALICE =
        "Kept for alice alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.";
    const FOR_PROJECT =
        "Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.";

    /** Two notes of the tool's, `mem_a` and `mem_b`, of which the daemon keeps those of `own` for alice, on a route that names `person`. */
    function route({ own = [], person = ALICE }: { own?: string[]; person?: NamedPerson | null }) {
        const { kernel, transport, client } = harness();
        // As the plugin's transport does, the fake sends no call over a route of another name than the one that the call asks for.
        const sendNamed = transport.call.bind(transport);
        transport.call = async (call) => {
            const { expectedPerson: asked } = call;
            if (asked && asked.name !== transport.person?.name)
                throw new ConnectionIdentityChangedError();
            return sendNamed(call);
        };
        transport.person = person ?? undefined;
        for (const object_id of ["mem_a", "mem_b"]) {
            kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: object_id });
        }
        const keepForAlice = (objectId: string) =>
            kernel.scopeIds.set(objectId, aliceScopeId(PROJECT));
        own.forEach(keepForAlice);
        const answer = async (
            action: EidnaraMemoryAction,
            args: EidnaraMemoryArgs,
            call = "call-1",
        ) => JSON.parse(await run(client, action, args, call)) as Record<string, string>;
        /** The `principal_only` that each `spec` sent so far holds, and `"none"` for one without the member. */
        const members = () =>
            transport.calls
                .filter(({ method }) => method === "kernel.commit")
                .flatMap(({ body }) => (body as Commit).operations)
                .map(({ spec }) => ("principal_only" in spec ? spec.principal_only : "none"));
        return { kernel, transport, client, keepForAlice, answer, members };
    }

    // Rejects the starting head, which sends no member, the member on every route, and a `forProject` other than `true` read as one.
    test("a create is kept for that person unless the call says that it is for the project", async () => {
        // A generated expiry could fall on two days in the two calls that are compared.
        const antiMemory = { ...ANTI_MEMORY, expiresAt: 4_102_444_800_000 };
        const anti = { category: "REJECTED_APPROACH", antiMemory };
        for (const args of [
            NOTE,
            anti,
            { ...NOTE, forProject: false },
            rawArgs({ ...NOTE, forProject: null }),
            rawArgs({ ...NOTE, forProject: "true" }),
        ]) {
            const named = route({});
            expect((await named.answer("create", args)).outcome).toBe("applied");
            expect(named.members()).toEqual([true]);
            const nameless = route({ person: null });
            await nameless.answer("create", args);
            expect(nameless.members()).toEqual(["none"]);
            // Nothing but the member and the digest over it differs: an own note keeps its lineage and its source kind.
            const [hers, everybodys] = [named, nameless].map(({ transport }) => {
                const body = structuredClone(sentCommits(transport)[0]) as Commit;
                const { request_digest: _, ...intent } = body.intent as Record<string, unknown>;
                return { ...body, intent };
            });
            const [operation] = everybodys?.operations ?? [];
            Object.assign(operation?.spec ?? {}, { principal_only: true });
            expect(hers).toEqual(everybodys);
        }
    });

    /** Has each call of `transport`, or each call of `method` alone, open the route under `person`'s name. */
    const opensWith = (transport: FakeKernelTransport, person: NamedPerson, method?: string) => {
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (method === undefined || call.method === method) transport.person = person;
            return send(call);
        };
    };

    /** The requests that each call below sent at `f21e26f50`, the head that ticket #2299 starts from, and its answer; the archive's has the note that the default branch gave it since, and the create's has the look for an equal memory ahead of it. A change that sends another request takes its bytes from its own starting head. */
    const BEFORE: [EidnaraMemoryAction, EidnaraMemoryArgs, string, string][] = [
        [
            "create",
            NOTE,
            '[["kernel.read",{"method":"kernel.read","session_id":"ses-exec","project_root":"/tmp/exec","surface":"explicit_search","as_of":null,"gated":false}],["kernel.commit",{"method":"kernel.commit","session_id":"ses-exec","project_root":"/tmp/exec","intent":{"producer":"plugin","operation_key":"8456bed03cad53870c5334e2ad8a754c0be533ab3bda37e578061fa43a2783cf","request_digest":"835994487ca6065199755155adf41e14e28039c724045fe3dbda5c4f5ea06063","actor":"agent:opencode","cause":"call-1"},"tokens":[],"operations":[{"op":"insert_decision","spec":{"decision_id":"dec_44507cdcf2f108c3981bcd0e4249ea14","object_id":"mem_e609cdb2b2ea179231f1b66430647244","domain_id":"memory","decision_kind":"PROJECT_RULES","payload":{"summary":"Made up: use tabs.","rationale":""},"source_id":"eidnara_memory","source_revision":1}}],"source_kind":"assistant"}]]',
            '{"action":"create","outcome":"applied","commitSeq":3,"knownAsOf":3,"objectId":"mem_e609cdb2b2ea179231f1b66430647244","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user\'s own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_e609cdb2b2ea179231f1b66430647244"]}',
        ],
        [
            "revise",
            { ...NOTE, objectId: "mem_a" },
            '[["kernel.read",{"method":"kernel.read","session_id":"ses-exec","project_root":"/tmp/exec","surface":"explicit_search","as_of":null,"gated":false,"object_ids":["mem_a","mem_e609cdb2b2ea179231f1b66430647244"]}],["kernel.commit",{"method":"kernel.commit","session_id":"ses-exec","project_root":"/tmp/exec","intent":{"producer":"plugin","operation_key":"8456bed03cad53870c5334e2ad8a754c0be533ab3bda37e578061fa43a2783cf","request_digest":"1ac4509f46c36c1f16386c41e5bd14dfc066b93e301d65b97ab5822e7b69a428","actor":"agent:opencode","cause":"call-1"},"tokens":[{"object_id":"mem_a","known_as_of":2}],"operations":[{"op":"supersede_decision","replaced_object_id":"mem_a","spec":{"decision_id":"dec_44507cdcf2f108c3981bcd0e4249ea14","object_id":"mem_e609cdb2b2ea179231f1b66430647244","domain_id":"memory","decision_kind":"PROJECT_RULES","payload":{"summary":"Made up: use tabs.","rationale":""},"source_id":"eidnara_memory","source_revision":2,"sensitivity":"normal"}}],"source_kind":"assistant"}]]',
            '{"action":"revise","outcome":"applied","commitSeq":3,"knownAsOf":3,"objectId":"mem_e609cdb2b2ea179231f1b66430647244","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user\'s own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a","mem_e609cdb2b2ea179231f1b66430647244"]}',
        ],
        [
            "merge",
            { ...NOTE, objectIds: ["mem_a", "mem_b"], category: "NAMING" },
            '[["kernel.read",{"method":"kernel.read","session_id":"ses-exec","project_root":"/tmp/exec","surface":"explicit_search","as_of":null,"gated":false,"object_ids":["mem_a","mem_b","mem_e609cdb2b2ea179231f1b66430647244"]}],["kernel.commit",{"method":"kernel.commit","session_id":"ses-exec","project_root":"/tmp/exec","intent":{"producer":"plugin","operation_key":"8456bed03cad53870c5334e2ad8a754c0be533ab3bda37e578061fa43a2783cf","request_digest":"2e795250b3006ffa46cda61b96edae33aaab8ad5bd91b93dc0d492d1b7b1f03d","actor":"agent:opencode","cause":"call-1"},"tokens":[{"object_id":"mem_a","known_as_of":2},{"object_id":"mem_b","known_as_of":2}],"operations":[{"op":"supersede_decision","replaced_object_id":"mem_a","spec":{"decision_id":"dec_44507cdcf2f108c3981bcd0e4249ea14","object_id":"mem_e609cdb2b2ea179231f1b66430647244","domain_id":"memory","decision_kind":"NAMING","payload":{"summary":"Made up: use tabs.","rationale":""},"source_id":"eidnara_memory","source_revision":2,"sensitivity":"normal"}},{"op":"supersede_decision","replaced_object_id":"mem_b","spec":{"decision_id":"dec_44507cdcf2f108c3981bcd0e4249ea14","object_id":"mem_e609cdb2b2ea179231f1b66430647244","domain_id":"memory","decision_kind":"NAMING","payload":{"summary":"Made up: use tabs.","rationale":""},"source_id":"eidnara_memory","source_revision":2,"sensitivity":"normal"}}],"source_kind":"assistant"}]]',
            '{"action":"merge","outcome":"applied","commitSeq":3,"knownAsOf":3,"objectId":"mem_e609cdb2b2ea179231f1b66430647244","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user\'s own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a","mem_b","mem_e609cdb2b2ea179231f1b66430647244"]}',
        ],
        [
            "archive",
            { objectId: "mem_a" },
            '[["kernel.read",{"method":"kernel.read","session_id":"ses-exec","project_root":"/tmp/exec","surface":"explicit_search","as_of":null,"gated":false,"object_ids":["mem_a"]}],["kernel.commit",{"method":"kernel.commit","session_id":"ses-exec","project_root":"/tmp/exec","intent":{"producer":"plugin","operation_key":"8456bed03cad53870c5334e2ad8a754c0be533ab3bda37e578061fa43a2783cf","request_digest":"a6fc9c90fe60fd7fc76a15a699efccde81de6f3b04035e967c083ddcebe07600","actor":"agent:opencode","cause":"call-1"},"tokens":[{"object_id":"mem_a","known_as_of":2}],"operations":[{"op":"retire_decision","object_id":"mem_a"}],"source_kind":"assistant"}]]',
            '{"action":"archive","outcome":"applied","commitSeq":3,"knownAsOf":3,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_a"]}',
        ],
        [
            "get",
            { objectIds: ["mem_a", "mem_b"] },
            '[["kernel.read",{"method":"kernel.read","session_id":"ses-exec","project_root":"/tmp/exec","surface":"explicit_search","as_of":null,"gated":false,"object_ids":["mem_a","mem_b"]}],["kernel.chain",{"method":"kernel.chain","session_id":"ses-exec","project_root":"/tmp/exec","ids":["mem_b","mem_a"]}]]',
            '{"action":"get","knownAsOf":2,"memories":[{"objectId":"mem_b","category":"NAMING","content":"mem_b","labeled":true,"sensitivity":"normal","knownAsOf":2},{"objectId":"mem_a","category":"NAMING","content":"mem_a","labeled":true,"sensitivity":"normal","knownAsOf":2}],"missingObjectIds":[]}',
        ],
    ];
    const sentBytes = ({ calls }: FakeKernelTransport) =>
        JSON.stringify(calls.map(({ method, body }) => [method, body]));

    const STANDS =
        " These words are stored already as mem_a; nothing was written. Its reason is the one this answer gives; to give it another, revise mem_a";
    const NOT_COMPARED =
        " This memory was not compared with the project's memories, which could not all be read, so it can stand beside one of the same words.";
    // Rejects a look that passes over her own notes or the project's, one that takes her note for the project's, an answer that names another reader than the memory has, and one that advises a revise of the project's memory which the tool refuses.
    test.each([
        ["her own note", ["mem_a"], undefined, "already stored", `${FOR_ALICE}${STANDS}.`],
        [
            "the project's",
            [],
            undefined,
            "already stored",
            `${FOR_PROJECT}${STANDS} with forProject: true. That gives the reason to every session of the project, so ask the user first.`,
        ],
        [
            "the project's",
            [],
            true,
            "already stored",
            `${FOR_PROJECT}${STANDS} with forProject: true.`,
        ],
        ["her own note", ["mem_a"], true, "applied", FOR_PROJECT],
    ])("beside %s (%j) a create with forProject %p is %s", async (_, own, forProject, outcome, note) => {
        const { answer, members } = route({ own });
        const said = await answer("create", { category: "NAMING", content: "mem_a", forProject });
        expect(said).toMatchObject({ outcome, note });
        expect(members()).toEqual(outcome === "applied" ? ["none"] : []);
    });

    test("the answer to a finding of the project's names all that a revise of it needs", async () => {
        const { answer, kernel } = route({});
        const finding = { category: "FINDING", content: "Made up.", evidence: "first run" };
        const { objectId } = await answer("create", { ...finding, forProject: true });
        const again = { ...finding, evidence: "second run", forProject: true };
        const said = await answer("create", again, "call-2");
        expect(said.note).toEndWith(`revise ${objectId} with evidence and forProject: true.`);
        // Her own create of the finding is told what a revise with the word would give away.
        const own = await answer("create", { ...finding, evidence: "third run" }, "call-own");
        expect(own.note).toEndWith(
            `revise ${objectId} with evidence and forProject: true. That gives the reason to every session of the project, so ask the user first.`,
        );
        const revise = { objectId, evidence: "second run", forProject: true };
        const revised = await answer("revise", revise, "call-3");
        const stored = kernel.objects.get(revised.objectId as string)?.decision;
        expect(stored?.payload.rationale).toBe("second run");
    });

    test("a create of her own that was not compared says so behind the words on its reader", async () => {
        const { answer, kernel } = route({});
        kernel.readTruncated = true;
        expect((await answer("create", NOTE)).note).toBe(FOR_ALICE + NOT_COMPARED);
    });

    // Rejects an argument that is passed over, and a `principal_only: false`, which changes the digest of a write sent again.
    test("a create for the project sends the bytes that it sent before", async () => {
        const { transport, answer, members } = route({});
        await answer("create", { ...NOTE, forProject: true });
        expect([sentBytes(transport), members()]).toEqual([BEFORE[0]?.[2] ?? "", ["none"]]);
    });

    // Rejects the argument read, or passed on, where the route names nobody.
    test.each(
        BEFORE,
    )("a %s on a route that names nobody sends and answers what it did before, whatever the call says", async (action, args, sent, said) => {
        for (const forProject of [undefined, true, false]) {
            const { transport, client } = route({ person: null });
            const answer = await run(client, action, { ...args, forProject }, "call-1");
            expect([sentBytes(transport), answer]).toEqual([sent, said]);
        }
    });

    // Rejects a successor that takes the route's default, and one that goes by the argument.
    test("a revise and a merge leave each memory with the reader that it has", async () => {
        const both = { objectIds: ["mem_a", "mem_b"], category: "NAMING", content: "Both." };
        for (const [own, member, note, words] of [
            [["mem_a", "mem_b"], true, FOR_ALICE, [undefined, true, false]],
            [[], "none", FOR_PROJECT, [true]],
        ] as const) {
            for (const forProject of words) {
                for (const [action, args, count] of [
                    ["revise", { objectId: "mem_a", content: "A2." }, 1],
                    ["merge", both, 2],
                ] as const) {
                    const { answer, members } = route({ own: [...own] });
                    const said = await answer(action, {
                        ...(args as EidnaraMemoryArgs),
                        ...(forProject === undefined ? {} : { forProject }),
                    });
                    expect(said).toMatchObject({ outcome: "applied", note });
                    expect(members()).toEqual(Array(count).fill(member));
                }
            }
        }
    });

    // Rejects a merge that the daemon alone refuses, one judged by some of its targets, and one that the word opens.
    test("a merge of a memory of each kind is refused in words and sends no commit", async () => {
        const objectIds = ["mem_a", "mem_b", "mem_c"];
        const args = { objectIds, category: "NAMING", content: "All." };
        const person = { ...ALICE, name: "bo\nb" };
        for (const own of objectIds) {
            for (const forProject of [undefined, true]) {
                const { client, kernel, transport } = route({ own: [own], person });
                kernel.seedDecision({ object_id: "mem_c", decision_kind: "NAMING", summary: "C." });
                const call = run(client, "merge", { ...args, forProject }, "call-mixed");
                await expect(call).rejects.toThrow(
                    new MemoryInputError(
                        "merge targets are kept for different readers (for bo\\u000ab alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.",
                    ),
                );
                expect(transport.methods()).toEqual(["kernel.read"]);
                expect(kernel.liveRows()).toHaveLength(3);
            }
        }
    });

    // Rejects a probe that rebuilds the `spec` without the member or with the route's default, and a replayed answer that prints another note.
    test("a write delivered twice takes effect once and says the same of its reader", async () => {
        const both = { objectIds: ["mem_a", "mem_b"], category: "NAMING", content: "Both." };
        const revised = { objectId: "mem_a", content: "A2." };
        for (const [action, args, live, isOwn] of [
            ["create", NOTE, 3, true],
            ["create", { ...NOTE, forProject: true }, 3, false],
            ["revise", revised, 2, true],
            ["revise", { ...revised, forProject: true }, 2, false],
            ["merge", both, 1, true],
            ["merge", { ...both, forProject: true }, 1, false],
        ] as [EidnaraMemoryAction, EidnaraMemoryArgs, number, boolean][]) {
            const { kernel, keepForAlice, answer } = route({ own: isOwn ? both.objectIds : [] });
            const first = await answer(action, args);
            if (isOwn) keepForAlice(first.objectId ?? "");
            expect(first).toMatchObject({
                outcome: "applied",
                note: isOwn ? FOR_ALICE : FOR_PROJECT,
            });
            expect(await answer(action, args)).toEqual({ ...first, outcome: "already applied" });
            expect(kernel.liveRows()).toHaveLength(live);
        }
    });

    /** Each change of the project's memories, the ids that its refusal names, and the count of live rows behind it. */
    const CHANGES: [EidnaraMemoryAction, EidnaraMemoryArgs, string, number][] = [
        ["revise", { ...NOTE, objectId: "mem_a" }, "mem_a is a memory", 2],
        [
            "merge",
            { ...NOTE, objectIds: ["mem_b", "mem_a"], category: "NAMING" },
            "mem_b and mem_a are memories",
            1,
        ],
        ["archive", { objectId: "mem_a" }, "mem_a is a memory", 1],
    ];
    const needsWord = (which: string) =>
        new MemoryInputError(
            `${which} of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.`,
        );

    // Rejects the starting head, a guard at some of the actions alone, a word other than `true` read as one, and a guard behind the commit.
    const refusedUnasked = async (
        action: EidnaraMemoryAction,
        args: EidnaraMemoryArgs,
        which: string,
        seed: (kernel: FakeKernel) => void = () => {},
    ) => {
        for (const forProject of [undefined, false, null, "true", 1]) {
            const { client, kernel, transport } = route({});
            seed(kernel);
            const store = () => structuredClone([kernel.tip, kernel.receipts, kernel.liveRows()]);
            const before = store();
            const said = forProject === undefined ? {} : { forProject };
            const call = run(client, action, rawArgs({ ...args, ...said }), "call-1");
            await expect(call).rejects.toThrow(needsWord(which));
            expect(transport.methods()).toEqual(["kernel.read"]);
            expect(store()).toEqual(before);
        }
    };
    test.each(
        CHANGES,
    )("a %s of the project's memory without the word is refused and sends no commit", (action, args, which) =>
        refusedUnasked(action, args, which));

    /** Beside the two notes: two rejected approaches of the tool's that the project keeps, `mem_c` and `mem_d`, since such a memory alone takes an `antiMemory`, and two findings with their evidence, `mem_e` and `mem_f`, whose merge must state an evidence of its own. */
    const seedKinds = (kernel: FakeKernel) => {
        const summary = renderAntiMemoryContent({ ...ANTI_MEMORY, expiresAt: 4_102_444_800_000 });
        for (const object_id of ["mem_c", "mem_d"])
            kernel.seedDecision({ object_id, decision_kind: "REJECTED_APPROACH", summary });
        for (const object_id of ["mem_e", "mem_f"]) {
            const rationale = `Made up: ${object_id} ran.`;
            kernel.seedDecision({ object_id, decision_kind: "FINDING", summary: "F.", rationale });
        }
    };
    const REJECTED = { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY };
    const BOTH = { objectIds: ["mem_b", "mem_a"] };
    const BOTH_REJECTED = { objectIds: ["mem_d", "mem_c"] };
    const BOTH_FOUND = { objectIds: ["mem_f", "mem_e"], evidence: "Made up: both ran." };
    /** Each thing that a change can state of the memory that it leaves, by its action, and what the tool answers where the call gives the word and nothing more, if not `applied`. A revise and a merge that state no category take the target's. */
    const STATED: [EidnaraMemoryAction, string, EidnaraMemoryArgs, string?][] = [
        ["archive", "nothing more", { objectId: "mem_a" }],
        ["revise", "nothing more", { objectId: "mem_a" }, "unchanged"],
        ["revise", "nothing more, of a rejected approach", { objectId: "mem_c" }, "unchanged"],
        ["revise", "a category", { objectId: "mem_a", category: NOTE.category }],
        ["revise", "a content", { objectId: "mem_a", content: NOTE.content }],
        ["revise", "a category and a content", { objectId: "mem_a", ...NOTE }],
        ["revise", "an antiMemory", { objectId: "mem_c", antiMemory: ANTI_MEMORY }],
        ["revise", "a category and an antiMemory", { objectId: "mem_c", ...REJECTED }],
        [
            "revise",
            "an antiMemory beside a content of null",
            rawArgs({ objectId: "mem_c", ...REJECTED, content: null }),
        ],
        ["merge", "a content", { ...BOTH, content: NOTE.content }],
        ["merge", "a category and a content", { ...BOTH, ...NOTE, category: "NAMING" }],
        ["merge", "an antiMemory", { ...BOTH_REJECTED, antiMemory: ANTI_MEMORY }],
        ["merge", "a category and an antiMemory", { ...BOTH_REJECTED, ...REJECTED }],
        [
            "merge",
            "an antiMemory beside a content of null",
            rawArgs({ ...BOTH_REJECTED, ...REJECTED, content: null }),
        ],
        [
            "merge",
            "a content and the evidence of two findings",
            { ...BOTH_FOUND, content: "Both." },
        ],
    ];

    // Rejects a guard that goes by what else the call states, as the refusal of capture's rows passes a revise of the category alone, a guard that the word does not open, and a call with the word that loses the evidence that a revise or a merge states, or the reason that an archive states. Each test sends its row with a reason, with an evidence, with both and with neither, under each word that is not `true`, and then with the word: once with both, where the evidence must stand in the memory that is left and an archive's reason in its commit, and once as the row stands, where a revise that states nothing more finds the memory as the call asks and answers `unchanged`. With the word, no revise and no merge is sent with a reason alone, so the table does not hold what becomes of their reason. The revise that states an `antiMemory` and no category reaches the guard here alone: each plugin's tool refuses it for its shape ahead of any read. Left out on purpose are the calls that the tool refuses with the word as well (a merge that states neither `content` nor `antiMemory`, a `content` beside an `antiMemory`, an `antiMemory` for a memory that is no rejected approach, a `content` for one that is, a merge of findings that states no evidence) and the fields that these three actions do not read.
    test.each(
        STATED,
    )("a %s of the project's memory that states %s is refused without the word, whatever reason or evidence it gives", async (action, _, args, alone = "applied") => {
        const which = args.objectIds
            ? `${args.objectIds.join(" and ")} are memories`
            : `${args.objectId} is a memory`;
        const [reason, evidence] = ["Made up: old.", "Made up: seen."];
        for (const also of [{}, { reason }, { evidence }, { reason, evidence }])
            await refusedUnasked(action, { ...args, ...also }, which, seedKinds);
        const { answer, kernel, transport } = route({});
        seedKinds(kernel);
        const said = await answer(action, { ...args, reason, evidence, forProject: true });
        expect(said.outcome).toBe("applied");
        const left = kernel.objects.get(said.objectId ?? "")?.decision?.payload.rationale;
        const [, sent] = transport.calls.map(({ body }) => body as { intent?: { cause: string } });
        expect([left, sent?.intent?.cause]).toEqual(
            action === "archive" ? [undefined, `call-1 reason: ${reason}`] : [evidence, "call-1"],
        );
        const bare = route({});
        seedKinds(bare.kernel);
        expect((await bare.answer(action, { ...args, forProject: true })).outcome).toBe(alone);
    });

    // Rejects a refusal that names an id as it is stored or drops one of three, and one that names a row whose reader is not known.
    test("the refusal names each of the project's memories as the tool's other refusals do", async () => {
        const { client, kernel } = route({});
        for (const object_id of ["my note", "mem_odd"])
            kernel.seedDecision({ object_id, decision_kind: "NAMING", summary: "." });
        kernel.scopeIds.set("mem_odd", null);
        const objectIds = ["mem_a", "my note", "mem_odd", "mem_b"];
        const args = { objectIds, category: "NAMING", content: "All." };
        await expect(run(client, "merge", args, "call-1")).rejects.toThrow(
            needsWord("mem_a and --id=my%20note and mem_b are memories"),
        );
    });

    /** The three changes among the recorded requests of the starting head, each with the bytes that it sent there. */
    const RECORDED_CHANGES = BEFORE.filter(([action]) =>
        ["revise", "merge", "archive"].includes(action),
    );

    // Rejects a new member and an argument passed on. The bytes are the starting head's, which sends them on this route with the word and without it.
    test.each(
        RECORDED_CHANGES,
    )("a %s of the project's memory with the word sends the bytes that it sent before", async (action, args, sent) => {
        const { transport, answer } = route({});
        expect((await answer(action, { ...args, forProject: true })).outcome).toBe("applied");
        expect(sentBytes(transport)).toBe(sent);
    });

    // Rejects a guard by the action alone. A revise and a merge of her own stand in the test of the readers above, and a route that names nobody beside the recorded bytes.
    test("an archive of a memory of her own is asked nothing", async () => {
        for (const forProject of [undefined, true, false]) {
            const { answer, transport } = route({ own: ["mem_a"] });
            const said = await answer("archive", { objectId: "mem_a", forProject });
            expect(said.outcome).toBe("applied");
            expect(transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
        }
    });

    // Rejects a guard for every row but her own, also where a merge names its ids in the other order or the call holds no `forProject` key.
    test.each(
        CHANGES,
    )("a %s of a memory whose scope tells no reader goes to the daemon", async (action, args) => {
        for (const scope of [null, "workspace:acme"]) {
            const { answer, kernel, transport } = route({});
            for (const id of ["mem_a", "mem_b"]) kernel.scopeIds.set(id, scope);
            expect((await answer(action, args)).outcome).toBe("applied");
            expect(transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
        }
    });

    // Rejects a successor of such a row that the route keeps for its person: the request is the starting head's, whatever the call says and where it says nothing.
    test.each(
        RECORDED_CHANGES,
    )("a %s of a memory whose scope tells no reader sends the bytes that it sent before", async (action, args, sent) => {
        const words = [{}, { forProject: undefined }, { forProject: true }, { forProject: false }];
        for (const scope of [null, "workspace:acme"]) {
            for (const said of words) {
                const { answer, kernel, transport } = route({});
                for (const id of ["mem_a", "mem_b"]) kernel.scopeIds.set(id, scope);
                expect((await answer(action, { ...args, ...said })).outcome).toBe("applied");
                expect(sentBytes(transport)).toBe(sent);
            }
        }
    });

    // Rejects a guard ahead of the replay probes.
    test.each(
        CHANGES,
    )("a %s with the word that is delivered again is applied once, also where the second delivery lacks the word", async (action, args, _, live) => {
        for (const again of [{ forProject: true }, {}, { forProject: false }]) {
            const { answer, kernel } = route({});
            const first = await answer(action, { ...args, forProject: true });
            expect(first.outcome).toBe("applied");
            const second = await answer(action, { ...args, ...again });
            expect(second).toMatchObject({
                outcome: "already applied",
                commitSeq: first.commitSeq,
            });
            expect(kernel.liveRows()).toHaveLength(live);
        }
    });

    // Rejects advice that cannot help: the daemon refuses these whatever the call says.
    test("a memory of the project that this tool did not write is left to the refusal that it had", async () => {
        for (const [action, args, source_id] of [
            ["archive", { objectId: "mem_x" }, "memory_capture"],
            ["revise", { objectId: "mem_x", category: "CONSTRAINTS" }, "memory_capture"],
            ["archive", { objectId: "mem_x" }, "acme_host"],
            ["revise", { objectId: "mem_x", content: "X2." }, "acme_host"],
            ["merge", { ...NOTE, objectIds: ["mem_x", "mem_y"], category: "NAMING" }, "acme_host"],
        ] as [EidnaraMemoryAction, EidnaraMemoryArgs, string][]) {
            const { client, kernel, transport } = route({});
            for (const object_id of ["mem_x", "mem_y"])
                kernel.seedDecision({
                    object_id,
                    decision_kind: "NAMING",
                    summary: ".",
                    source_id,
                });
            const answers: string[] = [];
            for (const forProject of [undefined, true]) {
                kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
                answers.push(await run(client, action, { ...args, forProject }, "call-1"));
                expect(transport.methods().at(-1)).toBe("kernel.commit");
            }
            expect(answers[0]).toStartWith("Error: Admission policy rejected the request");
            expect(answers[0]).toContain(
                "is a memory kept for the whole project that this tool did not write",
            );
            expect(answers[1]).toBe(answers[0] ?? "");
        }
        const { client, kernel, transport } = route({});
        const captured = { decision_kind: "NAMING", summary: ".", source_id: "memory_capture" };
        kernel.seedDecision({ object_id: "mem_x", ...captured });
        const rewrite = { objectId: "mem_x", content: "X2." };
        await expect(run(client, "revise", rewrite, "call-1")).rejects.toThrow(
            /^memory capture recorded mem_x from what was said in a session/,
        );
        expect(transport.methods()).toEqual(["kernel.read"]);
    });

    // Rejects a guard that answers ahead of the daemon where the row rests on the user's word.
    test.each([
        ["revise", { objectId: "mem_x", content: "X2." }, "This memory rests"],
        ["archive", { objectId: "mem_x" }, "This memory rests"],
        [
            "merge",
            { ...NOTE, objectIds: ["mem_x", "mem_y"], category: "NAMING" },
            "mem_x and mem_y rest",
        ],
    ] as const)("a %s of an approved statement of the project keeps its own answer", async (action, args, rests) => {
        for (const forProject of [undefined, true]) {
            const { client, kernel, transport } = route({});
            const approved = { decision_kind: "NAMING", summary: ".", source_id: "memory_capture" };
            for (const object_id of ["mem_x", "mem_y"])
                kernel.seedDecision({ object_id, ...approved, labeled: false });
            kernel.nextCommitState = { kind: "invalid", reason: "admission_policy" };
            const said = await run(client, action, rawArgs({ ...args, forProject }), "call-1");
            expect(said).toStartWith(
                `Error: ${rests} on the user's own statement or on an approval`,
            );
            expect(transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
        }
    });

    // Rejects a merge's guard ahead of a refusal that the word does not lift.
    test.each([
        ["memory_capture", /^memory capture recorded mem_x /],
        ["acme_host", /^merge targets have different lineages /],
    ])("a merge of the project's note with a row of %s keeps the refusal that it had", async (source_id, refusal) => {
        const { client, kernel, transport } = route({});
        const row = { decision_kind: "NAMING", summary: ".", source_id };
        kernel.seedDecision({ object_id: "mem_x", ...row });
        const args = { ...NOTE, objectIds: ["mem_a", "mem_x"], category: "NAMING" };
        await expect(run(client, "merge", args, "call-1")).rejects.toThrow(refusal);
        expect(transport.methods()).toEqual(["kernel.read"]);
    });

    // Rejects a person looked up ahead of the read.
    test.each(
        CHANGES,
    )("a %s whose read opens the route under a name needs the word", async (action, args, which) => {
        const { client, transport } = route({ person: null });
        opensWith(transport, ALICE);
        await expect(run(client, action, args, "call-1")).rejects.toThrow(needsWord(which));
        expect(transport.methods()).toEqual(["kernel.read"]);
    });

    // Rejects a create whose digest leaves the reader out.
    test("a create sent again for another reader is refused as a used key", async () => {
        for (const forProject of [true, false]) {
            const { client, kernel, answer } = route({});
            await answer("create", { ...NOTE, forProject });
            const other = { ...NOTE, forProject: !forProject };
            expect(await run(client, "create", other, "call-1")).toStartWith(
                "Error: The operation key was already used.",
            );
            expect(kernel.liveRows()).toHaveLength(3);
        }
    });

    // Rejects a row probe that passes over the reader. A generated expiry drifts, so the stored row alone tells a second delivery.
    test("a create recovered from its row is the same write for the same reader alone", async () => {
        const args = { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY };
        try {
            for (const forProject of [true, false]) {
                setSystemTime(new Date("2026-01-01T12:00:00Z"));
                const { client, keepForAlice, answer } = route({});
                const first = await answer("create", { ...args, forProject });
                if (!forProject) keepForAlice(first.objectId ?? "");
                setSystemTime(new Date("2026-01-03T12:00:00Z"));
                expect(await answer("create", { ...args, forProject })).toEqual({
                    ...first,
                    outcome: "already applied",
                    note: forProject ? FOR_PROJECT : FOR_ALICE,
                });
                const other = { ...args, forProject: !forProject };
                expect(await run(client, "create", other, "call-1")).toStartWith(
                    `Error: The operation key was already used. A call with this tool-call id has already written ${first.objectId}.`,
                );
            }
        } finally {
            setSystemTime();
        }
    });

    // Rejects an answer that leaves the agent to search for a note which a ranked search shows to nobody, and one that tells an own create of an earlier delivery where this call may have been stored.
    test("a create whose answers were both lost names its id, which reads the note back, for each reader", async () => {
        const unknown =
            "Error: The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect.";
        for (const [person, forProject] of [
            [ALICE, false],
            [ALICE, true],
            [null, false],
        ] as const) {
            const { client, kernel, transport, answer } = route({ person });
            const send = transport.call.bind(transport);
            let lost = 0;
            transport.call = async (call) => {
                const reply = await send(call);
                if (call.method !== "kernel.commit") return reply;
                lost += 1;
                throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
            };
            const said = await run(client, "create", { ...NOTE, forProject }, "call-1");
            const objectId = "mem_e609cdb2b2ea179231f1b66430647244";
            const reading = ` If this call was stored, its memory is \`${objectId}\`: read it before you send the call again.`;
            expect([lost, said]).toEqual([2, `${unknown}${reading}`]);
            const { memories } = await answer("get", { objectIds: [objectId] });
            expect(memories).toMatchObject([{ objectId, content: NOTE.content }]);
            expect(kernel.liveRows()).toHaveLength(3);
        }
    });

    // Rejects an answer that says of memory alone that it is unavailable and hides that the first send, whose answer was lost, stored the note.
    test.each([
        "store_busy",
        "store_starting",
        "store_unavailable",
        "store_unsupported",
        "queue_full",
    ])("an own create that meets %s behind a lost answer names its id, which reads it back", async (reason) => {
        const { client, kernel, transport, answer } = route({});
        const send = transport.call.bind(transport);
        let commits = 0;
        transport.call = async (call) => {
            if (call.method !== "kernel.commit") return send(call);
            commits += 1;
            if (commits > 1) return { state: { kind: "unavailable", reason } };
            await send(call);
            throw new HostCallError("outcome_unknown", "dropped", "connection_dropped");
        };
        const said = await run(client, "create", NOTE, "call-1");
        const objectId = "mem_e609cdb2b2ea179231f1b66430647244";
        expect(commits).toBe(2);
        expect(said).toStartWith("Error: ");
        expect(said).toEndWith(
            ` If an earlier delivery of this call was stored, its memory is \`${objectId}\`: read it before you send the call again.`,
        );
        const { memories } = await answer("get", { objectIds: [objectId] });
        expect(memories).toMatchObject([{ objectId, content: NOTE.content }]);
        expect(kernel.liveRows()).toHaveLength(3);
    });

    // Rejects an own note's answer that has the sentence for a lost answer in place of the one for a call that found no place.
    test("the busy answer of an own create names its id", async () => {
        const { client, transport } = route({});
        transport.call = async () => {
            throw new LaneFullError();
        };
        expect(await run(client, "create", NOTE, "call-1")).toBe(
            "Error: Memory is busy with other calls. Nothing is wrong: send this call again by itself. If an earlier delivery of this call was stored, its memory is `mem_e609cdb2b2ea179231f1b66430647244`: read it before you send the call again.",
        );
    });

    // Rejects an answer read from the text or from the argument as it came.
    test("the answer says whom the memory is kept for by what was written", async () => {
        const claims = { ...NOTE, content: "Made up: kept for the project, for every session." };
        const { answer } = route({});
        expect((await answer("create", claims)).note).toBe(FOR_ALICE);
        const shared = { ...NOTE, content: "Made up: for alice alone.", forProject: true };
        expect((await answer("create", shared, "call-2")).note).toBe(FOR_PROJECT);
    });

    // Rejects a person read ahead of the commit alone, and a name printed as the file holds it. A create that says `forProject` asks for no name at its commit, so its route can open there.
    test("the answer goes by the person whose name the commit opened the route with", async () => {
        const late = route({ person: null });
        opensWith(late.transport, ALICE, "kernel.commit");
        const shared = { ...NOTE, forProject: true };
        expect((await late.answer("create", shared)).note).toBe(FOR_PROJECT);
        expect(late.members()).toEqual(["none"]);
        const renamed = route({ person: { ...ALICE, name: "bo\nb" } });
        expect((await renamed.answer("create", NOTE)).note).toStartWith(
            "Kept for bo\\u000ab alone:",
        );
    });

    // Rejects an equal note of her own that is passed over where the look opens the route under her name, and a revise advised with no warning there. Whom such a create is kept for has the table below.
    test("a create whose look opens the route under a name is answered as that person's", async () => {
        const hers = route({ person: null, own: ["mem_a"] });
        opensWith(hers.transport, ALICE, "kernel.read");
        const said = await hers.answer("create", { category: "NAMING", content: "mem_a" });
        expect(said).toMatchObject({ outcome: "already stored", objectId: "mem_a" });
        expect(said.note).toStartWith("Kept for alice alone:");
        expect(hers.members()).toEqual([]);
        // The project's equal memory answers her create, which is told what a revise with the word gives away.
        const beside = route({ person: null });
        opensWith(beside.transport, ALICE, "kernel.read");
        const told = await beside.answer("create", { category: "NAMING", content: "mem_b" });
        expect(told.note).toEndWith(
            "revise mem_b with forProject: true. That gives the reason to every session of the project, so ask the user first.",
        );
    });

    const MOVED =
        "Error: The name of this session's route changed while the call ran, so this call wrote nothing. Send the call again.";
    /**
     * Whom a create is kept for, by the name that its route gives at the call's start, behind the look's read and behind
     * the marks: `n` for no name, `a` for alice, `b` for bob. The last column is written by hand from four rules and
     * from no code. One: the create is kept for the first person whom the route names at these three places, and for
     * the project where it names nobody (`alice`, `bob`, `project`). Two: once kept for a person it stays so, also
     * where the route loses its name. Three: where the route names another person behind that first one, nothing is
     * sent (`nothing`). Four: the commit is sent only over a route that names the person whom the create is kept for,
     * and nobody where it is the project's. With `forProject: true` every row is the project's, whatever the names.
     */
    const KEPT = [
        ["n n n", "project"],
        ["n n a", "alice"],
        ["n n b", "bob"],
        ["n a n", "alice"],
        ["n a a", "alice"],
        ["n a b", "nothing"],
        ["n b n", "bob"],
        ["n b a", "nothing"],
        ["n b b", "bob"],
        ["a n n", "alice"],
        ["a n a", "alice"],
        ["a n b", "nothing"],
        ["a a n", "alice"],
        ["a a a", "alice"],
        ["a a b", "nothing"],
        ["a b n", "nothing"],
        ["a b a", "nothing"],
        ["a b b", "nothing"],
        ["b n n", "bob"],
        ["b n a", "nothing"],
        ["b n b", "bob"],
        ["b a n", "nothing"],
        ["b a a", "nothing"],
        ["b a b", "nothing"],
        ["b b n", "bob"],
        ["b b a", "nothing"],
        ["b b b", "bob"],
    ] as const;
    const named = (letter: string | undefined): NamedPerson | undefined =>
        letter === "a" ? ALICE : letter === "b" ? { ...ALICE, name: "bob" } : undefined;
    // The name at the commit is the fourth place: each row runs with each of the three names there, and is sent where that name is the one of its last column.
    const AT_COMMIT = { n: "project", a: "alice", b: "bob" } as const;
    test.each(
        KEPT.flatMap(([names, kept]) =>
            (["n", "a", "b"] as const).flatMap((commit) => [
                [names, commit, false, kept] as const,
                [names, commit, true, "project"] as const,
            ]),
        ),
    )("a route that names %s at the start, the read and the marks, and %s at the commit, with forProject %p: %s", async (names, commit, forProject, kept) => {
        const [start, read, marks] = names.split(" ");
        const { client, kernel, transport, members } = route({ person: named(start) ?? null });
        // An equal memory that is marked stale has the look ask the marks and store.
        const content = "Made up: the table.";
        kernel.seedDecision({
            object_id: "mem_stale",
            decision_kind: "NAMING",
            summary: content,
            disposition: "stale",
        });
        const at = new Map([
            ["kernel.read", read],
            ["kernel.chain", marks],
            ["kernel.commit", commit],
        ]);
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (at.has(call.method)) transport.person = named(at.get(call.method));
            return send(call);
        };
        const args = { category: "NAMING", content, ...(forProject ? { forProject } : {}) };
        const said = await run(client, "create", args, "call-1");
        const isSent = forProject || AT_COMMIT[commit] === kept;
        expect(members()).toEqual(isSent ? [kept === "project" ? "none" : true] : []);
        const looked = ["kernel.read", "kernel.chain"];
        expect(transport.methods()).toEqual(isSent ? [...looked, "kernel.commit"] : looked);
        if (!isSent) expect(said).toBe(MOVED);
    });

    // Rejects a reader that is asked behind a whole look alone: a look that ends at its read, which failed or was cut, leaves the name that the read opened the route with unseen, and alice's note is kept for bob.
    test.each([
        (kernel: FakeKernel) => void (kernel.readTruncated = true),
        ({ surfaceStates }: FakeKernel) =>
            void surfaceStates.set("explicit_search", {
                kind: "unavailable",
                reason: "store_busy",
            }),
    ])("a create for one person whose route names another at a look that ends at its read sends nothing", async (arrange) => {
        const { client, kernel, transport, members } = route({});
        arrange(kernel);
        opensWith(transport, { ...ALICE, name: "bob" }, "kernel.read");
        expect(await run(client, "create", NOTE, "call-1")).toBe(MOVED);
        expect(members()).toEqual([]);
    });

    // Rejects a create that is stored for the project over a route which its commit opens under a name, and whose own call is refused as a used key when it is delivered again.
    test("a create whose commit opens the route under a name is sent on the next delivery as that person's, and then replays", async () => {
        const { answer, client, transport, members } = route({ person: null });
        opensWith(transport, ALICE, "kernel.commit");
        expect(await run(client, "create", NOTE, "call-1")).toBe(MOVED);
        expect(members()).toEqual([]);
        expect(await answer("create", NOTE)).toMatchObject({ outcome: "applied", note: FOR_ALICE });
        expect((await answer("create", NOTE)).outcome).toBe("already applied");
        expect(members()).toEqual([true, true]);
    });

    // Rejects marks that are taken for the rows of the read although the route was opened anew under a name while they were asked.
    test("marks that a route opened anew answers leave the create not compared", async () => {
        const { answer, transport, members } = route({ person: null });
        opensWith(transport, ALICE, "kernel.chain");
        const said = await answer("create", { category: "NAMING", content: "mem_a" });
        expect(said.outcome).toBe("applied");
        expect(said.note).toBe(FOR_ALICE + NOT_COMPARED);
        expect(members()).toEqual([true]);
    });

    // Rejects an equal note as the answer to a create of one person whose route has come to name another.
    test.each([
        "kernel.read",
        "kernel.chain",
    ])("a create for one person whose route names another at %s is answered with no equal note", async (method) => {
        const { client, transport, members, keepForAlice } = route({});
        keepForAlice("mem_b");
        opensWith(transport, { ...ALICE, name: "bob" }, method);
        for (const content of ["mem_a", "mem_b"]) {
            const said = await run(client, "create", { category: "NAMING", content }, content);
            expect(said).toBe(MOVED);
            transport.person = ALICE;
        }
        expect(members()).toEqual([]);
    });

    // Rejects a warning that goes by the route's name at the answer: her own create is told what a revise of the project's memory gives away also where the route has lost its name, and is not told of a word that such a route does not need.
    test("her own create that the project's memory answers is warned also on a route that lost its name", async () => {
        const { answer, transport } = route({});
        const send = transport.call.bind(transport);
        transport.call = async (call) => {
            if (call.method === "kernel.read") transport.person = undefined;
            return send(call);
        };
        const said = await answer("create", { category: "NAMING", content: "mem_a" });
        expect(said.outcome).toBe("already stored");
        expect(said.note).toEndWith(
            "revise mem_a. That gives the reason to every session of the project, so ask the user first.",
        );
        expect(said.note).not.toContain("forProject");
    });

    // Rejects a look that takes a row whose scope tells no reader for the project's or for her own.
    test.each([
        null,
        "project:elsewhere",
    ])("her own create beside an equal memory of the scope %p is stored for her", async (scope) => {
        const { answer, kernel, transport, members } = route({});
        kernel.scopeIds.set("mem_a", scope);
        const said = await answer("create", { category: "NAMING", content: "mem_a" });
        expect(said.outcome).toBe("applied");
        expect(said.objectId).not.toBe("mem_a");
        expect(transport.methods()).toEqual(["kernel.read", "kernel.commit"]);
        expect(members()).toEqual([true]);
    });
});
