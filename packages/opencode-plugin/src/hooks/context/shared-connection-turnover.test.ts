import { afterEach, beforeEach, expect, test } from "bun:test";
import { RING_FULL_MESSAGE } from "@eidnara/shm-native";
import { FrameType } from "../../shared/host-client/protocol";
import { WaiterDetachedError } from "../../shared/host-lifecycle/policy";
import { executeEidnaraSearch } from "../../tools/eidnara-search/execute";
import {
    ConnectionTurnoverHarness,
    MEMORY_ID,
    MEMORY_SUMMARY,
    type ModuleCall,
} from "./__tests__/connection-turnover-harness";
import { createKernelClient, kernelClientResolver } from "./kernel-transport";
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

function search() {
    return executeEidnaraSearch(
        {
            kernelClient: kernelClientResolver({
                host: { connection_file: harness.connectionFile },
            }),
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
