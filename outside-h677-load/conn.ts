// Seat h677: how many gateways one daemon binds at once, and what the next one is told.
import { Gateway, hostCmd, ROOM } from "./lib";
import { readFileSync } from "node:fs";
const root = process.argv[2];
const held: Gateway[] = [];
for (let i = 1; i <= 20; i++) {
  const err = `${ROOM}/conn-${i}.err`;
  const g = new Gateway(root, [], err);
  const t0 = performance.now();
  let said = "";
  try {
    const line = await Promise.race([g.raw(JSON.stringify({ bind: { request_id: `b-${i}`, versions: [1, 2], workspace: `conn-ws-${i}`, principal: "alice", host_session: `conn-${i}`, sources: ["memory"], operations: ["find", "read"] } })), new Promise<string>((_, rej) => setTimeout(() => rej(new Error("no answer in 15 s")), 15000))]);
    said = line.slice(0, 200);
  } catch (e) { said = String(e).slice(0, 200); }
  const ms = performance.now() - t0;
  let log = "";
  try { log = readFileSync(err, "utf8").trim().split("\n").slice(-2).join(" | ").slice(0, 400); } catch {}
  console.log(`gateway ${i}: ${ms.toFixed(0)} ms: ${said}\n    log: ${log}`);
  held.push(g);
}
const st = await hostCmd(root, ["status"]);
console.log("status with 20 launched:", st.out.slice(0, 300));
for (const g of held) { try { g.proc.kill(); } catch {} }
