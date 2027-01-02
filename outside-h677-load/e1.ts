// E1: only hidden records are added between equal asks of alice. Gateway Find under versions 1 and 2, several scan bounds.
import { Gateway, seed, ROOM, resultKeys, reports } from "./lib";
const root = process.argv[2] ?? `${ROOM}/r1`;
const ws = process.argv[3] ?? "ws-e1";
const other = ws + "-other";
const log = (...a: unknown[]) => console.log(...a);
const mem = (summary: string, kind = "user") => ({ category: "DECISION", summary, rationale: "", source_kind: kind, lineage: "h677" });

async function ask(tag: string) {
  const out: Record<string, string> = {};
  for (const bound of ["default", "64", "41", "40", "39", "32"]) {
    for (const v of [2, 1]) {
      const args = bound === "default" ? [] : ["--scan-bound", bound];
      const g = new Gateway(root, args);
      await g.bind(ws, "alice", v === 1 ? { versions: [1], sources: ["memory"], operations: ["find", "read"] } : {});
      const f = await g.find("harbor", 32);
      const keys = (f.answer.results ?? []).map((r: any) => r.key + "@" + r.revision);
      out[`v${v} bound=${bound}`] = `${keys.length} results | ${reports(f.answer)} | ${Bun.hash(keys.join(",")).toString(16)}`;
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
// Visible to alice: 20 records of the workspace and 20 of her own.
for (let i = 0; i < 20; i++) {
  const w = await ga.write(`e1-ws-${i}`, { put: { content: { category: "DECISION", summary: `harbor workspace rule ${i}: berth ${i} is kept free`, rationale: "" } } });
  if (w.answer.outcome !== "written") throw new Error(JSON.stringify(w.answer));
}
for (let i = 0; i < 20; i++) {
  const s = await seed(root, { workspace: ws, author: "alice", own: true, write: { put: { name: `e1-alice-${i}`, memory: mem(`harbor note of alice ${i}: quay ${i} is hers`) } } });
  if (s.code !== 0) throw new Error(JSON.stringify(s));
}
const base = await ask("phase 0: 20 workspace records and 20 of alice's own, all holding the term");

// K1: bob's own records, newer, holding the term.
let t0 = performance.now();
for (let i = 0; i < 100; i++) {
  const s = await seed(root, { workspace: ws, author: "bob", own: true, write: { put: { name: `e1-bob-${i}`, memory: mem(`harbor note of bob ${i}: private ledger ${i}`) } } });
  if (s.code !== 0) throw new Error(JSON.stringify(s));
}
log(`100 seeds took ${(performance.now() - t0).toFixed(0)} ms`);
const k1 = await ask("phase 1: + 100 records of bob's own");
diff(base, k1, "K1 bob's own");

// K2: retired workspace records.
for (let i = 0; i < 100; i++) {
  const w = await ga.write(`e1-ret-${i}`, { put: { content: { category: "DECISION", summary: `harbor retired rule ${i}`, rationale: "" } } });
  const r = await ga.write(`e1-ret-r-${i}`, { retire: { key: w.answer.key, revision: w.answer.revision } });
  if (r.answer.outcome !== "written") throw new Error(JSON.stringify(r.answer));
}
const k2 = await ask("phase 2: + 100 retired records");
diff(k1, k2, "K2 retired");

// K3: records corrected three times each, whose earlier versions hold the term and whose head does not.
for (let i = 0; i < 100; i++) {
  let w = await ga.write(`e1-cor-${i}`, { put: { content: { category: "DECISION", summary: `harbor first wording ${i}`, rationale: "" } } });
  for (let c = 0; c < 3; c++) {
    const last = c === 2;
    w = await ga.write(`e1-cor-${i}-${c}`, { correct: { key: w.answer.key, revision: w.answer.revision, content: { category: "DECISION", summary: last ? `dockside final wording ${i}` : `harbor wording ${i} take ${c}`, rationale: "" } } });
    if (w.answer.outcome !== "written") throw new Error(JSON.stringify(w.answer));
  }
}
const k3 = await ask("phase 3: + 100 records whose three earlier versions hold the term and whose head does not");
diff(k2, k3, "K3 earlier versions");

// K4: another workspace's records.
const go = new Gateway(root);
await go.bind(other, "alice");
for (let i = 0; i < 100; i++) {
  const w = await go.write(`e1-oth-${i}`, { put: { content: { category: "DECISION", summary: `harbor rule of another workspace ${i}`, rationale: "" } } });
  if (w.answer.outcome !== "written") throw new Error(JSON.stringify(w.answer));
}
await go.close();
const k4 = await ask("phase 4: + 100 records of another workspace");
diff(k3, k4, "K4 other workspace");
await ga.close();
