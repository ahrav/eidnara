// Seat h299: one sentence of the second finding says no more than story 19 measured: bun fix-requests13.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-waits-under-the-old-name.md";
let t = readFileSync(file, "utf8");
const from = "It does not take a switched-off summarizer. In OpenCode it is the ordinary case for the last thing a person typed: a rule typed as the last line before OpenCode closes waits in the queue until the next session opens, and if a name was set meanwhile, that session is another queue's.";
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(from, "It does not take a switched-off summarizer. In OpenCode it is enough to close the terminal before the last message was read for memory: a rule typed as the last line before OpenCode closes waits in the queue until the next session opens, and if a name was set meanwhile, that session is another queue's.");
writeFileSync(file, t);
console.log("fixed");
