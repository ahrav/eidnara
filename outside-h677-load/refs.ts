// Seat h677: a host hands in <count> more references for one principal in one project.
// usage: bun run refs.ts <root> <projects dir> <principal> <project> <first n> <count>
import { Gateway } from "./lib";
import { rng, hash, word } from "./gen";
const [root, projDir, principal, pText, firstText, countText] = process.argv.slice(2);
const p = Number(pText), first = Number(firstText), count = Number(countText);
const dir = `${projDir}/proj-${String(p).padStart(2, "0")}`, ws = `proj-${String(p).padStart(2, "0")}`;
const g = new Gateway(root);
await g.bind(ws, principal, { directory: dir, existing_project: true, host_session: `refs-${principal}-${first}` });
const t0 = performance.now();
let written = 0;
const other: Record<string, number> = {};
for (let n = first; n < first + count; n++) {
  const r = rng(hash(`more-ref/${principal}/${p}/${n}`));
  const a = await g.write(`more-ref-${principal}-${p}-${n}`, { refer: { key: `tickets/pj${p}/${principal}-${n}`, revision: 1, order: n + 1, fields: [`${word(Math.floor(r() * 3000), 3)} ${word(Math.floor(r() * 3000), 3)} ticket`, `team ${word(p, 2)}`] } }, "host_references");
  if (a.answer.outcome === "written") written++; else other[a.answer.outcome ?? a.answer.refusal] = (other[a.answer.outcome ?? a.answer.refusal] ?? 0) + 1;
}
await g.close();
console.log(`${written} references written for ${principal} in ${ws} in ${((performance.now() - t0) / 1000).toFixed(1)} s ${JSON.stringify(other)}`);
