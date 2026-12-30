// Seat h330 rig, part 13: bun same.ts <reports of the final run> <reports of another build>. Whether a cell on the build with the unsent doors closed holds each other door's word in the same places, at each search, as a cell of the final run in the same arm.
import { readdirSync, readFileSync } from "node:fs";
const [a, b] = process.argv.slice(2) as [string, string];
const SKIP = new Set(["up", "ss", "as", "td"]);
const load = (dir: string) => readdirSync(dir).filter((n) => /^(wire|pi)-.*\.json$/.test(n)).map((n) => JSON.parse(readFileSync(`${dir}/${n}`, "utf8"))).filter((r) => !r.fault || r.fault === "none");
const norm = (r: any) => {
    const strip = (s: string) => s.replaceAll(r.tag, "TAG").replace(/pi-e2e-[0-9a-z-]+/g, "PI").replace(/\.inspect-[0-9a-f-]+/g, ".inspect-*").replace(/objects\/[0-9a-f]{2}\/[0-9a-f]{62}/g, "objects/*").replace(/sessions\/.*\.jsonl/g, "sessions/*.jsonl");
    const out = new Set<string>();
    for (const s of r.scans ?? []) {
        for (const f of s.files) for (const m of Object.keys(f.marks)) if (!SKIP.has(m.slice(4, 6)) && !/-wal$/.test(f.path)) out.add(`${s.at} file ${strip(f.path)} ${m.slice(4, 6)}`);
        for (const c of s.cells) for (const m of Object.keys(c.marks)) if (!SKIP.has(m.slice(4, 6))) out.add(`${s.at} cell ${strip(c.where)} ${m.slice(4, 6)}`);
    }
    return out;
};
const base = load(a);
for (const r of load(b).sort((x: any, y: any) => `${x.rig}${x.arm}`.localeCompare(`${y.rig}${y.arm}`))) {
    const twin = base.find((x: any) => x.rig === r.rig && x.arm === r.arm);
    if (!twin) { console.log(`${r.rig} ${r.arm}: no cell of the final run`); continue; }
    const [x, y] = [norm(twin), norm(r)];
    const onlyBase = [...x].filter((line) => !y.has(line));
    const onlyClosed = [...y].filter((line) => !x.has(line));
    console.log(`${r.rig} ${r.arm}: ${y.size} places; differ ${onlyBase.length + onlyClosed.length}${onlyBase.length + onlyClosed.length > 0 ? `: ${[...onlyBase.map((l) => `-${l}`), ...onlyClosed.map((l) => `+${l}`)].slice(0, 4).join(" || ").slice(0, 300)}` : ""}; acts failed: ${(r.acts ?? []).filter((act: any) => !act.ok).length}`);
}
