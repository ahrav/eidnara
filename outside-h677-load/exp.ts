// Seat h677: the bound of one export file (8,192 revisions or 8 MiB), met four ways.
// usage: bun run exp.ts <root> <case: a|b|c|d> 
import { existsSync, statSync, readFileSync, unlinkSync } from "node:fs";
import { Gateway, hostCmd, ROOM } from "./lib";
const [root, which] = process.argv.slice(2);
const ws = `ex-${which}`;
const plan: Record<string, { live: number; retired: number; erased: number }> = {
  a: { live: 8192, retired: 0, erased: 0 },
  b: { live: 8193, retired: 0, erased: 0 },
  c: { live: 100, retired: 8100, erased: 0 },
  d: { live: 100, retired: 0, erased: 8100 },
};
const { live, retired, erased } = plan[which];
const g = new Gateway(root);
await g.bind(ws, "alice");
const t0 = performance.now();
const keys: string[] = [];
for (let i = 0; i < live + retired + erased; i++) {
  const a = await g.write(`${ws}-put-${i}`, { put: { content: { category: "FACT", summary: `export case ${which} record ${i} about the quay`, rationale: "" } } });
  if (a.answer.outcome !== "written") throw new Error(JSON.stringify(a.answer));
  if (i >= live && i < live + retired) {
    const r = await g.write(`${ws}-ret-${i}`, { retire: { key: a.answer.key, revision: a.answer.revision } });
    if (r.answer.outcome !== "written") throw new Error(JSON.stringify(r.answer));
  }
  if (i >= live + retired) keys.push(a.answer.key);
}
await g.close();
let erasedDone = 0;
const pool = Array.from({ length: 6 }, async () => {
  for (;;) {
    const key = keys.pop();
    if (!key) return;
    const e = await hostCmd(root, ["workspace", "erase-record", "--workspace", ws, "--key", key, "--operator", "h677"]);
    if (e.code === 0) erasedDone++; else console.log(`erase failed: ${(e.out + e.err).slice(0, 200)}`);
  }
});
await Promise.all(pool);
console.log(`case ${which}: ${live} live, ${retired} retired, ${erasedDone} erased, built in ${((performance.now() - t0) / 1000).toFixed(0)} s`);
const show = await hostCmd(root, ["workspace", "show", "--workspace", ws]);
console.log(`show: ${show.out.trim()}`);
const arch = await hostCmd(root, ["workspace", "archive", "--workspace", ws, "--operator", "h677"]);
console.log(`archive: exit ${arch.code} ${arch.ms.toFixed(0)} ms: ${(arch.out + " | " + arch.err).trim().slice(0, 500)}`);
const file = `${ROOM}/export-${which}.jsonl`;
if (existsSync(file)) unlinkSync(file);
const exp = await hostCmd(root, ["workspace", "export", "--workspace", ws, "--operator", "h677", "--to", file]);
console.log(`export: exit ${exp.code} ${exp.ms.toFixed(0)} ms: ${(exp.out + " | " + exp.err).trim().slice(0, 900)}`);
if (existsSync(file)) {
  const text = readFileSync(file, "utf8");
  const lines = text.trim().split("\n");
  console.log(`file: ${statSync(file).size} bytes, ${lines.length} lines; last line: ${lines.at(-1)?.slice(0, 200)}`);
} else console.log("file: none");
const rest = await hostCmd(root, ["workspace", "restore", "--workspace", ws, "--operator", "h677"]);
console.log(`restore: exit ${rest.code}: ${(rest.out + " | " + rest.err).trim().slice(0, 300)}`);
