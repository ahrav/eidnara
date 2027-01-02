// Seat h677: the asks of one person's ordinary day, recorded word for word and timed. Reads only.
// usage: bun run day.ts <root> <projects dir> <person> <out.json> [repeats]
import { writeFileSync } from "node:fs";
import { Gateway, hostCmd, median, reports } from "./lib";
import { Wire } from "./wire";
import { tag, word } from "./gen";
const [root, projDir, person, outPath, repText] = process.argv.slice(2);
const repeats = Number(repText ?? 7);
const me = person === "alice" ? "a" : "b";
const other = person === "alice" ? "b" : "a";
const dirOf = (p: number) => `${projDir}/proj-${String(p).padStart(2, "0")}`;
const wsOf = (p: number) => `proj-${String(p).padStart(2, "0")}`;
const out: Record<string, { said: string; ms: number[]; bytes?: number }> = {};
const rec = (name: string, said: string, ms: number, bytes?: number) => {
  const e = (out[name] ??= { said, ms: [], bytes });
  if (e.said !== said) e.said = `${e.said} ||| LATER: ${said}`;
  e.ms.push(Math.round(ms * 100) / 100);
};
const sayFind = (a: any) => `${(a.results ?? []).length} results [${(a.results ?? []).map((r: any) => `${r.source === "memory" ? "" : r.source + ":"}${r.key}@${r.revision}${r.label ? "/" + r.label : ""}${r.provenance ? "/" + r.provenance.scope : ""}`).join(" ")}] ${reports(a)}${a.refusal ? " refusal=" + a.refusal : ""}`;

for (const p of [1, 5, 20]) {
  const queries: [string, string, number][] = [
    ["own-tag", tag(me, p, 2), 32], ["own-corrected-tag", tag(me, p, 3), 32], ["own-erased-tag", tag(me, p, 1), 32],
    ["ws-tag", tag("w", p, 2), 32], ["ws-retired-tag", tag("w", p, 1), 32], ["other-person-tag", tag(other, p, 2), 32], ["later-wave-tag", tag("c", p, 2), 32],
    ["deploy", "deploy", 32], ["deploy-limit5", "deploy", 5], ["harbor", "harbor", 32], ["lantern", "lantern", 32], ["deploy harbor", "deploy harbor", 32],
    ["project-word", `pj${word(p, 2)}`, 32], ["review", "review", 32], ["no-match", "zzyzxq", 32], ["question", "what did we decide about the deploy of the ledger before a release", 32],
  ];
  for (const version of [2, 1]) {
    const g = new Gateway(root);
    const t0 = performance.now();
    const b = await g.bind(wsOf(p), person, { directory: dirOf(p), existing_project: true, host_session: `day-${person}-${p}`, ...(version === 1 ? { versions: [1], sources: ["memory"], operations: ["find", "read"] } : {}) });
    rec(`p${p} v${version} bind`, `version ${b.version}`, performance.now() - t0);
    for (const [name, query, limit] of queries) {
      let first: any;
      for (let i = 0; i < repeats; i++) {
        const f = await g.find(query, limit);
        first ??= f.answer;
        rec(`p${p} v${version} find ${name}`, sayFind(f.answer), f.ms, f.bytes);
      }
      const hit = (first.results ?? [])[0];
      if (hit && ["own-tag", "own-corrected-tag", "ws-tag", "deploy"].includes(name)) {
        for (let i = 0; i < repeats; i++) {
          const r = await g.read(hit.key, hit.revision);
          rec(`p${p} v${version} read ${name}`, `${r.answer.outcome} rev ${r.answer.revision} ${JSON.stringify(r.answer.content ?? {}).slice(0, 160)}`, r.ms, r.bytes);
        }
      }
    }
    if (version === 2) {
      for (const [name, query, sources] of [["refs deploy", "deploy", ["host_references"]], ["refs team", `team`, ["host_references"]], ["refs+memory deploy", "deploy", ["memory", "host_references"]], ["refs no-match", "zzyzxq", ["host_references"]]] as [string, string, string[]][]) {
        for (let i = 0; i < repeats; i++) {
          const f = await g.find(query, 32, sources);
          rec(`p${p} v2 find ${name}`, sayFind(f.answer), f.ms, f.bytes);
        }
      }
    }
    await g.close();
  }
  // The list's one read, as a Pi session of the person and as one that names nobody.
  for (const who of [person, ""]) {
    const identity = { project_root: dirOf(p), harness: "pi", session: `pi-day-${who || "none"}-${p}`, ...(who ? { principal: who } : {}) };
    const wire = await Wire.connect(root, identity);
    for (let i = 0; i < Math.min(repeats, 5); i++) {
      const { ms, answer } = await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false, block_room: true });
      const a = answer as any;
      const kinds: Record<string, number> = {};
      for (const r of a.rows ?? []) {
        const k = `${r.object.object_kind}/${r.object.source_kind}/${(r.scope_id ?? "").includes(":principal:") ? "own" : "project"}${r.object.superseded_by ? "/superseded" : ""}`;
        kinds[k] = (kinds[k] ?? 0) + 1;
      }
      const bytes = JSON.stringify(a).length;
      rec(`p${p} list read as ${who || "nobody"}`, `state ${a.state?.kind} rows ${a.rows?.length} truncated ${a.truncated} left_out ${Array.isArray(a.block_left_out) ? a.block_left_out.length : a.block_left_out} kinds ${JSON.stringify(kinds)}`, ms, bytes);
    }
    await wire.close();
  }
  const show = await hostCmd(root, ["workspace", "show", "--workspace", "any", "--directory", dirOf(p)]);
  rec(`p${p} workspace show`, show.out.trim().replace(/"root":"[^"]*"/, '"root":"…"'), show.ms);
}
const status = await hostCmd(root, ["status"]);
rec("host status", `${JSON.parse(status.out).state}/${JSON.parse(status.out).reason}`, status.ms);
const summary: Record<string, unknown> = {};
for (const [k, v] of Object.entries(out)) summary[k] = { said: v.said, median_ms: median(v.ms), min_ms: Math.min(...v.ms), max_ms: Math.max(...v.ms), n: v.ms.length, bytes: v.bytes };
writeFileSync(outPath, JSON.stringify(summary, null, 1));
console.log(`wrote ${Object.keys(summary).length} asks to ${outPath}`);
