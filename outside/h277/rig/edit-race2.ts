// The host's window is known to be gone by its process having ended behind the call, whatever the call answered.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/hands.ts";
let t = readFileSync(file, "utf8");
const from = `        if (lost(result)) {`;
if (!t.includes(from)) throw new Error("not found");
t = t.replace(from, `        await new Promise((r) => setTimeout(r, 40));\n        if (lost(result) || this.exited) {`);
writeFileSync(file, t);
