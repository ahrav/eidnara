// Seat h677: a key that alice may not see (bob's own record, an erased one, a retired one, another project's) against a key never written:
// Read, correct and retire as alice; the answers must be equal but for the request id.
import { Gateway, median } from "./lib";
import { tag } from "./gen";
const [root, projDir] = process.argv.slice(2);
const dir = (p: number) => `${projDir}/proj-${String(p).padStart(2, "0")}`;
const gb = new Gateway(root);
await gb.bind("proj-01", "bob", { directory: dir(1), existing_project: true, host_session: "hk-bob" });
const bobHit = (await gb.find(tag("b", 1, 2), 5)).answer.results?.[0];
await gb.close();
const g2 = new Gateway(root);
await g2.bind("proj-02", "alice", { directory: dir(2), existing_project: true, host_session: "hk-alice-2" });
const otherHit = (await g2.find(tag("a", 2, 2), 5)).answer.results?.[0];
await g2.close();
const ga = new Gateway(root);
await ga.bind("proj-01", "alice", { directory: dir(1), existing_project: true, host_session: "hk-alice" });
const own = (await ga.find(tag("a", 1, 2), 5)).answer.results?.[0];
const keys: [string, string, number][] = [
  ["never written", "mem_0123456789abcdef0123456789abcdef", 1],
  ["bob's own record in the same project", bobHit?.key, bobHit?.revision],
  ["alice's own record of another project", otherHit?.key, otherHit?.revision],
  ["alice's own record (control)", own?.key, own?.revision],
];
const strip = (a: any) => JSON.stringify({ ...a, request_id: undefined });
for (const [label, key, revision] of keys) {
  if (!key) { console.log(`${label}: no key`); continue; }
  const rd: number[] = [];
  let said = "";
  for (let i = 0; i < 15; i++) { const r = await ga.read(key, revision); rd.push(r.ms); said = strip(r.answer); }
  const c = await ga.write(`hk-cor-${label.length}-${key.slice(4, 10)}`, { correct: { key, revision, content: { category: "PROJECT_RULES", summary: "hidden key probe", rationale: "" } } });
  const t = await ga.write(`hk-ret-${label.length}-${key.slice(4, 10)}`, { retire: { key, revision } });
  console.log(`${label}: read ${said.slice(0, 80)} (${median(rd).toFixed(2)} ms, ${Math.min(...rd).toFixed(2)}..${Math.max(...rd).toFixed(2)}) | correct ${strip(c.answer)} | retire ${strip(t.answer)}`);
}
await ga.close();
