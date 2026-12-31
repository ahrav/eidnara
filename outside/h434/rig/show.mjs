// node show.mjs <cell> [keys...]: one row of out/rows.json, whole
import { readFileSync } from "node:fs";
const rows = JSON.parse(readFileSync("/data/tsw/tmp/h434.YzKmzj/out/rows.json", "utf8"));
const [cell, ...keys] = process.argv.slice(2);
const r = rows.find((x) => x.cell === cell);
if (!r) { console.log("no row", cell); process.exit(0); }
const ks = keys.length ? keys : ["wrote", "toldAtOpen", "toldUnasked", "footer", "status", "doctorBehindSlip", "doctorAtEnd", "setupAgain", "fileChangedBySetupAgain", "daemonLog", "pluginLog", "captureJobs"];
console.log("=====", cell);
for (const k of ks) console.log(`${k}:`, typeof r[k] === "string" ? r[k] : JSON.stringify(r[k], null, 1));
