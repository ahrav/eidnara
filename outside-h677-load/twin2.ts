// Seat h677: ranked answers over several sources at once (the binding's memory, two reached workspaces, the host's candidates), by content,
// for comparing two roots whose records visible to the person are equal.
// usage: bun run twin2.ts <root> <projects dir> <person> <out.json>
import { writeFileSync } from "node:fs";
import { Gateway, reports } from "./lib";
import { word } from "./gen";
const [root, projDir, person, outPath] = process.argv.slice(2);
const dirOf = (p: number) => `${projDir}/proj-${String(p).padStart(2, "0")}`;
const out: Record<string, string[]> = {};
const g = new Gateway(root);
await g.bind("proj-05", person, { directory: dirOf(5), existing_project: true, host_session: `twin2-${person}`, sources: ["memory", "team", "next", "host_records"], operations: ["find", "read", "reach", "end"] });
const reached = await g.send("reach", { sources: [{ source: "team", workspace: "proj-12", directory: dirOf(12), existing_project: true }, { source: "next", workspace: "proj-03", directory: dirOf(3), existing_project: true }] });
out["reach"] = [JSON.stringify({ outcome: reached.outcome, refusal: reached.refusal })];
const candidates = Array.from({ length: 200 }, (_, i) => ({ source: "host_records", key: `ticket-${i}`, revision: 1 + (i % 5), fields: [`${i % 4 === 0 ? "deploy" : "plan"} ${i % 10 === 0 ? "harbor" : "quay"} ticket ${word(i, 2)}`] }));
const queries = ["deploy", "harbor", "deploy harbor", "review", "release notes", "importer", "zzyzxq", `pj${word(12, 2)}`, `pj${word(3, 2)}`, "what did we decide about the deploy of the ledger before a release", "ticket", "deploy ticket"];
for (const sources of [["memory", "team"], ["team", "memory"], ["memory", "team", "next"], ["team"], ["memory", "host_records"], ["memory", "team", "next", "host_records"]]) {
  for (const q of queries) for (const limit of [32, 7, 1]) {
    const extra = sources.includes("host_records") ? { candidates } : {};
    const f = await g.find(q, limit, sources, 5000, extra);
    const lines: string[] = [`${(f.answer.results ?? []).length} results; ${reports(f.answer)}${f.answer.refusal ? " refusal " + f.answer.refusal : ""}`];
    for (const r of f.answer.results ?? []) {
      if (r.source === "host_records") { lines.push(`host_records|${r.key}|${r.revision}`); continue; }
      const rd = await g.read(r.key, r.revision, r.source);
      lines.push(`${r.source}|${r.revision}|${r.label ?? ""}|${r.provenance?.scope ?? ""}|${rd.answer.outcome}|${rd.answer.content?.summary ?? ""}`);
    }
    out[`[${sources.join(",")}] limit ${limit}: ${q}`] = lines;
  }
}
await g.close();
writeFileSync(outPath, JSON.stringify(out, null, 1));
const n = Object.values(out).reduce((a, b) => a + b.length - 1, 0);
console.log(`wrote ${Object.keys(out).length} asks, ${n} results; reach: ${out["reach"][0]}`);
