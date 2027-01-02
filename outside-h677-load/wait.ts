// Seat h677: the waiting places of capture. Parts are handed in and no work is asked for, as where the host's model is away.
// usage: bun run wait.ts <root> <projects dir>
import { Gateway, hostCmd, ROOM } from "./lib";
const [root, projDir] = process.argv.slice(2);
const dirOf = (p: number) => `${projDir}/proj-${String(p).padStart(2, "0")}`;
const wsOf = (p: number) => `proj-${String(p).padStart(2, "0")}`;
async function fill(person: string, p: number, label: string, maxOffers = 40) {
  const said: string[] = [];
  let accepted = 0;
  for (let n = 0; n < maxOffers; n++) {
    const g = new Gateway(root, [], `${ROOM}/wait-${label}.err`);
    await g.bind(wsOf(p), person, { directory: dirOf(p), existing_project: true, host_session: `wait-${label}-${n}` });
    const parts = Array.from({ length: 32 }, (_, k) => ({ id: `m${k}`, by: "user", text: `Waiting ${label} session ${n} message ${k}: please keep the tide table in mind.` }));
    const o = await g.timed("capture", { deadline_ms: 5000, offer: { parts } });
    await g.close();
    const word = o.answer.outcome ?? o.answer.refusal;
    if (word === "accepted") accepted++;
    if (said.at(-1) !== word) said.push(`offer ${n + 1}: ${word} (${o.ms.toFixed(0)} ms)`);
    if (word !== "accepted") break;
  }
  console.log(`${label}: ${person} in ${wsOf(p)}: ${accepted} offers of 32 parts accepted (${accepted * 32} parts); ${said.join("; ")}`);
  return accepted;
}
await fill("alice", 1, "alice-p1");
// One part more for alice in the same project, from another session.
{
  const g = new Gateway(root);
  await g.bind(wsOf(1), "alice", { directory: dirOf(1), existing_project: true, host_session: "wait-alice-one-more" });
  const o = await g.timed("capture", { deadline_ms: 5000, offer: { parts: [{ id: "x1", by: "user", text: "From now on always check the tide table before sailing." }] } });
  console.log(`alice, one part more in proj-01: ${JSON.stringify(o.answer)}`);
  const f = await g.find("tide table");
  console.log(`alice, Find "tide table" meanwhile: ${(f.answer.results ?? []).length} results ${JSON.stringify(f.answer.sources)}`);
  await g.close();
}
// The same person in another project still has room.
await fill("alice", 2, "alice-p2", 2);
// Bob fills the rest of the daemon's places in other projects.
for (let p = 3; p <= 9; p++) await fill("bob", p, `bob-p${p}`);
await fill("bob", 10, "bob-p10", 3);
// Now alice in a project where nothing of hers waits.
{
  const g = new Gateway(root, [], `${ROOM}/wait-alice-p11.err`);
  await g.bind(wsOf(11), "alice", { directory: dirOf(11), existing_project: true, host_session: "wait-alice-p11" });
  const o = await g.timed("capture", { deadline_ms: 5000, offer: { parts: [{ id: "y1", by: "user", text: "From now on always reef the sails before the harbor mouth." }] } });
  console.log(`alice, one part in proj-11 where nothing of hers waits: ${JSON.stringify(o.answer)} (${o.ms.toFixed(0)} ms)`);
  const w = await g.timed("capture", { deadline_ms: 5000, work: {} });
  console.log(`alice, work in proj-11: ${JSON.stringify(w.answer).slice(0, 200)}`);
  await g.close();
}
const projects = await hostCmd(root, ["status"]);
console.log(`host status: ${projects.out.slice(0, 200)}`);
