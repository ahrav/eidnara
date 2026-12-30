// Whether the two cells of each arm agree: the same answer word and the same places at each search, door by door.
import { readdirSync, readFileSync } from "node:fs";
const dir = process.argv[2] as string;
const byArm = new Map<string, any[]>();
for (const name of readdirSync(dir).filter((n) => /^(wire|pi)-.*\.json$/.test(n))) {
    const r = JSON.parse(readFileSync(`${dir}/${name}`, "utf8"));
    if (r.fault && r.fault !== "none") continue;
    const key = `${r.rig}:${r.arm}`;
    byArm.set(key, [...(byArm.get(key) ?? []), r]);
}
const norm = (r: any) => {
    const tag = r.tag as string;
    const strip = (s: string) => s.replaceAll(tag, "TAG").replace(/pi-e2e-[0-9a-z-]+/g, "PI").replace(/\.inspect-[0-9a-f-]+/g, ".inspect-*").replace(/objects\/[0-9a-f]{2}\/[0-9a-f]{62}/g, "objects/*").replace(/sessions\/.*\.jsonl/g, "sessions/*.jsonl");
    const out: string[] = [];
    for (const d of r.doors ?? []) out.push(`door ${d.code} ${strip(d.answer).replace(/"(jobs|lease|handle|object_id|module_row_ids|came_on_ms|row_version)":[^,}\]]*(\]|,|})/g, "").replace(/[0-9a-f]{32,64}/g, "HEX").replace(/"duration_us":\d+|"wait_us":\d+/g, "").slice(0, 80)}`);
    for (const s of r.scans ?? []) {
        for (const f of s.files) out.push(`${s.at} file ${strip(f.path)} ${Object.keys(f.marks).map((m) => m.slice(4, 6)).sort().join(",")} ${f.digests.map((d: string) => d.slice(0, 2)).sort().join(",")}`);
        for (const c of s.cells) out.push(`${s.at} cell ${strip(c.where)} ${Object.keys(c.marks).map((m) => m.slice(4, 6)).sort().join(",")} ${c.digests.map((d: string) => d.slice(0, 2)).sort().join(",")}`);
    }
    return out.sort();
};
for (const [key, list] of [...byArm.entries()].sort()) {
    const [a, b] = list.map(norm);
    if (!b) { console.log(`${key}: one cell`); continue; }
    const onlyA = (a as string[]).filter((line) => !(b as string[]).includes(line));
    const onlyB = (b as string[]).filter((line) => !(a as string[]).includes(line));
    console.log(`${key}: ${list.length} cells; lines ${a?.length}; differ: ${onlyA.length + onlyB.length}${onlyA.length + onlyB.length > 0 ? ` e.g. ${[...onlyA, ...onlyB].slice(0, 4).join(" || ").slice(0, 400)}` : ""}`);
}
