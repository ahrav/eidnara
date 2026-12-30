// Seat h301: the arms with the fold under the fixture's summarizer, which repeats, and under one that shortens.
//   bun outside/h301/rig/summarizer-digest.ts <records dir>
import { readFileSync } from "node:fs";
import { join } from "node:path";
// biome-ignore lint/suspicious/noExplicitAny: rows of records.
type Rec = Record<string, any>;
const root = process.argv[2] as string;
const load = (name: string): Rec[] => JSON.parse(readFileSync(join(root, `${name}.json`), "utf8")) as Rec[];
const sets = { repeats: [load("r1"), load("r2")], shortens: [load("short"), load("short-b")] };
console.log("harness, window | arm | turns answered: repeats, shortens | Eidnara's tokens | Eidnara's share of the request | person's tokens | person's share | typed messages whole | summaries begun");
console.log("---|---|---|---|---|---|---|---|---");
for (const harness of ["pi", "opencode"])
    for (const window of [16_000, 32_000, 64_000, 128_000, 200_000])
        for (const arm of ["H", "all"]) {
            const cell = `${harness}-${arm}-w${window}`;
            const pick = (runs: Rec[][]) => runs.map((run) => run.find((r) => r.cell === cell)).filter((r): r is Rec => r !== undefined);
            const a = pick(sets.repeats);
            const b = pick(sets.shortens);
            if (a.length < 2 || b.length < 2) continue;
            const mean = (rs: Rec[], f: (r: Rec) => number) => rs.reduce((s, r) => s + f(r), 0) / rs.length;
            const two = (f: (r: Rec) => number, digits = 0) => `${mean(a, f).toFixed(digits)}, ${mean(b, f).toFixed(digits)}`;
            const share = (rs: Rec[], field: string) => `${Math.round((100 * mean(rs, (r) => r.day[field])) / Math.max(1, mean(rs, (r) => r.day.request)))}%`;
            console.log([
                `${harness === "pi" ? "Pi" : "OpenCode"}, ${window}`, arm, `${a.map((r) => r.answered).join("/")}, ${b.map((r) => r.answered).join("/")}`,
                two((r) => r.day.eidnara), `${share(a, "eidnara")}, ${share(b, "eidnara")}`, two((r) => r.day.person), `${share(a, "person")}, ${share(b, "person")}`,
                two((r) => r.day.typedWhole, 1), two((r) => r.day.summariesBegun),
            ].join(" | "));
        }
