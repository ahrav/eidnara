/**
 * Lays several runs' `lay.json` side by side: one table an age, a column a means, a row a figure, each cell the median
 * of the runs with their least and greatest where they differ. Seat h326 (explore, fields).
 *
 * Run: bun outside-h326/spread.ts <out> [<out> ...]
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const runs = process.argv.slice(2).map((out) => JSON.parse(readFileSync(join(out, "lay.json"), "utf8")) as any[]);
if (runs.length === 0) throw new Error("spread.ts <out> [<out> ...]");
const MEANS = ["none", "keyed", "eidnara", "eidnara_off"];
const AGES = ["fresh", "aged"];
const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
const mean = (values: number[]) => (values.length ? sum(values) / values.length : 0);
const armOf = (run: any[], age: string, means: string) => run.find((arm) => arm.age === age && arm.means === means);
const m = (arm: any, key: string, of: "calls" | "tokensIn" | "tokensOut") => arm.meter[key]?.[of] ?? 0;
const outside = (arm: any, of: "calls" | "tokensIn") =>
    sum(Object.entries(arm.meter).filter(([key]) => key.endsWith("/outside")).map(([, value]: any) => value[of]));
const storeOf = (upkeep: any) =>
    upkeep?.index ? upkeep.index.store.file + upkeep.index.store.wal + upkeep.index.store.shm : (upkeep?.log?.bytes ?? null);
const sessions = (arm: any) => arm.time.by_session as any[];
type Row = [string, (arm: any, none: any) => number | null];
const SECTIONS: [string, Row[]][] = [
    [
        "Calls",
        [
            ["R `calls.model_calls` (harness, tasks)", (a) => a.reported.harness.calls],
            ["M requests of the harness under the tasks' turns", (a) => a.harnessInTasks.calls],
            ["R `product_calls` (tasks)", (a) => (a.means.startsWith("eidnara") ? a.reported.product.calls : null)],
            ["M capture requests under the tasks' turns", (a) => m(a, "capture/task", "calls")],
            ["R scripted work turns, calls", (a) => a.reported.work.calls],
            ["M agent requests under turns of history", (a) => m(a, "agent/history", "calls")],
            ["M capture requests under turns of history", (a) => m(a, "capture/history", "calls")],
            ["  (the driver's `work.json` counts)", (a) => a.reported.toldProductBehindHistory],
            ["M title requests", (a) => m(a, "title/all", "calls")],
            ["M other requests", (a) => m(a, "other/all", "calls")],
            ["M requests outside every turn", (a) => outside(a, "calls")],
            ["M all requests", (a) => m(a, "all/all", "calls")],
            ["R calls in any figure", (a) => a.reported.harness.calls + a.reported.product.calls + a.reported.work.calls],
        ],
    ],
    [
        "Input tokens (the usage each answer carried)",
        [
            ["R `tokens.tokens_in` (harness, tasks)", (a) => a.reported.harness.tokensIn],
            ["M the same requests", (a) => a.harnessInTasks.tokensIn],
            ["R `upkeep_tokens.tokens_in` (product, tasks)", (a) => (a.means === "none" ? null : a.reported.product.tokensIn)],
            ["M capture under the tasks' turns", (a) => m(a, "capture/task", "tokensIn")],
            ["R scripted work turns, input tokens", (a) => a.reported.work.tokensIn],
            ["M agent under turns of history", (a) => m(a, "agent/history", "tokensIn")],
            ["M capture under turns of history", (a) => m(a, "capture/history", "tokensIn")],
            ["M title requests", (a) => m(a, "title/all", "tokensIn")],
            ["M all requests", (a) => m(a, "all/all", "tokensIn")],
            ["R tokens in any figure", (a) => a.reported.harness.tokensIn + a.reported.product.tokensIn + a.reported.work.tokensIn],
        ],
    ],
    [
        "Output tokens",
        [
            ["R `tokens.tokens_out` (harness, tasks)", (a) => a.reported.harness.tokensOut],
            ["M the same requests", (a) => a.harnessInTasks.tokensOut],
            ["R `upkeep_tokens.tokens_out`", (a) => (a.means === "none" ? null : a.reported.product.tokensOut)],
            ["M capture under the tasks' turns", (a) => m(a, "capture/task", "tokensOut")],
            ["M capture under turns of history", (a) => m(a, "capture/history", "tokensOut")],
            ["M all requests", (a) => m(a, "all/all", "tokensOut")],
        ],
    ],
    [
        "Latency and time, ms",
        [
            ["R `latency` p50", (a) => a.latency.p50_reported],
            ["R sum of the tasks' `elapsed_ms`", (a) => a.time.reported_tasks_ms],
            ["M sum of the clock around the same prompts", (a) => a.time.task_prompts_ms],
            ["M a task's time ahead of its first model request, mean", (a) => mean(a.latency.tasks.map((t: any) => t.before_first_request_ms))],
            ["M the driver's wait behind the tasks, sum", (a) => a.time.behind_tasks_ms],
            ["M the driver's wait behind turns of history, sum", (a) => a.time.behind_history_ms],
            ["M first turn of a session, mean", (a) => mean(sessions(a).map((s) => s.first_turn_ms))],
            ["M later turns of history, mean", (a) => mean(sessions(a).flatMap((s) => s.later_turns_ms).slice(0, -4))],
            ["M the arm's first session open", (a) => sessions(a)[0].open_ms],
            ["M a later session's open, mean", (a) => mean(sessions(a).slice(1).map((s) => s.open_ms))],
            ["M the daemon's start", (a) => (a.upkeep.daemon ? a.time.start_ms : null)],
            ["M the arm from its start to its stop", (a) => a.time.arm_wall_ms],
        ],
    ],
    [
        "Processor time by the kernel's accounting, ms",
        [
            ["R `processor_ms` (last row)", (a) => a.upkeep.reported?.index?.processor_ms ?? null],
            ["M the daemon's process at that reading", (a) => a.upkeep.daemon?.own_at_last_reading_ms ?? null],
            ["M of it, spent when the daemon's start returned", (a) => a.upkeep.daemon?.own_at_start_end_ms ?? null],
            ["M of it, spent ahead of the first prompt", (a) => a.upkeep.daemon?.own_at_first_prompt_ms ?? null],
            ["M the daemon's children, reaped and live", (a) => (a.upkeep.daemon ? a.upkeep.daemon.reaped_at_last_reading_ms + a.upkeep.daemon.live_children_at_last_reading_ms : null)],
            ["M the harness's processes with their children, all sessions", (a) => a.upkeep.harness.tree_ms],
            ["M that less the harness alone", (a, none) => a.upkeep.harness.tree_ms - none.upkeep.harness.tree_ms],
            ["M the harness in its first session's open", (a) => sessions(a)[0].harness_cpu_at_open_end_ms],
            ["M the harness in a later session's open, mean", (a) => mean(sessions(a).slice(1).map((s) => s.harness_cpu_at_open_end_ms))],
            ["M the harness behind its opens (the turns), sum", (a) => sum(sessions(a).map((s) => s.harness_cpu_in_turns_ms))],
            ["M that less the harness alone", (a, none) => sum(sessions(a).map((s) => s.harness_cpu_in_turns_ms)) - sum(sessions(none).map((s) => s.harness_cpu_in_turns_ms))],
            ["M of the harness's, the keyed server", (a) => a.upkeep.harness.keyed_server_own_ms],
        ],
    ],
    [
        "Bytes",
        [
            ["R `store` file+wal+shm, or `log` (last row)", (a) => storeOf(a.upkeep.reported)],
            ["M the two stores' files at that reading", (a) => (a.upkeep.daemon ? a.upkeep.bytes_at_last_reading.the_two_stores : null)],
            ["M the rest of the daemon's own directory", (a) => (a.upkeep.daemon ? a.upkeep.bytes_at_last_reading.host_data_eidnara_beside_them : null)],
            ["M the harness copies under the data root", (a) => a.upkeep.bytes_at_stop_by_place["host-data/harness-closures"] ?? null],
            ["M the keyed directory (log and call log)", (a) => (a.means === "keyed" ? a.upkeep.bytes_at_last_reading.keyed : null)],
            ["M the harness's home", (a) => a.upkeep.bytes_at_last_reading.harness_home],
            ["M that less the harness alone", (a, none) => a.upkeep.bytes_at_last_reading.harness_home - none.upkeep.bytes_at_last_reading.harness_home],
            ["M bytes the daemon wrote by its start's end (`wchar`)", (a) => a.upkeep.daemon?.wchar_at_start_end ?? null],
            ["M bytes the daemon wrote from there to the reading", (a) => (a.upkeep.daemon ? a.upkeep.daemon.wchar_at_last_reading - a.upkeep.daemon.wchar_at_start_end : null)],
        ],
    ],
    [
        "The arm's whole life by its four tasks (a fourth of each sum)",
        [
            ["R model calls a task (harness and product, of the rows)", (a) => (a.reported.harness.calls + a.reported.product.calls) / 4],
            ["M model calls a task (every request of the arm)", (a) => m(a, "all/all", "calls") / 4],
            ["R input tokens a task (harness and product, of the rows)", (a) => (a.reported.harness.tokensIn + a.reported.product.tokensIn) / 4],
            ["M input tokens a task (every request of the arm)", (a) => m(a, "all/all", "tokensIn") / 4],
            ["R time a task, ms (mean `elapsed_ms`)", (a) => a.time.reported_tasks_ms / 4],
            ["M time a task, ms (the opens and every turn, no wait of the driver)", (a) => (a.time.opens_ms + a.time.history_prompts_ms + a.time.task_prompts_ms) / 4],
            ["R processor time a task, ms (`processor_ms`)", (a) => (a.upkeep.reported?.index ? a.upkeep.reported.index.processor_ms / 4 : null)],
            ["M processor time a task, ms (harness and daemon)", (a) => (a.upkeep.harness.tree_ms + (a.upkeep.daemon?.own_at_last_reading_ms ?? 0)) / 4],
            ["M that less the harness alone", (a, none) => (a.upkeep.harness.tree_ms + (a.upkeep.daemon?.own_at_last_reading_ms ?? 0) - none.upkeep.harness.tree_ms) / 4],
        ],
    ],
];
const shown = (value: number) => (Number.isInteger(value) ? String(value) : value.toFixed(value < 20 ? 1 : 0));
function cell(values: (number | null)[]): string {
    const seen = values.filter((value): value is number => value !== null);
    if (seen.length === 0) return "-";
    const sorted = [...seen].sort((a, b) => a - b);
    const median = sorted[Math.floor((sorted.length - 1) / 2)] as number;
    const [least, greatest] = [sorted[0] as number, sorted.at(-1) as number];
    return least === greatest ? shown(median) : `${shown(median)} (${shown(least)} to ${shown(greatest)})`;
}
for (const age of AGES) {
    console.log(`\n### ${age}\n`);
    console.log(`| figure | ${MEANS.join(" | ")} |`);
    console.log(`| --- | ${MEANS.map(() => "---").join(" | ")} |`);
    for (const [title, rows] of SECTIONS) {
        console.log(`| **${title}** | ${MEANS.map(() => "").join(" | ")} |`);
        for (const [label, figure] of rows) {
            const cells = MEANS.map((means) =>
                cell(
                    runs.map((run) => {
                        const arm = armOf(run, age, means);
                        return arm ? figure(arm, armOf(run, age, "none")) : null;
                    }),
                ),
            );
            console.log(`| ${label} | ${cells.join(" | ")} |`);
        }
    }
}
