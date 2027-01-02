// Seat h677: alice's ranked asks on the three workspaces of the store that an earlier release wrote; answers by key and revision.
// usage: bun run oldasks.ts <root> <out.json>   (H677_HOST names the program whose gateway asks)
import { writeFileSync } from "node:fs";
import { Gateway, reports } from "./lib";
import { tag, word } from "./gen";
const [root, outPath] = process.argv.slice(2);
const out: Record<string, string> = {};
for (const p of [1, 2, 3]) {
  for (const [label, args, version] of [["v2", [], 2], ["v1", [], 1], ["v2 bound 16", ["--scan-bound", "16"], 2], ["v2 bound 64", ["--scan-bound", "64"], 2], ["v1 bound 16", ["--scan-bound", "16"], 1]] as [string, string[], number][]) {
    const g = new Gateway(root, args);
    await g.bind(`old-ws-${p}`, "alice", version === 1 ? { versions: [1], sources: ["memory"], operations: ["find", "read"] } : { sources: ["memory", "host_references"], operations: ["find", "read"] });
    if (version === 2 && process.env.REFS) for (const q of ["deploy", "document", "team north", "zzyzxq"]) for (const sources of [["host_references"], ["memory", "host_references"]]) { const f = await g.find(q, 32, sources); out[`ws${p} ${label} [${sources.join(",")}]: ${q}`] = `${(f.answer.results ?? []).length} results [${(f.answer.results ?? []).map((r: any) => `${r.source === "memory" ? r.key.slice(4, 14) : r.key}@${r.revision}`).join(" ")}] ${reports(f.answer)}`; }
    for (const q of ["deploy", "harbor", "lantern", "deploy harbor", "review", "release notes", "importer", `pj${word(p, 2)}`, "never skip the linter before a merge", "zzyzxq", tag("o", p, 2), tag("o", p, 3), tag("o", p, 1), tag("a", p, 2), tag("b", p, 2)]) for (const limit of [32, 5]) {
      const f = await g.find(q, limit);
      const a = f.answer;
      let line = `${(a.results ?? []).length} results [${(a.results ?? []).map((r: any) => `${r.key.slice(4, 14)}@${r.revision}${r.label ? "/" + r.label : ""}${r.provenance ? "/" + r.provenance.scope : ""}`).join(" ")}] ${reports(a)}${a.refusal ? " refusal " + a.refusal : ""}`;
      const hit = (a.results ?? [])[0];
      if (hit && limit === 5) { const r = await g.read(hit.key, hit.revision); line += ` | read ${r.answer.outcome} ${r.answer.revision ?? ""} ${(r.answer.content?.summary ?? "").slice(0, 50)}`; }
      out[`ws${p} ${label} limit ${limit}: ${q}`] = line;
    }
    await g.close();
  }
}
writeFileSync(outPath, JSON.stringify(out, null, 1));
console.log(`wrote ${Object.keys(out).length} asks`);
