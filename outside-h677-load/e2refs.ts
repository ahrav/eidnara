// Seat h677: only hidden references are added between equal asks of alice: Find of host_references under several scan bounds.
import { Gateway, reports } from "./lib";
const [root, ws] = process.argv.slice(2);
const log = (...a: unknown[]) => console.log(...a);
async function ask(tag: string) {
  const out: Record<string, string> = {};
  for (const bound of ["default", "64", "41", "40", "39", "32", "8"]) {
    for (const [name, query, sources] of [["refs", "ticket", ["host_references"]], ["refs two words", "ticket north", ["host_references"]], ["refs+memory", "ticket", ["memory", "host_references"]]] as [string, string, string[]][]) {
      const g = new Gateway(root, bound === "default" ? [] : ["--scan-bound", bound]);
      await g.bind(ws, "alice");
      const f = await g.find(query, 32, sources);
      const keys = (f.answer.results ?? []).map((r: any) => `${r.source}:${r.key}@${r.revision}`);
      out[`${name} bound=${bound}`] = `${keys.length} results | ${reports(f.answer)} | ${Bun.hash(keys.join(",")).toString(16)}`;
      await g.close();
    }
  }
  log(`--- ${tag}`);
  for (const [k, v] of Object.entries(out)) log(`  ${k}: ${v}`);
  return out;
}
function diff(a: Record<string, string>, b: Record<string, string>, tag: string) {
  let n = 0;
  for (const k of Object.keys(a)) if (a[k] !== b[k]) { n++; log(`  DIFF ${tag} ${k}: before [${a[k]}] after [${b[k]}]`); }
  log(`  ${tag}: ${n} of ${Object.keys(a).length} asks differ`);
}
const ga = new Gateway(root);
await ga.bind(ws, "alice");
const refer = async (g: Gateway, id: string, key: string, order: number, fields: string[]) => {
  const a = await g.write(id, { refer: { key, revision: 1, order, fields } }, "host_references");
  if (a.answer.outcome !== "written") throw new Error(JSON.stringify(a.answer));
};
// Visible: 40 references of alice that hold the word, every fourth also "north"; 5 memories of the workspace that hold it.
for (let i = 0; i < 40; i++) await refer(ga, `r-vis-${i}`, `vis/${i}`, 1, [`ticket ${i} of the quay`, i % 4 === 0 ? "team north" : "team south"]);
for (let i = 0; i < 5; i++) await ga.write(`m-vis-${i}`, { put: { content: { category: "FACT", summary: `the ticket board ${i} hangs in the hall`, rationale: "" } } });
const base = await ask("phase 0: 40 references of alice and 5 memories hold the word");
// K1: 200 references handed in and retired.
for (let i = 0; i < 200; i++) {
  await refer(ga, `r-ret-${i}`, `ret/${i}`, 1, [`ticket ${i} retired north`]);
  const r = await ga.write(`r-ret-x-${i}`, { retire: { key: `ret/${i}`, revision: 1, order: 1 } }, "host_references");
  if (r.answer.outcome !== "written") throw new Error(JSON.stringify(r.answer));
}
const k1 = await ask("phase 1: + 200 references handed in and retired");
diff(base, k1, "K1 retired references");
// K2: 200 references whose first hand-in held the word and whose second, at a higher order, does not.
for (let i = 0; i < 200; i++) {
  await refer(ga, `r-old-${i}`, `old/${i}`, 1, [`ticket ${i} first fields north`]);
  await refer(ga, `r-old-2-${i}`, `old/${i}`, 2, [`invoice ${i} second fields`]);
}
const k2 = await ask("phase 2: + 200 references whose earlier hand-in held the word");
diff(k1, k2, "K2 earlier hand-ins");
// K3: 200 references of bob in the same workspace.
const gb = new Gateway(root);
await gb.bind(ws, "bob");
for (let i = 0; i < 200; i++) await refer(gb, `r-bob-${i}`, `bob/${i}`, 1, [`ticket ${i} of bob north`]);
await gb.close();
const k3 = await ask("phase 3: + 200 references of bob");
diff(k2, k3, "K3 bob's references");
await ga.close();
