import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("probe.ts", "utf8");
const a = `    if (typeof pid === "number" && readFileSync(\`/proc/\${pid}/environ\`, "utf8").includes(dataRoot)) {`;
if (!t.includes(a)) throw new Error("not found");
t = t.replace(
    a,
    `    // The pid stands in the record that the daemon of this cell's own data root wrote behind the cell's start, and
    // the process is the product's host binary: it is the daemon that this cell's harness started.
    const began = Date.parse(String(out.began));
    const isOwn = typeof pid === "number" && Number((record as { written_at_ms?: number }).written_at_ms) >= began && readFileSync(\`/proc/\${pid}/cmdline\`, "utf8").includes("eidnara-host");
    if (typeof pid === "number" && isOwn) {`,
);
writeFileSync("probe.ts", t);
console.log("probe patched");
