// Seat h331: the two runs of one build against each other: bun aa2.ts
import { readFileSync } from "node:fs";
import { S } from "./lib";
const a = JSON.parse(readFileSync(`${S}/out/fingerprints-r1.json`, "utf8")) as Record<string, unknown>;
const b = JSON.parse(readFileSync(`${S}/out/fingerprints-r2.json`, "utf8")) as Record<string, unknown>;
const flat = (v: unknown, p: string, out: Record<string, string>): void => {
    if (v !== null && typeof v === "object") for (const [k, x] of Object.entries(v as Record<string, unknown>)) flat(x, `${p}.${k}`, out);
    else out[p] = String(v).replaceAll("-r1", "-rN").replaceAll("-r2", "-rN").replace(/\d{1,2}:\d\d (AM|PM)/g, "T").replace(/eidnara\/[0-9a-zA-Z/._-]*objects\/[0-9a-f/]+/g, "OBJ").replace(/m[12]-\d+/g, "LANE").replace(/ses_[0-9a-f]+/g, "SES").replace(/last active \d+s ago/g, "ACTIVE").replace(/pending \(\d+s\)/g, "pending (Ns)");
};
let same = 0;
const diff: string[] = [];
for (const cell of Object.keys(a)) {
    const fa: Record<string, string> = {};
    const fb: Record<string, string> = {};
    flat(a[cell], "", fa);
    flat(b[cell.replace("-r1", "-r2")], "", fb);
    for (const k of new Set([...Object.keys(fa), ...Object.keys(fb)])) {
        if (fa[k] === fb[k]) same += 1;
        else diff.push(`${cell}${k}: ${String(fa[k]).slice(0, 140)} | ${String(fb[k]).slice(0, 140)}`);
    }
}
console.log(`alike ${same}, different ${diff.length}`);
for (const d of diff) console.log(d);
