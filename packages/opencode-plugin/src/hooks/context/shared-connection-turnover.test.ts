import { afterEach, beforeEach, expect, test } from "bun:test";
import { RING_FULL_MESSAGE } from "@eidnara/shm-native";
import { closeProcessHostClients } from "../../shared/host-client/owner";
import { FrameType } from "../../shared/host-client/protocol";
import { WaiterDetachedError } from "../../shared/host-lifecycle/policy";
import { executeEidnaraSearch } from "../../tools/eidnara-search/execute";
import {
    ConnectionTurnoverHarness,
    MEMORY_ID,
    MEMORY_SUMMARY,
    type ModuleCall,
} from "./__tests__/connection-turnover-harness";
import {
    createKernelClient,
    disconnectKernelTransports,
    kernelClientResolver,
} from "./kernel-transport";
import { HostModuleTransport } from "./module-transport";

const SESSION = "session-shared-connection";

let harness: ConnectionTurnoverHarness;
let transform: HostModuleTransport;

beforeEach(async () => {
    harness = await ConnectionTurnoverHarness.start();
    transform = new HostModuleTransport(harness.connectionFile);
});

afterEach(async () => {
    transform.disconnect();
    await harness.stop();
});

const transformCall: ModuleCall = (args) => transform.call(args);

function search(lifetime?: AbortSignal) {
    return executeEidnaraSearch(
        {
            kernelClient: kernelClientResolver(
                { host: { connection_file: harness.connectionFile } },
                lifetime,
            ),
            resolveProjectPath: () => "git:shared-connection",
        },
        { query: "release branch" },
        { sessionID: SESSION, directory: harness.root },
    );
}

test("a search whose ranking is in flight when the connection is lost returns its results", async () => {
    await harness.warm(transformCall, SESSION);
    const searching = search();
    await harness.acceptRoute();
    expect((await harness.nextRequest()).json.method).toBe("retrieval.query");
    expect(harness.connections).toBe(1);

    // The ranking and the transform are both pending when the daemon closes the connection.
    const lost = await harness.lostTransform(transformCall, SESSION);
    expect(lost).toMatchObject({ kind: "outcome_unknown" });
    expect(harness.clients[0]?.isClosed).toBe(true);

    const { result, answered } = await harness.serve(searching);
    expect(answered).toEqual(["route.open", "retrieval.query", "kernel.read"]);
    expect(harness.connections).toBe(2);
    expect(result.status).toBe("complete");
    expect(result.text).toContain(MEMORY_SUMMARY);
    expect(result.text).not.toContain("Error");
});

test("the first search after the shared connection was lost under a transform returns its results", async () => {
    await harness.warm(transformCall, SESSION);
    const warm = await harness.serve(search());
    expect(warm.result.status).toBe("complete");
    expect(harness.connections).toBe(1);

    const lost = await harness.lostTransform(transformCall, SESSION);
    expect(lost).toMatchObject({ kind: "outcome_unknown" });
    expect(harness.clients[0]?.isClosed).toBe(true);

    const { result, answered } = await harness.serve(search());
    expect(answered).toEqual(["route.open", "retrieval.query", "kernel.read"]);
    expect(harness.connections).toBe(2);
    expect(result.status).toBe("complete");
    expect(result.text).toContain(MEMORY_SUMMARY);
    expect(result.text).not.toContain("Error");
});

test("a kernel call that begins after another transport closed the shared connection is answered on the next one", async () => {
    await harness.warm(transformCall, SESSION);
    const kernel = createKernelClient({
        sessionId: SESSION,
        projectRoot: harness.root,
        config: { host: { connection_file: harness.connectionFile } },
    });
    const ranked = () => kernel.query({ query: "release branch", destination: "local" });
    expect((await harness.serve(ranked())).result.state).toEqual({ kind: "available" });
    const before = kernel.connectionIdentity();

    await harness.lostTransform(transformCall, SESSION);
    expect(harness.clients[0]?.isClosed).toBe(true);
    expect(kernel.connectionIdentity()).not.toBe(before);

    const { result, answered } = await harness.serve(ranked());
    expect(answered).toEqual(["route.open", "retrieval.query"]);
    expect(result.state).toEqual({ kind: "available" });
    expect(harness.connections).toBe(2);
});

test("a memory whose row came with the end of its connection is read again and archived, and is not called retracted", async () => {
    await harness.warm(transformCall, SESSION);
    const kernel = createKernelClient({
        sessionId: SESSION,
        projectRoot: harness.root,
        config: { host: { connection_file: harness.connectionFile } },
    });
    const archiving = kernel.archive(MEMORY_ID, {
        actor: "assistant",
        operationId: "archive-over-a-turnover",
        cause: "eidnara_memory",
    });
    archiving.catch(() => {});
    await harness.acceptRoute();
    const read = await harness.nextRequest();
    // One batch brings the row and the end of the connection. The client stays open for the transform's transport.
    expect(harness.answer(read)).toBe("kernel.read");
    harness.daemon.send({ ty: FrameType.Goodbye });
    harness.kernel.touch(MEMORY_ID);

    await harness.acceptRoute();
    expect(harness.connections).toBe(2);
    const again = await harness.nextRequest();
    expect(again.json).toMatchObject({ method: "kernel.read", object_ids: [MEMORY_ID] });
    harness.answer(again);
    const commit = await harness.nextRequest();
    expect(commit.json).toMatchObject({
        method: "kernel.commit",
        tokens: [{ object_id: MEMORY_ID, known_as_of: harness.kernel.tip }],
    });
    harness.answer(commit);
    expect((await archiving).state).toEqual({ kind: "available" });
    expect(harness.clients).toHaveLength(1);
    expect(harness.clients[0]?.isClosed).toBe(false);
});

/** A memory write of another transport of the process that the daemon has received and not answered. */
async function pendingWrite() {
    const memory = new HostModuleTransport(harness.connectionFile);
    const written = memory.call({
        method: "kernel.commit",
        sessionId: "session-writes",
        projectRoot: harness.root,
        body: { method: "kernel.commit", session_id: "session-writes" },
    });
    written.catch(() => {});
    await harness.acceptRoute();
    const request = await harness.nextRequest();
    expect(request.json.method).toBe("kernel.commit");
    return { memory, written, request };
}

/** A pass's look at the boundary, which has less than a second, and what it ends with. */
const look = (sessionId: string): Promise<unknown> =>
    transformCall({
        method: "transform.boundary",
        sessionId,
        projectRoot: harness.root,
        body: { method: "transform.boundary", session_id: sessionId },
        timeoutMs: 200,
    }).then(
        () => new Error("the look was answered"),
        (error: unknown) => error,
    );

const status = (sessionId: string, signal?: AbortSignal): Promise<unknown> =>
    transformCall({
        method: "session.status",
        sessionId,
        projectRoot: harness.root,
        body: { method: "session.status", session_id: sessionId },
        ...(signal === undefined ? {} : { signal }),
    });

/** Answers the next `session.status` that the daemon reads, which has to be `asked`. */
async function answersStatus(asked: Promise<unknown>): Promise<void> {
    const { header, json } = await harness.nextRequest();
    expect(json.method).toBe("session.status");
    harness.daemon.respond(header, { ok: true });
    await expect(asked).resolves.toEqual({ ok: true });
}

test("a user's abort of a request that is pending cancels it once, and the session's next one waits for the answer to that", async () => {
    await harness.warm(transformCall, SESSION);
    const user = new AbortController();
    const asking = status(SESSION, user.signal).catch((error: unknown) => error);
    const asked = await harness.nextRequest();
    user.abort(new Error("the user pressed escape"));
    expect(await asking).toMatchObject({ kind: "outcome_unknown", code: "aborted" });

    const next = status(SESSION);
    await Bun.sleep(30);
    expect(harness.cancelsOf(asked)).toBe(1);
    harness.daemon.fail(asked.header, { code: "cancelled", message: "request cancelled" });
    await answersStatus(next);
    expect(harness.connections).toBe(1);
});

test("an abort whose reason looks like a lost connection costs another session of the transport nothing", async () => {
    await harness.warm(transformCall, SESSION);
    const pending = status(SESSION);
    pending.catch(() => {});
    const asked = await harness.nextRequest();

    const user = new AbortController();
    const cold = status("session-cold", user.signal);
    cold.catch(() => {});
    const open = await harness.nextRequest();
    expect(open.json.op).toBe("route.open");
    const reason = Object.assign(new Error("the tool took too long"), { code: "ETIMEDOUT" });
    user.abort(reason);
    await expect(cold).rejects.toBe(reason);

    harness.daemon.respond(asked.header, { ok: true });
    await expect(pending).resolves.toEqual({ ok: true });
    // The opening goes on, and the session's next call takes its route.
    harness.openRoute(open);
    await answersStatus(status("session-cold"));
    expect(harness.connections).toBe(1);
});

/** The daemon reads the ring no more: it takes no frame until `empty` is called. `refused` counts the frames that found no room. */
function fillRing(): { refused: number; empty(): void } {
    const { native } = harness.daemon.link;
    const { produce } = native;
    let full = true;
    const ring = {
        refused: 0,
        empty: () => {
            full = false;
            native.produce = produce;
        },
    };
    native.armCapacity = () => full;
    native.produce = () => {
        ring.refused += 1;
        throw new Error(RING_FULL_MESSAGE);
    };
    return ring;
}

test("a request whose time ends ahead of its write is told so, and the next one goes over the same connection", async () => {
    await harness.warm(transformCall, SESSION);
    const ring = fillRing();
    const began = performance.now();
    expect(await look(SESSION)).toMatchObject({ kind: "not_sent", code: "deadline_expired" });
    // The look came to the ring, and ended with its own 200 ms. The client's timer stands a second behind them.
    expect(performance.now() - began).toBeLessThan(1_000);
    expect(ring.refused).toBeGreaterThan(0);
    ring.empty();
    // The first frame is the next request: neither the look nor a Cancel for it went out.
    const next = status(SESSION);
    const { header } = await harness.daemon.next();
    expect(header.ty).toBe(FrameType.Request);
    harness.daemon.respond(header, { ok: true });
    await expect(next).resolves.toEqual({ ok: true });
    expect(harness.connections).toBe(1);
});

test("a daemon that takes no more frames is found, though each request ends ahead of its write", async () => {
    await harness.warm(transformCall, SESSION);
    fillRing();
    for (let looks = 0; looks < 2; looks += 1) {
        expect(await look(SESSION)).toMatchObject({ kind: "not_sent", code: "deadline_expired" });
    }
    expect(harness.connections).toBe(1);
    // This one waits for room until the connection is given up, and goes out over the next one.
    const next = status(SESSION);
    harness.openRoute(await harness.nextRequest(10_000));
    await answersStatus(next);
    expect(harness.connections).toBe(2);
}, 20_000);

test("a write that is pending while another transport's look runs out of time gets its receipt", async () => {
    await harness.warm(transformCall, SESSION);
    const { memory, written, request } = await pendingWrite();

    const looking = look(SESSION);
    const asked = await harness.nextRequest();
    expect(asked.json.method).toBe("transform.boundary");
    expect(await looking).toMatchObject({ kind: "outcome_unknown", code: "request_deadline" });

    // The session's next call waits for the daemon's word that the look has ended, and the look is not sent again.
    const next = status(SESSION);
    await Bun.sleep(30);
    expect(harness.cancelsOf(asked)).toBe(1);
    harness.daemon.fail(asked.header, { code: "cancelled", message: "request cancelled" });
    const follows = await harness.nextRequest();
    expect(follows.json.method).toBe("session.status");
    harness.daemon.respond(follows.header, { ok: true });
    await expect(next).resolves.toEqual({ ok: true });

    harness.daemon.respond(request.header, { receipt: 1 });
    await expect(written).resolves.toEqual({ receipt: 1 });
    expect(harness.connections).toBe(1);
    expect(harness.clients[0]?.isClosed).toBe(false);
    memory.disconnect();
});

test("a write that is pending while another transport's look runs out of time before its route is open gets its receipt", async () => {
    const { memory, written, request } = await pendingWrite();

    const looking = look(SESSION);
    const open = await harness.nextRequest();
    expect(open.json.op).toBe("route.open");
    expect(await looking).toBeInstanceOf(WaiterDetachedError);

    // The route that comes late is the session's, and its next call goes over it.
    const next = status(SESSION);
    const channel = harness.openRoute(open);
    const follows = await harness.nextRequest();
    expect(follows.json.method).toBe("session.status");
    expect(follows.header.channel).toBe(channel);
    harness.daemon.respond(follows.header, { ok: true });
    await expect(next).resolves.toEqual({ ok: true });

    harness.daemon.respond(request.header, { receipt: 1 });
    await expect(written).resolves.toEqual({ receipt: 1 });
    expect(harness.connections).toBe(1);
    expect(harness.clients[0]?.isClosed).toBe(false);
    memory.disconnect();
});

test("a look that the daemon never answers ends the connection when its cleanup time is over", async () => {
    await harness.warm(transformCall, SESSION);
    const { memory, written, request } = await pendingWrite();
    const looking = look(SESSION);
    await harness.nextRequest();
    await looking;

    // The write is answered within the five seconds. Behind them the session's next call goes over a new connection.
    harness.daemon.respond(request.header, { receipt: 1 });
    await expect(written).resolves.toEqual({ receipt: 1 });
    const next = status(SESSION);
    harness.openRoute(await harness.nextRequest(10_000));
    const follows = await harness.nextRequest();
    expect(follows.json.method).toBe("session.status");
    harness.daemon.respond(follows.header, { ok: true });
    await expect(next).resolves.toEqual({ ok: true });
    expect(harness.connections).toBe(2);
    memory.disconnect();
}, 20_000);

/** A kernel client of the instance that ends with `lifetime`. */
const clientOf = (lifetime: AbortSignal) =>
    createKernelClient({
        sessionId: SESSION,
        projectRoot: harness.root,
        config: { host: { connection_file: harness.connectionFile } },
        lifetime,
    });

const retireOver = (lifetime: AbortSignal) =>
    clientOf(lifetime).commit({
        actor: "assistant",
        operationId: "retire-at-the-end",
        cause: "eidnara_memory",
        operations: [{ op: "retire_decision", object_id: MEMORY_ID }],
        tokens: [],
    });

test("an instance that ends beside another one sends nothing more, and what it has sent is cancelled alone", async () => {
    await harness.warm(transformCall, SESSION);
    const ending = new AbortController();
    const waiting = clientOf(ending.signal).read({ surface: "explicit_search" });
    const open = await harness.nextRequest();
    expect(open.json.op).toBe("route.open");
    ending.abort();
    expect((await waiting).state).toMatchObject({ kind: "unavailable", reason: "daemon_absent" });
    // The route opens on for the instance that stays, whose requests are the only ones over it.
    harness.openRoute(open);
    const staying = await harness.serve(search(new AbortController().signal));
    expect(staying.answered).toEqual(["retrieval.query", "kernel.read"]);
    expect(staying.result.status).toBe("complete");

    const second = new AbortController();
    const writing = retireOver(second.signal);
    const write = await harness.nextRequest();
    expect(write.json.method).toBe("kernel.commit");
    second.abort();
    expect((await writing).state).toMatchObject({ kind: "unavailable", reason: "outcome_unknown" });
    await Bun.sleep(30);
    expect(harness.cancelsOf(write)).toBe(1);
    harness.daemon.fail(write.header, { code: "cancelled", message: "request cancelled" });
    expect((await harness.serve(search())).result.status).toBe("complete");
    expect(harness.connections).toBe(1);
    expect(harness.clients[0]?.isClosed).toBe(false);
});

test("an operation of an ended instance does not go on, alone or beside the next instance", async () => {
    // Each of these asks a second time by itself when its first attempt ends with the connection.
    const operations = {
        "route.open": (lifetime: AbortSignal) => search(lifetime).then(({ status }) => status),
        "kernel.read": async (lifetime: AbortSignal) =>
            (await clientOf(lifetime).read({ surface: "explicit_search" })).state,
        "kernel.commit": async (lifetime: AbortSignal) => (await retireOver(lifetime)).state,
    };
    for (const [held, operation] of Object.entries(operations)) {
        const ending = new AbortController();
        const dialed = harness.connections;
        const asked = operation(ending.signal);
        if (held !== "route.open") await harness.acceptRoute();
        const request = await harness.nextRequest();
        expect(request.json.op ?? request.json.method).toBe(held);

        ending.abort();
        disconnectKernelTransports();
        const closed = closeProcessHostClients();
        // A close waits for a route that opens.
        if (held === "route.open") harness.openRoute(request);
        // The next instance uses the same transport while the old operation ends.
        const next = await harness.serve(search(new AbortController().signal));
        expect(next.result.status).toBe("complete");
        expect(next.answered).toEqual(["route.open", "retrieval.query", "kernel.read"]);
        const ended = await Promise.race([asked, Bun.sleep(1_000)]);
        if (held === "route.open") expect(ended).toBe("invalid");
        else if (held === "kernel.read") expect(ended).toMatchObject({ kind: "unavailable" });
        // The daemon can have stored a write that it received.
        else expect(ended).toMatchObject({ kind: "unavailable", reason: "outcome_unknown" });
        // A call that begins only now asks for nothing either.
        disconnectKernelTransports();
        await Promise.all([closed, closeProcessHostClients()]);
        await operation(ending.signal);
        // One connection of the old instance, and one of the next.
        expect(harness.connections).toBe(dialed + 2);
    }
});

test("the end of the kernel transports ends a call that has no route yet, and a later call is answered", async () => {
    await harness.warm(transformCall, SESSION);
    const kernel = createKernelClient({
        sessionId: SESSION,
        projectRoot: harness.root,
        config: { host: { connection_file: harness.connectionFile } },
    });
    const ranked = () => kernel.query({ query: "release branch", destination: "local" });
    const waiting = ranked();
    const open = await harness.nextRequest();
    expect(open.json.op).toBe("route.open");
    disconnectKernelTransports();
    harness.openRoute(open);
    expect((await waiting).state).not.toEqual({ kind: "available" });
    // The transform's transport holds the connection on, and the client that was resolved before still works.
    expect(harness.clients[0]?.isClosed).toBe(false);
    expect((await harness.serve(ranked())).result.state).toEqual({ kind: "available" });
    expect(harness.connections).toBe(1);
});
