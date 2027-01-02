// Summarizes one run directory of gap.ts: for each case, the median and the worst of each figure.
// Usage: bun summ.ts <run dir> [<run dir> ...]
import { readFileSync, existsSync } from "node:fs";

const rows = (dir: string, name: string): any[] =>
    existsSync(`${dir}/${name}.jsonl`)
        ? readFileSync(`${dir}/${name}.jsonl`, "utf8")
              .split("\n")
              .filter((l) => l)
              .map((l) => JSON.parse(l))
        : [];
const med = (xs: number[]) => {
    const s = xs.filter((x) => x !== null && !Number.isNaN(x)).sort((a, b) => a - b);
    return s.length ? s[Math.floor(s.length / 2)] : NaN;
};
const max = (xs: number[]) => Math.max(...xs.filter((x) => x !== null && !Number.isNaN(x)));
const min = (xs: number[]) => Math.min(...xs.filter((x) => x !== null && !Number.isNaN(x)));
const f = (x: number) => (Number.isFinite(x) ? x.toFixed(x >= 100 ? 0 : x >= 10 ? 1 : 3) : "-");
const sum = (xs: number[]) => xs.reduce((a, b) => a + b, 0);
const mw = (xs: number[]) => `${f(med(xs))} / ${f(max(xs))}`;

for (const dir of process.argv.slice(2)) {
    console.log(`\n### ${dir}`);
    const idle = rows(dir, "idle");
    if (idle.length) {
        console.log(
            `idle | reps ${idle.length} | end answered behind its write, ms (median / worst): ${mw(idle.map((r) => r.end_answer_ms))} | min ${f(min(idle.map((r) => r.end_answer_ms)))} | behind holding records: ${sum(idle.map((r) => r.behind_holding))} of ${idle.length * 4} | behind outcomes: ${[...new Set(idle.flatMap((r) => r.behind_outcomes))]}`,
        );
    }
    const queue = rows(dir, "queue");
    for (const n of [...new Set(queue.map((r) => r.n))]) {
        const q = queue.filter((r) => r.n === n);
        const outcomes: Record<string, number> = {};
        for (const r of q) for (const [k, v] of Object.entries(r.ahead_outcomes)) outcomes[k] = (outcomes[k] ?? 0) + (v as number);
        console.log(
            `queue n=${n} | reps ${q.length} | end answered ms: ${mw(q.map((r) => r.end_answer_ms))} | last answer holding records ms: ${mw(q.map((r) => r.last_holding_ms))} | answers ahead holding: ${mw(q.map((r) => r.ahead_holding))} | their bytes: ${mw(q.map((r) => r.ahead_holding_bytes))} | ahead outcomes: ${JSON.stringify(outcomes)} | behind holding: ${sum(q.map((r) => r.behind_holding))} of ${q.length * 4} | behind outcomes: ${[...new Set(q.flatMap((r) => r.behind_outcomes))]} | log wait_us of the end: ${mw(q.map((r) => r.log_end?.wait_us))}`,
        );
    }
    const onway = rows(dir, "onway");
    if (onway.length) {
        console.log(
            `onway | reps ${onway.length} | a Find alone ms: ${f(onway[0].find_alone_ms)} | the Find under way held records: ${onway.filter((r) => r.under_way_holds).length} of ${onway.length} | its answer behind the end's write, ms: ${mw(onway.map((r) => r.under_way_answer_behind_end_write_ms))} | end answered ms: ${mw(onway.map((r) => r.end_answer_ms))} | behind holding: ${sum(onway.map((r) => r.behind_holding))} of ${onway.length * 4}`,
        );
    }
    const reads = rows(dir, "reads");
    for (const n of [...new Set(reads.map((r) => r.n))]) {
        const q = reads.filter((r) => r.n === n);
        console.log(
            `reads n=${n} | reps ${q.length} | end answered ms: ${mw(q.map((r) => r.end_answer_ms))} | last answer holding text ms: ${mw(q.map((r) => r.last_holding_ms))} | Reads ahead holding text: ${mw(q.map((r) => r.ahead_holding))} | bytes of the record's text in them: ${mw(q.map((r) => r.ahead_text_bytes))} | behind holding: ${sum(q.map((r) => r.behind_holding))} of ${q.length * 4}`,
        );
    }
    const second = rows(dir, "second");
    if (second.length) {
        console.log(
            `second | reps ${second.length} | observed ms ${second[0].observed_ms} | second gateway's Finds holding / asked: ${sum(second.map((r) => r.second_gateway_holding))} / ${sum(second.map((r) => r.second_gateway_finds))} | last holding ms behind the end: ${mw(second.map((r) => r.second_gateway_last_holding_ms_behind_end))} | a new Bind and reach behind the end held records: ${second.filter((r) => r.new_bind_and_reach_behind_end_holds).length} of ${second.length} | the ending gateway behind: ${[...new Set(second.map((r) => r.ending_gateway_behind))]}`,
        );
    }
    const close = rows(dir, "close");
    if (close.length) {
        console.log(
            `close n=${close[0].n} | reps ${close.length} | answers holding / written: ${sum(close.map((r) => r.holding))} / ${sum(close.map((r) => r.n))} | last holding answer behind the close ms: ${mw(close.map((r) => r.last_holding_ms_behind_close))} | exit behind the close ms: ${mw(close.map((r) => r.exit_ms_behind_close))} | exit status: ${[...new Set(close.map((r) => r.exit))]}`,
        );
    }
    const kill = rows(dir, "kill");
    if (kill.length) {
        console.log(
            `kill n=${kill[0].n} | reps ${kill.length} | killed behind the write ms: ${mw(kill.map((r) => r.kill_behind_write_ms))} | answers before the kill: ${mw(kill.map((r) => r.answers - r.answers_arrived_behind_kill))} | answers that arrived behind the kill: ${sum(kill.map((r) => r.answers_arrived_behind_kill))} (holding ${sum(kill.map((r) => r.holding_arrived_behind_kill))}) | exit behind the kill ms: ${mw(kill.map((r) => r.exit_ms_behind_kill))}`,
        );
    }
}
