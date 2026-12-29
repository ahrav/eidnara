// What a running daemon says of its own memory: a status with no session (seat h203's way).
const SRC = "/data/tsw/checkout";
const { dialDaemon } = await import(`${SRC}/packages/e2e-tests/src/rust-runner/dial.ts`);
const { connectionFilePath } = await import(`${SRC}/packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`);
const root = process.argv[2] as string;
const identity = { project_root: `${root}/p`, harness: "opencode", session: "h255-holders" };
const client = await dialDaemon({ connectionFile: connectionFilePath(`${root}/d`), identity, targetKind: "tool_provider" });
try {
    const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
    const answer = (await client.request(route, { method: "status" })) as Record<string, unknown>;
    console.log(JSON.stringify({ process_memory: answer.process_memory, memory_holders: answer.memory_holders }, null, 1).slice(0, 6000));
    await client.closeRoute(route).catch(() => undefined);
} finally {
    await client.closeAsync().catch(() => undefined);
}
process.exit(0);
