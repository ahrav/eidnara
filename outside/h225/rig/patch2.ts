// the seat's second edit of its scripted model: a correction typed as "No: from the main branch." is read as a model
// reads it beside the conversation, as the correction of the deploy rule, and quoted whole as the instructions ask.
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("peer.ts", "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 60)}`);
    t = t.replaceAll(a, b);
};
rep("const FACT = /deploy\\w*\\s+from/i;", "const FACT = /deploy\\w*\\s+from|^no[:,]\\s*from the \\w+ branch/i;");
writeFileSync("peer.ts", t);
