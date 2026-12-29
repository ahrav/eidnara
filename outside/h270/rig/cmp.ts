// Seat h270: the acts of the cells side by side, one row an act, one column a cell. bun cmp.ts <prefix: a|pa>
// Each cell: P[bsl] O[bsl] G[f], a letter where that surface held the release decision (b block, s search, l list, f Find),
// a dot where it did not; behind it the project that each harness's status named, by its last path parts.
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h270.MAVagl";
const prefix = process.argv[2] ?? "a";
const cells = ["K1PO", "K1OP", "K2PO", "K2OP", "K3PO", "K3OP"];
const acts = ["a0", "rename", "rename-back", "move", "move-new-at-old", "move-moved-again", "move-back", "copy", "link", "parent", "parent-init", "parent-init-back", "init", "commit", "remade"];
const tail = (p: string): string => p.replace(/ ::.*$/, "").split("/").slice(-2).join("/");
const rows: string[][] = [];
for (const act of acts) {
    const row = [act];
    for (const cell of cells) {
        const file = `${S}/out/${prefix}${cell}.json`;
        if (!existsSync(file)) {
            row.push("(no record)");
            continue;
        }
        const o = JSON.parse(readFileSync(file, "utf8")) as { steps: Array<Record<string, any>> };
        const name = `${prefix}${cell}-${act}`;
        const pick = (suffix: string): Record<string, any> | undefined => o.steps.find((s) => s.step === `${name}${suffix}`);
        const harness = (s: Record<string, any> | undefined): string => {
            if (!s) return "";
            if (s.error) return "ERR";
            const last = (s.requests ?? []).at(-1);
            const letter = s.surface === "pi" ? "P" : "O";
            const project = String(s.statusProject ?? "");
            const two = /Block, capture and list: (.*) :: Memory search, memory tool and the count: (.*)/.exec(project);
            return `${letter}[${last?.blockHas?.[0] === "R" ? "b" : "."}${last?.lastToolHas?.[0] === "R" ? "s" : "."}${String(s.listHas)[0] === "R" ? "l" : "."}]${two ? `{${tail(two[1] as string)}|${tail(two[2] as string)}}` : `{${tail(project)}}`}`;
        };
        const gw = (s: Record<string, any> | undefined): string => (s ? `G[${String(s.has)[0] === "R" ? "f" : "."}]` : "");
        const first = act === "a0" ? pick("") : pick("-h1");
        const second = pick("-h2");
        const gateway = pick("-gw");
        const parts = [harness(first), harness(second), gw(gateway)].filter(Boolean);
        row.push(parts.length ? parts.join(" ") : "-");
    }
    rows.push(row);
}
console.log(`| act | ${cells.join(" | ")} |`);
console.log(`|---|${cells.map(() => "---").join("|")}|`);
for (const r of rows) console.log(`| ${r.join(" | ")} |`);
// The duration of the bound answer in the gateway's own log, over every mapped Bind of the cells.
const durations: number[] = [];
for (const cell of cells) {
    const file = `${S}/out/${prefix}${cell}.json`;
    if (!existsSync(file)) continue;
    const o = JSON.parse(readFileSync(file, "utf8")) as { steps: Array<Record<string, any>> };
    for (const s of o.steps) {
        const d = /"outcome":"bound","duration_us":(\d+)/.exec(String(s.launchLog ?? ""));
        if (d) durations.push(Number(d[1]));
    }
}
durations.sort((a, b) => a - b);
const q = (p: number): number => durations[Math.min(durations.length - 1, Math.floor(p * durations.length))] ?? 0;
console.log(`\nBind's duration_us in the gateway's log: n=${durations.length} min=${durations[0]} median=${q(0.5)} p90=${q(0.9)} max=${durations.at(-1)}`);
