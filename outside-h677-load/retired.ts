// Seat h677: do references that the host has retired still take places of the one read? Three memories, 8,300 references, the list; then every reference retired, the list again.
import { Gateway } from "./lib";
const [root, dir, phase] = process.argv.slice(2);
const g = new Gateway(root);
await g.bind("retired-ws", "alice", { directory: dir, existing_project: true, host_session: `retired-${phase}` });
const t0 = performance.now();
if (phase === "fill") {
  for (let i = 0; i < 3; i++) { const a = await g.write(`ret-mem-${i}`, { put: { content: { category: "PROJECT_RULES", summary: `Standing note ${i}: the breakwater light is tested on Fridays`, rationale: "" } } }); if (a.answer.outcome !== "written") console.log(JSON.stringify(a.answer)); }
  for (let n = 0; n < 8300; n++) { const a = await g.write(`ret-ref-${n}`, { refer: { key: `tickets/${n}`, revision: 1, order: 1, fields: [`ticket ${n}`] } }, "host_references"); if (a.answer.outcome !== "written") { console.log(JSON.stringify(a.answer)); break; } }
} else {
  const other: Record<string, number> = {};
  for (let n = 0; n < 8300; n++) { const a = await g.write(`ret-refx-${n}`, { retire: { key: `tickets/${n}`, revision: 1, order: 1 } }, "host_references"); const w = a.answer.outcome ?? a.answer.refusal; other[w] = (other[w] ?? 0) + 1; }
  console.log(JSON.stringify(other));
}
await g.close();
console.log(`${phase}: ${((performance.now() - t0) / 1000).toFixed(0)} s`);
