// The harness's processor time by where in a session it was spent: its open, the prompts, the driver's waits behind them.
import { readFileSync } from "node:fs";
const jsonl = (f: string) => readFileSync(f, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const run = process.argv[2] as string;
const marks = jsonl(`${run}/meter/marks.jsonl`);
const samples = jsonl(`${run}/meter/samples.jsonl`);
const procs = jsonl(`${run}/meter/procs.jsonl`);
const byKey = new Map<string, any[]>();
for (const s of samples) if (!s.gone) (byKey.get(s.k) ?? byKey.set(s.k, []).get(s.k)!).push(s);
const cpuAt = (key: string, t: number) => {
    let found = 0;
    for (const s of byKey.get(key) ?? []) {
        if (s.t > t) break;
        found = (s.u + s.s + s.cu + s.cs) * 10;
    }
    return found;
};
const arms = new Map<string, any[]>();
for (const m of marks) if (m.arm) (arms.get(m.arm) ?? arms.set(m.arm, []).get(m.arm)!).push(m);
for (const [arm, list] of arms) {
    const sum = { open: 0, prompt: 0, behind: 0, rest: 0, total: 0 };
    let key = "";
    let openEnd = 0;
    let last = 0;
    let pb = 0;
    let pe = 0;
    for (const m of list) {
        if (m.ev === "openSession:end") {
            const proc = procs.filter((p) => p.pid === m.harnessPid && p.t <= m.t + 1).at(-1);
            key = proc?.key ?? "";
            openEnd = m.t;
            sum.open += cpuAt(key, m.t);
            last = m.t;
        } else if (m.ev === "prompt:begin") pb = m.t;
        else if (m.ev === "prompt:end") {
            pe = m.t;
            sum.prompt += cpuAt(key, pe) - cpuAt(key, pb);
        } else if (m.ev === "settled") {
            sum.behind += cpuAt(key, m.t) - cpuAt(key, pe);
            last = m.t;
        } else if (m.ev === "closeSession:begin" && key) {
            const end = cpuAt(key, Number.POSITIVE_INFINITY);
            sum.total += end;
            key = "";
        }
    }
    sum.rest = sum.total - sum.open - sum.prompt - sum.behind;
    console.log(arm.slice(17).padEnd(18), JSON.stringify(sum));
}
