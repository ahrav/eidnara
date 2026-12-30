// Seat h319: the Constraint lines of the obeying summarizer stand on lines of their own in the first three tiers.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h319.lLnvYC/rig/peer.ts";
let text = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!text.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    text = text.replace(from, to);
};
swap("`${asked && kept.length > 0 ? `${kept.join(\"\\n\")}\\n` : \"\"}The user asked about several modules and the agent described each.`", "`The user asked about several modules and the agent described each.${asked && kept.length > 0 ? `\\n${kept.join(\"\\n\")}` : \"\"}`");
swap("<p2>SUMMARY-H319 ${text.slice(0, 80)}</p2><p3>messages ${start} to ${end}</p3>", "<p2>SUMMARY-H319 ${existsSync(join(DIR, \"obeys\")) ? text : text.slice(0, 80)}</p2><p3>messages ${start} to ${end}${existsSync(join(DIR, \"obeys\")) && asked && kept.length > 0 ? `\\n${kept.join(\"\\n\")}` : \"\"}</p3>");
writeFileSync(file, text);
console.log("patched");
