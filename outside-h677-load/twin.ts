// Seat h677: one person's ranked answers by content (summary and revision of each result in order), for comparing two roots
// whose records visible to the person are equal and whose keys differ.
// usage: bun run twin.ts <root> <projects dir> <person> <out.json>
import { writeFileSync } from "node:fs";
import { Gateway, reports } from "./lib";
import { tag, word } from "./gen";
const [root, projDir, person, outPath] = process.argv.slice(2);
const me = person === "alice" ? "a" : "b";
const out: Record<string, string[]> = {};
for (const p of [1, 2, 5, 12, 20]) {
  const dir = `${projDir}/proj-${String(p).padStart(2, "0")}`, ws = `proj-${String(p).padStart(2, "0")}`;
  for (const version of [2, 1]) {
    const g = new Gateway(root);
    await g.bind(ws, person, { directory: dir, existing_project: true, host_session: `twin-${person}-${p}`, ...(version === 1 ? { versions: [1], sources: ["memory"], operations: ["find", "read"] } : {}) });
    const queries = ["deploy", "harbor", "lantern", "deploy harbor", `pj${word(p, 2)}`, "review", "release notes", "never skip the linter", "what did we decide about the deploy of the ledger before a release", "importer", "zzyzxq", tag(me, p, 2), tag(me, p, 3), tag("w", p, 2), tag("b", p, 2), tag("d", p, 2)];
    for (const q of queries) for (const limit of [32, 5, 1]) {
      const f = await g.find(q, limit);
      const lines: string[] = [`${(f.answer.results ?? []).length} results; ${reports(f.answer)}`];
      for (const r of f.answer.results ?? []) {
        const rd = await g.read(r.key, r.revision);
        lines.push(`${r.revision}|${r.label ?? ""}|${r.provenance?.scope ?? ""}|${rd.answer.outcome}|${rd.answer.content?.summary ?? ""}`);
      }
      out[`p${p} v${version} limit ${limit}: ${q}`] = lines;
    }
    await g.close();
  }
}
writeFileSync(outPath, JSON.stringify(out, null, 1));
console.log(`wrote ${Object.keys(out).length} asks`);
