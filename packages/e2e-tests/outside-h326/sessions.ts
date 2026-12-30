// A session's harness processor time, a means and a run: at its open's end, in its turns, whole.
import { readFileSync } from "node:fs";
const [base, ...sets] = process.argv.slice(2);
for (const set of sets) {
    const [label, means, ...runs] = set.split(",");
    for (const age of ["fresh", "aged"]) {
        const per: string[] = [];
        const lays = runs.map((r) => JSON.parse(readFileSync(`${base}/${r}/lay.json`, "utf8")) as any[]);
        const sessions = lays[0].find((a) => a.age === age && a.means === means).time.by_session.length;
        for (let i = 0; i < sessions; i++) {
            const of = (k: string) => lays.map((lay) => lay.find((a) => a.age === age && a.means === means).time.by_session[i][k]);
            const show = (v: number[]) => (Math.min(...v) === Math.max(...v) ? `${v[0]}` : `${Math.min(...v)}..${Math.max(...v)}`);
            per.push(`s${i}[t${of("turns")[0]}] open ${show(of("harness_cpu_at_open_end_ms"))} turns ${show(of("harness_cpu_in_turns_ms"))} all ${show(of("harness_cpu_ms"))}`);
        }
        console.log(label.padEnd(22), age.padEnd(6), per.join(" | "));
    }
}
