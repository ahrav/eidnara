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
