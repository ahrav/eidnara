// Seat h706: one route request on the daemon's wire through the plugins' own client, to see the answers' shapes.
import { HostClient } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client/index.ts";
const [root, project] = process.argv.slice(2);
const identity = { project_root: project, harness: "pi", session: "h706-probe" };
const t0 = performance.now();
const client = await HostClient.connect({ connectionFile: `${root}/eidnara/run/connection.json`, identity, targetKind: "tool_provider" } as any);
console.log("connected", (performance.now() - t0).toFixed(1), "ms");
const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" } as any, identity as any, {} as any);
for (const body of [{ method: "session.status" }, { method: "kernel.read", surface: "explicit_search", gated: false }, { method: "ping" }]) {
  const t1 = performance.now();
  try {
    const a: any = await client.request(route, { session_id: identity.session, project_root: project, ...body } as any, { timeoutMs: 5000 } as any);
    console.log(body.method, (performance.now() - t1).toFixed(1), "ms", JSON.stringify(a).slice(0, 500));
  } catch (e: any) { console.log(body.method, "ERR", e?.code, String(e?.message).slice(0, 300)); }
}
await client.closeRoute(route).catch(() => undefined);
await client.closeAsync().catch(() => undefined);
