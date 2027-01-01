// Seat h525: the rows of the findings' tables made again from the analysis tables, and each looked up in the
// request files as filed. Run: bun verify.ts
import { readFileSync } from "node:fs";
const fmt = (n: number) => n.toLocaleString("en-US");
// The rows of one run in a tables file: road, limit and the numbers behind them.
function rows(file: string, run: string): Map<string, number[]> {
    const text = readFileSync(`/home/tsw/research/outside/${file}`, "utf8");
    const from = text.indexOf(`## Run \`${run}\``);
    if (from < 0) throw new Error(`${file}: no run ${run}`);
    const next = text.indexOf("\n## Run ", from + 1);
    const part = text.slice(from, next < 0 ? undefined : next);
    const out = new Map<string, number[]>();
    for (const line of part.split("\n")) {
        const cells = line.split("|").map((cell) => cell.trim());
        if (cells.length > 10 && /^(naive|overask|live|index|ledger)$/.test(cells[1])) out.set(`${cells[1]} ${cells[2]}`, cells.slice(3).map(Number));
    }
    return out;
}
// Columns behind road and limit: 0 Finds, 1 model, 2 twice, 3 second, 4 host places, 5 distinct, 6 wanted, 7 kept out, 8 target.
const one = readFileSync("/home/tsw/requests/OUTSIDE-explore-one-record-two-roads.md", "utf8");
const two = readFileSync("/home/tsw/requests/OUTSIDE-explore-live-copy-speaks-for-its-key.md", "utf8");
const three = readFileSync("/home/tsw/requests/OUTSIDE-explore-host-rule-twice-the-limit.md", "utf8");
let found = 0, missing = 0;
const look = (text: string, row: string, where: string) => { if (text.includes(row)) found += 1; else { missing += 1; console.log(`not in ${where}: ${row}`); } };
for (const index of ["level", "day", "week"]) {
    const tip = rows(`tables-tip-${index}.md`, `tip-${index}`), proto = rows(`tables-proto-${index}.md`, `proto-${index}`);
    for (const limit of [5, 10, 16, 32]) {
        const t = tip.get(`naive ${limit}`)!, p = proto.get(`naive ${limit}`)!;
        look(one, `| ${index} | ${limit} | ${fmt(t[0])} | ${fmt(t[2])} | ${fmt(t[3])} | ${fmt(t[7])} | ${fmt(t[8])} |`, "the first finding");
        look(two, `| ${index}, live first, 100 | ${limit} | ${fmt(t[0])} | ${fmt(t[2])} | ${fmt(t[7])} | ${fmt(t[8])} | ${fmt(p[2])} | ${fmt(p[7])} | ${fmt(p[8])} |`, "the second finding");
    }
}
for (const [label, file, tipRun, protoRun] of [["day, index first, 100", "tables-day-mrh.md", "tip-day-mrh", "proto-day-mrh"], ["day, live first, 30", "tables-day-p30.md", "tip-day-p30", "proto-day-p30"]]) {
    const tip = rows(file, tipRun), proto = rows(file, protoRun);
    for (const limit of [5, 10, 16, 32]) {
        const t = tip.get(`naive ${limit}`)!, p = proto.get(`naive ${limit}`)!;
        look(two, `| ${label} | ${limit} | ${fmt(t[0])} | ${fmt(t[2])} | ${fmt(t[7])} | ${fmt(t[8])} | ${fmt(p[2])} | ${fmt(p[7])} | ${fmt(p[8])} |`, "the second finding");
    }
}
const over = (file: string, run: string) => [5, 10, 16, 32].map((limit) => rows(file, run).get(`overask ${limit}`)![8]);
for (const [label, file, run] of [["level, live first, 100", "tables-tip-level.md", "tip-level"], ["day, live first, 100", "tables-tip-day.md", "tip-day"], ["week, live first, 100", "tables-tip-week.md", "tip-week"], ["day repaired (part 3 below), live first, 100", "tables-tip-repair.md", "tip-repair"], ["day, live first, 30", "tables-day-p30.md", "tip-day-p30"], ["day, index first, 100", "tables-day-mrh.md", "tip-day-mrh"]]) {
    const o = over(file, run);
    const first = label.startsWith("level") ? `${fmt(o[0])} of 1,915` : fmt(o[0]);
    look(three, `| ${label} | ${first} | ${fmt(o[1])} | ${fmt(o[2])} | ${fmt(o[3])} |`, "the third finding");
}
console.log(`${found} rows of the findings' tables stand in the analysis tables as filed; ${missing} do not`);
