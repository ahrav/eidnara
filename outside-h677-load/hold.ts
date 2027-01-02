// Seat h677: hold an ordinary day's open things while other asks run: a Pi route and an OpenCode route of alice in one project,
// and two capture leases that are taken and not yet handed back (alice's and bob's), for <seconds>.
import { Gateway } from "./lib";
import { Wire } from "./wire";
const [root, projDir, secondsText] = process.argv.slice(2);
const dir = `${projDir}/proj-05`;
const held: Gateway[] = [];
for (const person of ["alice", "bob"]) {
  const g = new Gateway(root);
  await g.bind("proj-05", person, { directory: dir, existing_project: true, host_session: `hold-${person}` });
  const o = await g.send("capture", { deadline_ms: 5000, offer: { parts: [{ id: "h1", by: "user", text: `Rule qholdword${person}: in the cache of the hold, always keep the deploy notes before a release.` }, { id: "h2", by: "assistant", text: "Noted." }] } });
  const w = await g.send("capture", { deadline_ms: 5000, work: {} });
  console.log(`${person}: offer ${o.outcome}, work ${w.outcome} lease_ms ${w.lease_ms}`);
  held.push(g);
  (g as any).work = w;
}
const routes: Wire[] = [];
for (const harness of ["pi", "opencode"]) {
  const identity = { project_root: dir, harness, session: `hold-${harness}`, principal: "alice" };
  const wire = await Wire.connect(root, identity);
  const route = await wire.client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity, {});
  console.log(`${harness}: route open`);
  routes.push(wire);
  (wire as any).route = route;
}
console.log("HOLDING");
await Bun.sleep(Number(secondsText) * 1000);
for (const g of held) {
  const w = (g as any).work;
  if (w?.work_id) { const r = await g.send("capture", { deadline_ms: 5000, result: { work_id: w.work_id, outcome: "cancelled" } }); console.log(`result cancelled: ${r.outcome}`); }
  await g.close();
}
for (const wire of routes) await wire.close();
