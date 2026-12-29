// Second edit of the peer: a summarizer that answers prose where the file "badsummary" stands in the peer's directory.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/peer.ts";
let t = readFileSync(file, "utf8");
const a = `if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: shortSummary(all) } };`;
if (!t.includes(a)) throw new Error("missing");
t = t.replace(a, `if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: existsSync(join(DIR, "badsummary")) ? "I am sorry, I cannot summarize this." : shortSummary(all) } };`);
writeFileSync(file, t);
console.log("edited");
