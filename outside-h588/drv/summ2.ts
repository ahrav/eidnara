// Summarizes the archive, daemon and switch rows of gap2.ts. Usage: bun summ2.ts <archive dir> <daemon dir>
import { readFileSync, existsSync } from "node:fs";

const rows = (dir: string, name: string): any[] =>
    existsSync(`${dir}/${name}.jsonl`)
        ? readFileSync(`${dir}/${name}.jsonl`, "utf8")
              .split("\n")
              .filter((l) => l)
              .map((l) => JSON.parse(l))
        : [];
const clean = (xs: number[]) => xs.filter((x) => x !== null && x !== undefined && !Number.isNaN(x)).sort((a, b) => a - b);
const med = (xs: number[]) => {
    const s = clean(xs);
    return s.length ? s[Math.floor(s.length / 2)] : NaN;
};
const max = (xs: number[]) => Math.max(...clean(xs));
const min = (xs: number[]) => Math.min(...clean(xs));
const f = (x: number) => (Number.isFinite(x) ? x.toFixed(Math.abs(x) >= 100 ? 0 : Math.abs(x) >= 10 ? 1 : 3) : "-");
const sum = (xs: number[]) => xs.reduce((a, b) => a + b, 0);
const mw = (xs: number[]) => `${f(med(xs))} / ${f(max(xs))}`;

const [archiveDir, daemonDir] = process.argv.slice(2);
const archive = rows(archiveDir, "archive");
for (const ws of [...new Set(archive.map((r) => r.ws))]) {
    const a = archive.filter((r) => r.ws === ws);
    console.log(`\narchive of ${ws} | reps ${a.length} | the command's time ms (median / worst): ${mw(a.map((r) => r.archive.ms))} | restore ms: ${mw(a.map((r) => r.restore.ms))}`);
    for (const side of ["alias", "own"]) {
        const s = a.map((r) => r[side]);
        console.log(
            `  ${side}: Finds asked ${sum(s.map((x) => x.finds))} | under way during the command: ${sum(s.map((x) => x.under_way_during_the_act))}, holding ${sum(s.map((x) => x.under_way_holding))} | written behind the command's exit: ${sum(s.map((x) => x.written_behind_the_act))}, holding ${sum(s.map((x) => x.written_behind_and_holding))}, outcomes ${[...new Set(s.flatMap((x) => x.behind_outcomes))]} | last answer holding records, ms against the command's exit (median / latest): ${mw(s.map((x) => x.last_holding_answer_ms_behind_act_end))} (earliest ${f(min(s.map((x) => x.last_holding_answer_ms_behind_act_end)))}) | against its start: ${mw(s.map((x) => x.last_holding_answer_ms_behind_act_start))} | behind the restore: written ${sum(s.map((x) => x.written_behind_the_restore))}, holding ${sum(s.map((x) => x.holding_behind_the_restore))}`,
        );
        const late = s.flatMap((x) => x.under_way_last_holding).filter((u: any) => u.answered_behind_act_end > 0);
        console.log(`    Finds that held records and were answered behind the command's exit: ${late.length} ${JSON.stringify(late.slice(0, 3))}`);
    }
}
const daemon = rows(daemonDir, "daemon");
if (daemon.length) {
    console.log(`\ndaemon | reps ${daemon.length}`);
    console.log(`  stop ms: ${mw(daemon.map((r) => r.stop.ms))} | start ms: ${mw(daemon.map((r) => r.start.ms))} | restart ms: ${mw(daemon.map((r) => r.restart.ms))}`);
    console.log(`  idle gateway alive 2 s behind the stop: ${daemon.filter((r) => r.idle_gateway_alive_2s_behind_stop).length} of ${daemon.length}; alive 1 s behind the new daemon's start: ${daemon.filter((r) => r.idle_gateway_alive_1s_behind_new_daemon).length} of ${daemon.length}`);
    console.log(`  its next Find: ${[...new Set(daemon.map((r) => r.find_behind_the_restart?.line))].join(" || ")} in ms ${mw(daemon.map((r) => r.find_behind_the_restart?.ms))}; exit status ${[...new Set(daemon.map((r) => r.idle_gateway_exit))]} ms behind that Find ${mw(daemon.map((r) => r.idle_gateway_exit_ms_behind_find))}; log tail ${JSON.stringify(daemon[0].idle_gateway_log_tail.slice(-2))}`);
    console.log(`  a new gateway's Bind, reach and Find behind the restart held records: ${daemon.filter((r) => r.new_gateway_behind_restart?.holds).length} of ${daemon.length}`);
    const b = daemon.map((r) => r.busy);
    console.log(
        `  busy gateway under a restart: Finds under way during the command ${sum(b.map((x) => x.under_way_during_the_act))}, holding ${sum(b.map((x) => x.under_way_holding))}; last answer holding records ms behind the restart's start: ${mw(b.map((x) => x.last_holding_answer_ms_behind_act_start))}; written behind the command's exit ${sum(b.map((x) => x.written_behind_the_act))}, holding ${sum(b.map((x) => x.written_behind_and_holding))}; gateway exit status ${[...new Set(daemon.map((r) => r.busy_gateway_exit))]} at ms behind the restart's start ${mw(daemon.map((r) => r.busy_gateway_exit_ms_behind_restart_start))}`,
    );
    console.log(`  busy last rows (rep 0): ${JSON.stringify(daemon[0].busy_last_rows)}; log tail ${JSON.stringify(daemon[0].busy_gateway_log_tail.slice(-2))}`);
}
for (const s of rows(daemonDir, "switch")) {
    console.log(`\nswitch | observed ms ${s.observed_ms}`);
    for (const side of ["standing_alias", "standing_own"]) {
        const x = s[side];
        console.log(`  ${side}: written behind the switch ${x.written_behind_the_act}, holding ${x.written_behind_and_holding}; last holding answer ms behind the file's write ${f(x.last_holding_answer_ms_behind_act_end)}`);
    }
    console.log(`  bound behind the switch: alias holds ${s.bound_behind_the_switch_alias.holds} ${s.bound_behind_the_switch_alias.line}`);
    console.log(`  bound behind the switch: own holds ${s.bound_behind_the_switch_own.holds} ${s.bound_behind_the_switch_own.line}`);
}
