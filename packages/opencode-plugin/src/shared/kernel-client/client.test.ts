import { describe, expect, spyOn, test } from "bun:test";
import { ConnectionFileError } from "../host-client/connection-file";
import { HostCallError } from "../host-client/errors";
import * as logger from "../logger";
import { forgetRequest, noteRequestBegun, noteRequestRead } from "../request-answers";
import {
    ConnectionIdentityChangedError,
    type DecisionSpecInput,
    type DispositionOperation,
    deriveObjectId,
    deriveOperationKey,
    deriveRequestDigest,
    isAvailable,
    KernelClient,
    type KernelClientOptions,
    type KernelRebind,
    type KernelTransport,
    type KernelTransportCall,
    kernelMemorySnapshotFrom,
    LaneFullError,
    StoreLifecycleError,
} from "./client";
import { renderToolStateText } from "./render";
import { readSearchMemorySnapshot, readStaleMarks } from "./snapshot-read";
import { stateKey } from "./state";
import {
    type DispositionEvent,
    MAX_COMMIT_OPERATIONS,
    MAX_COMMIT_TOKENS,
    MAX_READ_OBJECT_IDS,
} from "./wire";

const PROJECT = "/repo/project";
const SESSION = "session-a";

type Reply = unknown | ((call: KernelTransportCall) => unknown | Promise<unknown>);

class FakeTransport implements KernelTransport {
    calls: KernelTransportCall[] = [];
    rebinds = 0;
    rebindArgs: KernelRebind[] = [];
    fileExists = true;
    identity = "";
    private replies: Reply[] = [];
    rebindError: Error | null = null;
    onRebind: ((args: KernelRebind) => void) | null = null;

    queue(...replies: Reply[]): this {
        this.replies.push(...replies);
        return this;
    }

    connectionFileExists(): boolean {
        return this.fileExists;
    }

    connectionIdentity(): string {
        return this.identity;
    }

    async call(args: KernelTransportCall): Promise<unknown> {
        this.calls.push(args);
        const reply = this.replies.shift();
        if (reply === undefined) throw new Error(`no scripted reply for ${args.method}`);
        const value = typeof reply === "function" ? await reply(args) : reply;
        if (value instanceof Error) throw value;
        return value;
    }

    async ensureRoute(args: KernelRebind): Promise<void> {
        this.rebinds += 1;
        this.rebindArgs.push(args);
        this.onRebind?.(args);
        if (this.rebindError) throw this.rebindError;
    }

    bodies(method: string): Record<string, unknown>[] {
        return this.calls
            .filter((call) => call.method === method)
            .map((call) => call.body as Record<string, unknown>);
    }
}

function client(
    transport: FakeTransport,
    enabled = true,
    options: Partial<KernelClientOptions> = {},
): KernelClient {
    return new KernelClient({
        transport,
        enabled,
        sessionId: SESSION,
        projectRoot: PROJECT,
        ...options,
    });
}

function row(objectId: string, knownAsOf: number) {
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
        },
        visibility: "labeled",
        labeled: true,
        scope_id: "project:x",
        token: { object_id: objectId, known_as_of: knownAsOf },
        decision: { decision_kind: "memory", payload: { summary: objectId, rationale: "" } },
    };
}

function readReply(knownAsOf: number, ...objectIds: string[]) {
    return {
        state: { kind: "available" },
        known_as_of: knownAsOf,
        tip: knownAsOf,
        gated: false,
        rows: objectIds.map((id) => row(id, knownAsOf)),
    };
}

function commitReply(commitSeq: number, replayed: boolean, ...objectIds: string[]) {
    return {
        state: { kind: "available" },
        receipt: { commit_seq: commitSeq, replayed },
        known_as_of: commitSeq,
        tokens: objectIds.map((id) => ({ object_id: id, known_as_of: commitSeq })),
    };
}

/** A `mark_stale` preview on a labeled object: every served surface keeps its verdict. */
function previewReply(knownAsOf: number, objectId: string) {
    const labeled = { auto_inject: "hidden", auto_search: "hidden", explicit_search: "labeled" };
    return {
        state: { kind: "available" },
        known_as_of: knownAsOf,
        previews: [
            {
                object_id: objectId,
                event: "mark_stale",
                outcome: "deny",
                previous_disposition: "active",
                disposition: "stale",
                denied: false,
                current: labeled,
                projected: labeled,
                visibility_changes: false,
            },
        ],
    };
}

const DIVERGED = { state: { kind: "unavailable", reason: "snapshot_diverged" } };

const spec: DecisionSpecInput = {
    decision_id: "decision-1",
    object_id: "decision-object-1",
    domain_id: "memory",
    decision_kind: "memory",
    payload: { summary: "s", rationale: "r" },
    source_id: "memory-lineage",
    source_revision: 1,
};

const intent = {
    actor: "assistant",
    operationId: "session-1\u001fcall-1",
    cause: "eidnara_memory",
};

describe("KernelClient gating", () => {
    test("where memory is off, the user's list and marks go out and every other call ends at the gate", async () => {
        const transport = new FakeTransport();
        const off = client(transport, false);
        const mark = (event: DispositionEvent, more: Partial<DispositionOperation> = {}) =>
            ({ op: "disposition", object_id: "mem_a", event, ...more }) as const;
        const events = ["mark_stale", "explicit_reject", "quarantine"] as const;
        const cited = { evidence_id: "evidence-1" };
        const read = { surface: "explicit_search", objectIds: ["mem_a"] } as const;
        const gated = [
            off.read(read),
            ...[off, off.forUserList()].flatMap((asked) => [
                asked.create(spec, intent),
                asked.revise("mem_a", spec, intent),
                asked.archive("mem_a", intent),
                asked.commit({ ...intent, operations: [] }),
                asked.query({ query: "clippy", destination: "local" }),
                asked.candidates({ decisionObjectId: "mem_a" }),
                asked.chainHeads({ objectIds: ["mem_a"] }),
                asked.staleMarks({ objectIds: ["mem_a"] }),
                asked.contestMarks({ objectIds: ["mem_a"] }),
            ]),
            ...[
                [mark("mark_disputed", cited)],
                [mark("contradict", cited)],
                ...events.map((event) => [mark(event, { approval_object_id: "approval-1" })]),
                Array(1) as DispositionOperation[],
                [mark("mark_stale"), mark("mark_disputed", cited)],
                [mark("mark_disputed", cited), mark("mark_stale")],
            ].flatMap((operations) => [
                off.commit({ ...intent, operations }),
                off.previewDispositions({ ...intent, operations }),
            ]),
            off.commit({
                ...intent,
                operations: [mark("mark_stale"), { op: "insert_decision", spec }],
            }),
        ];
        for (const { state } of await Promise.all(gated)) {
            expect(state).toEqual({ kind: "disabled" });
        }
        expect(off.connectionIdentity()).toBeUndefined();
        expect(transport.calls).toEqual([]);

        for (const event of events) {
            const operations = [mark(event, { approval_object_id: null as never })];
            transport.queue(previewReply(4, "mem_a"), commitReply(5, false, "mem_a"));
            await off.previewDispositions({ ...intent, operations });
            const { state } = await off.commit({ ...intent, operations });
            expect(state).toEqual({ kind: "available" });
        }
        // A mark replaces no memory, so its commit reads no target ahead of it, also with no token held.
        expect(transport.calls.map(({ method }) => method)).toEqual(Array(6).fill("kernel.commit"));
        expect(
            transport.bodies("kernel.commit").map(({ preview, tokens, operations }) => ({
                preview,
                tokens,
                event: (operations as DispositionOperation[])[0]?.event,
            })),
        ).toEqual(
            events.flatMap((event) => [
                { preview: true, tokens: [], event },
                { preview: undefined, tokens: [], event },
            ]),
        );

        transport.queue(...[1, 2, 3].map(() => readReply(4, "mem_a")));
        expect((await off.forUserList().read(read)).state).toEqual({ kind: "available" });
        const on = client(transport);
        await on.forUserList().read(read);
        await on.read(read);
        expect(transport.bodies("kernel.read").map((body) => body.user_list)).toEqual([
            true,
            undefined,
            undefined,
        ]);
        expect([off.tokens.get(PROJECT, "mem_a"), on.tokens.size(PROJECT)]).toEqual([undefined, 1]);
    });

    test("a batch with a hole in it is refused by the daemon's word, and not by a throw", async () => {
        const refusal = new HostCallError("terminal", "invalid type: null", "invalid_params");
        const transport = new FakeTransport().queue(refusal, refusal, refusal);
        const on = client(transport);
        const batch = { ...intent, operations: Array(1) as DispositionOperation[] };
        for (const { state } of [
            await on.previewDispositions(batch),
            await on.commit(batch),
            await on.commit({ ...batch, tokens: [] }),
        ]) {
            expect(state).toEqual({ kind: "invalid", reason: "invalid_input" });
        }
    });

    test("the client of the user's list keeps what its client was made with", async () => {
        const transport = new FakeTransport().queue(readReply(4, "mem_a"));
        const options: KernelClientOptions = {
            transport,
            enabled: false,
            sessionId: SESSION,
            projectRoot: PROJECT,
        };
        const off = new KernelClient(options);
        Object.assign(options, {
            transport: new FakeTransport(),
            enabled: true,
            sessionId: "another",
            projectRoot: "/repo/another",
            userList: true,
        });
        const read = { surface: "explicit_search" } as const;
        expect((await off.read(read)).state).toEqual({ kind: "disabled" });
        const asked = off.forUserList();
        expect(asked.tokens).toBe(off.tokens);
        expect((await asked.read(read)).state).toEqual({ kind: "available" });
        expect(transport.bodies("kernel.read")).toEqual([
            expect.objectContaining({
                session_id: SESSION,
                project_root: PROJECT,
                user_list: true,
            }),
        ]);
    });

    test("disabled returns before any transport work", async () => {
        const transport = new FakeTransport();
        transport.fileExists = false;
        const result = await client(transport, false).read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "disabled" });
        expect(transport.calls).toHaveLength(0);
    });

    test("a missing connection file is daemon_absent with no route opened", async () => {
        const transport = new FakeTransport();
        transport.fileExists = false;
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        expect(transport.calls).toHaveLength(0);
        expect(transport.rebinds).toBe(0);
    });

    test("an already-aborted signal is cancelled with no transport call", async () => {
        const transport = new FakeTransport();
        const controller = new AbortController();
        controller.abort();
        const result = await client(transport).read({
            surface: "auto_inject",
            signal: controller.signal,
        });
        expect(result.state).toEqual({ kind: "cancelled" });
        expect(transport.calls).toHaveLength(0);
    });

    test("a signal aborted mid-call is cancelled", async () => {
        const transport = new FakeTransport();
        const controller = new AbortController();
        transport.queue(() => {
            controller.abort();
            throw new Error("module transport call aborted");
        });
        const result = await client(transport).read({
            surface: "auto_inject",
            signal: controller.signal,
        });
        expect(result.state).toEqual({ kind: "cancelled" });
        expect(transport.calls).toHaveLength(1);
    });

    test("an outcome_unknown racing an abort keeps its classification instead of cancelled", async () => {
        const transport = new FakeTransport();
        const controller = new AbortController();
        transport.queue(() => {
            controller.abort();
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        });
        // The commit was sent and may have been applied; reporting a plain cancellation would invite a retry under a fresh identity and a duplicate commit.
        const result = await client(transport).create(spec, {
            ...intent,
            signal: controller.signal,
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
        expect(transport.bodies("kernel.commit")).toHaveLength(1);
    });

    test("a write that the host ended as cancelled may have been applied, and is not sent again", async () => {
        const ended = () => new HostCallError("terminal", "request cancelled", "cancelled");
        for (const isCallers of [true, false]) {
            const transport = new FakeTransport();
            const controller = new AbortController();
            transport.queue(() => {
                if (isCallers) controller.abort();
                throw ended();
            });
            const result = await client(transport).create(spec, {
                ...intent,
                signal: controller.signal,
            });
            expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
            expect(transport.bodies("kernel.commit")).toHaveLength(1);
        }
        // A read leaves nothing that anybody could be in doubt of.
        const read = await client(new FakeTransport().queue(ended())).read({
            surface: "auto_inject",
        });
        expect(read.state).toEqual({ kind: "invalid", reason: "internal" });
    });
});

describe("KernelClient transport mapping", () => {
    test("not_sent, ECONNREFUSED, a closed socket, and an expired connection-file read are daemon_absent", async () => {
        const refused = Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
        const closed = Object.assign(new Error("closed"), { name: "SocketClosedError" });
        for (const error of [
            new HostCallError("not_sent", "never wrote"),
            refused,
            closed,
            new ConnectionFileError("stage expired", "deadline_expired"),
        ]) {
            const transport = new FakeTransport().queue(error);
            const result = await client(transport).read({ surface: "auto_inject" });
            expect(result.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
            expect(transport.calls).toHaveLength(1);
        }
    });

    test("outcome_unknown on a read reissues once and serves the retried response", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline", "request_deadline"),
            readReply(1),
        );
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(isAvailable(result)).toBe(true);
        expect(transport.calls).toHaveLength(2);
    });

    test("outcome_unknown on a lookup of newest versions reissues once, under the session and the project of the client", async () => {
        const chains = [{ state: "resolved", head_id: "mem_b", head_live: true }];
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline", "request_deadline"),
            { state: { kind: "available" }, chains },
        );
        const result = await client(transport).chainHeads({ objectIds: ["mem_a"] });
        expect(isAvailable(result) && [...result.heads]).toEqual([["mem_a", "mem_b"]]);
        const sent = {
            method: "kernel.chain",
            session_id: SESSION,
            project_root: PROJECT,
            ids: ["mem_a"],
        };
        expect(transport.calls.map(({ body }) => body)).toEqual([sent, sent]);
        // The 2 s that `staleMarks` waits at most are its own: a door's answer rests on this one.
        expect(transport.calls[0]?.timeoutMs).toBeGreaterThan(2_000);
    });

    test("a second outcome_unknown on the same read is daemon_absent", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline"),
            new HostCallError("outcome_unknown", "deadline"),
        );
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        expect(transport.calls).toHaveLength(2);
    });

    test("outcome_unknown on a write is reissued once with identical bytes", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline", "request_deadline"),
            commitReply(5, true, "decision-object-1"),
        );
        const result = await client(transport).create(spec, intent);
        expect(isAvailable(result)).toBe(true);
        if (!isAvailable(result)) throw new Error("unreachable");
        expect(result.receipt.replayed).toBe(true);
        const bodies = transport.bodies("kernel.commit");
        expect(bodies).toHaveLength(2);
        expect(JSON.stringify(bodies[0])).toBe(JSON.stringify(bodies[1]));
    });

    test("each send of a write and of a preview says what its step answers as the client was made, or what its tool set", async () => {
        noteRequestBegun(SESSION, true);
        noteRequestRead(SESSION, [{ role: "toolResult", toolName: "vault" }], () => "m1");
        const answers = { results: ["m1"], tools: ["vault"], sessions: [] };
        const set = { results: [], tools: [], sessions: ["child"] };
        // The user has stopped the turn, and the next request is under way as the answer is lost.
        const lost = () => {
            forgetRequest(SESSION);
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        try {
            const written = new FakeTransport().queue(lost, commitReply(5, true, "mem_a"));
            await client(written).create(spec, intent);
            const previewed = new FakeTransport().queue(lost, {
                state: { kind: "available" },
                previews: [],
            });
            const mark = { op: "disposition", object_id: "mem_a", event: "mark_stale" } as const;
            const previewing = client(previewed);
            previewing.answers = set;
            await previewing.previewDispositions({ ...intent, operations: [mark] });
            for (const [transport, named] of [
                [written, answers],
                [previewed, set],
            ] as const) {
                const bodies = transport.bodies("kernel.commit");
                expect(bodies.map((body) => body.answers)).toEqual([named, named]);
            }
        } finally {
            forgetRequest(SESSION);
        }
        const bare = new FakeTransport().queue(commitReply(6, false, "mem_b"));
        await client(bare).create(spec, intent);
        expect(JSON.stringify(bare.bodies("kernel.commit"))).not.toContain("answers");
    });

    test("a refusal ahead of the receipt or a used key settles a first send and leaves a reissued write outcome_unknown", async () => {
        // A route whose memory is off, or whose window holds a transient result, refuses ahead of the receipt lookup, so a refusal behind an ambiguous send says nothing of that send.
        const refused = { state: { kind: "invalid", reason: "admission_policy" } };
        const withheld = {
            state: { kind: "invalid", reason: "unsupported_retention", path: "memory_write" },
        };
        // A used key behind a reissue can be that of the first send, applied and its memory erased since.
        const used = { state: { kind: "invalid", reason: "operation_key_reused" } };
        // A `not_found` comes from inside the commit's transaction, behind the receipt lookup, so behind a reissue it
        // still settles the write. A busy store and a conflict behind a reissue are returned as they came, as before.
        const missing = { state: { kind: "invalid", reason: "not_found" } };
        const busy = { state: { kind: "unavailable", reason: "store_busy" } };
        const advanced = { state: { kind: "conflict", reason: "known_as_of_advanced" } };
        const lost = () => new HostCallError("outcome_unknown", "dropped", "connection_dropped");
        const unbound = new HostCallError("terminal", "no binding", "route_unbound");
        const unknown = { kind: "unavailable", reason: "outcome_unknown" };
        for (const [replies, state] of [
            [[refused], refused.state],
            [[withheld], withheld.state],
            [[lost(), withheld], unknown],
            [[unbound, refused], refused.state],
            [[lost(), refused], unknown],
            [[used], used.state],
            [[lost(), used], unknown],
            [[lost(), unbound, refused], unknown],
            [[lost(), missing], missing.state],
            [[lost(), busy], busy.state],
            [[lost(), advanced], advanced.state],
        ] as const) {
            const transport = new FakeTransport().queue(...replies);
            const result = await client(transport).create(spec, intent);
            expect(result.state).toEqual(state as typeof result.state);
            expect(transport.bodies("kernel.commit")).toHaveLength(replies.length);
        }
    });

    test("an already-expired deadline is deadline_passed before any transport call, and cancelled where the caller aborted", async () => {
        const transport = new FakeTransport().queue(commitReply(5, false, "decision-object-1"));
        const late = { ...intent, deadlineMs: 0 };
        const result = await client(transport).create(spec, late);
        expect(result.state).toEqual({ kind: "unavailable", reason: "deadline_passed" });
        const signal = AbortSignal.abort();
        const aborted = await client(transport).create(spec, { ...late, signal });
        expect(aborted.state).toEqual({ kind: "cancelled" });
        expect(transport.calls).toHaveLength(0);
    });

    test("a call whose time ends with it says whether a write may stand, and keeps an abort and an answer as they are", async () => {
        const unavailable = (reason: string) => ({ kind: "unavailable", reason });
        const invalid = (reason: string) => ({ kind: "invalid", reason });
        const passed = unavailable("deadline_passed");
        const sent = () => new HostCallError("outcome_unknown", "deadline", "request_deadline");
        const unsent = () => new HostCallError("not_sent", "deadline", "deadline_expired");
        const terminal = (code: string) => () => new HostCallError("terminal", "no", code);
        const silent = () =>
            Object.assign(new Error("refused"), { code: "startup_timeout", state: "running" });
        const cancelled = { kind: "cancelled" };
        const waited = () => Object.assign(new Error("late"), { code: "ETIMEDOUT" });
        const refused = () => Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
        const closed = () => Object.assign(new Error("closed"), { code: "session_closed" });
        const ended = () => new HostCallError("not_sent", "ended", "session_closed");
        for (const [name, error, isAborted, read, write] of [
            ["sent", sent, false, passed, unavailable("outcome_unknown")],
            ["sent, aborted", sent, true, cancelled, unavailable("outcome_unknown")],
            ["unsent", unsent, false, passed, passed],
            ["unsent, aborted", unsent, true, cancelled, cancelled],
            // The daemon's answers and the word of the start read as with time left.
            [
                "input",
                terminal("invalid_params"),
                false,
                ...Array(2).fill(invalid("invalid_input")),
            ],
            ["fault", terminal("bad_request"), false, ...Array(2).fill(invalid("internal"))],
            [
                "store",
                () => new StoreLifecycleError("store_unavailable"),
                false,
                ...Array(2).fill(unavailable("store_unavailable")),
            ],
            ["silent start", silent, false, ...Array(2).fill(unavailable("daemon_silent"))],
            ["silent start, aborted", silent, true, cancelled, cancelled],
            // The lane turns a call away that has less than 25 ms left, and the transport's timer can end a wait early.
            ["waited", waited, false, passed, passed],
            ["refused", refused, false, passed, passed],
            // The transport says that its session closed in the place of the host's answer, which may have been to a sent write.
            ["closed", closed, false, passed, unavailable("outcome_unknown")],
            // An abort ahead of the send can meet the closed session too.
            ["closed, aborted", closed, true, cancelled, cancelled],
            // The end of the plugin's instance has the same code, and says that nothing was sent.
            ["ended", ended, false, passed, passed],
            // An unbound route ran nothing, and the time for a second send is over.
            ["route", terminal("route_unbound"), false, passed, passed],
        ] as [string, () => Error, boolean, object, object][]) {
            for (const [kind, state] of [
                ["read", read],
                ["write", write],
            ] as const) {
                let now = 0;
                const controller = new AbortController();
                const transport = new FakeTransport().queue(() => {
                    now = error === waited ? 4_975 : 5_000;
                    if (isAborted) controller.abort();
                    return error();
                });
                const kernel = client(transport, true, { clock: () => now });
                const options = { signal: controller.signal, deadlineMs: 5_000 };
                const result =
                    kind === "read"
                        ? await kernel.read({ surface: "auto_inject", ...options })
                        : await kernel.create(spec, { ...intent, ...options });
                expect<unknown>([name, kind, result.state]).toEqual([name, kind, state]);
                expect([transport.calls.length, transport.rebinds]).toEqual([1, 0]);
            }
        }
    });

    test("a wait that timed out with the call's own time left, or another failure in its last moment, is daemon_absent", async () => {
        for (const [code, deadlineMs] of [
            ["ETIMEDOUT", 26],
            ["ECONNREFUSED", 1],
        ] as const) {
            const error = Object.assign(new Error("connect"), { code });
            const kernel = client(new FakeTransport().queue(error), true, { clock: () => 0 });
            const { state } = await kernel.create(spec, { ...intent, deadlineMs });
            expect<unknown>([code, state]).toEqual([
                code,
                { kind: "unavailable", reason: "daemon_absent" },
            ]);
        }
    });

    test("a receipt that comes as the time ends is the answer", async () => {
        let now = 0;
        const transport = new FakeTransport().queue(() => {
            now = 5_000;
            return commitReply(5, false, "decision-object-1");
        });
        const kernel = client(transport, true, { clock: () => now });
        const result = await kernel.create(spec, { ...intent, deadlineMs: 5_000 });
        expect(result).toMatchObject({
            state: { kind: "available" },
            receipt: { commit_seq: 5 },
            tokens: [{ object_id: "decision-object-1" }],
        });
        expect(transport.calls).toHaveLength(1);
    });

    test("a code that cannot be read hides neither an abort nor the start's refusal in the pause", async () => {
        const controller = new AbortController();
        const unreadable = (behind?: object) =>
            Object.defineProperty(Object.assign(new Error("odd"), { behind }), "code", {
                get: () => {
                    throw new Error("unreadable");
                },
            });
        const refusal = { code: "incompatible_daemon", state: "running" };
        const paused = client(new FakeTransport().queue(unreadable(refusal)));
        const refused = await paused.read({ surface: "auto_inject" });
        expect(refused.state).toEqual({ kind: "unavailable", reason: "daemon_unconfirmed" });
        const transport = new FakeTransport().queue(() => {
            controller.abort();
            return unreadable();
        });
        const { signal } = controller;
        const result = await client(transport).read({ surface: "auto_inject", signal });
        expect(result.state).toEqual({ kind: "cancelled" });
    });

    test("a write that may have been sent stays outcome_unknown where the time ends ahead of its second send", async () => {
        for (const second of [
            new HostCallError("not_sent", "deadline", "deadline_expired"),
            new HostCallError("terminal", "no binding", "route_unbound"),
            Object.assign(new Error("late"), { code: "ETIMEDOUT" }),
        ]) {
            let now = 0;
            const transport = new FakeTransport().queue(
                new HostCallError("outcome_unknown", "dropped", "connection_dropped"),
                () => {
                    now = 5_000;
                    return second;
                },
            );
            const kernel = client(transport, true, { clock: () => now });
            const result = await kernel.create(spec, { ...intent, deadlineMs: 5_000 });
            expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
            expect(transport.calls).toHaveLength(2);
        }
    });

    test("a negative or non-finite deadlineMs is invalid_input, never a thrown RangeError", async () => {
        for (const deadlineMs of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
            const transport = new FakeTransport().queue(readReply(1), commitReply(2, false));
            const read = await client(transport).read({ surface: "auto_inject", deadlineMs });
            expect(read.state).toEqual({ kind: "invalid", reason: "invalid_input" });
            const commit = await client(transport).create(spec, { ...intent, deadlineMs });
            expect(commit.state).toEqual({ kind: "invalid", reason: "invalid_input" });
            expect(transport.calls).toHaveLength(0);
        }
    });

    test("an invalid defaultDeadlineMs surfaces as invalid_input on the call that would use it", async () => {
        const transport = new FakeTransport().queue(readReply(1), readReply(1));
        const c = client(transport, true, { defaultDeadlineMs: -5 });
        const defaulted = await c.read({ surface: "auto_inject" });
        expect(defaulted.state).toEqual({ kind: "invalid", reason: "invalid_input" });
        const explicit = await c.read({ surface: "auto_inject", deadlineMs: 1_000 });
        expect(isAvailable(explicit)).toBe(true);
        expect(transport.calls).toHaveLength(1);
    });

    test("an envelope over the daemon's operation limit is refused before any read or commit", async () => {
        const transport = new FakeTransport();
        const targets = Array.from({ length: MAX_COMMIT_OPERATIONS + 1 }, (_, i) => `t${i}`);
        const result = await client(transport).merge(targets, spec, intent);
        expect(result.state).toEqual({ kind: "invalid", reason: "invalid_input" });
        expect(transport.calls).toHaveLength(0);
    });

    test("an envelope at the operation limit is sent", async () => {
        const targets = Array.from({ length: MAX_COMMIT_OPERATIONS }, (_, i) => `t${i}`);
        const reads: unknown[] = [];
        for (let start = 0; start < targets.length; start += MAX_READ_OBJECT_IDS) {
            reads.push(readReply(3, ...targets.slice(start, start + MAX_READ_OBJECT_IDS)));
        }
        const transport = new FakeTransport().queue(
            ...reads,
            commitReply(4, false, ...targets, spec.object_id),
        );
        const result = await client(transport).merge(targets, spec, intent);
        expect(isAvailable(result)).toBe(true);
        expect(transport.bodies("kernel.commit")[0]?.operations).toHaveLength(
            MAX_COMMIT_OPERATIONS,
        );
    });

    test("caller-supplied tokens over the daemon's token limit are refused before any commit", async () => {
        const transport = new FakeTransport();
        const tokens = Array.from({ length: MAX_COMMIT_TOKENS + 1 }, (_, i) => ({
            object_id: `t${i}`,
            known_as_of: 1,
        }));
        const result = await client(transport).commit({
            ...intent,
            operations: [{ op: "insert_decision", spec }],
            tokens,
        });
        expect(result.state).toEqual({ kind: "invalid", reason: "invalid_input" });
        expect(transport.calls).toHaveLength(0);
    });

    test("a second outcome_unknown on the same write stays ambiguous", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline"),
            new HostCallError("outcome_unknown", "deadline"),
        );
        const result = await client(transport).create(spec, intent);
        // Both attempts were sent and either may have committed; daemon_absent would read as a definitive failure and invite a fresh-identity retry.
        expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
        expect(transport.bodies("kernel.commit")).toHaveLength(2);
    });

    test("a write reissue that is never sent keeps the first attempt's ambiguity", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline"),
            new HostCallError("not_sent", "connection retired"),
        );
        const result = await client(transport).create(spec, intent);
        // `not_sent` proves only that the reissue never left; the first attempt may still have committed.
        expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
        expect(transport.bodies("kernel.commit")).toHaveLength(2);
    });

    test("an undecodable commit response stays ambiguous instead of a definitive error", async () => {
        const transport = new FakeTransport().queue({ garbage: true });
        const result = await client(transport).create(spec, intent);
        // The transport delivered a response, so the commit may have applied; only its receipt was lost to the malformed payload.
        expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
    });

    test("route_unbound rebinds once, then retries once, then is daemon_absent", async () => {
        const unbound = () => new HostCallError("terminal", "no binding", "route_unbound");
        const recovered = new FakeTransport().queue(unbound(), readReply(1));
        const ok = await client(recovered).read({ surface: "auto_inject" });
        expect(ok.state).toEqual({ kind: "available" });
        expect(recovered.rebinds).toBe(1);
        expect(recovered.calls).toHaveLength(2);

        const stuck = new FakeTransport().queue(unbound(), unbound());
        const absent = await client(stuck).read({ surface: "auto_inject" });
        expect(absent.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        expect(stuck.rebinds).toBe(1);
        expect(stuck.calls).toHaveLength(2);
    });

    test("the rebind carries the caller's signal and the budget left on the deadline", async () => {
        let now = 0;
        const controller = new AbortController();
        const transport = new FakeTransport().queue(() => {
            now += 2_500;
            return new HostCallError("terminal", "no binding", "route_unbound");
        }, readReply(1));
        const result = await client(transport, true, { clock: () => now }).read({
            surface: "auto_inject",
            signal: controller.signal,
            deadlineMs: 10_000,
        });
        expect(isAvailable(result)).toBe(true);
        expect(transport.rebindArgs).toEqual([
            {
                sessionId: SESSION,
                projectRoot: PROJECT,
                signal: controller.signal,
                timeoutMs: 7_500,
            },
        ]);
    });

    test("a rebind that fails once the deadline has passed is deadline_passed, not daemon_absent", async () => {
        let now = 0;
        const transport = new FakeTransport().queue(
            new HostCallError("terminal", "no binding", "route_unbound"),
        );
        transport.onRebind = () => {
            now += 10_000;
        };
        transport.rebindError = new Error("rebind deadline expired");
        const result = await client(transport, true, { clock: () => now }).read({
            surface: "auto_inject",
            deadlineMs: 5_000,
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "deadline_passed" });
        expect(transport.calls).toHaveLength(1);
    });

    test("a rebind that fails after the caller aborts is cancelled", async () => {
        const controller = new AbortController();
        const transport = new FakeTransport().queue(
            new HostCallError("terminal", "no binding", "route_unbound"),
        );
        transport.onRebind = () => controller.abort();
        transport.rebindError = new Error("rebind aborted");
        const result = await client(transport).read({
            surface: "auto_inject",
            signal: controller.signal,
        });
        expect(result.state).toEqual({ kind: "cancelled" });
        expect(transport.calls).toHaveLength(1);
    });

    test("a rebind interrupted after a reissued write stays outcome_unknown", async () => {
        // The first attempt was sent and may have committed; the interrupted rebind cannot resolve that, and a plain cancellation would invite a retry under a fresh identity.
        const controller = new AbortController();
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "deadline", "request_deadline"),
            new HostCallError("terminal", "no binding", "route_unbound"),
        );
        transport.onRebind = () => controller.abort();
        transport.rebindError = new Error("rebind aborted");
        const result = await client(transport).create(spec, {
            ...intent,
            signal: controller.signal,
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
        expect(transport.bodies("kernel.commit")).toHaveLength(2);
    });

    test("a refused start is daemon_unconfirmed for a write, and outcome_unknown behind one that was sent", async () => {
        const refused = () =>
            Object.assign(new Error("refused"), { code: "incompatible_daemon", state: "running" });
        const write = (transport: FakeTransport) => client(transport).create(spec, intent);
        const first = await write(new FakeTransport().queue(refused()));
        expect(first.state).toEqual({ kind: "unavailable", reason: "daemon_unconfirmed" });
        const sent = new HostCallError("outcome_unknown", "deadline", "request_deadline");
        const second = await write(new FakeTransport().queue(sent, refused()));
        expect(second.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
    });

    test("a start is told by its code and state, on the call that asked and in the pause behind it", async () => {
        const refusal = (code: string, state?: string) =>
            Object.assign(new Error("refused"), { code }, state === undefined ? {} : { state });
        const pause = (behind?: Error) =>
            Object.assign(new Error("daemon connection backoff active"), {
                code: "EIDNARA_HOST_CONNECTION_BACKOFF",
                behind,
            });
        const internal = { kind: "invalid", reason: "internal" };
        const unavailable = (reason: string) => ({ kind: "unavailable", reason });
        for (const [code, state, asked, paused] of [
            ["startup_timeout", "running", unavailable("daemon_silent"), "daemon_silent"],
            ["startup_timeout", "stopped", internal, "daemon_absent"],
            ["startup_timeout", undefined, internal, "daemon_absent"],
            ["startup_timeout", "wedged", internal, "daemon_absent"],
            ["authentication_failed", "running", internal, "daemon_absent"],
            ["incompatible_daemon", "stopped", internal, "daemon_absent"],
            ["native_payload_invalid", undefined, internal, "daemon_absent"],
        ] as const) {
            for (const [error, said] of [
                [refusal(code, state), asked],
                [pause(refusal(code, state)), unavailable(paused)],
            ] as const) {
                const read = client(new FakeTransport().queue(error)).read({
                    surface: "auto_inject",
                });
                const write = client(new FakeTransport().queue(error)).create(spec, intent);
                const states = [(await read).state, (await write).state];
                expect<unknown>([code, state, states]).toEqual([code, state, [said, said]]);
            }
        }
        const bare = await client(new FakeTransport().queue(pause())).create(spec, intent);
        expect(bare.state).toEqual({ kind: "unavailable", reason: "daemon_absent" });
        const sent = new HostCallError("outcome_unknown", "deadline", "request_deadline");
        const answers = new FakeTransport().queue(sent, refusal("startup_timeout", "running"));
        const second = await client(answers).create(spec, intent);
        expect(second.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
    });

    test("a daemon of another build that was met with no state is daemon_unconfirmed, and its text names no command", async () => {
        const refused = Object.assign(new Error("no route"), { code: "incompatible_daemon" });
        const pause = Object.assign(new Error("daemon connection backoff active"), {
            code: "EIDNARA_HOST_CONNECTION_BACKOFF",
            behind: refused,
        });
        for (const error of [refused, pause]) {
            const read = client(new FakeTransport().queue(error)).read({ surface: "auto_inject" });
            const write = client(new FakeTransport().queue(error)).create(spec, intent);
            for (const { state } of [await read, await write]) {
                expect(stateKey(state)).toBe("unavailable:daemon_unconfirmed");
                expect(renderToolStateText(state)).toBe(
                    "The daemon that runs is not confirmed as this install's. It can be from before an upgrade.",
                );
            }
        }
    });

    test("a full lane is outcome_unknown for a write behind one that was sent, and lane_full for a read", async () => {
        const answers = () =>
            new FakeTransport().queue(
                new HostCallError("outcome_unknown", "deadline", "request_deadline"),
                new LaneFullError(),
            );
        const write = await client(answers()).create(spec, intent);
        expect(write.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
        const read = await client(answers()).read({ surface: "auto_inject" });
        expect(read.state).toEqual({ kind: "unavailable", reason: "lane_full" });
    });

    test("a full lane is answered at once, and the same call sent again is answered", async () => {
        for (const [call, reply] of [
            [(kernel: KernelClient) => kernel.read({ surface: "auto_inject" }), readReply(3)],
            [(kernel: KernelClient) => kernel.create(spec, intent), commitReply(4, false)],
        ] as const) {
            const transport = new FakeTransport().queue(new LaneFullError(), reply);
            const kernel = client(transport);
            const refused = await call(kernel);
            expect([refused.state, transport.calls.length]).toEqual([
                { kind: "unavailable", reason: "lane_full" },
                1,
            ]);
            expect([isAvailable(await call(kernel)), transport.calls.length]).toEqual([true, 2]);
        }
    });

    test("an error whose members cannot be read is invalid(internal)", async () => {
        for (const name of ["behind", "state"]) {
            const error = Object.defineProperty(new Error("odd"), name, {
                get: () => {
                    throw new Error("unreadable");
                },
            });
            const result = await client(new FakeTransport().queue(error)).read({
                surface: "auto_inject",
            });
            expect([name, result.state]).toEqual([name, { kind: "invalid", reason: "internal" }]);
        }
    });

    test("other terminal codes, foreign errors, and terminal connection-file faults are invalid(internal), not daemon_absent", async () => {
        // host-client treats every connection-file code but `deadline_expired` as terminal; a foreign-owned or insecure file is a misconfiguration, not a daemon that is not running.
        for (const error of [
            new HostCallError("terminal", "bad", "bad_request"),
            new HostCallError("terminal", "bad", "session_mismatch"),
            new TypeError("boom"),
            new ConnectionFileError("bad file", "foreign_owner"),
            new ConnectionFileError("bad file", "insecure_permissions"),
            new ConnectionFileError("bad file", "invalid_key"),
        ]) {
            const transport = new FakeTransport().queue(error);
            const result = await client(transport).read({ surface: "auto_inject" });
            expect(result.state).toEqual({ kind: "invalid", reason: "internal" });
        }
    });

    test("the log line of an internal fault shows the daemon's answer with its secrets masked", async () => {
        const made = ["made", "up", "value"].join("-");
        const assignment = ["password", "=", made].join("");
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation(() => {});
        try {
            const transport = new FakeTransport().queue(
                new HostCallError("terminal", `refused, ${assignment}`, "bad_request"),
            );
            await client(transport).read({ surface: "auto_inject" });
            expect(warn.mock.calls.length).toBe(1);
            const [session, line] = warn.mock.calls[0];
            expect(session).toBe(SESSION);
            expect(line).toContain("(terminal/bad_request): refused, ");
            expect(line).not.toContain(made);
        } finally {
            warn.mockRestore();
        }
    });

    test("a store lifecycle error from the transport is the same-named unavailable state", async () => {
        for (const reason of ["store_starting", "store_unavailable"] as const) {
            const transport = new FakeTransport().queue(new StoreLifecycleError(reason));
            const result = await client(transport).read({ surface: "auto_inject" });
            expect(result.state).toEqual({ kind: "unavailable", reason });
            expect(transport.calls).toHaveLength(1);
        }
    });

    test("every attempt of one request carries the connection identity captured before the first send", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "dropped", "connection_dropped"),
            new HostCallError("terminal", "no binding", "route_unbound"),
            readReply(1),
        );
        transport.identity = "gen-3";
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "available" });
        expect(transport.calls.map((call) => call.connectionIdentity)).toEqual([
            "gen-3",
            "gen-3",
            "gen-3",
        ]);
    });

    test("a connection identity refusal is snapshot_diverged: tokens drop and the caller's retry rebuilds against the new daemon", async () => {
        const transport = new FakeTransport().queue(
            readReply(5, "mem_a"),
            new ConnectionIdentityChangedError(),
            readReply(2, "mem_a"),
            commitReply(3, false, "mem_a"),
        );
        const kernel = client(transport);
        await kernel.read({ surface: "auto_inject" });
        expect(kernel.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 5 });

        const result = await kernel.revise("mem_a", spec, intent);
        expect(result.state).toEqual({ kind: "available" });
        const commits = transport.bodies("kernel.commit");
        // The first commit carried the stale token and was refused before any send; the retry read first and rebuilt.
        expect(commits).toHaveLength(2);
        expect(commits[0]?.tokens).toEqual([{ object_id: "mem_a", known_as_of: 5 }]);
        expect(commits[1]?.tokens).toEqual([{ object_id: "mem_a", known_as_of: 2 }]);
        expect(kernel.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 3 });
    });

    test("a row carries the mark of one principal's record as the caller gave it, and none where it gave none", async () => {
        const reply = commitReply(3, false, "mem_a");
        const transport = new FakeTransport().queue(readReply(2, "mem_a"), reply, reply, reply);
        const kernel = client(transport);
        await kernel.read({ surface: "auto_inject" });
        const marked: DecisionSpecInput = { ...spec, principal_only: true };
        await kernel.create(marked, intent);
        await kernel.revise("mem_a", marked, intent);
        await kernel.create(spec, intent);
        const sent = transport.bodies("kernel.commit").map((body) => body.operations);
        expect(sent).toMatchObject([[{ spec: marked }], [{ spec: marked }], [{ spec }]]);
        expect(JSON.stringify(sent[2])).not.toContain("principal_only");
    });

    test("a read whose row says that it is hidden or secret gives no token of any of its rows", async () => {
        const hidden = { ...row("mem_b", 5), visibility: "hidden", labeled: false };
        const { object, ...rest } = row("mem_b", 5);
        const secret = { ...rest, object: { ...object, sensitivity: "secret" } };
        for (const contradictory of [undefined, hidden, secret]) {
            const reply = readReply(5, "mem_a");
            if (contradictory) reply.rows.push(contradictory);
            const kernel = client(new FakeTransport().queue(reply));
            const { state } = await kernel.read({ surface: "explicit_search" });
            expect(state.kind).toBe(contradictory ? "invalid" : "available");
            const token = kernel.tokens.get(PROJECT, "mem_a");
            expect(token?.known_as_of).toBe(contradictory ? undefined : 5);
        }
    });

    test("a connection identity refusal after a reissued write stays outcome_unknown", async () => {
        const transport = new FakeTransport().queue(
            new HostCallError("outcome_unknown", "dropped", "connection_dropped"),
            new ConnectionIdentityChangedError(),
        );
        const operations = [{ op: "insert_decision" as const, spec }];
        const expectedPerson = { name: "alice" };
        const sending = client(transport).commit({ ...intent, operations, expectedPerson });
        // As with the operations, what the caller makes of it behind the call has no effect.
        expectedPerson.name = "bob";
        const result = await sending;
        expect(result.state).toEqual({ kind: "unavailable", reason: "outcome_unknown" });
        // The second send is held to the name of the first.
        const expected = transport.calls.map((call) => call.expectedPerson);
        expect(expected).toEqual([{ name: "alice" }, { name: "alice" }]);
    });

    test("a connection identity refusal that races a cancellation still drops the stale tokens", async () => {
        const controller = new AbortController();
        const transport = new FakeTransport().queue(readReply(5, "mem_a"), () => {
            controller.abort();
            return new ConnectionIdentityChangedError();
        });
        const kernel = client(transport);
        await kernel.read({ surface: "auto_inject" });
        expect(kernel.tokens.get(PROJECT, "mem_a")).toBeDefined();

        const result = await kernel.read({ surface: "auto_inject", signal: controller.signal });
        expect(result.state).toEqual({ kind: "cancelled" });
        expect(kernel.tokens.get(PROJECT, "mem_a")).toBeUndefined();
    });

    test("tokens cached under one connection identity are not collected into a body once the transport reports another", async () => {
        const transport = new FakeTransport().queue(
            readReply(5, "mem_a"),
            readReply(2, "mem_a"),
            commitReply(3, false, "mem_a"),
        );
        transport.identity = "daemon-a";
        const kernel = client(transport);
        await kernel.read({ surface: "auto_inject" });
        expect(kernel.tokens.get(PROJECT, "mem_a")).toEqual({ object_id: "mem_a", known_as_of: 5 });

        // The daemon behind the transport changes before the next mutation; nothing in flight observes it.
        transport.identity = "daemon-b";
        const result = await kernel.revise("mem_a", spec, intent);
        expect(result.state).toEqual({ kind: "available" });
        // The stale token was dropped at collection, so the commit read first and carried daemon-b's token.
        expect(transport.calls.map((call) => call.method)).toEqual([
            "kernel.read",
            "kernel.read",
            "kernel.commit",
        ]);
        expect(transport.bodies("kernel.commit")[0]?.tokens).toEqual([
            { object_id: "mem_a", known_as_of: 2 },
        ]);
    });

    test("a commit with caller-supplied tokens is not retried after a connection identity refusal", async () => {
        const transport = new FakeTransport().queue(new ConnectionIdentityChangedError());
        const result = await client(transport).commit({
            ...intent,
            operations: [{ op: "supersede_decision", replaced_object_id: "mem_a", spec }],
            tokens: [{ object_id: "mem_a", known_as_of: 5 }],
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "snapshot_diverged" });
        expect(transport.bodies("kernel.commit")).toHaveLength(1);
    });

    test("the connection identity a response was served under accompanies the token write", async () => {
        const writes: Array<string | undefined> = [];
        const transport = new FakeTransport().queue(
            readReply(2, "mem_a"),
            commitReply(3, false, "mem_a"),
        );
        transport.identity = "gen-7";
        const kernel = new KernelClient({
            transport,
            enabled: true,
            sessionId: SESSION,
            projectRoot: PROJECT,
            tokens: {
                remember: (_root, _rows, _knownAsOf, identity) => {
                    writes.push(identity);
                },
                rememberTokens: (_root, _tokens, _knownAsOf, identity) => {
                    writes.push(identity);
                },
                get: () => ({ object_id: "mem_a", known_as_of: 2 }),
                knownAsOfFor: () => 2,
                dropProject: () => {},
                size: () => 1,
            },
        });
        await kernel.read({ surface: "auto_inject" });
        await kernel.revise("mem_a", spec, intent);
        expect(writes).toEqual(["gen-7", "gen-7"]);
    });

    test("a daemon invalid_params rejection is invalid_input, not an internal error", async () => {
        // The kernel routes refuse an over-limit or malformed envelope with this transport code, which is the caller's fault, not the daemon's.
        const transport = new FakeTransport().queue(
            new HostCallError("terminal", "too many operations", "invalid_params"),
        );
        const result = await client(transport).create(spec, intent);
        expect(result.state).toEqual({ kind: "invalid", reason: "invalid_input" });
    });

    test("an unparseable success body is unrecognized_state", async () => {
        const transport = new FakeTransport().queue({ state: { kind: "available" }, rows: 3 });
        const result = await client(transport).read({ surface: "auto_inject" });
        expect(result.state).toEqual({ kind: "invalid", reason: "unrecognized_state" });
    });

    test("a daemon without kernel routes is unrecognized_state, not internal", async () => {
        for (const code of ["unrecognized_request_shape", "facade_envelope_not_supported"]) {
            const transport = new FakeTransport().queue(
                new HostCallError("terminal", "no such method", code),
            );
            const result = await client(transport).read({ surface: "auto_inject" });
            expect(result.state).toEqual({ kind: "invalid", reason: "unrecognized_state" });
        }
    });
});

describe("KernelClient reads", () => {
    test("read sends the wire shape and mints tokens", async () => {
        const transport = new FakeTransport().queue(readReply(9, "o1", "o2"));
        const c = client(transport);
        const result = await c.read({ surface: "explicit_search", asOf: 9, gated: true });
        expect(transport.bodies("kernel.read")[0]).toEqual({
            method: "kernel.read",
            session_id: SESSION,
            project_root: PROJECT,
            surface: "explicit_search",
            as_of: 9,
            gated: true,
        });
        expect(isAvailable(result) && result.rows.length).toBe(2);
        expect(c.tokens.get(PROJECT, "o2")).toEqual({ object_id: "o2", known_as_of: 9 });
    });

    test("a lagging read keeps its lag facts and carries no rows", async () => {
        const transport = new FakeTransport().queue({
            state: { kind: "stale", lag_positions: 12, oldest_unconsumed_age_ms: 900 },
        });
        const result = await client(transport).read({ surface: "explicit_search", gated: true });
        expect(result.state).toEqual({
            kind: "stale",
            lag_positions: 12,
            oldest_unconsumed_age_ms: 900,
        });
        expect("rows" in result).toBe(false);
    });

    test("snapshot_diverged on read drops tokens and re-reads the tip once", async () => {
        const transport = new FakeTransport().queue(
            readReply(3, "o1"),
            DIVERGED,
            readReply(4, "o1"),
        );
        const c = client(transport);
        await c.read({ surface: "auto_inject" });
        const result = await c.read({ surface: "auto_inject", asOf: 99 });
        expect(result.state).toEqual({ kind: "available" });
        const bodies = transport.bodies("kernel.read");
        expect(bodies[1]?.as_of).toBe(99);
        expect(bodies[2]?.as_of).toBeNull();
        expect(c.tokens.get(PROJECT, "o1")?.known_as_of).toBe(4);
    });

    test("a second divergence in one call stays unavailable with tokens dropped", async () => {
        const transport = new FakeTransport().queue(readReply(3, "o1"), DIVERGED, DIVERGED);
        const c = client(transport);
        await c.read({ surface: "auto_inject" });
        const result = await c.read({ surface: "auto_inject", asOf: 99 });
        expect(result.state).toEqual({ kind: "unavailable", reason: "snapshot_diverged" });
        expect(transport.calls).toHaveLength(3);
        expect(c.tokens.get(PROJECT, "o1")).toBeUndefined();
        expect(c.tokens.knownAsOfFor(PROJECT)).toBeUndefined();
    });

    test("a page whose snapshot diverged is not read again with its cursor, and the tokens drop", async () => {
        for (const refusal of [new ConnectionIdentityChangedError(), DIVERGED]) {
            const transport = new FakeTransport().queue(readReply(5, "o1"), refusal);
            const c = client(transport);
            await c.read({ surface: "explicit_search" });
            const page = await c.read({
                surface: "explicit_search",
                asOf: 5,
                before: { createdCommitSeq: 1, objectId: "o1" },
            });
            expect(page.state).toEqual({ kind: "unavailable", reason: "snapshot_diverged" });
            expect(transport.calls).toHaveLength(2);
            expect(c.tokens.get(PROJECT, "o1")).toBeUndefined();
        }
    });

    test("a filtered read carries object_ids on the wire", async () => {
        const transport = new FakeTransport().queue(readReply(5, "o1"));
        const result = await client(transport).read({
            surface: "explicit_search",
            objectIds: ["o1", "o2"],
        });
        expect(isAvailable(result)).toBe(true);
        expect(transport.bodies("kernel.read")[0]?.object_ids).toEqual(["o1", "o2"]);
    });

    test("an over-limit objectIds filter is invalid_input with no transport call", async () => {
        const transport = new FakeTransport();
        const objectIds = Array.from({ length: 65 }, (_, index) => `o${index}`);
        const result = await client(transport).read({ surface: "explicit_search", objectIds });
        expect(result.state).toEqual({ kind: "invalid", reason: "invalid_input" });
        expect(transport.calls).toHaveLength(0);
    });
});

describe("KernelClient mutations", () => {
    test("identity fields alone move the operation key and body fields alone move the request digest", () => {
        const identity = { producer: "plugin", actor: "a", operationId: "session-1\u001fcall-1" };
        const key = deriveOperationKey(identity);
        expect(key).toMatch(/^[0-9a-f]{64}$/);
        expect(deriveOperationKey({ ...identity })).toBe(key);
        expect(deriveOperationKey({ ...identity, producer: "other" })).not.toBe(key);
        expect(deriveOperationKey({ ...identity, operationId: "session-2\u001fcall-1" })).not.toBe(
            key,
        );

        const operations = [{ op: "insert_decision" as const, spec }];
        const digest = deriveRequestDigest({ operations, sourceKind: "assistant" });
        expect(digest).toBe(
            deriveRequestDigest({
                operations: [{ op: "insert_decision", spec: { ...spec } }],
                sourceKind: "assistant",
            }),
        );
        expect(
            deriveRequestDigest({
                operations: [{ op: "retire_decision", object_id: "mem_other" }],
                sourceKind: "assistant",
            }),
        ).not.toBe(digest);
    });

    test("the request digest covers the classification fields the daemon admits the write under", () => {
        // `source_kind` and the asserted classes decide the stored trust class, so a reused key that changes them must read as a different body, not a replay.
        const operations = [{ op: "insert_decision" as const, spec }];
        const base = deriveRequestDigest({ operations, sourceKind: "assistant" });
        expect(deriveRequestDigest({ operations, sourceKind: "user" })).not.toBe(base);
        expect(
            deriveRequestDigest({ operations, sourceKind: "assistant", assertedSourceClass: "x" }),
        ).not.toBe(base);
        expect(
            deriveRequestDigest({ operations, sourceKind: "assistant", assertedTaintClass: "y" }),
        ).not.toBe(base);
        expect(
            deriveRequestDigest({
                operations,
                sourceKind: "assistant",
                assertedSourceClass: undefined,
            }),
        ).toBe(base);
    });

    test("source_kind enters the wire digest: omitted equals the explicit default, another value moves the digest but not the key", async () => {
        const transport = new FakeTransport().queue(
            commitReply(2, false, spec.object_id),
            commitReply(3, false, spec.object_id),
            commitReply(4, false, spec.object_id),
        );
        const c = client(transport);
        await c.create(spec, intent);
        await c.create(spec, { ...intent, sourceKind: "assistant" });
        await c.create(spec, { ...intent, sourceKind: "user" });
        const [omitted, assistant, user] = transport
            .bodies("kernel.commit")
            .map((body) => (body as { intent: Record<string, string> }).intent);
        expect(omitted?.request_digest).toBe(assistant?.request_digest);
        expect(user?.operation_key).toBe(assistant?.operation_key);
        expect(user?.request_digest).not.toBe(assistant?.request_digest);
    });

    test("deriveObjectId joins the fields under the unit separator and pins byte-for-byte", () => {
        // The literal detects changes to hash inputs, separator, field order, or slice.
        expect(deriveObjectId("mem", "a", "b")).toBe("mem_f04cdced9736a69da6103f08a4daaf8c");
        expect(deriveObjectId("dec", "a", "b")).toBe("dec_f04cdced9736a69da6103f08a4daaf8c");
        expect(deriveObjectId("mem", "a\u001fb")).toBe(deriveObjectId("mem", "a", "b"));
        expect(deriveObjectId("mem", "a", "b")).not.toBe(deriveObjectId("mem", "b", "a"));
    });

    test("a separator inside a non-final key field is refused instead of shifting the field boundary", () => {
        // With every field but the last separator-free, the joined bytes parse back to exactly one field list of that arity, so distinct inputs cannot collide.
        expect(() => deriveObjectId("mem", "a\u001fb", "c")).toThrow(RangeError);
        expect(() =>
            deriveOperationKey({
                producer: "plugin",
                actor: "assistant\u001fsession-1",
                operationId: "call-1",
            }),
        ).toThrow(RangeError);
        expect(() =>
            deriveOperationKey({
                producer: "plug\u001fin",
                actor: "assistant",
                operationId: "call-1",
            }),
        ).toThrow(RangeError);
    });

    test("a commit whose actor carries the separator is invalid_input with no transport call", async () => {
        const transport = new FakeTransport().queue(commitReply(2, false, spec.object_id));
        const result = await client(transport).create(spec, {
            ...intent,
            actor: "assistant\u001fsession-1",
        });
        expect(result.state).toEqual({ kind: "invalid", reason: "invalid_input" });
        expect(transport.calls).toHaveLength(0);
    });

    test("two spellings of one project root derive one operation key", async () => {
        // The daemon canonicalizes the bound root and prefixes every receipt key with its digest, so the client must not fold the raw spelling into the key: a redelivery through a symlink would otherwise miss the receipt the resolved path wrote.
        const bodies: Record<string, string>[] = [];
        for (const projectRoot of ["/repo/project", "/repo/link-to-project"]) {
            const transport = new FakeTransport().queue(commitReply(2, false, spec.object_id));
            await client(transport, true, { projectRoot }).create(spec, intent);
            bodies.push(
                (transport.bodies("kernel.commit")[0] as { intent: Record<string, string> }).intent,
            );
        }
        expect(bodies[0]?.operation_key).toBe(bodies[1]?.operation_key);
        expect(bodies[0]?.request_digest).toBe(bodies[1]?.request_digest);
    });

    test("a reissue sends the identity and digest read at call entry, not a caller-mutated argument", async () => {
        // The reissue after `outcome_unknown` must be the same operation; an argument object the caller kept and mutated during the pending call would otherwise mint a second identity or a changed body.
        const args = {
            ...intent,
            operations: [{ op: "insert_decision" as const, spec: { ...spec } }],
        };
        const transport = new FakeTransport().queue(
            () => {
                args.actor = "someone-else";
                args.operationId = "another-call";
                args.cause = "rewritten";
                args.operations.push({ op: "insert_decision", spec: { ...spec, object_id: "x" } });
                (args.operations[0] as { spec: { source_revision: number } }).spec.source_revision =
                    99;
                return new HostCallError("outcome_unknown", "deadline", "request_deadline");
            },
            commitReply(5, true, spec.object_id),
        );
        const result = await client(transport).commit(args);
        expect(isAvailable(result)).toBe(true);
        const [first, second] = transport.bodies("kernel.commit");
        expect(second).toEqual(first);
        expect((first?.intent as Record<string, string>).actor).toBe(intent.actor);
        expect((first?.intent as Record<string, string>).cause).toBe(intent.cause);
        expect(first?.operations).toEqual([{ op: "insert_decision", spec }]);
        expect((first?.intent as Record<string, string>).operation_key).toBe(
            deriveOperationKey({
                producer: "plugin",
                actor: intent.actor,
                operationId: intent.operationId,
            }),
        );
    });

    test("create sends one insert_decision under a derived intent", async () => {
        const transport = new FakeTransport().queue(commitReply(2, false, spec.object_id));
        const c = client(transport);
        const result = await c.create(spec, { ...intent, sourceKind: "assistant" });
        expect(isAvailable(result)).toBe(true);
        const body = transport.bodies("kernel.commit")[0] as Record<string, unknown>;
        expect(body.operations).toEqual([{ op: "insert_decision", spec }]);
        expect(body.tokens).toEqual([]);
        expect(body.source_kind).toBe("assistant");
        const wireIntent = body.intent as Record<string, string>;
        expect(wireIntent.producer).toBe("plugin");
        expect(wireIntent.request_digest).toBe(
            deriveRequestDigest({
                operations: [{ op: "insert_decision", spec }],
                sourceKind: "assistant",
            }),
        );
        expect(wireIntent.cause).toBe(intent.cause);
        expect(wireIntent.operation_key).toBe(
            deriveOperationKey({
                producer: "plugin",
                actor: intent.actor,
                operationId: intent.operationId,
            }),
        );
        expect(c.tokens.get(PROJECT, spec.object_id)?.known_as_of).toBe(2);
    });

    test("the free-text cause travels in the intent and never enters the operation key", async () => {
        const transport = new FakeTransport().queue(
            commitReply(2, false, spec.object_id),
            commitReply(3, false, spec.object_id),
        );
        const c = client(transport);
        await c.create(spec, { ...intent, cause: "call-1 reason: superseded" });
        await c.create(spec, { ...intent, cause: "call-1 reason: obsolete" });
        const [first, second] = transport
            .bodies("kernel.commit")
            .map((body) => (body as { intent: Record<string, string> }).intent);
        expect(first?.cause).toBe("call-1 reason: superseded");
        expect(second?.cause).toBe("call-1 reason: obsolete");
        expect(first?.operation_key).toBe(second?.operation_key);
    });

    test("a mutation without a cached token does one ungated explicit_search read first", async () => {
        const transport = new FakeTransport().queue(
            readReply(6, "old-object"),
            commitReply(7, false, "old-object", spec.object_id),
        );
        const result = await client(transport).revise("old-object", spec, intent);
        expect(isAvailable(result)).toBe(true);
        expect(transport.calls.map((call) => call.method)).toEqual([
            "kernel.read",
            "kernel.commit",
        ]);
        const read = transport.bodies("kernel.read")[0];
        expect(read?.surface).toBe("explicit_search");
        expect(read?.gated).toBe(false);
        expect(read?.as_of).toBeNull();
        expect(read?.object_ids).toEqual(["old-object"]);
        expect(transport.bodies("kernel.commit")[0]?.tokens).toEqual([
            { object_id: "old-object", known_as_of: 6 },
        ]);
    });

    test("a cached token skips the pre-read", async () => {
        const transport = new FakeTransport().queue(
            readReply(3, "o1"),
            commitReply(4, false, "o1"),
        );
        const c = client(transport);
        await c.read({ surface: "auto_inject" });
        await c.archive("o1", intent);
        expect(transport.calls.map((call) => call.method)).toEqual([
            "kernel.read",
            "kernel.commit",
        ]);
        expect(transport.bodies("kernel.commit")[0]?.operations).toEqual([
            { op: "retire_decision", object_id: "o1" },
        ]);
        expect(transport.bodies("kernel.commit")[0]?.tokens).toEqual([
            { object_id: "o1", known_as_of: 3 },
        ]);
    });

    test("merge supersedes every object with one survivor in one envelope", async () => {
        const transport = new FakeTransport().queue(
            readReply(3, "a", "b"),
            commitReply(4, false, "a", "b", spec.object_id),
        );
        await client(transport).merge(["a", "b"], spec, intent);
        expect(transport.bodies("kernel.commit")).toHaveLength(1);
        expect(transport.bodies("kernel.commit")[0]?.operations).toEqual([
            { op: "supersede_decision", replaced_object_id: "a", spec },
            { op: "supersede_decision", replaced_object_id: "b", spec },
        ]);
    });

    test("snapshot_diverged on commit drops tokens, re-reads the tip, and commits once more", async () => {
        const transport = new FakeTransport().queue(
            readReply(3, "o1"),
            DIVERGED,
            readReply(8, "o1"),
            commitReply(9, false, "o1"),
        );
        const c = client(transport);
        await c.read({ surface: "auto_inject" });
        const result = await c.archive("o1", intent);
        expect(isAvailable(result)).toBe(true);
        expect(transport.calls.map((call) => call.method)).toEqual([
            "kernel.read",
            "kernel.commit",
            "kernel.read",
            "kernel.commit",
        ]);
        expect(transport.bodies("kernel.commit")[1]?.tokens).toEqual([
            { object_id: "o1", known_as_of: 8 },
        ]);
    });

    test("a second divergence in the same commit returns snapshot_diverged", async () => {
        const transport = new FakeTransport().queue(
            readReply(3, "o1"),
            DIVERGED,
            readReply(8, "o1"),
            DIVERGED,
        );
        const c = client(transport);
        await c.read({ surface: "auto_inject" });
        const result = await c.archive("o1", intent);
        expect(result.state).toEqual({ kind: "unavailable", reason: "snapshot_diverged" });
        expect(transport.calls).toHaveLength(4);
        expect(c.tokens.get(PROJECT, "o1")).toBeUndefined();
    });

    test("a target whose connection changed behind the refresh is read once more and not called retracted", async () => {
        for (const changes of [1, 2]) {
            const transport = new FakeTransport();
            transport.identity = "daemon-0";
            const reads = [3, 8].map((knownAsOf, index) => () => {
                if (index < changes) transport.identity = `daemon-${index + 1}`;
                return readReply(knownAsOf, "o1");
            });
            transport.queue(...reads, commitReply(9, false, "o1"));
            const result = await client(transport).archive("o1", intent);
            expect(transport.bodies("kernel.read")).toHaveLength(2);
            expect(transport.bodies("kernel.commit").map((body) => body.tokens)).toEqual(
                changes === 1 ? [[{ object_id: "o1", known_as_of: 8 }]] : [],
            );
            // The second change is told as it is. The commit is not tried a third time.
            expect(result.state).toEqual(
                changes === 1
                    ? { kind: "available" }
                    : { kind: "unavailable", reason: "snapshot_diverged" },
            );
        }
    });

    test("a target still absent after the refresh read is never committed", async () => {
        const transport = new FakeTransport().queue(readReply(3, "other"));
        const result = await client(transport).archive("foreign", intent);
        expect(result.state).toEqual({ kind: "conflict", reason: "retracted" });
        expect(transport.bodies("kernel.commit")).toHaveLength(0);
    });

    test("a refresh for more targets than one filter holds reads them in filter-sized batches", async () => {
        // An unfiltered fallback would be subject to the daemon's newest-rows cap, where a live target can simply be past the cut.
        const targets = Array.from({ length: MAX_READ_OBJECT_IDS + 1 }, (_, i) => `t${i}`);
        const transport = new FakeTransport().queue(
            readReply(3, ...targets.slice(0, MAX_READ_OBJECT_IDS)),
            readReply(3, ...targets.slice(MAX_READ_OBJECT_IDS)),
            commitReply(4, false, ...targets, spec.object_id),
        );
        const result = await client(transport).merge(targets, spec, intent);
        expect(isAvailable(result)).toBe(true);
        const reads = transport.bodies("kernel.read");
        expect(reads.map((body) => (body.object_ids as string[]).length)).toEqual([
            MAX_READ_OBJECT_IDS,
            1,
        ]);
        expect(transport.bodies("kernel.commit")[0]?.tokens).toHaveLength(targets.length);
    });

    test("a target dropped from a truncated refresh batch is re-read alone before it is judged", async () => {
        // The byte budget keeps a newest-first prefix of a filtered read, so absence in a truncated batch proves nothing; a one-object read always fits.
        const transport = new FakeTransport().queue(
            { ...readReply(3, "a"), truncated: true },
            readReply(3, "b"),
            commitReply(4, false, "a", "b", spec.object_id),
        );
        const result = await client(transport).merge(["a", "b"], spec, intent);
        expect(isAvailable(result)).toBe(true);
        expect(transport.bodies("kernel.read").map((body) => body.object_ids)).toEqual([
            ["a", "b"],
            ["b"],
        ]);
        expect(transport.bodies("kernel.commit")[0]?.tokens).toEqual([
            { object_id: "a", known_as_of: 3 },
            { object_id: "b", known_as_of: 3 },
        ]);
    });

    test("a target absent from a complete one-object refresh is retracted", async () => {
        const transport = new FakeTransport().queue(
            { ...readReply(3, "a"), truncated: true },
            readReply(3),
        );
        const result = await client(transport).merge(["a", "b"], spec, intent);
        expect(result.state).toEqual({ kind: "conflict", reason: "retracted" });
        expect(transport.bodies("kernel.commit")).toHaveLength(0);
    });

    test("a truncated one-object refresh with no row is an internal error, not a retraction", async () => {
        // The words for that state send the reader to the plugin's log.
        const lines: unknown[] = [];
        const warn = spyOn(logger.sessionLog, "warn").mockImplementation((_session, line) => {
            lines.push(line);
        });
        const transport = new FakeTransport().queue({ ...readReply(3), truncated: true });
        const result = await client(transport)
            .archive("o1", intent)
            .finally(() => warn.mockRestore());
        expect(result.state).toEqual({ kind: "invalid", reason: "internal" });
        expect(lines).toEqual([
            "memory kernel.read failed as invalid:internal: one object alone did not fit an answer",
        ]);
        expect(transport.bodies("kernel.read")).toHaveLength(1);
        expect(transport.bodies("kernel.commit")).toHaveLength(0);
    });

    test("snapshot_diverged with caller-supplied tokens is returned without a second commit", async () => {
        // The caller's tokens are sent verbatim, so dropping the cache cannot change the retry; a second identical send only risks downgrading the definitive state to outcome_unknown.
        const transport = new FakeTransport().queue(DIVERGED);
        const result = await client(transport).commit({
            ...intent,
            operations: [{ op: "retire_decision", object_id: "o1" }],
            tokens: [{ object_id: "o1", known_as_of: 99 }],
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "snapshot_diverged" });
        expect(transport.bodies("kernel.commit")).toHaveLength(1);
    });

    test("the wire deadline_ms is the budget left after the refresh read, not the caller's total", async () => {
        let now = 0;
        const transport = new FakeTransport().queue(
            () => {
                now += 3_000;
                return readReply(6, "o1");
            },
            commitReply(7, false, "o1"),
        );
        const c = client(transport, true, { clock: () => now });
        const result = await c.archive("o1", { ...intent, deadlineMs: 10_000 });
        expect(isAvailable(result)).toBe(true);
        expect(transport.bodies("kernel.commit")[0]?.deadline_ms).toBe(7_000);
    });

    test("the divergence retry sends the remaining budget rather than the original", async () => {
        let now = 0;
        const transport = new FakeTransport().queue(
            readReply(3, "o1"),
            () => {
                now += 4_000;
                return DIVERGED;
            },
            readReply(8, "o1"),
            commitReply(9, false, "o1"),
        );
        const c = client(transport, true, { clock: () => now });
        await c.read({ surface: "auto_inject" });
        const result = await c.archive("o1", { ...intent, deadlineMs: 10_000 });
        expect(isAvailable(result)).toBe(true);
        const commits = transport.bodies("kernel.commit");
        expect(commits[0]?.deadline_ms).toBe(10_000);
        expect(commits[1]?.deadline_ms).toBe(6_000);
    });

    test("no deadline_ms travels when the caller passes none", async () => {
        const transport = new FakeTransport().queue(commitReply(2, false, spec.object_id));
        await client(transport).create(spec, intent);
        expect("deadline_ms" in (transport.bodies("kernel.commit")[0] ?? {})).toBe(false);
    });

    test("a reissued write carries the budget left at the reissue, not the first attempt's", async () => {
        let now = 0;
        const transport = new FakeTransport().queue(
            () => {
                now += 3_000;
                return new HostCallError("outcome_unknown", "deadline", "request_deadline");
            },
            commitReply(5, true, spec.object_id),
        );
        const result = await client(transport, true, { clock: () => now }).create(spec, {
            ...intent,
            deadlineMs: 10_000,
        });
        expect(isAvailable(result)).toBe(true);
        const commits = transport.bodies("kernel.commit");
        expect(commits.map((body) => body.deadline_ms)).toEqual([10_000, 7_000]);
        // Only the budget field differs between the attempts, so the daemon's receipt lookup still sees one identity and digest.
        const { deadline_ms: _first, ...first } = commits[0] ?? {};
        const { deadline_ms: _second, ...second } = commits[1] ?? {};
        expect(second).toEqual(first);
    });

    test("a conflict from the daemon passes through", async () => {
        const transport = new FakeTransport().queue(readReply(3, "o1"), {
            state: { kind: "conflict", reason: "known_as_of_advanced" },
        });
        const result = await client(transport).archive("o1", intent);
        expect(result.state).toEqual({ kind: "conflict", reason: "known_as_of_advanced" });
    });

    test("a connection identity refusal on a preview sends the same body once more", async () => {
        const transport = new FakeTransport().queue(
            new ConnectionIdentityChangedError(),
            previewReply(4, "o1"),
        );
        const result = await client(transport).previewDispositions({
            ...intent,
            operations: [{ op: "disposition", object_id: "o1", event: "mark_stale" }],
        });
        expect(result.state).toEqual({ kind: "available" });
        const bodies = transport.bodies("kernel.commit");
        expect(bodies).toHaveLength(2);
        expect(bodies[1]).toEqual(bodies[0]);
        expect(bodies[0]).toMatchObject({ preview: true, tokens: [] });
    });

    test("a second connection identity refusal on a preview is returned as snapshot_diverged", async () => {
        const transport = new FakeTransport().queue(
            new ConnectionIdentityChangedError(),
            new ConnectionIdentityChangedError(),
        );
        const result = await client(transport).previewDispositions({
            ...intent,
            operations: [{ op: "disposition", object_id: "o1", event: "mark_stale" }],
        });
        expect(result.state).toEqual({ kind: "unavailable", reason: "snapshot_diverged" });
        expect(transport.calls).toHaveLength(2);
    });
});

describe("kernelMemorySnapshotFrom", () => {
    test("an available read's rows and truncated flag ride the snapshot projection, absent as false", async () => {
        const transport = new FakeTransport().queue(
            { ...readReply(9, "o1"), truncated: true },
            readReply(9, "o1"),
        );
        const c = client(transport);
        const truncated = await c.read({ surface: "explicit_search" });
        expect(kernelMemorySnapshotFrom(truncated)).toMatchObject({
            rows: [
                expect.objectContaining({ object: expect.objectContaining({ object_id: "o1" }) }),
            ],
            knownAsOf: 9,
            truncated: true,
        });
        const complete = await c.read({ surface: "explicit_search" });
        expect(kernelMemorySnapshotFrom(complete).truncated).toBe(false);
    });

    test("a non-available read projects no rows and no truncation", async () => {
        const transport = new FakeTransport().queue({
            state: { kind: "unavailable", reason: "store_busy" },
        });
        const read = await client(transport).read({ surface: "explicit_search" });
        expect(kernelMemorySnapshotFrom(read)).toEqual({
            state: { kind: "unavailable", reason: "store_busy" },
            rows: [],
            knownAsOf: null,
        });
    });
});

describe("readSearchMemorySnapshot", () => {
    const gatedFlags = (transport: FakeTransport) =>
        transport.bodies("kernel.read").map((body) => body.gated);
    /** Of `o1` and `o2`, the first alone is marked stale. */
    const MARKS = {
        state: { kind: "available" },
        chains: [
            { state: "resolved", head_id: "o1", caution: "outdated" },
            { state: "resolved", head_id: "o2", caution: "inferred" },
        ],
    };

    test("an available gated read is the snapshot, in one read", async () => {
        const transport = new FakeTransport().queue(
            { ...readReply(9, "o1", "o2"), gated: true },
            MARKS,
        );
        const snapshot = await readSearchMemorySnapshot(client(transport));
        expect(snapshot.state).toEqual({ kind: "available" });
        expect(snapshot.rows.map((row) => row.object.object_id)).toEqual(["o1", "o2"]);
        expect(gatedFlags(transport)).toEqual([true]);
        expect(snapshot.markedStale).toEqual({ ids: new Set(["o1"]), atLeast: false });
    });

    test("a state that leaves the canonical rows complete carries the rows of an ungated read under the gate's state", async () => {
        const lagging = { kind: "stale", lag_positions: 4, oldest_unconsumed_age_ms: 61_000 };
        const unjudged = { kind: "unavailable", reason: "no_required_consumer" };
        for (const state of [lagging, unjudged]) {
            const transport = new FakeTransport().queue(
                { state },
                { ...readReply(9, "o1", "o2"), truncated: true },
                MARKS,
            );
            const signal = new AbortController().signal;
            const snapshot = await readSearchMemorySnapshot(client(transport), signal);
            expect(snapshot).toMatchObject({ state, knownAsOf: 9, truncated: true });
            expect(snapshot.rows.map((row) => row.object.object_id)).toEqual(["o1", "o2"]);
            expect(gatedFlags(transport)).toEqual([true, false]);
            // The third call asks which of the labeled rows are marked stale.
            expect(transport.calls.map((call) => call.signal)).toEqual(Array(3).fill(signal));
            expect(transport.bodies("kernel.chain")).toMatchObject([{ ids: ["o1", "o2"] }]);
            expect(snapshot.markedStale).toEqual({ ids: new Set(["o1"]), atLeast: false });
        }
    });

    test("a status read moves no token of a writer that read ahead of it", async () => {
        const lagging = { kind: "stale", lag_positions: 4, oldest_unconsumed_age_ms: 61_000 };
        for (const replies of [[readReply(9, "o1")], [{ state: lagging }, readReply(9, "o1")]]) {
            const transport = new FakeTransport().queue(readReply(5, "o1"), ...replies, MARKS);
            const reader = client(transport);
            await reader.read({ surface: "explicit_search" });
            await readSearchMemorySnapshot(reader);
            expect(reader.tokens.get(PROJECT, "o1")?.known_as_of).toBe(5);
            // An ordinary read does move it.
            transport.calls.length = 0;
            await client(new FakeTransport().queue(readReply(9, "o1")), true, {
                tokens: reader.tokens,
            }).read({ surface: "explicit_search" });
            expect(reader.tokens.get(PROJECT, "o1")?.known_as_of).toBe(9);
        }
    });

    test("marks that another daemon can have given leave the rows, and are not known", async () => {
        const many = Array.from({ length: 65 }, (_, at) => `m${at}`);
        const marks = (ids: string[]) => ({
            state: { kind: "available" },
            chains: ids.map((id) => ({ state: "resolved", head_id: id, caution: "outdated" })),
        });
        for (const turnover of ["ahead of the first call", "between two calls"] as const) {
            const transport = new FakeTransport();
            transport.identity = "gen-1";
            const turn = (at: typeof turnover, reply: object) => () => {
                if (at === turnover) transport.identity = "gen-2";
                return reply;
            };
            transport.queue(
                turn("ahead of the first call", readReply(9, ...many)),
                turn("between two calls", marks(many.slice(0, 64))),
                marks(many.slice(64)),
            );
            const snapshot = await readSearchMemorySnapshot(client(transport));
            expect(snapshot.state).toEqual({ kind: "available" });
            expect(snapshot.rows).toHaveLength(65);
            expect(snapshot.markedStale).toBeNull();
            // Behind a change that it has seen the lookup asks no more.
            if (turnover === "between two calls")
                expect(transport.bodies("kernel.chain")).toHaveLength(1);
        }
    });

    test("the question for the marks has two seconds, and less where the rows took long", async () => {
        const many = Array.from({ length: 65 }, (_, at) => `m${at}`);
        for (const [rowsTook, callTook, budgets] of [
            [0, 100, [2_000, 1_900]],
            [2_500, 100, [1_500, 1_400]],
            // Spent by the first call, or by the rows: no more is asked, and the rows stand.
            [0, 2_000, [2_000]],
            [4_500, 100, []],
        ] as const) {
            let now = 0;
            const transport = new FakeTransport();
            const spend = (ms: number, reply: object) => async () => {
                await Promise.resolve();
                now += ms;
                return reply;
            };
            const marks = (ids: string[]) => ({
                state: { kind: "available" },
                chains: ids.map(() => ({ state: "absent" })),
            });
            transport.queue(
                spend(rowsTook, readReply(9, ...many)),
                spend(callTook, marks(many.slice(0, 64))),
                spend(callTook, marks(many.slice(64))),
            );
            const reader = client(transport, true, { clock: () => now });
            const snapshot = await readSearchMemorySnapshot(reader);
            const asked = transport.calls.filter(({ method }) => method === "kernel.chain");
            expect(asked.map(({ timeoutMs }) => timeoutMs)).toEqual([...budgets]);
            expect(snapshot.rows).toHaveLength(65);
            const known = { ids: new Set(), atLeast: false };
            expect(snapshot.markedStale).toEqual(budgets.length === 2 ? known : null);
        }
    });

    test("every labeled row that it is given is asked about, past the bound of a snapshot too", async () => {
        const many = Array.from({ length: 257 }, (_, at) => `m${at}`);
        const transport = new FakeTransport().queue(readReply(9, ...many));
        const reader = client(transport);
        const read = await reader.read({ surface: "explicit_search" });
        if (!isAvailable(read)) throw new Error(read.state.kind);
        const reply: Reply = ({ body }) => ({
            state: { kind: "available" },
            chains: (body as { ids: string[] }).ids.map((id) => ({
                state: "resolved",
                head_id: id,
                ...(id === "m256" ? { caution: "outdated" } : {}),
            })),
        });
        transport.queue(...Array<Reply>(5).fill(reply));
        expect(await readStaleMarks(reader, read.rows)).toEqual(new Set(["m256"]));
        // A snapshot asks about the newest 256, and says that one was left out.
        transport.queue(readReply(9, ...many), ...Array<Reply>(4).fill(reply));
        const snapshot = await readSearchMemorySnapshot(reader);
        expect(snapshot.markedStale).toEqual({ ids: new Set(), atLeast: true });
    });

    test("any other state is reported with no rows and no second read", async () => {
        const busy = { kind: "unavailable", reason: "store_busy" };
        const transport = new FakeTransport().queue({ state: busy });
        expect(await readSearchMemorySnapshot(client(transport))).toEqual({
            state: busy,
            rows: [],
            knownAsOf: null,
        });
        expect(gatedFlags(transport)).toEqual([true]);
    });

    test("a state the ungated read answers replaces the gate's state", async () => {
        const busy = { kind: "unavailable", reason: "store_busy" };
        const transport = new FakeTransport().queue(
            { state: { kind: "stale", lag_positions: 1, oldest_unconsumed_age_ms: 60_000 } },
            { state: busy },
        );
        expect(await readSearchMemorySnapshot(client(transport))).toEqual({
            state: busy,
            rows: [],
            knownAsOf: null,
        });
        expect(gatedFlags(transport)).toEqual([true, false]);
    });

    test("a connection that changed between the two reads is snapshot_diverged, with no rows", async () => {
        const lagging = { kind: "stale", lag_positions: 4, oldest_unconsumed_age_ms: 61_000 };
        const unjudged = { kind: "unavailable", reason: "no_required_consumer" };
        for (const state of [lagging, unjudged]) {
            const transport = new FakeTransport();
            transport.identity = "gen-1";
            transport.queue(
                () => {
                    transport.identity = "gen-2";
                    return { state };
                },
                readReply(9, "o1"),
            );
            expect(await readSearchMemorySnapshot(client(transport))).toEqual({
                state: { kind: "unavailable", reason: "snapshot_diverged" },
                rows: [],
                knownAsOf: null,
            });
            expect(transport.calls.map((call) => call.connectionIdentity)).toEqual([
                "gen-1",
                "gen-2",
            ]);
            expect(gatedFlags(transport)).toEqual([true, false]);
        }
    });

    test("after a connection change, a state the ungated read answers is still the snapshot's state", async () => {
        const busy = { kind: "unavailable", reason: "store_busy" };
        const transport = new FakeTransport();
        transport.identity = "gen-1";
        transport.queue(
            () => {
                transport.identity = "gen-2";
                return { state: { kind: "unavailable", reason: "no_required_consumer" } };
            },
            { state: busy },
        );
        expect(await readSearchMemorySnapshot(client(transport))).toEqual({
            state: busy,
            rows: [],
            knownAsOf: null,
        });
    });
});
