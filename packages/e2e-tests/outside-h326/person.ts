import { readFileSync } from "node:fs";
const med = (v: number[]) => [...v].sort((a, b) => a - b)[Math.floor((v.length - 1) / 2)] as number;
const sum = (v: number[]) => v.reduce((a, b) => a + b, 0);
const mean = (v: number[]) => sum(v) / v.length;
for (const set of [["r1", "r2", "r3"], ["p1", "p2", "p3"]]) {
    const runs = set.map((r) => JSON.parse(readFileSync(`${process.argv[2]}/${r}/lay.json`, "utf8")) as any[]);
    for (const age of ["fresh", "aged"]) {
        for (const means of ["none", "keyed", "eidnara", "eidnara_off"]) {
            const rows = runs.map((run) => {
                const a = run.find((x) => x.age === age && x.means === means);
                const s = a.time.by_session as any[];
                const later = s.length > 1 ? mean(s.slice(1).map((x) => x.open_ms)) : s[0].open_ms;
                const opensNoInstall = later * s.length;
                const turns = a.time.history_prompts_ms + a.time.task_prompts_ms;
                return {
                    lived: (a.time.opens_ms + turns) / 4,
                    livedNoFirst: (opensNoInstall + turns) / 4,
                    reported: a.time.reported_tasks_ms / 4,
                    openFirstTurn: mean(s.slice(1).map((x) => x.open_ms + x.first_turn_ms)),
                    behindTask: a.time.behind_tasks_ms / 4,
                    behindHist: a.time.behind_history_ms / (a.time.turns - 4),
                    cpuOpenLater: mean(s.slice(1).map((x) => x.harness_cpu_at_open_end_ms)),
                };
            });
            const f = (k: keyof (typeof rows)[number]) => Math.round(med(rows.map((r) => r[k])));
            console.log(set[0][0], age, means.padEnd(12), "R/task", f("reported"), "M/task", f("lived"), "M/task(first open as later)", f("livedNoFirst"), "later open+first turn", f("openFirstTurn"), "wait behind a task", f("behindTask"), "behind a history turn", f("behindHist"));
        }
    }
}
