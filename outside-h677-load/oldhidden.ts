// Seat h677: on the store that an earlier release wrote, now served by the tip: first records of alice's own (phase "own"),
// then only records that alice may not see (phase "hidden").
import { Gateway } from "./lib";
import { statementText, scriptedModel, tag } from "./gen";
const [root, phase] = process.argv.slice(2);
const stats = { statements: 0, replaced: 0, unreplaced: 0 };
const count: Record<string, number> = {};
const note = (k: string) => { count[k] = (count[k] ?? 0) + 1; };
async function sessions(ws: string, person: string, who: string, p: number, n: number, corrections: number) {
  for (let i = 0; i < n + corrections; i++) {
    const g = new Gateway(root);
    await g.bind(ws, person, { host_session: `oh-${who}-${p}-${i}` });
    const text = i < n ? statementText(who, p, i, 0) : statementText(who, p, (i - n) * 2, 1);
    const o = await g.send("capture", { deadline_ms: 5000, offer: { parts: [{ id: "m1", by: "user", text }, { id: "m2", by: "assistant", text: "Noted." }] } });
    if (o.outcome !== "accepted") note(`offer:${o.outcome ?? o.refusal}`);
    for (let k = 0; k < 4; k++) {
      const w = await g.send("capture", { deadline_ms: 5000, work: {} });
      if (w.outcome !== "work") { if (k === 0) note(`work:${w.outcome ?? w.refusal}`); break; }
      const r = await g.send("capture", { deadline_ms: 5000, result: { work_id: w.work_id, output: scriptedModel(w.prompt, stats) } });
      note(`result:${r.outcome ?? r.refusal}`);
    }
    await g.close();
  }
}
async function workspace(p: number) {
  const ws = `old-ws-${p}`;
  if (phase === "own") {
    await sessions(ws, "alice", "a", p, 40, 10);
    const g = new Gateway(root);
    await g.bind(ws, "alice", { host_session: `oh-a-tools-${p}` });
    for (let i = 0; i < 200; i++) { const a = await g.write(`oh-a-ref-${p}-${i}`, { refer: { key: `docs/${p}/a-${i}`, revision: 1, order: 1, fields: [`${i % 4 === 0 ? "deploy" : "plan"} document ${i}`, "team north"] } }, "host_references"); note(`refer:${a.answer.outcome ?? a.answer.refusal}`); }
    await g.close();
    return;
  }
  await sessions(ws, "bob", "b", p, 100, 30);
  const g = new Gateway(root);
  await g.bind(ws, "bob", { host_session: `oh-b-tools-${p}` });
  for (let i = 0; i < 300; i++) { const a = await g.write(`oh-b-ref-${p}-${i}`, { refer: { key: `docs/${p}/b-${i}`, revision: 1, order: 1, fields: [`deploy document ${i} of bob`, "team north"] } }, "host_references"); note(`refer:${a.answer.outcome ?? a.answer.refusal}`); }
  for (let i = 0; i < 100; i++) {
    const a = await g.write(`oh-ret-${p}-${i}`, { put: { content: { category: "PROJECT_RULES", summary: `Note retired ${i}: deploy harbor review importer pj of ${tag("o", p, 2)}`, rationale: "" } } });
    const r = await g.write(`oh-ret-x-${p}-${i}`, { retire: { key: a.answer.key, revision: a.answer.revision } });
    note(`retire:${r.answer.outcome ?? r.answer.refusal}`);
  }
  for (let i = 0; i < 100; i++) {
    let w = await g.write(`oh-cor-${p}-${i}`, { put: { content: { category: "PROJECT_RULES", summary: `Note early ${i}: deploy harbor review importer lantern`, rationale: "" } } });
    for (let c = 0; c < 3; c++) w = await g.write(`oh-cor-${p}-${i}-${c}`, { correct: { key: w.answer.key, revision: w.answer.revision, content: { category: "PROJECT_RULES", summary: c === 2 ? `Entry final ${i} about the dockside` : `Note early ${i} take ${c}: deploy harbor review importer`, rationale: "" } } });
    note(`correct:${w.answer.outcome ?? w.answer.refusal}`);
  }
  await g.close();
  const go = new Gateway(root);
  await go.bind(`old-other-${p}`, "alice", { host_session: `oh-other-${p}` });
  for (let i = 0; i < 100; i++) { const a = await go.write(`oh-oth-${p}-${i}`, { put: { content: { category: "PROJECT_RULES", summary: `Note of another workspace ${i}: deploy harbor review importer`, rationale: "" } } }); note(`other:${a.answer.outcome ?? a.answer.refusal}`); }
  await go.close();
}
const t0 = performance.now();
await Promise.all([1, 2, 3].map(workspace));
console.log(JSON.stringify({ phase, secs: Math.round((performance.now() - t0) / 1000), stats, count }));
