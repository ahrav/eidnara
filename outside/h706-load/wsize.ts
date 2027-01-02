// Seat h706: the size of one kernel.read answer of a project, through the plugins' client.
import { HostClient } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client/index.ts";
const [root, project] = process.argv.slice(2);
const identity = { project_root: project, harness: "pi", session: "h706-size" };
const client: any = await HostClient.connect({ connectionFile: `${root}/eidnara/run/connection.json`, identity, targetKind: "tool_provider" } as any);
const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" } as any, identity as any, {} as any);
for (const body of [{ method: "kernel.read", surface: "explicit_search", gated: false }, { method: "session.status" }]) {
  const t0 = performance.now();
  const a: any = await client.request(route, { session_id: identity.session, project_root: project, ...body } as any, { timeoutMs: 10000 } as any);
  const text = JSON.stringify(a);
  console.log(body.method, (performance.now() - t0).toFixed(1), "ms", "answer bytes", text.length, "rows", a?.rows?.length, "truncated", a?.truncated, Object.keys(a ?? {}).join(","));
  if (a?.rows?.length) console.log("row keys", Object.keys(a.rows[0]).join(","), "row0 bytes", JSON.stringify(a.rows[0]).length);
}
await client.closeRoute(route).catch(() => undefined);
await client.closeAsync().catch(() => undefined);
