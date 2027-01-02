/**
 * Holds the three columns of a day's runs against each other, request by request: the outside seat h701.
 *
 * `bun table.ts <out dir> <group>...` reads each group's `meter.jsonl`, `readings.jsonl`, `bills.jsonl` and the copies
 * of its Pi session files, and prints one block a session. A request of the meter is joined to Pi's usage entries by
 * the count that the meter gave it alone (its bytes by four as input, 100 and its number as output), and to the
 * daemon's rows by the sums of those counts.
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Line {
    n: number;
    peer: string;
    t_in: number;
    caller?: string;
    model?: string;
    status: number;
    fault: string;
    mark?: string;
    request_bytes: number;
    reported: { input: number; output: number } | null;
    delivered: string;
    t_done?: number;
    t_client_close?: number;
    t_release?: number;
    drips?: number;
}
interface Row {
    kind: string;
    model?: string;
    calls: number;
    unreported: number;
    refused: number;
    input?: number;
    output?: number;
    cache_read?: number;
    cache_write?: number;
    unreported_sent_bytes?: number;
}
interface Entry {
    kind: string;
    input: number;
    output: number;
    cacheRead: number;
    cacheWrite: number;
    cost: number;
    file: string;
}

const [out, ...groups] = process.argv.slice(2);
if (!out || groups.length === 0) throw new Error("usage: table.ts <out dir> <group>...");
const jsonl = <T>(path: string): T[] =>
    existsSync(path)
        ? readFileSync(path, "utf8")
              .split("\n")
              .filter(Boolean)
              .map((line) => JSON.parse(line) as T)
        : [];
const n = (value: number | undefined): string => (value ?? 0).toLocaleString("en-US");
const short = (model: string | undefined): string =>
    (model ?? "?").replace("us.anthropic.claude-", "").replace(/-\d{8}-v1:0$/, "");
const kindOf = (line: Line): string =>
    line.caller === "memory_capture"
        ? "extraction"
        : line.caller === "history_summarizer"
          ? "summary"
          : line.peer === "closure"
            ? "other daemon run"
            : "own";

/** How a request ended at the meter, in a few words. */
function ended(line: Line): string {
    const count = line.reported ? `count ${n(line.reported.input)}/${n(line.reported.output)}` : "no count";
    const status = line.status === 200 ? "" : `HTTP ${line.status}, `;
    if (line.delivered === "whole") {
        const held = line.t_release === undefined ? "" : `, kept back ${n(line.t_release - line.t_in)} ms`;
        return `${status}answered whole, ${count}${held}`;
    }
    if (line.delivered === "cut_by_peer") return "begun, cut by the peer, no count";
    if (line.delivered === "closed_by_client")
        return `begun, closed by the client ${n((line.t_client_close ?? 0) - line.t_in)} ms behind its arrival${line.drips ? ` (${line.drips} pieces written meanwhile)` : ""}, no count`;
    return `still open at the run's end, ${count}`;
}

for (const group of groups) {
    const dir = join(out, group);
    const lines = jsonl<Line>(join(dir, "meter.jsonl"));
    const readings = jsonl<{ at: number; mark: string; label: string; model_usage: { session?: Row[]; project?: Row[] } | null }>(
        join(dir, "readings.jsonl"),
    );
    const bills = jsonl<{
        at: number;
        mark: string;
        label: string;
        status_calls: string[];
        stats?: { tokens?: { input: number; output: number; cacheRead: number; cacheWrite: number }; cost?: number };
        own_messages?: { answers: number; input: number; output: number; cost: number };
    }>(join(dir, "bills.jsonl"));
    const entries: Entry[] = [];
    if (existsSync(dir))
        for (const file of readdirSync(dir).filter((name) => name.startsWith("pi-session-")))
            for (const text of readFileSync(join(dir, file), "utf8").split("\n")) {
                if (!text.includes('"type":"usage"')) continue;
                const { kind, usage } = JSON.parse(text);
                entries.push({
                    kind,
                    input: usage?.input ?? 0,
                    output: usage?.output ?? 0,
                    cacheRead: usage?.cacheRead ?? 0,
                    cacheWrite: usage?.cacheWrite ?? 0,
                    cost: usage?.cost?.total ?? 0,
                    file: file.replace("pi-session-", "").replace(".jsonl", ""),
                });
            }
    const isPi = entries.length > 0 || bills.some((bill) => bill.stats !== undefined);
    const own = lines.filter((line) => kindOf(line) === "own");
    const work = lines.filter((line) => kindOf(line) !== "own");
    console.log(`\n### ${group}: ${isPi ? "Pi 1.10.0" : "OpenCode 1.19.6"}; ${lines.length} requests at the meter, ${own.length} of the person's own turns and ${work.length} of Eidnara's`);
    const lastReading = (mark?: string) =>
        [...readings].reverse().find((one) => one.model_usage && (mark === undefined || one.mark === mark));
    const lastBill = (mark?: string) =>
        [...bills].reverse().find((one) => mark === undefined || one.mark === mark);
    const booked = (line: Line, kind: string): Entry | undefined =>
        line.reported
            ? entries.find(
                  (entry) =>
                      entry.kind === kind &&
                      entry.output === line.reported?.output &&
                      (entry.input === line.reported?.input || entry.cacheRead > 0),
              )
            : undefined;
    const sum = (rows: { input: number; output: number }[]) =>
        `${n(rows.reduce((all, one) => all + one.input, 0))}/${n(rows.reduce((all, one) => all + one.output, 0))}`;
    const rowText = (row: Row | undefined): string =>
        row
            ? `${row.calls} ${row.calls === 1 ? "call" : "calls"}, ${row.unreported} without a report, ${row.refused} refused, tokens ${row.input === undefined ? "none" : `${n((row.input ?? 0) + (row.cache_read ?? 0) + (row.cache_write ?? 0))}/${n(row.output)}${row.cache_read ? ` (${n(row.cache_read)} read from the cache, ${n(row.cache_write)} written to it)` : ""}`}${row.unreported_sent_bytes ? `, ${n(row.unreported_sent_bytes)} bytes sent without a report` : ""}`
            : "no row";

    // The readings of messages for memory: the harness's own calls, one row for the project.
    const readingsOfMessages = work.filter((line) => kindOf(line) === "extraction");
    if (readingsOfMessages.length > 0) {
        const plain = readingsOfMessages.filter((line) => line.reported && line.delivered === "whole");
        const odd = readingsOfMessages.filter((line) => !plain.includes(line));
        const unbooked = plain.filter((line) => !booked(line, "eidnara_extraction"));
        const row = lastReading()?.model_usage?.project?.find((one) => one.kind === "extraction");
        console.log(
            `- extraction, meter: ${readingsOfMessages.length} requests; ${plain.length} answered whole with a count (sum ${sum(plain.map((line) => line.reported ?? { input: 0, output: 0 }))})${odd.length === 0 ? "" : `; ${odd.length} otherwise:`}`,
        );
        for (const line of odd) console.log(`  - live#${line.n} (${line.mark ?? "no mark"}, ${n(line.request_bytes)} bytes): ${ended(line)}`);
        console.log(`- extraction, reading (the project's row at the run's end): ${rowText(row)}`);
        if (isPi) {
            const held = entries.filter((entry) => entry.kind === "eidnara_extraction");
            console.log(
                `- extraction, bill (Pi's usage entries of all sessions): ${held.length} entries, sum ${sum(held)}; ${plain.length - unbooked.length} of the ${plain.length} counted requests have their entry${unbooked.length === 0 ? "" : `; without one: ${unbooked.map((line) => `live#${line.n} (${line.mark})`).join(", ")}`}`,
            );
        }
    }
    // The summaries: the daemon's runs, one row a model for each session.
    const marks = [...new Set(work.filter((line) => kindOf(line) === "summary").map((line) => line.mark ?? "?"))];
    const sessionsRead = [...new Set(readings.map((one) => one.mark))];
    for (const mark of [...new Set([...marks, ...sessionsRead])]) {
        const asked = work.filter((line) => kindOf(line) === "summary" && (line.mark ?? "?") === mark);
        const rows = lastReading(mark)?.model_usage?.session ?? [];
        if (asked.length === 0 && rows.length === 0) continue;
        console.log(`- summary of session ${mark}, meter: ${asked.length === 0 ? "no request" : ""}`);
        for (const line of asked) console.log(`  - closure#${line.n} (${short(line.model)}, ${n(line.request_bytes)} bytes): ${ended(line)}`);
        console.log(`  - reading: ${rows.length === 0 ? "no row for the session" : rows.map((row) => `${short(row.model?.replace("amazon-bedrock/", ""))}: ${rowText(row)}`).join("; ")}`);
        const statusLine = lastBill(mark)?.status_calls.find((line) => line.startsWith("- Summaries"));
        console.log(`  - bill, status: ${statusLine ? `"${statusLine.slice(2)}"` : "no line for summaries"}`);
        if (isPi) {
            const held = entries.filter((entry) => entry.kind === "eidnara_summary" && entry.file === mark);
            const counted = asked.filter((line) => line.reported && line.delivered === "whole");
            console.log(
                `  - bill, Pi's totals: ${held.length} summary ${held.length === 1 ? "entry" : "entries"}${held.length === 0 ? "" : ` (${held.map((entry) => `${n(entry.input + entry.cacheRead + entry.cacheWrite)}/${n(entry.output)}, ${entry.cost.toFixed(4)} USD`).join("; ")})`}; counted requests with an entry: ${counted.filter((line) => booked(line, "eidnara_summary")).length} of ${counted.length}`,
            );
        }
    }
    const others = work.filter((line) => kindOf(line) === "other daemon run");
    if (others.length > 0) {
        console.log(`- other runs of the daemon, meter:`);
        for (const line of others) console.log(`  - closure#${line.n} (${n(line.request_bytes)} bytes): ${ended(line)}`);
        for (const kind of ["sorting", "review"]) {
            const row = lastReading()?.model_usage?.project?.find((one) => one.kind === kind);
            if (row) console.log(`  - reading, ${kind}: ${rowText(row)}`);
        }
        const statusLines = (lastBill()?.status_calls ?? []).filter((line) => /^- (Sorting|Review)|^ {2}- /.test(line));
        for (const line of statusLines) console.log(`  - bill, status: "${line.trim().replace(/^- /, "")}"`);
    }
    const bill = lastBill();
    if (bill?.stats?.tokens)
        console.log(`- Pi's session stats at the last bill (session ${bill.mark}): ${n(bill.stats.tokens.input + bill.stats.tokens.cacheRead + bill.stats.tokens.cacheWrite)}/${n(bill.stats.tokens.output)} tokens, ${(bill.stats.cost ?? 0).toFixed(4)} USD; the person's own turns at the meter: ${sum(own.filter((line) => line.reported && line.mark === bill.mark).map((line) => line.reported ?? { input: 0, output: 0 }))}`);
    if (bill?.own_messages)
        console.log(`- OpenCode's own messages of session ${bill.mark}: ${bill.own_messages.answers} answers, ${n(bill.own_messages.input)}/${n(bill.own_messages.output)} tokens, ${bill.own_messages.cost.toFixed(4)} USD; the person's own turns at the meter: ${sum(own.filter((line) => line.reported).map((line) => line.reported ?? { input: 0, output: 0 }))}`);
}
