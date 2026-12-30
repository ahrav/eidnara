// Seat h319: the same build against itself: every leaf of the fingerprints of replicate 1 against replicate 2.
import { readFileSync } from "node:fs";
import { S } from "./lib";
const a = JSON.parse(readFileSync(`${S}/out/fingerprints-r1.json`, "utf8")) as Record<string, unknown>;
const b = JSON.parse(readFileSync(`${S}/out/fingerprints-r2.json`, "utf8")) as Record<string, unknown>;
const leaves = (v: unknown, path: string, out: Map<string, string>): void => {
    if (v !== null && typeof v === "object" && !Array.isArray(v)) for (const [k, x] of Object.entries(v as Record<string, unknown>)) leaves(x, `${path}.${k}`, out);
    else out.set(path, JSON.stringify(v));
};
const differ = new Map<string, string[]>();
let same = 0;
let total = 0;
for (const cell of Object.keys(a)) {
    const la = new Map<string, string>();
    const lb = new Map<string, string>();
    leaves(a[cell], "", la);
    leaves(b[cell], "", lb);
    for (const [k, v] of la) {
        if (k === ".cell") continue;
        total += 1;
        const norm = (s: string | undefined): string => (s ?? "").replace(/mem_[0-9a-f]{32}/g, "mem_X").replace(/-r[12]/g, "-rN").replace(/01[0-9a-f]{6}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g, "SESSION").replace(/ses_\w+/g, "SESSION");
        if (norm(v) === norm(lb.get(k))) same += 1;
        else (differ.get(k) ?? differ.set(k, []).get(k))?.push(`${cell}: ${v.slice(0, 90)} | ${(lb.get(k) ?? "absent").slice(0, 90)}`);
    }
}
console.log(`leaves alike: ${same} of ${total}`);
for (const [k, cells] of [...differ].sort((x, y) => y[1].length - x[1].length)) console.log(`${k}: differs in ${cells.length} cells; e.g. ${cells[0]}`);
