// Print a compact line per row of one kernel.read page.
import { Wire, type Identity } from "./wire";
const [root, project, principal, session] = process.argv.slice(2);
const identity: Identity = { project_root: project, harness: "pi", session: session || `h677-${principal || "none"}-probe`, ...(principal ? { principal } : {}) };
const wire = await Wire.connect(root, identity);
const { ms, answer } = await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false });
const a = answer as any;
console.log(JSON.stringify({ ms: Math.round(ms), rows: a.rows?.length, truncated: a.truncated, known_as_of: a.known_as_of, tip: a.tip }));
const kinds: Record<string, number> = {};
for (const r of a.rows ?? []) {
  const k = `${r.object.domain_id}/${r.object.object_kind}/${r.object.source_kind}/${r.visibility}/sup=${r.object.superseded_by ? 1 : 0}/inv=${r.object.invalidated_commit_seq ? 1 : 0}/scope=${(r.scope_id ?? "").includes(":principal:") ? "principal" : "project"}`;
  kinds[k] = (kinds[k] ?? 0) + 1;
}
for (const [k, n] of Object.entries(kinds)) console.log(n, k);
if (process.env.SHOW) for (const r of (a.rows ?? []).slice(0, Number(process.env.SHOW))) console.log(JSON.stringify(r).slice(0, 700));
await wire.close();
