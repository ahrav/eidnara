// Mends three places of the matrix's third part.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-matrix-3.md";
let t = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
rep("(the README says so, L88-93)", "(the README says so, L75-83)");
rep("the scripted model refused the next one and each of the ten after it (`ContextOverflowError`, `Input is too long for requested model.`), since nothing else compacts here;", "the scripted model refused each of the next ten (`ContextOverflowError`, `Input is too long for requested model.`), since nothing else compacts here;");
rep("OpenCode compacted by itself (turn 24: 638,816 bytes and 27 messages, then 145,646 and 7).", "OpenCode compacted by itself, at turns 13 and 24 (639,598 bytes and 27 messages, then 145,646 and 7).");
writeFileSync(f, t);
console.log("mended");
