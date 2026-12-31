// The outside seat h453: one line for each of the 33 rows that crates/eval-core/fault-cases.tsv holds for the seven
// cases of O6.4, with what the product's layers met while the row's test ran. The rows are named in
// registry-rows.tsv; the histories come from run-rust-rows.sh and run-ts-rows.sh.
//
// Usage: bun outside-h453/registry-table.ts <directory of the Rust runs> <directory of the TypeScript runs> [--hold]
//
// With `--hold` the program prints, for each row, whether its own run met the count that the row's sixth field
// names, and ends with status 1 where one did not: the holder that the registry's seventh field would have.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { load, situations } from "./read-history";

const [rust, ts] = process.argv.slice(2).filter((word) => !word.startsWith("--"));
const hold = process.argv.includes("--hold");
let [held, unheld, failed] = [0, 0, 0];
if (!rust || !ts) throw new Error("usage: registry-table.ts <Rust runs> <TypeScript runs>");

/// What the table says of a row, by its case: the probes of that case, each with its count.
const probes: Record<string, string[]> = {
    "crossed-identities": ["daemon_session_unresolved", "daemon_authority_project_mismatch", "handle_of_no_binding_here"],
    "access-revoked-during-retrieval": [
        "end_arrived_during_retrieval",
        "close_read_during_retrieval",
        "handle_behind_an_end",
        "route_gone_during_daemon_request",
        "daemon_request_dropped",
    ],
    "stale-updates": ["gateway_read_changed_marks", "commit_during_retrieval"],
    crashes: [
        "plugin_calls_failed",
        "daemon_processes",
        "kernel_processes",
        "kernel_store_opens_over_a_left_log",
        "daemon_request_in_flight_at_process_end",
        "kernel_commit_in_flight_at_process_end",
    ],
    cancellation: ["plugin_calls_failed", "client_cancelled", "gateway_shed", "gateway_calls_given_up", "daemon_request_dropped"],
    replay: ["kernel_replayed", "kernel_receipt_conflicts", "daemon_commit_sent_again"],
    disabled: ["memory_off_requests", "routes_bound_memory_off", "plugin_calls_total", "daemon_requests_total"],
};
const layers = ["plugin_calls_total", "client_requests_total", "gateway_lines_total", "gateway_calls_total", "daemon_requests_total", "kernel_commits_total"];

const lines = readFileSync(join(import.meta.dir, "registry-rows.tsv"), "utf8").split("\n");
if (!hold) {
    console.log(["case", "row", "run", "window", "plugin_calls", "client", "gateway_lines", "gateway_calls", "daemon_requests", "kernel_commits", "probes"].join("\t"));
}
for (const line of lines) {
    if (line === "" || line.startsWith("#")) continue;
    const [hazard, row, where, run, window, meets = "-:no count is named"] = line.split("\t");
    const path = join(where === "rust" ? rust : ts, `${run}.history`);
    if (meets.startsWith("-:")) {
        unheld += 1;
        if (hold) {
            console.log(["none", hazard, row, meets.slice(2)].join("\t"));
            continue;
        }
    }
    if (!existsSync(path)) {
        if (hold) {
            failed += 1;
            console.log(["FAILS", hazard, row, `${meets}: the run wrote no line`].join("\t"));
        } else {
            console.log([hazard, row, run, window, 0, 0, 0, 0, 0, 0, "no line was written"].join("\t"));
        }
        continue;
    }
    const history = load(path);
    const reported = history.marks.filter((mark) => mark.layer === "test" && mark.event === "probe_reported");
    const at = (name: string) => {
        const mark = reported.find((mark) => mark.detail === name);
        if (!mark) throw new Error(`${run}: no probe ${name}`);
        return mark;
    };
    let [from, to] = [0, Number.POSITIVE_INFINITY];
    if (window.includes("..")) {
        // From the run's start to a probe's report: a block of probes that report behind their acts.
        to = at(window.split("..")[1]).at;
    } else if (window !== "whole") {
        const mark = at(window);
        const before = reported.filter((other) => other.at < mark.at).at(-1);
        [from, to] = [before?.at ?? 0, mark.at];
    }
    const met = situations(history, from, to) as Record<string, string | number>;
    if (hold) {
        const [count, least] = meets.includes(">=") ? meets.split(">=") : meets.split("=");
        const saw = Number(met[count]);
        const passes = meets.includes(">=") ? saw >= Number(least) : saw === Number(least);
        held += 1;
        failed += passes ? 0 : 1;
        console.log([passes ? "holds" : "FAILS", hazard, row, `${meets}: ${saw}`].join("\t"));
        continue;
    }
    const counts = probes[hazard].map((probe) => `${probe}=${met[probe]}`).join(" ");
    console.log([hazard, row, run, window, ...layers.map((layer) => met[layer]), counts].join("\t"));
}
if (hold) {
    console.log(`${held} rows held to a count, ${failed} of them failing; ${unheld} rows that no count of the tapped layers can hold`);
    process.exit(failed === 0 ? 0 : 1);
}
