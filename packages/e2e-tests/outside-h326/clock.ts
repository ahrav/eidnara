// How long an arm's sessions stood open behind their opens, and how much of it the driver waited behind turns.
import { readFileSync } from "node:fs";
const med = (v: number[]) => [...v].sort((a, b) => a - b)[Math.floor((v.length - 1) / 2)] as number;
const [base, ...sets] = process.argv.slice(2);
for (const set of sets) {
    const [label, ...runs] = set.split(",");
    const lays = runs.map((r) => JSON.parse(readFileSync(`${base}/${r}/lay.json`, "utf8")) as any[]);
    for (const age of ["fresh", "aged"]) {
        for (const means of ["none", "keyed", "eidnara", "eidnara_off"]) {
            const arms = lays.map((lay) => lay.find((a) => a.age === age && a.means === means)).filter(Boolean);
            if (arms.length === 0) continue;
            const prompts = med(arms.map((a) => a.time.history_prompts_ms + a.time.task_prompts_ms));
            const waits = med(arms.map((a) => a.time.behind_history_ms + a.time.behind_tasks_ms));
            const turns = arms[0].time.turns;
            console.log(label.padEnd(10), age.padEnd(6), means.padEnd(12), "turns", turns, "prompts ms", Math.round(prompts), "waits ms", Math.round(waits), "open time ms", Math.round(prompts + waits), "wait a turn", Math.round(waits / turns));
        }
    }
}
