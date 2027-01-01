// What a build that does not know the prototype's member answers to a `work` that holds it. Outside seat h545.
// usage: bun probe-room.ts <gateway argv...>
import { Gateway, bind } from "./host.ts";
const gw = new Gateway(process.argv.slice(2), "probe");
const b = await bind(gw, { versions: [2], workspace: "h545-probe-room", principal: "alice", host_session: "s-1", sources: ["memory"], operations: ["find", "read", "capture", "infer"] });
let offer = await gw.send("capture", { handle: b.handle, deadline_ms: 5000, offer: { parts: [{ id: "p-1", by: "user", text: "The probe's one part says that releases are tagged on Tuesdays." }] } });
for (let tries = 0; offer.outcome === "unavailable" && tries < 60; tries += 1) {
  await new Promise((resolve) => setTimeout(resolve, 250));
  offer = await gw.send("capture", { handle: b.handle, deadline_ms: 5000, offer: { parts: [{ id: "p-1", by: "user", text: "The probe's one part says that releases are tagged on Tuesdays." }] } });
}
console.log("offer ->", JSON.stringify(offer));
const withRoom = await gw.send("capture", { handle: b.handle, deadline_ms: 5000, work: { room_bytes: 16384 } });
const { system: _s, prompt: _p, ...shown } = withRoom as Record<string, unknown>;
console.log('work {"room_bytes":16384} ->', JSON.stringify(shown));
if (typeof withRoom.work_id === "string") console.log("result cancelled ->", JSON.stringify(await gw.send("capture", { handle: b.handle, deadline_ms: 5000, result: { work_id: withRoom.work_id, outcome: "cancelled" } })));
const plain = await gw.send("capture", { handle: b.handle, deadline_ms: 5000, work: {} });
const { system: _s2, prompt: _p2, ...shown2 } = plain as Record<string, unknown>;
console.log("work {} ->", JSON.stringify(shown2));
if (typeof plain.work_id === "string") console.log("result cancelled ->", JSON.stringify(await gw.send("capture", { handle: b.handle, deadline_ms: 5000, result: { work_id: plain.work_id, outcome: "cancelled" } })));
await gw.close();
