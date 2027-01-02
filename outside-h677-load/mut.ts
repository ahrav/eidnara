// Seat h677: the writing acts of one person's day, timed. Each run uses tags of its own (<run> letter), so it can be run once per size.
// usage: bun run mut.ts <root> <projects dir> <person> <project> <run letter> <count>
import { Gateway, median } from "./lib";
import { statementText, tag, scriptedModel } from "./gen";
const [root, projDir, person, pText, run, countText] = process.argv.slice(2);
const p = Number(pText), count = Number(countText ?? 15);
const me = person === "alice" ? "a" : "b";
const dir = `${projDir}/proj-${String(p).padStart(2, "0")}`, ws = `proj-${String(p).padStart(2, "0")}`;
const t: Record<string, number[]> = {};
const add = (k: string, ms: number) => (t[k] ??= []).push(ms);
const stats = { statements: 0, replaced: 0, unreplaced: 0 };
let promptBytes: number[] = [], existing: number[] = [];
// New statements, then corrections of statements that stand since the person's first wave (index 2 mod 3, never corrected, never erased).
for (let i = 0; i < count; i++) {
  for (const kind of ["rule", "corr"]) {
    const g = new Gateway(root);
    const t0 = performance.now();
    await g.bind(ws, person, { directory: dir, existing_project: true, host_session: `mut-${run}-${kind}-${i}` });
    add("bind", performance.now() - t0);
    const text = kind === "rule" ? statementText(run, p, 30000 + i, 0) : statementText(me, p, 5 + 3 * (i + (run.charCodeAt(0) % 7) * count), 1 + (run.charCodeAt(0) % 5));
    const o = await g.timed("capture", { deadline_ms: 5000, offer: { parts: [{ id: "m1", by: "user", text }, { id: "m2", by: "assistant", text: "Noted." }] } });
    add(`offer`, o.ms);
    const w = await g.timed("capture", { deadline_ms: 5000, work: {} });
    add(`work`, w.ms);
    if (w.answer.outcome === "work") {
      promptBytes.push(w.answer.prompt.length);
      existing.push(JSON.parse(w.answer.prompt).existing_memories?.length ?? 0);
      const before = { ...stats };
      const r = await g.timed("capture", { deadline_ms: 5000, result: { work_id: w.answer.work_id, output: scriptedModel(w.answer.prompt, stats) } });
      add(`result ${kind}`, r.ms);
      if (kind === "corr" && stats.unreplaced > before.unreplaced) console.log(`unreplaced: ${text.slice(0, 60)}`);
    } else console.log(`no work: ${JSON.stringify(w.answer)}`);
    await g.close();
  }
}
const g = new Gateway(root);
await g.bind(ws, person, { directory: dir, existing_project: true, host_session: `mut-${run}-tools` });
for (let i = 0; i < count; i++) {
  const a = await g.write(`mut-${run}-put-${i}`, { put: { content: { category: "PROJECT_RULES", summary: statementText(run, p, 31000 + i, 0).replace(/^Rule /, "Note "), rationale: "" } } });
  add("write put", a.ms);
  const b = await g.write(`mut-${run}-cor-${i}`, { correct: { key: a.answer.key, revision: a.answer.revision, content: { category: "PROJECT_RULES", summary: statementText(run, p, 31000 + i, 1).replace(/^Correction for /, "Note corrected "), rationale: "" } } });
  add("write correct", b.ms);
  const c = await g.write(`mut-${run}-ret-${i}`, { retire: { key: b.answer.key, revision: b.answer.revision } });
  add("write retire", c.ms);
  if (c.answer.outcome !== "written") console.log(`retire: ${JSON.stringify(c.answer)}`);
  const d = await g.write(`mut-${run}-ref-${i}`, { refer: { key: `docs/mut/${run}-${i}`, revision: 1, order: 1, fields: ["mut probe", "team"] } }, "host_references");
  add("refer", d.ms);
  const e = await g.write(`mut-${run}-refr-${i}`, { retire: { key: `docs/mut/${run}-${i}`, revision: 1, order: 1 } }, "host_references");
  add("refer retire", e.ms);
}
await g.close();
const out: Record<string, string> = {};
for (const [k, v] of Object.entries(t)) out[k] = `${median(v).toFixed(2)} (${Math.min(...v).toFixed(2)}..${Math.max(...v).toFixed(2)}, n=${v.length})`;
console.log(JSON.stringify({ run, person, project: p, ms: out, corrections: { replaced: stats.replaced, unreplaced: stats.unreplaced }, promptBytesMedian: median(promptBytes), existingMemoriesMedian: median(existing), existingMax: Math.max(...existing) }, null, 1));
