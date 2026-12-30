// A replay by hand of steps 20 to 24 of fixtures-version-2/reach-refused-sets-nothing.json against a real gateway.
import { Gateway } from "./src/gateway.ts";
import { peek } from "./src/answers.ts";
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
const b = await ask("b", { bind: { request_id: "b", versions: [2], workspace: "a", principal: "p", host_session: "s", sources: ["s1"], operations: ["find", "read", "reach"] } });
const handle = typeof b === "string" ? "" : (b.root.m.find((m) => m.k === "handle")!.v as { s: string }).s;
Bun.spawnSync([bin!, "stop"]);
console.log(`${((performance.now() - t0) / 1000).toFixed(2)}s daemon stopped`);
await ask("r1", { reach: { request_id: "r1", handle, sources: [{ source: "s1", workspace: "b" }] } });
await Bun.sleep(300);
console.log(`gateway ended=${g.ended}`);
await ask("r2", { reach: { request_id: "r2", handle, sources: [{ source: "s1", workspace: "b" }] } });
await ask("f", { find: { request_id: "f", handle, query: "delta", sources: ["s1"], limit: 5, deadline_ms: 1000 } });
console.log("exit status", await g.close());
