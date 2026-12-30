import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/gw.ts`;
let s = readFileSync(f, "utf8");
const a = `} else if (scenario === "byhand") {`;
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, `} else if (scenario === "typo") {
    // The one who takes back misspells the alias: tied for tide.
    write([\`{"end":{"request_id":"e-typo","handle":"HANDLE","source":"tied"}}\`]);
    await until(3);
    write([find("f-after-typo")]);
    await until(4);
} else if (scenario === "byhand") {`);
writeFileSync(f, s);
