import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/teamhost.mjs`;
let s = readFileSync(f, "utf8");
s = s.replace("let busy = false;\nsetInterval(async () => {\n    if (busy) return;", "let busy = false;\nlet closing = false;\nsetInterval(async () => {\n    if (busy || closing) return;");
s = s.replace('process.stdin.on("end", () => {\n', 'process.stdin.on("end", () => {\n    closing = true;\n');
writeFileSync(f, s);
