// Fourth edit of the peer: a typed line carries the product's tag (a section sign, a number, a section sign) ahead of its text.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/peer.ts";
let t = readFileSync(file, "utf8");
const a = `exec(l.trim())).filter(Boolean).at(-1);`;
if (t.split(a).length !== 3) throw new Error(`expected two places, found ${t.split(a).length - 1}`);
t = t.replaceAll(a, `exec(l.replace(/§\\d+§/g, "").trim())).filter(Boolean).at(-1);`);
writeFileSync(file, t);
console.log("edited");
