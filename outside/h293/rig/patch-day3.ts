import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("day.ts", "utf8");
const a = `    if (process.env.H293_PT) c.protected_tags = Number(process.env.H293_PT);`;
if (!t.includes(a)) throw new Error("not found");
t = t.replace(a, `${a}\n    // H293_XT: execute_threshold_percentage of the user's file (65 where it is not set).\n    if (process.env.H293_XT) c.execute_threshold_percentage = Number(process.env.H293_XT);`);
writeFileSync("day.ts", t);
console.log("day patched 3");
