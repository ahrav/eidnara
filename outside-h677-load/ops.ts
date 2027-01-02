// Seat h677: the operator's acts of an ordinary day, timed: an erase, an export, the list of projects.
// usage: bun run ops.ts <root> <projects dir> <tagprefix>
import { existsSync, statSync, readFileSync, unlinkSync } from "node:fs";
import { Gateway, hostCmd, ROOM, median } from "./lib";
import { tag } from "./gen";
const [root, projDir, label] = process.argv.slice(2);
const dirOf = (p: number) => `${projDir}/proj-${String(p).padStart(2, "0")}`;
// An erase of five of alice's standing rules in proj-02 (never corrected, not erased before).
{
  const g = new Gateway(root);
  await g.bind("proj-02", "alice", { directory: dirOf(2), existing_project: true, host_session: `ops-${label}` });
  const ms: number[] = [];
  const said: string[] = [];
  const base = { A: 8, B: 38, C: 68, D: 98 }[label] ?? 128;
  for (const idx of [base, base + 6, base + 12, base + 18, base + 24]) {
    const f = await g.find(tag("a", 2, idx), 5);
    const hit = (f.answer.results ?? [])[0];
    if (!hit) { said.push(`no hit for ${idx}`); continue; }
    const e = await hostCmd(root, ["workspace", "erase-record", "--workspace", "any", "--directory", dirOf(2), "--key", hit.key, "--operator", "h677", "--principal", "alice"]);
    ms.push(e.ms);
    said.push(`exit ${e.code} ${e.out.trim().slice(0, 120)}`);
    const again = await g.find(tag("a", 2, idx), 5);
    if ((again.answer.results ?? []).length) said.push(`STILL FOUND ${idx}`);
  }
  await g.close();
  console.log(`erase-record x${ms.length}: median ${median(ms).toFixed(0)} ms (${Math.min(...ms).toFixed(0)}..${Math.max(...ms).toFixed(0)}); ${said[0]}`);
  for (const s of said.slice(1)) if (!s.startsWith("exit 0")) console.log(`  ${s}`);
}
for (const p of [5, 1]) {
  const show = await hostCmd(root, ["workspace", "show", "--workspace", "any", "--directory", dirOf(p)]);
  const arch = await hostCmd(root, ["workspace", "archive", "--workspace", "any", "--directory", dirOf(p), "--operator", "h677"]);
  const file = `${ROOM}/export-${label}-p${p}.jsonl`;
  if (existsSync(file)) unlinkSync(file);
  const exp = await hostCmd(root, ["workspace", "export", "--workspace", "any", "--directory", dirOf(p), "--operator", "h677", "--to", file]);
  const rest = await hostCmd(root, ["workspace", "restore", "--workspace", "any", "--directory", dirOf(p), "--operator", "h677"]);
  console.log(`proj-${p}: show ${show.out.trim().replace(/,"root".*/, "}")} (${show.ms.toFixed(0)} ms); archive exit ${arch.code} (${arch.ms.toFixed(0)} ms); export exit ${exp.code} (${exp.ms.toFixed(0)} ms): ${exp.out.trim().slice(0, 400)} ${exp.code ? exp.err.trim().slice(0, 300) : ""}; restore exit ${rest.code} (${rest.ms.toFixed(0)} ms); file ${existsSync(file) ? statSync(file).size + " bytes, " + readFileSync(file, "utf8").trim().split("\n").length + " lines" : "none"}`);
}
