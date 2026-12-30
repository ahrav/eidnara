// Seat h299: repeat.ts compares the owner and the cells without the spacing, and leaves out the owner of a rule typed
// last, which the first pass did not read on disk: bun patch-repeat.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("repeat.ts", "utf8");
const from = `    } else if (/^zq/.test(line) && current) runs.get(current)?.push(line.replace(/; waits in queue of [^|;]+/g, "").replace(/ \\| /, " | "));`;
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(from, `    } else if (/^zq/.test(line) && current) runs.get(current)?.push(line.replace(/; waits in queue of [^|;]+/g, "").replace(/owner: waits in queue of [^|;]+/, "owner: no row").replace(/\\s*\\|\\s*/, " | ").replace(/(\\[last-typed[^\\]]*\\]) owner: [^|]*\\|/, "$1 |"));`);
writeFileSync("repeat.ts", t);
console.log("patched");
