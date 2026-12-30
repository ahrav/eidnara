/**
 * Holds the driver's own account of an arm (the prototype in `src/ab-eval/compare.ts`: `account` in `work.json`)
 * against the meter's figures of the same run (`lay.json`). Seat h326 (explore, fields).
 *
 * Run: bun outside-h326/account.ts <out>     (behind lay.ts)
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const OUT = process.argv[2] ?? "";
if (!OUT) throw new Error("account.ts <out>");
const laid = JSON.parse(readFileSync(join(OUT, "lay.json"), "utf8")) as any[];
const work = JSON.parse(readFileSync(join(OUT, "run/work.json"), "utf8")) as any[];
const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
const rows: [string, (account: any, arm: any) => [number | null, number | null]][] = [
    ["harness processor ms, all sessions", (a, m) => [a.harness.processor_ms, m.upkeep.harness.tree_ms]],
    [
        "daemon processor ms at the first prompt",
        (a, m) => [a.daemon?.processor_ms.first_prompt ?? null, m.upkeep.daemon?.own_at_first_prompt_ms ?? null],
    ],
    [
        "daemon processor ms behind the last turn",
        (a, m) => [a.daemon?.processor_ms.last ?? null, m.upkeep.daemon?.own_at_stop_begin_ms ?? null],
    ],
    [
        "daemon bytes written since the first prompt",
        (a, m) => [
            a.daemon ? a.daemon.written_bytes.last - a.daemon.written_bytes.first_prompt : null,
            m.upkeep.daemon ? m.upkeep.daemon.wchar_at_last_reading - m.upkeep.daemon.wchar_at_start_end : null,
        ],
    ],
    ["harness bytes written, all sessions", (a, m) => [a.harness.written_bytes, m.upkeep.harness.wchar]],
    [
        "session opens ms, sum",
        (a, m) => [sum(a.sessions.map((s: any) => s.open_ms)), Math.round(m.time.opens_ms)],
    ],
    [
        "first turns of the sessions ms, sum",
        (a, m) => [
            sum(a.sessions.map((s: any) => s.first_turn_ms)),
            Math.round(sum(m.time.by_session.map((s: any) => s.first_turn_ms))),
        ],
    ],
    [
        "product calls behind history",
        (a, m) => [a.product_behind_history.calls, m.meter["capture/history"]?.calls ?? 0],
    ],
    [
        "their input tokens",
        (a, m) => [a.product_behind_history.tokens_in, m.meter["capture/history"]?.tokensIn ?? 0],
    ],
    [
        "their output tokens",
        (a, m) => [a.product_behind_history.tokens_out, m.meter["capture/history"]?.tokensOut ?? 0],
    ],
];
const arms = laid.map((arm) => ({
    arm,
    account: work.find((of) => of.age === arm.age && of.means === arm.means)?.account,
}));
console.log(`| the driver's account / the meter | ${arms.map(({ arm }) => `${arm.age} ${arm.means}`).join(" | ")} |`);
console.log(`| --- | ${arms.map(() => "---").join(" | ")} |`);
for (const [label, figure] of rows) {
    const cells = arms.map(({ arm, account }) => {
        if (!account) return "no account";
        const [driver, meter] = figure(account, arm);
        return driver === null && meter === null ? "-" : `${driver ?? "-"} / ${meter ?? "-"}`;
    });
    console.log(`| ${label} | ${cells.join(" | ")} |`);
}
