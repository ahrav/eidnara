// A replay by hand of steps 35 to 38 of fixtures-version-2/end-of-an-alias.json against a real gateway:
// a binding that reached an alias, the daemon stopped, an `end` of the alias, then a Find and a Read.
import { Gateway } from "./src/gateway.ts";
const [bin] = process.argv.slice(2);
const g = new Gateway([bin!, "gateway"], process.env.H325_GATEWAY_LOG);
const t0 = performance.now();
const ask = async (id: string, line: object) => {
  const at = performance.now();
  const got = await g.send(id, JSON.stringify(line), 70_000, (p) => p, () => "NO ANSWER (the host's own outcome)", "wait");
  const text = typeof got === "string" ? got : JSON.stringify(got.refused ?? Object.fromEntries(got.root.m.map((m) => [m.k, (m.v as { s?: string }).s ?? "…"])));
  console.log(`${((at - t0) / 1000).toFixed(2)}s +${(performance.now() - at).toFixed(0)}ms ${id}: ${text.slice(0, 160)} ended=${g.ended}`);
  return got;
};
const b = await ask("b", { bind: { request_id: "b", versions: [2], workspace: "a", principal: "p", host_session: "s", sources: ["memory", "north"], operations: ["find", "read", "reach", "end"] } });
const handle = typeof b === "string" ? "" : (b.root.m.find((m) => m.k === "handle")!.v as { s: string }).s;
await ask("r", { reach: { request_id: "r", handle, sources: [{ source: "north", workspace: "b" }] } });
await ask("f0", { find: { request_id: "f0", handle, query: "delta echo", sources: ["memory", "north"], limit: 2, deadline_ms: 1000 } });
Bun.spawnSync([bin!, "stop"]);
console.log(`${((performance.now() - t0) / 1000).toFixed(2)}s daemon stopped`);
await ask("e", { end: process.env.H325_WHOLE ? { request_id: "e", handle } : { request_id: "e", handle, source: "north" } });
await Bun.sleep(300);
console.log(`gateway ended=${g.ended}`);
await ask("f1", { find: { request_id: "f1", handle, query: "delta echo", sources: ["memory", "north"], limit: 2, deadline_ms: 1000 } });
await Bun.sleep(300);
console.log(`gateway ended=${g.ended}`);
await ask("rd", { read: { request_id: "rd", handle, source: "north", key: "k", revision: 1, deadline_ms: 1000 } });
console.log("exit status", await g.close());
