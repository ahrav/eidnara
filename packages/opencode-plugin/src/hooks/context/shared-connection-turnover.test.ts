import { afterEach, beforeEach, expect, test } from "bun:test";
import { FrameType } from "../../shared/host-client/protocol";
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

test("a search whose ranking is in flight when a transform deadline expires returns its results", async () => {
    await harness.warm(transformCall, SESSION);
    const searching = search();
    await harness.acceptRoute();
    expect((await harness.nextRequest()).json.method).toBe("retrieval.query");
    expect(harness.connections).toBe(1);

    // The ranking and the transform both stay pending until the transform's deadline expires and its transport closes the connection.
    const expired = await harness.expiringTransform(transformCall, SESSION);
    expect(expired).toMatchObject({ kind: "outcome_unknown" });
    expect(harness.clients[0]?.isClosed).toBe(true);

    const { result, answered } = await harness.serve(searching);
    expect(answered).toEqual(["route.open", "retrieval.query", "kernel.read"]);
    expect(harness.connections).toBe(2);
    expect(result.status).toBe("complete");
    expect(result.text).toContain(MEMORY_SUMMARY);
    expect(result.text).not.toContain("Error");
});

test("the first search after a transform deadline closed the shared connection returns its results", async () => {
    await harness.warm(transformCall, SESSION);
    const warm = await harness.serve(search());
    expect(warm.result.status).toBe("complete");
    expect(harness.connections).toBe(1);

    const expired = await harness.expiringTransform(transformCall, SESSION);
    expect(expired).toMatchObject({ kind: "outcome_unknown" });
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

    await harness.expiringTransform(transformCall, SESSION);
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
