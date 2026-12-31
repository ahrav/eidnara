// The outside seat h453: reads the histories that EIDNARA_OP_HISTORY left and counts, for each run and for each probe
// of an isolation case, what the product's two serving layers met: the gateway's lines, its calls on the daemon, and
// the daemon's dispatched requests. A situation is read off the order of the lines alone.
//
// Usage: bun outside-h453/read-history.ts <directory of *.history> [--windows]
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

type Span = {
    pid: number;
    layer: string;
    number: number;
    operation: string;
    invoked: number;
    takenUp?: number;
    ended?: number;
    dropped?: number;
    detail: Record<string, string>;
    outcome?: string;
};
type Mark = { at: number; pid: number; layer: string; event: string; detail: string };
type History = { spans: Span[]; marks: Mark[]; first: number; last: number; lastOf: Map<number, number> };

const pairs = (text: string): Record<string, string> =>
    Object.fromEntries(
        text
            .split(" ")
            .filter((pair) => pair.includes("="))
            .map((pair) => [pair.slice(0, pair.indexOf("=")), pair.slice(pair.indexOf("=") + 1)]),
    );

function load(path: string): History {
    const spans = new Map<string, Span>();
    const marks: Mark[] = [];
    const lastOf = new Map<number, number>();
    let [first, last] = [Number.MAX_SAFE_INTEGER, 0];
    for (const line of readFileSync(path, "utf8").split("\n")) {
        if (line === "") continue;
        const [time, process, layer, kind, number, operation, detail = ""] = line.split("\t");
        const [at, pid] = [Number(time), Number(process)];
        // A queued line's start is written late with its arrival's instant, so the file is not in the order of time.
        [first, last] = [Math.min(first, at), Math.max(last, at)];
        lastOf.set(pid, Math.max(lastOf.get(pid) ?? 0, at));
        const key = `${pid}/${layer}/${number}`;
        if (kind === "invoke") {
            spans.set(key, { pid, layer, number: Number(number), operation, invoked: at, detail: pairs(detail) });
        } else if (kind === "mark" && number !== "0") {
            const span = spans.get(key);
            if (span && detail === "taken_up") span.takenUp = at;
        } else if (kind === "complete") {
            const span = spans.get(key);
            if (span) [span.ended, span.outcome] = [at, pairs(detail).outcome];
        } else if (kind === "dropped") {
            const span = spans.get(key);
            if (span) span.dropped = at;
        } else if (kind === "mark") {
            marks.push({ at, pid, layer, event: operation, detail });
        }
    }
    return { spans: [...spans.values()], marks, first, last, lastOf };
}

const retrieval = (span: Span) => span.layer === "gateway" && (span.operation === "find" || span.operation === "read");
const end = (span: Span) => span.ended ?? span.dropped;
const tally = (words: string[]) => {
    const counts = new Map<string, number>();
    for (const word of words) counts.set(word, (counts.get(word) ?? 0) + 1);
    return [...counts].sort().map(([word, count]) => `${word}:${count}`).join(" ") || "-";
};

/// What a window of a history holds: the spans that started inside it, and the marks inside it.
function situations(history: History, from: number, to: number) {
    const inside = (at: number) => at > from && at <= to;
    const spans = history.spans.filter((span) => inside(span.takenUp ?? span.invoked));
    const marks = history.marks.filter((mark) => inside(mark.at));
    const lines = spans.filter((span) => span.layer === "gateway");
    const calls = spans.filter((span) => span.layer === "gateway_call");
    const served = spans.filter((span) => span.layer === "daemon");
    const all = history.spans;
    // An `end` that arrived while a Find or a Read of its gateway had arrived and was not yet answered.
    const endDuring = lines.filter(
        (line) =>
            line.operation === "end" &&
            all.some((other) => other.pid === line.pid && retrieval(other) && other.invoked <= line.invoked && (end(other) ?? Infinity) > line.invoked),
    );
    // The end of the input, read while a Find or a Read of that gateway had arrived and was not yet answered.
    const closes = marks.filter((mark) => mark.layer === "gateway" && mark.event === "input_ended");
    const closeDuring = closes.filter((mark) =>
        all.some((other) => other.pid === mark.pid && retrieval(other) && other.invoked <= mark.at && (end(other) ?? Infinity) > mark.at),
    );
    // A retrieval taken up behind an `end` that ended its binding.
    const ended = lines.filter((line) => line.operation === "end" && line.outcome === "ended");
    const behindEnd = lines.filter(
        (line) => retrieval(line) && all.some((other) => other.pid === line.pid && ended.includes(other) && (other.ended ?? Infinity) <= (line.takenUp ?? line.invoked)),
    );
    // A route that ended at the daemon while a request of that route was being served there.
    const gone = marks.filter((mark) => mark.layer === "daemon" && mark.event === "route_gone");
    const goneDuring = gone.filter((mark) => {
        const route = pairs(mark.detail).route;
        // In flight at the route's end, or dropped inside the 10 ms ahead of it: the daemon drops a request of a
        // connection that ended and then ends the route.
        const cutShort = (other: Span) => (end(other) ?? Infinity) > mark.at || (other.dropped !== undefined && mark.at - other.dropped <= 10_000);
        return all.some((other) => other.layer === "daemon" && other.pid === mark.pid && other.detail.route === route && other.invoked <= mark.at && cutShort(other));
    });
    // A request whose handler was dropped before it answered, and one with no end although its process wrote later.
    const droppedAtDaemon = served.filter((span) => span.dropped !== undefined);
    const inFlightAtDeath = served.filter((span) => end(span) === undefined && (history.lastOf.get(span.pid) ?? 0) < history.last - 1_000);
    const neverEnded = served.filter((span) => end(span) === undefined);
    // A call the gateway gave up, and the daemon's requests of that method that went on behind it.
    const gaveUp = calls.filter((call) => call.outcome !== undefined && call.outcome !== "ok");
    const wentOn = gaveUp.filter((call) =>
        all.some((other) => other.layer === "daemon" && other.operation === call.operation && other.invoked >= call.invoked && other.invoked <= (call.ended ?? Infinity) && (end(other) ?? Infinity) > (call.ended ?? Infinity)),
    );
    // The daemon's requests whose method and body an earlier request of the history had, byte for byte.
    const again = served.filter((span) =>
        all.some((other) => other.layer === "daemon" && other !== span && other.operation === span.operation && other.detail.digest === span.detail.digest && other.invoked < span.invoked),
    );
    const linesAgain = lines.filter((line) =>
        all.some((other) => other.layer === "gateway" && other !== line && other.detail.digest === line.detail.digest && other.invoked < line.invoked),
    );
    // A commit that the daemon served between the start and the end of a gateway's Find or Read.
    const commits = all.filter((span) => span.layer === "daemon" && span.operation === "kernel.commit");
    // A Find or a Read of the gateway's library, whoever called it, with such a commit between its start and its end.
    const commitDuring = spans.filter(
        (span) => span.layer === "gateway_op" && commits.some((commit) => commit.invoked < (end(span) ?? Infinity) && (end(commit) ?? Infinity) > span.invoked),
    );
    const daemons = new Set(served.map((span) => span.pid));
    // The calls of a plugin on the daemon, as the plugin's own process wrote them.
    const called = spans.filter((span) => span.layer === "plugin");
    // The kernel store: its commits, those it took for a repeat of an earlier one, those in flight when their process
    // wrote its last line, and its opens over a write-ahead log that a writer left.
    const commitsOfStore = spans.filter((span) => span.layer === "kernel" && span.operation === "commit");
    const opens = marks.filter((mark) => mark.layer === "kernel" && mark.event === "store_open");
    const cut = (span: Span) => end(span) === undefined && (history.lastOf.get(span.pid) ?? 0) < history.last - 1_000;
    const asked = spans.filter((span) => span.layer === "client");
    const refused = marks.filter((mark) => mark.layer === "gateway" && mark.event === "handle_denied");
    return {
        plugin_calls_total: called.length,
        plugin_calls_failed: called.filter((span) => span.outcome !== undefined && span.outcome !== "ok").length,
        plugin_calls: tally(called.map((span) => `${span.operation}=${span.outcome ?? "unended"}`)),
        gateway_lines_total: lines.length,
        gateway_calls_total: calls.length,
        // Without the `status` requests by which a test waits for the store to open.
        daemon_requests_total: served.filter((span) => span.operation !== "status").length,
        gateway_calls_given_up: gaveUp.length,
        kernel_commits_total: commitsOfStore.length,
        client_requests_total: asked.length,
        daemon_session_unresolved: served.filter((span) => span.outcome === "session_unresolved").length,
        daemon_authority_project_mismatch: served.filter((span) => span.outcome === "authority_project_mismatch").length,
        handle_of_no_binding_here: refused.filter((mark) => pairs(mark.detail).why === "handle_of_no_binding_here").length,
        handle_behind_an_end: refused.filter((mark) => pairs(mark.detail).why === "handle_behind_an_end").length,
        handle_ahead_of_a_bind: refused.filter((mark) => pairs(mark.detail).why === "handle_ahead_of_a_bind").length,
        kernel_replayed: commitsOfStore.filter((span) => span.outcome === "replayed").length,
        kernel_receipt_conflicts: commitsOfStore.filter((span) => span.outcome === "error:kernel_operation_conflicts_with_an_existing_receipt").length,
        kernel_commit_in_flight_at_process_end: commitsOfStore.filter(cut).length,
        client_cancelled: asked.filter((span) => span.outcome === "cancelled").length,
        daemon_commit_sent_again: again.filter((span) => span.operation === "kernel.commit").length,
        daemon_work_units: spans.filter((span) => span.layer === "daemon_work").length,
        gateway_lines: tally(lines.map((line) => `${line.operation}=${line.outcome ?? (line.dropped ? "dropped" : "unanswered")}`)),
        gateway_calls: tally(calls.map((call) => `${call.operation}=${call.outcome ?? "unanswered"}`)),
        daemon_requests: tally(served.map((span) => `${span.operation}=${span.outcome ?? (span.dropped ? "dropped" : "unanswered")}`)),
        daemon_processes: daemons.size,
        end_arrived_during_retrieval: endDuring.length,
        close_read_during_retrieval: closeDuring.length,
        retrieval_behind_an_end: tally(behindEnd.map((line) => `${line.operation}=${line.outcome}`)),
        route_gone_during_daemon_request: goneDuring.length,
        daemon_request_dropped: droppedAtDaemon.length,
        daemon_request_in_flight_at_process_end: inFlightAtDeath.length,
        daemon_request_never_ended: tally(neverEnded.map((span) => span.operation)),
        gateway_call_given_up: tally(gaveUp.map((call) => `${call.operation}=${call.outcome}`)),
        daemon_went_on_behind_given_up_call: wentOn.length,
        gateway_shed: marks.filter((mark) => mark.event === "shed").length,
        daemon_request_sent_again: tally(again.map((span) => `${span.operation}=${span.outcome}`)),
        gateway_line_sent_again: tally(linesAgain.map((line) => `${line.operation}=${line.outcome}`)),
        commit_during_retrieval: commitDuring.length,
        read_changed: lines.filter((line) => line.operation === "read" && line.outcome === "changed").length,
        memory_off_requests: marks.filter((mark) => mark.event === "memory_off_request").length,
        routes_bound_memory_off: marks.filter((mark) => mark.event === "route_bound" && pairs(mark.detail).memory_on === "false").length,
        routes_bound: marks.filter((mark) => mark.event === "route_bound").length,
        kernel_commits: tally(commitsOfStore.map((span) => span.outcome ?? (cut(span) ? "in_flight_at_process_end" : "unended"))),
        kernel_store_opens: opens.length,
        kernel_store_opens_over_a_left_log: opens.filter((mark) => Number(pairs(mark.detail).log_bytes_left) > 0).length,
        kernel_processes: new Set([...commitsOfStore.map((span) => span.pid), ...opens.map((mark) => mark.pid)]).size,
        client_requests: tally(asked.map((span) => `${span.operation}=${span.outcome ?? "unended"}`)),
        gateway_handle_denied: tally(refused.map((mark) => pairs(mark.detail).why)),
        gateway_read_changed_marks: marks.filter((mark) => mark.event === "read_changed").length,
        routes_gone: gone.length,
    };
}

export { load, situations };
if (import.meta.main) main();
function main() {
const directory = process.argv[2];
if (!directory) throw new Error("usage: read-history.ts <directory of *.history> [--windows]");
const windows = process.argv.includes("--windows");
const rows: Array<Record<string, string | number>> = [];
for (const file of readdirSync(directory).filter((name) => name.endsWith(".history")).sort()) {
    const history = load(join(directory, file));
    const run = file.replace(/\.history$/, "");
    rows.push({ run, window: "whole", ...situations(history, 0, Infinity) });
    if (!windows) continue;
    let from = 0;
    for (const mark of history.marks.filter((mark) => mark.layer === "test" && mark.event === "probe_reported")) {
        rows.push({ run, window: mark.detail, ...situations(history, from, mark.at) });
        from = mark.at;
    }
}
const columns = rows.length ? Object.keys(rows[0]) : [];
const table = [columns.join("\t"), ...rows.map((row) => columns.map((column) => row[column]).join("\t"))].join("\n");
writeFileSync(join(directory, windows ? "situations-by-probe.tsv" : "situations.tsv"), `${table}\n`);
console.log(table);
}
