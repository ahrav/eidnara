// Seat h677 scratch (not for landing): one route request on the daemon's wire, as the plugins' kernel client sends it.
import { HostClient } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client/index.ts";

export interface Identity { project_root: string; harness: string; session: string; principal?: string }

export class Wire {
  constructor(public client: HostClient) {}
  static async connect(root: string, identity: Identity): Promise<Wire> {
    const client = await HostClient.connect({ connectionFile: `${root}/eidnara/run/connection.json`, identity, targetKind: "tool_provider" });
    return new Wire(client);
  }
  async request(identity: Identity, body: Record<string, unknown>, timeoutMs = 30000): Promise<{ ms: number; answer: any }> {
    const route = await this.client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity, {});
    try {
      const t0 = performance.now();
      const answer = await this.client.request(route, { session_id: identity.session, project_root: identity.project_root, ...body }, { timeoutMs });
      return { ms: performance.now() - t0, answer };
    } finally {
      await this.client.closeRoute(route).catch(() => undefined);
    }
  }
  async close() { await this.client.closeAsync().catch(() => undefined); }
}

if (import.meta.main) {
  const [root, project, principal, ...rest] = process.argv.slice(2);
  const identity: Identity = { project_root: project, harness: "pi", session: `h677-${principal || "none"}-probe`, ...(principal ? { principal } : {}) };
  const wire = await Wire.connect(root, identity);
  const body = rest.length ? JSON.parse(rest[0]) : { method: "kernel.read", surface: "explicit_search", gated: false };
  const { ms, answer } = await wire.request(identity, body);
  const a = answer as any;
  const rows = Array.isArray(a?.rows) ? a.rows : undefined;
  console.log(JSON.stringify({ ms: Math.round(ms), keys: Object.keys(a ?? {}), state: a?.state, rows: rows?.length, truncated: a?.truncated, known_as_of: a?.known_as_of }));
  if (rows?.length) console.log(JSON.stringify(rows[0]).slice(0, 1500));
  await wire.close();
}
