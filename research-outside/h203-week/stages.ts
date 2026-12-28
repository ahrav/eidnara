// stages.ts ROOT: per day, the median of every stage of the daemon's pass-timing lines for the plain probe session.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
const root = process.argv[2] as string;
const sessions = readFileSync(join(root, "out/sessions.jsonl"), "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const probes = new Map<string, number>();
for (const s of sessions) if (s.index >= 900 && s.index < 950 && s.id) probes.set(s.id, s.day);
const byDay = new Map<number, Map<string, number[]>>();
for (const name of ["eidnara.log.1", "eidnara.log"]) {
    const file = join(root, "d/.eidnara-coordination", name);
    if (!existsSync(file)) continue;
    for (const line of readFileSync(file, "utf8").split("\n")) {
        const at = line.indexOf("eidnara-pass-timing session=");
        if (at < 0) continue;
        const rest = line.slice(at + 28);
        const id = rest.slice(0, rest.indexOf(" "));
        const day = probes.get(id);
        if (day === undefined) continue;
        let stages = byDay.get(day);
        if (!stages) byDay.set(day, (stages = new Map()));
        for (const pair of rest.split(" ").slice(1)) {
            const eq = pair.indexOf("=");
            if (eq < 0) continue;
            const value = Number(pair.slice(eq + 1));
            if (!Number.isFinite(value)) continue;
            const key = pair.slice(0, eq);
            let list = stages.get(key);
            if (!list) stages.set(key, (list = []));
            list.push(value);
        }
    }
}
const days = [...byDay.keys()].sort((a, b) => a - b);
const median = (v: number[]): number => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)] ?? -1;
const keys = [...(byDay.get(days[0] as number)?.keys() ?? [])];
console.log(`| stage (median, ms or count) | ${days.map((d) => `day ${d}`).join(" | ")} |`);
console.log(`|---|${days.map(() => "---:").join("|")}|`);
for (const key of keys) {
    const values = days.map((d) => median(byDay.get(d)?.get(key) ?? []));
    if (values.every((v) => v === 0)) continue;
    console.log(`| ${key} | ${values.join(" | ")} |`);
}
console.log(`passes per day: ${days.map((d) => byDay.get(d)?.get("total")?.length).join(", ")}`);
