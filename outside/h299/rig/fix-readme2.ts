// Seat h299: the peer's logs stay with the research files; the README says so: bun fix-readme2.ts
import { readFileSync, writeFileSync } from "node:fs";
for (const file of ["/data/tsw/tmp/h299.VbNU/rig/README.md", "/data/tsw/checkout/outside/h299/README.md"]) {
    let t = readFileSync(file, "utf8");
    const from = "- `peer-logs-*.tar.gz`: every request that the scripted model was sent, by round.";
    if (!t.includes(from)) throw new Error(`anchor not found in ${file}`);
    t = t.replace(from, "- Every request that the scripted model was sent stands by round in `peer-logs-*.tar.gz` under\n  `~/research/outside/h299/` on the seat's host (22 MB), and not on this branch's head; the branch's first commit of\n  this directory holds the archives of the rounds up to 01:10 UTC.");
    writeFileSync(file, t);
}
let p = readFileSync("/data/tsw/tmp/h299.VbNU/rig/publish.sh", "utf8");
p = p.replaceAll('tar -czf "$D/peer-logs-', 'tar -czf "/home/tsw/research/outside/h299-peer-logs-').replace("rsync -a --delete --exclude reference.md", "rsync -a --delete --exclude reference.md --exclude 'peer-logs-*.tar.gz' --exclude result-draft.md");
writeFileSync("/data/tsw/tmp/h299.VbNU/rig/publish.sh", p);
console.log("fixed");
