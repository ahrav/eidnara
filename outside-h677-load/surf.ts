// Seat h677: one page of another surface of kernel.read, by kinds.
import { Wire, type Identity } from "./wire";
const [root, project, principal, surface] = process.argv.slice(2);
const identity: Identity = { project_root: project, harness: "pi", session: `h677-surf-${principal || "none"}`, ...(principal ? { principal } : {}) };
const wire = await Wire.connect(root, identity);
for (const gated of [false, true]) {
  try {
    const { ms, answer } = await wire.request(identity, { method: "kernel.read", surface, gated });
    const a = answer as any;
    const kinds: Record<string, number> = {};
    for (const r of a.rows ?? []) { const k = `${r.object.domain_id}/${r.object.object_kind}/${r.object.source_kind}/${r.visibility}`; kinds[k] = (kinds[k] ?? 0) + 1; }
    console.log(`${surface} gated=${gated}: ${Math.round(ms)} ms state ${JSON.stringify(a.state)} rows ${a.rows?.length} truncated ${a.truncated} ${JSON.stringify(kinds)}`);
  } catch (e) { console.log(`${surface} gated=${gated}: ${String(e).slice(0, 200)}`); }
}
await wire.close();
