// Seat h299: tui.sh keeps the peer's own process id, so that its end stops the peer: bun patch-tui2.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("tui.sh", "utf8");
const from = '(cd $S/rig && nohup /usr/bin/bun peer.ts $S/peer-$cell $port > $S/peer-$cell.out 2>&1 & echo $! > $S/peer-$cell.pid)';
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(from, '/usr/bin/bun $S/rig/peer.ts $S/peer-$cell $port > $S/peer-$cell.out 2>&1 &\necho $! > $S/peer-$cell.pid');
writeFileSync("tui.sh", t);
console.log("patched");
