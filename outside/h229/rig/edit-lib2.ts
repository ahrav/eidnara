// Edit of the lib: another Pi first on the PATH of a cell, by H229_PI_BIN in the environment of the cell's program.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/lib.ts";
let t = readFileSync(file, "utf8");
const a = "        PATH: `/opt/node/line-24/bin:${S}/i/node_modules/.bin:${S}/h/g/bin:/usr/local/bin:/usr/bin:/bin`,";
if (!t.includes(a)) throw new Error("missing");
t = t.replace(a, "        PATH: `/opt/node/line-24/bin:${S}/i/node_modules/.bin:${process.env.H229_PI_BIN ? `${process.env.H229_PI_BIN}:` : \"\"}${S}/h/g/bin:/usr/local/bin:/usr/bin:/bin`,");
writeFileSync(file, t);
console.log("edited");
