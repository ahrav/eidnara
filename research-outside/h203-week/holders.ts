// holders.ts ROOT [SECONDS]: the daemon's own account of what its caches hold (`memory_holders` and `process_memory`
// of a status with no session), once, or every SECONDS until the daemon is gone, appended to ROOT/out/holders.jsonl.
import { appendFileSync, existsSync } from "node:fs";
import { join } from "node:path";
const SRC = "/data/tsw/checkout";
const { dialDaemon } = await import(`${SRC}/packages/e2e-tests/src/rust-runner/dial.ts`);
const { connectionFilePath } = await import(`${SRC}/packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`);
const root = process.argv[2] as string;
const every = Number(process.argv[3] ?? "0");
const connectionFile = connectionFilePath(join(root, "d"));
const identity = { project_root: join(root, "p1"), harness: "opencode", session: "h203-probe" };
async function once(): Promise<Record<string, unknown>> {
    const client = await dialDaemon({ connectionFile, identity, targetKind: "tool_provider" });
    try {
        const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
        const answer = (await client.request(route, { method: "status" })) as Record<string, unknown>;
        await client.closeRoute(route).catch(() => undefined);
        return { at: new Date().toISOString(), memory_holders: answer.memory_holders, process_memory: answer.process_memory, kernel: answer.kernel };
    } finally {
        await client.closeAsync().catch(() => undefined);
    }
}
let failures = 0;
for (;;) {
    try {
        const row = await once();
        failures = 0;
        if (every > 0) appendFileSync(join(root, "out/holders.jsonl"), `${JSON.stringify(row)}\n`);
        else console.log(JSON.stringify(row, null, 1));
    } catch (error) {
        failures += 1;
        if (every === 0) console.log(`no answer: ${String(error).slice(0, 300)}`);
        if (failures > 5 || !existsSync(connectionFile)) break;
    }
    if (every === 0) break;
    await Bun.sleep(every * 1000);
}
process.exit(0);
