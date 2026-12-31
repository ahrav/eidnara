/**
 * Outside seat h416 (use, ergonomics; O5.3): reads the records of `walk.ts` and prints, for each session of each
 * run, what the model was sent beside what the plugin's facts and the reports say of it.
 *
 * `bun outside-h416/table.ts <out directory> <run> [<run> ...]`. No part of a tree that lands.
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

type Json = Record<string, unknown>;
const [out, ...runs] = process.argv.slice(2);
if (!out || runs.length === 0) throw new Error("usage: bun table.ts <out directory> <run> [<run> ...]");

const passOf = (line: string): Json | undefined => {
    const at = line.indexOf(" fact pass ");
    return at < 0 ? undefined : (JSON.parse(line.slice(at + " fact pass ".length)) as Json);
};

console.log("| run | session | passes in the log | requests the model got | of them with the daemon's output | facts `applied true` | facts `applied false` | said applied, sent as the harness made it | said not applied, sent with the output | passes the daemon ran |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const run of runs) {
    const record = JSON.parse(readFileSync(join(out, run, "record.json"), "utf8")) as { sessions: Json[]; doctors: Json[] };
    for (const session of record.sessions) {
        const facts = (session.facts as string[]).map(passOf).filter((fact): fact is Json => fact !== undefined);
        // The line that a tool's command wrote in the cell `forged` holds a count of messages that no pass of the rig has.
        const own = facts.filter((fact) => fact.messages !== 4242);
        const requests = session.requests as { has_session_history: boolean }[];
        let next = 0;
        let saidAppliedSentRaw = 0;
        let saidNotAppliedSentEdited = 0;
        for (const fact of own) {
            if (fact.decision === "cancelled") continue;
            const request = requests[next];
            next += 1;
            if (request === undefined) continue;
            if (fact.applied === true && !request.has_session_history) saidAppliedSentRaw += 1;
            if (fact.applied === false && request.has_session_history) saidNotAppliedSentEdited += 1;
        }
        const daemon = typeof session.daemon_passes === "number" ? String(session.daemon_passes / 2) : "-";
        console.log(
            `| ${run} | ${String(session.name)} | ${own.length}${facts.length > own.length ? ` (+${facts.length - own.length} written by a tool)` : ""} | ${requests.length} | ${requests.filter((request) => request.has_session_history).length} | ${own.filter((fact) => fact.applied === true).length} | ${own.filter((fact) => fact.applied === false).length} | ${saidAppliedSentRaw} | ${saidNotAppliedSentEdited} | ${daemon} |`,
        );
    }
}

console.log("");
console.log("| run | report | exit | session-tagged lines in order | `applied true` in order | `applied false` in order | lines read | free text counted | process facts without a session |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const run of runs) {
    const directory = join(out, run);
    for (const file of readdirSync(directory).filter((entry) => entry.startsWith("doctor-") && entry.endsWith(".md")).sort()) {
        const text = readFileSync(join(directory, file), "utf8");
        const ordered = text.slice(Math.max(0, text.indexOf("\nThe last "))).split("\n");
        const tagged = ordered.filter((line) => /, session \d+: /.test(line));
        const untagged = ordered.filter((line) => /^- \d{4}-\d{2}-\d{2} \d{2}:\d{2}: /.test(line));
        const read = /lines read from its end: (\d+)/.exec(text)?.[1] ?? "-";
        const free = /- (\d+) lines of free text/.exec(text)?.[1] ?? "-";
        const name = file.replace(/^doctor-/, "").replace(/\.eidnara-pi-issue-.*$/, "").replace(/\.eidnara-issue-.*$/, "");
        const screen = join(directory, `doctor-${name}.screen.txt`);
        const exit = existsSync(screen) ? (/--- exit (\S+)/.exec(readFileSync(screen, "utf8"))?.[1] ?? "-") : "-";
        console.log(`| ${run} | ${name} | ${exit} | ${tagged.length} | ${tagged.filter((line) => line.includes("applied true")).length} | ${tagged.filter((line) => line.includes("applied false")).length} | ${read} | ${free} | ${untagged.length} |`);
    }
}

// The cell `caught`: for each hold of the daemon, what the daemon's own status says of the pass beside the plugin's fact.
const caught: string[] = [];
for (const run of runs) {
    const record = JSON.parse(readFileSync(join(out, run, "record.json"), "utf8")) as { sessions: Json[] };
    for (const session of record.sessions.filter((entry) => entry.name === "caught")) {
        const marks = session.marks as Json[];
        const facts = (session.facts as string[]).filter((line) => line.includes(" fact pass "));
        const requests = session.requests as { has_session_history: boolean; messages: number }[];
        for (let at = 0; at < marks.length; at += 1) {
            const before = marks[at] as Json;
            const delay = /^probe ahead of the hold at (\d+) ms$/.exec(String(before.what))?.[1];
            if (delay === undefined) continue;
            const after = marks.slice(at + 1).find((mark) => String(mark.what).startsWith("probe two seconds behind the hold")) as Json | undefined;
            const over = marks.slice(at + 1).find((mark) => mark.what === "turn over") as Json | undefined;
            if (after === undefined || over === undefined) continue;
            const traceBefore = (before.pass_trace ?? {}) as Json;
            const traceAfter = (after.pass_trace ?? {}) as Json;
            const received = traceAfter.last_received_at_ms !== traceBefore.last_received_at_ms;
            const completed = traceAfter.last_completed_at_ms !== traceBefore.last_completed_at_ms;
            // The request of the held turn is the one that the mock provider had got when the turn was over.
            const request = requests[Number(over.requests) - 1];
            // The fact of the held turn is the last one written before the turn was over.
            const overAt = String(over.at);
            const fact = facts.filter((line) => line.slice(1, 25) <= overAt).at(-1) ?? "";
            const told = fact.slice(fact.indexOf(" fact pass ") + " fact pass ".length);
            const turnOverMs = Date.parse(overAt);
            caught.push(
                `| ${run} | ${delay} | ${received ? "yes" : "no"} | ${completed ? `yes, ${Number(traceAfter.last_completed_at_ms) - turnOverMs} ms behind the turn's end` : "no"} | ${String(before.coverage_ordinal)} to ${String(after.coverage_ordinal)} | ${String(before.row_version)} to ${String(after.row_version)} | ${request ? `${request.messages} messages, ${request.has_session_history ? "with" : "without"} the daemon's output` : "-"} | \`${told}\` |`,
            );
        }
    }
}
if (caught.length > 0) {
    console.log("");
    console.log("| run | daemon held, ms behind the turn's start | the daemon received the pass | the daemon completed it | coverage ordinal, ahead of the hold to two seconds behind it | row version | the request the model got | the plugin's fact |");
    console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const line of caught) console.log(line);
}
