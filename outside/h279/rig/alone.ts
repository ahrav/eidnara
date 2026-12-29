// Seat h279: each capability alone against the run with all four off: the leaves of the fingerprint that differ.
import { readFileSync } from "node:fs";
import { S } from "./lib";
const leaves = (v: unknown, path: string, out: Map<string, string>): void => {
    if (v !== null && typeof v === "object" && !Array.isArray(v)) for (const [k, x] of Object.entries(v as Record<string, unknown>)) leaves(x, `${path}.${k}`, out);
    else out.set(path, JSON.stringify(v));
};
const norm = (s: string | undefined): string => (s ?? "absent").replace(/mem_[0-9a-f]{32}/g, "mem_X").replace(/(pi|oc)-[01]{4}-r[12]/g, "CELL").replace(/\d+:\d+ [AP]M/g, "TIME").replace(/Dec 29, 2026, TIME/g, "DATE");
for (const rep of ["1", "2"]) {
    const all = JSON.parse(readFileSync(`${S}/out/fingerprints-r${rep}.json`, "utf8")) as Record<string, unknown>;
    for (const h of ["pi", "oc"]) {
        const base = new Map<string, string>();
        leaves(all[`${h}-0000`], "", base);
        for (const combo of ["1000", "0100", "0010", "0001"]) {
            const mine = new Map<string, string>();
            leaves(all[`${h}-${combo}`], "", mine);
            const diff = [...new Set([...mine.keys(), ...base.keys()])].filter((k) => k !== ".cell" && k !== ".combo" && !k.includes("opencode.db") && !k.includes("artifacts/objects") && norm(mine.get(k)) !== norm(base.get(k)));
            console.log(`r${rep} ${h}-${combo} against ${h}-0000: ${diff.length} leaves differ of ${mine.size}`);
            for (const k of diff.slice(0, 14)) console.log(`   ${k}: ${norm(mine.get(k)).slice(0, 150)} | all off: ${norm(base.get(k)).slice(0, 110)}`);
        }
    }
}
