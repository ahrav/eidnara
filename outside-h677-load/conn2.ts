// Seat h677: with sixteen gateways bound, what a harness session's route (the plugins' own host client) and the plugins' list are told.
import { Gateway, ROOM } from "./lib";
import { Wire } from "./wire";
import { createKernelClient } from "/data/tsw/checkout/packages/opencode-plugin/src/hooks/context/kernel-transport.ts";
import { renderMemoryList, parseMemoryListArgs } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/memory-list.ts";
const [root, projDir] = process.argv.slice(2);
const held: Gateway[] = [];
for (let i = 1; i <= 16; i++) {
  const g = new Gateway(root);
  await g.bind(`conn2-ws-${i}`, "alice", { host_session: `conn2-${i}`, sources: ["memory"], operations: ["find", "read"] });
  held.push(g);
}
console.log("16 gateways bound");
const identity = { project_root: `${projDir}/proj-01`, harness: "pi", session: "conn2-pi" };
let t0 = performance.now();
try {
  const wire = await Wire.connect(root, identity);
  const { answer } = await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false }, 15000);
  console.log(`seventeenth, a harness route: answered, state ${JSON.stringify((answer as any).state)} rows ${(answer as any).rows?.length} (${(performance.now() - t0).toFixed(0)} ms)`);
  await wire.close();
} catch (e: any) {
  console.log(`seventeenth, a harness route (${(performance.now() - t0).toFixed(0)} ms): ${e?.name}: ${String(e?.message ?? e).slice(0, 400)} code=${e?.code} kind=${e?.kind}`);
}
t0 = performance.now();
try {
  const client = createKernelClient({ sessionId: "conn2-list", projectRoot: `${projDir}/proj-01`, config: { host: { connection_file: `${root}/eidnara/run/connection.json` } } as any });
  const list = await renderMemoryList({ client, projectRoot: `${projDir}/proj-01`, request: parseMemoryListArgs("list")! });
  console.log(`the list as the seventeenth (${(performance.now() - t0).toFixed(0)} ms): ${list?.title}: ${(list?.text ?? "").split("\n")[0].slice(0, 300)}`);
} catch (e: any) { console.log(`the list threw: ${String(e?.message ?? e).slice(0, 300)}`); }
for (const g of held) { try { g.proc.kill(); } catch {} }
process.exit(0);
