import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("day.ts", "utf8");
const a = `    if (process.env.H293_TTL) c.cache_ttl = process.env.H293_TTL;`;
if (!t.includes(a)) throw new Error("not found");
t = t.replace(a, `${a}\n    // H293_PT: protected_tags of the user's file (20 where it is not set).\n    if (process.env.H293_PT) c.protected_tags = Number(process.env.H293_PT);`);
writeFileSync("day.ts", t);
console.log("day patched 2");
