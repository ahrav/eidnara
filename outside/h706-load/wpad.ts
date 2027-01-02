// Seat h706: does a route request with a large body travel? One request of each size, through the plugins' client.
import { HostClient } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client/index.ts";
const [root, project] = process.argv.slice(2);
const identity = { project_root: project, harness: "pi", session: "h706-pad" };
const client: any = await HostClient.connect({ connectionFile: `${root}/eidnara/run/connection.json`, identity, targetKind: "tool_provider" } as any);
const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" } as any, identity as any, {} as any);
for (const bytes of [1000, 65536, 262144, 1048576, 4194304, 16777216]) {
  const t0 = performance.now();
  try {
    const a: any = await client.request(route, { session_id: identity.session, project_root: project, method: "session.status", pad: "p".repeat(bytes) } as any, { timeoutMs: 10000 } as any);
    console.log(bytes, (performance.now() - t0).toFixed(1), "ms ok", Object.keys(a ?? {}).slice(0, 4).join(","));
  } catch (e: any) { console.log(bytes, (performance.now() - t0).toFixed(1), "ms ERR", e?.name, e?.kind, e?.code, String(e?.message).slice(0, 160)); }
}
await client.closeRoute(route).catch(() => undefined);
await client.closeAsync().catch(() => undefined);
