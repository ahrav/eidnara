// Outside seat h459: the table of state by surface, from the records under cases/ and the readings below.
// usage: bun table.ts <cases directory> > table.md
import { readdirSync, readFileSync } from "node:fs";

const dir = process.argv[2] ?? "cases";
// case: [what was set, how the words read (fits | less | other), whether the next act is told (told | not told | -), a note]
const readings: Record<string, [string, string, string, string]> = {
    "c01-level": ["service up, gives all; three memories and two records hold a word", "fits", "-", "the hand-worked order: more terms first, a memory ahead of a record"],
    "c02-nothing-listens": ["nothing listens at the address", "less", "not told", "one of the thirteen of 611 equal bytes"],
    "c03-held-at-access": ["service takes `access` and never answers", "less", "not told", "5 s wait; asked nothing more"],
    "c04-closed-at-access": ["service closes behind `access` with no line", "less", "not told", ""],
    "c05-records-no-line-feed": ["`records` answered with the right JSON and no line feed", "less", "not told", "a mistake of the service's author"],
    "c06-records-lacks-all": ["`records` answered without `all`", "less", "not told", "a mistake of the service's author"],
    "c07-revision-a-string": ["`records` gives `\"revision\":\"5\"`", "less", "not told", "a mistake of the service's author"],
    "c08-access-true": ["`access` answered `{\"given\":true}`", "less", "not told", "a mistake of the service's author"],
    "c09-denied-at-access": ["a person the service does not know", "fits", "told", "the Find names `memory` alone (t02)"],
    "c10-denied-at-records": ["`access` given, `records` denied", "fits", "told", ""],
    "c11-denied-at-record": ["access ends at the second reading", "fits", "told", "a second Find without the records (t04)"],
    "c12-a-part": ["service says `all: false`", "fits", "told", "ask the service for the rest"],
    "c13-a-key-twice": ["service says `all: true`, one key twice", "less", "not told", "1 of 3 records dropped by the host; same bytes as c12 but for the time"],
    "c14-out-of-bounds": ["`all: true`; a key of 513 bytes, a revision of 2^53, a text over 4,096 bytes", "less", "not told", "3 of 5 dropped by the host; same bytes as c12 but for the time"],
    "c15-1025-records": ["1,025 records", "fits", "told", "the one cause with a line of its own"],
    "c15b-1024-records": ["1,024 records of two terms, the bound itself", "fits", "-", "1 memory and 31 records shown; 993 records and 2 memories that match are behind the cut, as the comment says"],
    "c15c-answer-over-8-mib": ["an answer of 9,437,387 bytes", "fits", "told", ""],
    "c16-changed-between": ["a record changes between the ranking and the second reading", "fits", "-", "`told: changed`, the new revision and text"],
    "c17-deleted-between": ["a record is deleted between the two", "fits", "-", "left out, nothing in its place"],
    "c18-changed-to-no-match": ["a record changes to a text with no word of the query", "fits", "-", "shown at the place its old text earned, `told: changed`"],
    "c19-slow-1s": ["each request takes 1 s", "fits", "-", "4 requests, 4 s"],
    "c20-closed-at-record": ["service closes at the second reading", "less", "not told", "a second Find without the records (t05)"],
    "c21-record-of-another-key": ["second reading gives another key's record", "less", "not told", ""],
    "c22-slow-4500ms-forty-records": ["each of 33 requests takes 4.5 s, under the wait of 5 s", "fits", "-", "one question, 148.6 s, nothing on either stream for 139 s"],
    "c23-no-records-all": ["service holds no record for her, `all: true`", "fits", "-", ""],
    "c24-not-json": ["`records` answered `503 service temporarily unavailable`", "less", "not told", ""],
    "c25-crlf": ["`access` answered with CR LF at its end", "fits", "-", "taken"],
    "c26-pretty-printed": ["`records` answered as JSON over six lines", "less", "not told", "a mistake of the service's author"],
    "c28-member-beside-given": ["`records` answered with a member beside `given`", "less", "not told", "a mistake of the service's author"],
    "c29-member-in-record": ["a member more in a record and beside `records`", "fits", "-", "taken"],
    "c30-one-record-lacks-text": ["one of two records lacks `text`", "less", "not told", "the whole answer is lost, where c14's faulty records are dropped alone"],
    "c31-forty-records": ["forty records of two terms", "fits", "-", "1 memory and 31 records shown; 9 records and 2 memories behind the cut"],
    "c32-control-characters": ["a line feed in a key; a line feed, ESC, quotes and U+2028 in a text", "fits", "-", "one line, ESC escaped"],
    "c33-an-http-server": ["an HTTP server at the address", "less", "not told", "a fourteenth state of the same word and no line (another workspace, so other bytes)"],
    "m01-daemon-stopped-before": ["daemon stopped before the run; service up", "less", "told", "no line though the service gave her records; the log names `discovery_failed`"],
    "m02-daemon-stopped-between-bind-and-find": ["daemon stopped between the Bind and the Find; service up", "other", "not told", "`unavailable` beside a service that answered; status 0"],
    "m03-daemon-stopped-between-find-and-read": ["daemon stopped between the Find and a Read; service up", "less", "told", "a served Find, a read memory and a read record discarded"],
    "m04-memory-corrected-between": ["a memory is corrected between the Find and its Read", "fits", "-", "`told: changed`, revision 2, the new text"],
    "m05-memory-off": ["the daemon's user file turns memory off", "other", "not told", "`complete`, `current` beside none of three memories that hold the words"],
    "m06-memory-retired-between": ["a memory is retired between the Find and its Read", "fits", "-", "left out"],
    "m07-right-behind-a-start": ["asked right behind a restart of the daemon", "fits", "-", "the store was ready"],
    "m08-scan-bound-1": ["gateway argument `--scan-bound 1`", "fits", "told", "the memory's gap is named"],
    "m09-memory-written-during-second-reading": ["a memory is written 24 ms behind the Find; second readings take 3 s each", "less", "-", "`current` on a line printed 6 s later that lacks it"],
    "m09b-asked-again": ["the same question again at once", "fits", "-", "the new memory stands first"],
    "a01-address-by-name": ["service address `localhost:47401`", "less", "not told", "usage line, no word on the form"],
    "a02-address-with-scheme": ["service address `http://127.0.0.1:47402`", "less", "not told", "usage line"],
    "a03-address-no-port": ["service address `127.0.0.1`", "less", "not told", "usage line"],
    "a04-empty-query": ["query `\"\"`", "fits", "-", "no term: no result, both `complete`"],
    "a05-query-no-term": ["query `?!`", "fits", "-", "no term"],
    "a06-empty-person": ["person `\"\"`", "less", "not told", "the log holds no line of the Bind; the service was asked"],
    "a07-workspace-space": ["workspace `ws live`, never written", "less", "not told", "`complete`, `current` beside a memory that was never there"],
    "a08-no-gateway-program": ["a gateway program that is not there", "fits", "told", ""],
    "a09-gateway-argument": ["gateway argument `gatway`", "fits", "told", "the gateway's 46 lines of usage stand above the phrase"],
    "a10-no-gateway-argument": ["no gateway argument, which the usage line marks as optional", "fits", "told", "the gateway's `missing command` and 46 lines"],
    "a11-empty-data-root": ["a data root with no daemon", "fits", "told", "the log names `discovery_failed`"],
    "a12-empty-workspace": ["workspace `\"\"`", "less", "not told", "the log holds no line of the Bind; the service gave her records"],
    "a13-person-257-bytes": ["a person of 257 bytes", "less", "not told", "the log holds no line of the Bind"],
    "a14-query-4097-bytes": ["a query of 4,097 bytes", "less", "not told", "the log holds no line of the Find; the service gave her records"],
    "a15-person-line-feed": ["a person with a line feed in the name", "fits", "told", "bound; the service denies an unknown person"],
    "a16-workspace-a-path": ["workspace given as a directory's path", "less", "not told", "no project is mapped; `complete`, `current` beside nothing"],
    "b01-as-ada": ["ada, who has a memory of her own and reads every record", "fits", "-", "her own memory first"],
    "b02-as-ben": ["ben, who reads one record", "fits", "-", "none of ada's own memory, one record"],
    "t01-sent-level": ["c01 behind a gateway that keeps the lines it is sent", "fits", "-", "Find: both sources, 3 candidates"],
    "t02-sent-denied": ["c09 behind that gateway", "fits", "told", "Find: `memory` alone, no `candidates` member"],
    "t03-sent-nothing-listens": ["c02 behind that gateway", "less", "not told", "Find: both sources, no `candidates` member"],
    "t04-sent-denied-at-record": ["c11 behind that gateway", "fits", "told", "two Finds, the second of `memory` alone"],
    "t05-sent-closed-at-record": ["c20 behind that gateway", "less", "not told", "two Finds, the second with no `candidates` member"],
};

const rows: string[] = [];
const count: Record<string, number> = {};
for (const file of readdirSync(dir).filter((name) => name.endsWith(".txt")).sort()) {
    const name = file.slice(0, -4);
    const text = readFileSync(`${dir}/${file}`, "utf8");
    const lines = text.split("\n");
    const at = lines.findIndex((line) => line.startsWith("--- standard output"));
    const out = lines[at + 1] ?? "";
    const status = /^--- status (\d+), (\d+) ms/m.exec(text);
    const said = lines.filter((line) => line.startsWith("live_question: ") || line.startsWith("usage: live_question")).map((line) => `\`${line.replace(/^usage: live_question .*$/, "usage: live_question …")}\``);
    let shown = "no line";
    let reports = "";
    if (out.startsWith("{")) {
        const line = JSON.parse(out) as { results: { source: string }[]; sources: Record<string, unknown>[] };
        const of = (source: string) => line.results.filter((result) => result.source === source).length;
        shown = `${of("memory")} m, ${of("host_records")} r`;
        reports = line.sources.map((report) => {
            const word = [report.outcome, report.gap, report.freshness].filter(Boolean).join(" ");
            return `${report.source === "memory" ? "M" : "R"}: ${word}${"fetched_at_ms" in report ? " +time" : ""}`;
        }).join("; ");
    }
    const [set, words, next, note] = readings[name] ?? ["", "?", "?", ""];
    if (!name.startsWith("t")) count[`words ${words}`] = (count[`words ${words}`] ?? 0) + 1;
    if (!name.startsWith("t")) count[`next act ${next}`] = (count[`next act ${next}`] ?? 0) + 1;
    rows.push(`| ${name.replace(/-.*/, "")} | ${set} | ${shown} | ${reports} | ${said.join(" ") || "none"} | ${status?.[1]}, ${status?.[2]} ms | ${words} | ${next} | ${note} |`);
}
console.log("| case | what was set | results shown | the reports | the example's own lines on standard error | status, time | the words | the next act | note |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
console.log(rows.join("\n"));
console.log("");
// the counts are printed at the end, with the walk
// The three runs of the walk that are runs of the example, from walk/w4-pin.*, w5-tip-gateway-pin-daemon.* and w9-first-line.*.
console.log("");
console.log("The walk's three runs of the example (records under `walk/`), counted with the states above:");
console.log("");
console.log("| case | what was set | results shown | the reports | the example's own lines on standard error | status | the words | the next act | note |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
console.log("| w4 | the pinned build's gateway and daemon, as the README's walk has them | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1 | fits | told | the log's line says `unsupported_version`; the service had given her records |");
console.log("| w5 | the tip's gateway beside the pinned daemon | no line |  | `live_question: the Bind was refused; see the gateway's log` | 1 | fits | told | the log says `daemon_unreachable`, `another_build` and what to do |");
console.log("| w9 | the tip's gateway and daemon, one memory, three records | 1 m, 2 r | M: complete current; R: complete +time | none | 0 | fits | - | the first printed line, 17:03:04 UTC |");
count["words fits"] = (count["words fits"] ?? 0) + 3;
count["next act told"] = (count["next act told"] ?? 0) + 2;
count["next act -"] = (count["next act -"] ?? 0) + 1;
console.log("");
console.log(`Counts over the ${rows.filter((row) => !row.startsWith("| t")).length + 3} states (t01 to t05 left out): ${Object.entries(count).sort().map(([what, n]) => `${what}: ${n}`).join("; ")}.`);
