// Seat h299: check.ts also judges the rows of the act d (a rule on the deploy branch): bun patch13.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("check.ts", "utf8");
const from = "            const made = /^(c|n|w|q):(.+)$/.exec(a.act);\n            if (made) written.add(made[2] as string);";
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(from, "            const made = /^(c|n|w|q):(.+)$/.exec(a.act);\n            if (made) written.add(made[2] as string);\n            if (/^d:/.test(a.act)) written.add(a.act.split(\":\")[2] as string);");
writeFileSync("check.ts", t);
console.log("patched");
