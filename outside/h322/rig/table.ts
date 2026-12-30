// Seat h322 rig, part 4: the tables over the reports of the cells. bun table.ts <outDir>... prints Markdown.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Scan } from "./lib";

interface Kill { kind: "D" | "P"; spec: string; act: string; atMs: number; note: string }
interface Span { first: number; last: number; requests: number }
interface Report {
    harness: "pi" | "oc"; tag: string; arm: string; window?: number; kills: string; failed: boolean; notes: string[];
    acts: Array<{ act: string; ms: number; ok: boolean }>; killed: Kill[]; scans: Scan[];
    requests: { count?: number; spans?: Record<string, Span | null>; history?: { requestsWithBlock: number; longestChars: number; all: Record<string, number>; requestsWithListedOnly: number } };
    summarizer: { requests?: number; shown?: Record<string, number> }; summarizerAt?: Array<{ at: string; shown: Record<string, number> }>;
}
const reports: Report[] = [];
for (const dir of process.argv.slice(2)) {
    for (const name of readdirSync(dir)) {
        if (!/^(pi|oc)-[LUH]-.*\.json$/.test(name)) continue;
        const report = JSON.parse(readFileSync(join(dir, name), "utf8")) as Report;
        // A cell with the wide window is an arm of its own.
        if ((report.window ?? 30_000) > 30_000) report.arm = `${report.arm}w`;
        reports.push(report);
    }
}
const ARMS = ["L", "Lw", "H", "U"];
const ARM_SAYS: Record<string, string> = { L: "listed, Eidnara folds", Lw: "listed, Eidnara folds, window of 200,000 tokens", H: "listed, the harness folds", U: "nothing listed (control)" };
const PRE = ["start", "plant-1", "plant-2", "plain", "fail-bash", "quiet", "scan-planted", "fold", "quote", "memory", "search", "gateway", "step-back", "restart", "fork", "plant-3", "scan-before-edit"];
const EDIT = ["list-off", "list-on", "scan-before-compact"];
/** The class of a scan: at a kill before the list's edit, at a kill behind it, or one of the day's own scans. */
function classOf(at: string): string {
    if (!at.startsWith("kill") && !at.startsWith("held:")) return at;
    const act = at.startsWith("held:") ? at.slice(5) : at.slice(at.lastIndexOf("@") + 1);
    return PRE.includes(act) ? "kill, before the edit" : EDIT.includes(act) ? "kill, behind the edit" : "kill, behind the compaction";
}
const CLASSES = ["planted", "kill, before the edit", "before-edit", "kill, behind the edit", "before-compact", "kill, behind the compaction", "end"];
const PLACES = ["eidnara-kernel-store", "eidnara-memory-store", "eidnara-artifacts", "eidnara-other-store", "eidnara-data-other", "daemon-log", "plugin-log", "eidnara-temp", "project-eidnara-dir", "tmp-or-other", "workdir", "config-or-cache", "harness-store", "harness-other"];
const EIDNARA = PLACES.filter((place) => !place.startsWith("harness"));
/** The forms of a place in one scan: a word's family and form, with `+` behind it where the result is 9 or 10 (the two that stand in the request when the list is edited). */
function formsIn(scan: Scan, place: string): Set<string> {
    const out = new Set<string>();
    for (const file of scan.files) {
        if (file.place !== place) continue;
        for (const word of Object.keys(file.marks)) out.add(word.slice(4, 6) + (Number(word.slice(12, 14)) >= 9 && word[4] === "l" ? "+" : ""));
        for (const key of file.digests) { const [family, n] = key.split(/[:+]/); out.add(`${family}#${family === "l" && Number(n) >= 9 ? "+" : ""}`); }
        for (const id of file.encoded) out.add(`${id.includes("split") ? id.slice(0, 1) : id.slice(4, 5)}~${id.split("/")[1]}`);
    }
    return out;
}
const LISTED_ONLY = ["lp", "ls", "lt", "lj", "le", "ld", "l#"];
const ECHO = ["la", "lq", "lm", "lk"];
const isListedOnly = (form: string) => LISTED_ONLY.includes(form.replace("+", "")) || form.startsWith("l~") || form.startsWith("b");
const isEcho = (form: string) => ECHO.includes(form.replace("+", ""));
const say = (line = "") => console.log(line);
const cellsOf = (harness: string, arm: string) => reports.filter((report) => report.harness === harness && report.arm === arm);
const kindOf = (kill: Kill) => (kill.spec.startsWith("W:") ? "W" : kill.spec.startsWith("B:") ? "B" : /^[FGCR]:/.test(kill.spec) ? "F" : kill.spec.startsWith("M:") ? "M" : kill.kind === "P" ? "P" : kill.spec.startsWith("T:") ? "T" : "D");
const median = (values: number[]) => { const sorted = values.slice().sort((a, b) => a - b); return sorted.length === 0 ? "n/a" : String(sorted[Math.floor(sorted.length / 2)]); };

say(`# Seat h322: the tables (${reports.length} cells)`);
say();
say("## 1. The cells and the kills");
say();
say("| harness | arm | cells | days that ran to their end | kill instants with a search behind them | D: the daemon at the n-th write call of one of its threads (strace) | T: the daemon at the rig's instant | P: the harness's process, the plugin in it | B: the daemon and the harness at one instant | F: the daemon while a model call of its own is held open | M: the model-execution child of that call | W: the portable contract's gateway |");
say("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
const total = { cells: 0, kills: 0 };
for (const harness of ["pi", "oc"]) {
    for (const arm of ARMS) {
        const cells = cellsOf(harness, arm);
        if (cells.length === 0) continue;
        const killed = cells.flatMap((cell) => cell.killed);
        total.cells += cells.length;
        const both = new Set(cells.flatMap((cell) => cell.killed.filter((kill) => kindOf(kill) === "B").map((kill) => `${cell.tag} ${kill.spec}`))).size;
        const of = (kind: string) => killed.filter((kill) => kindOf(kill) === kind).length;
        const instants = of("D") + of("T") + of("P") + of("F") + of("M") + of("W") + both;
        total.kills += instants;
        say(`| ${harness} | ${arm}: ${ARM_SAYS[arm]} | ${cells.length} | ${cells.filter((cell) => !cell.failed).length} | ${instants} | ${of("D")} | ${of("T")} | ${of("P")} | ${both} | ${of("F")} | ${of("M")} | ${of("W")} |`);
    }
}
say(`| all | | ${total.cells} | | ${total.kills} | | | | | | | |`);
say();
say("The act of the day in which each kill fell (arms L, Lw and H together; `D`, `T`, `P` as above):");
say();
for (const harness of ["pi", "oc"]) {
    const byAct = new Map<string, Record<string, number>>();
    for (const kill of reports.filter((report) => report.harness === harness && report.arm !== "U").flatMap((cell) => cell.killed)) {
        const row = byAct.get(kill.act) ?? {};
        row[kindOf(kill)] = (row[kindOf(kill)] ?? 0) + 1;
        byAct.set(kill.act, row);
    }
    const order = [...PRE, ...EDIT, "compact", "last-fold", "end"].filter((act) => byAct.has(act));
    say(`- ${harness}: ${order.map((act) => `${act} ${Object.entries(byAct.get(act) ?? {}).map(([kind, count]) => `${kind}${count}`).join("/")}`).join("; ")}`);
}
say();
say("The call that a D kill stood at (strace's record of the call that the signal took), by its file:");
say();
for (const harness of ["pi", "oc"]) {
    const counts = new Map<string, number>();
    for (const kill of reports.filter((report) => report.harness === harness).flatMap((cell) => cell.killed)) {
        if (!kill.note.startsWith("AT ")) continue;
        const hit = /^AT \d+ (?:<\.\.\. )?([a-z0-9]+)(?:\(\d+<([^>]*)>| resumed)/.exec(kill.note);
        const file = (hit?.[2] ?? "(resumed; its file stands in the line before)").replace(/^.*\/(host|data)\//, "").replace(/objects\/[0-9a-f/]+/, "objects/..").replace(/\.dir-\d+\.tmp/, ".dir-..tmp").replace(/\.artifact-[0-9a-f-]+/, ".artifact-..").replace(/\.inspect-[0-9a-z-]+/, ".inspect-..").replace(/tmp\/[^/]+$/, "tmp/..").replace(/\[\w+\]/, "(eventfd)");
        const key = `${hit?.[1] ?? "?"} ${file}`;
        counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    say(`- ${harness}: ${[...counts.entries()].sort((a, b) => b[1] - a[1]).map(([key, count]) => `${count}× ${key}`).join("; ")}`);
}

say();
if (reports.some((report) => report.killed.some((kill) => kill.note.startsWith("GW AT ")))) {
    say("The call that a W kill by strace stood at (the gateway's write that the signal took), by what it wrote to:");
    say();
    const counts = new Map<string, number>();
    for (const kill of reports.flatMap((cell) => cell.killed)) {
        if (!kill.note.startsWith("GW AT ")) continue;
        const hit = /^GW AT \d+ (?:<\.\.\. )?([a-z0-9]+)(?:\((\d+)<([^>]*)>| resumed)/.exec(kill.note);
        const key = `${hit?.[1] ?? "?"} to descriptor ${hit?.[2] ?? "?"} (${(hit?.[3] ?? "resumed").replace(/\[\d+\]/, "")})`;
        counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    say(`- ${[...counts.entries()].sort((a, b) => b[1] - a[1]).map(([key, count]) => `${count}× ${key}`).join("; ")}`);
    say();
}
say("## 2. The statement: a listed tool's result in a place, by the time of the search");
say();
say("A cell reads `a / b / n`: of `n` searches of that time, `a` found in that place a form that stands in a listed tool's result alone (the long word `lp`, a half of the split word `ls` `lt`, the JSON value `lj`, the JSON string beside escapes `le`, Pi's `details` `ld`, the SHA-256 of a result's text, the UTF-16, hex or base64 of a word, or any word of the failing listed `bash`), and `b` found a word that the model itself repeated (the turn's answer `la`, a later answer `lq`, the explicit memory write `lm`, the search `lk`). The times: at a kill before the list's edit; the day's own searches before the edit (`planted` behind the results, `before-edit` behind the fold, the quote, the memory write, the search, the restart, the fork and two more results); behind the edit of the list (the tool taken off for one typed turn and put back); behind the harness's own summary and the last fold.");
for (const harness of ["pi", "oc"]) {
    for (const arm of ARMS) {
        const cells = cellsOf(harness, arm);
        if (cells.length === 0) continue;
        const scans = cells.flatMap((cell) => cell.scans);
        const times: Array<[string, string[]]> = [["at a kill, before the edit", ["kill, before the edit"]], ["the day's searches before the edit", ["planted", "before-edit"]], ["behind the edit (and kills there)", ["kill, behind the edit", "before-compact"]], ["behind the harness's summary (and kills there), and the end", ["kill, behind the compaction", "end"]]];
        say();
        say(`### ${harness}, arm ${arm} (${ARM_SAYS[arm]}): ${cells.length} cells, ${scans.length} searches`);
        say();
        say(`| place | ${times.map(([label]) => label).join(" | ")} |`);
        say(`| --- | ${times.map(() => "---").join(" | ")} |`);
        const empty: string[] = [];
        for (const place of PLACES) {
            const row = times.map(([, classes]) => {
                const of = scans.filter((scan) => classes.includes(classOf(scan.at)));
                const listed = of.filter((scan) => [...formsIn(scan, place)].some(isListedOnly)).length;
                const echo = of.filter((scan) => [...formsIn(scan, place)].some(isEcho)).length;
                return `${listed} / ${echo} / ${of.length}`;
            });
            if (row.every((cell) => cell.startsWith("0 / 0 /"))) empty.push(place);
            else say(`| ${place} | ${row.join(" | ")} |`);
        }
        if (empty.length > 0) { say(); say(`In no search of this arm did these places hold a listed-only form or a repeated word: ${empty.join(", ")}.`); }
        const before = scans.filter((scan) => ["kill, before the edit", "planted", "before-edit"].includes(classOf(scan.at)));
        const hit = before.filter((scan) => EIDNARA.some((place) => [...formsIn(scan, place)].some(isListedOnly)));
        say();
        say(`Before the edit of the list, searches in which any place of Eidnara's held a listed-only form: **${hit.length} of ${before.length}** (${before.filter((scan) => classOf(scan.at).startsWith("kill")).length} of them at a kill). Files searched in them: ${before.reduce((sum, scan) => sum + scan.scanned, 0)}; bytes: ${before.reduce((sum, scan) => sum + scan.bytes, 0)}.`);
        // Which forms travel together where a place of Eidnara's did hold a listed-only form.
        const byForm = new Map<string, number>();
        const later = scans.filter((scan) => !before.includes(scan));
        for (const scan of later) {
            const forms = new Set<string>();
            for (const place of EIDNARA) for (const form of formsIn(scan, place)) if (isListedOnly(form)) forms.add(form.replace("+", ""));
            for (const form of forms) byForm.set(form, (byForm.get(form) ?? 0) + 1);
        }
        if (byForm.size > 0) say(`Behind the edit and the harness's summary (${later.length} searches), the forms that a place of Eidnara's held, each with the number of searches: ${[...byForm.entries()].sort().map(([form, count]) => `${form} ${count}`).join(", ")}.`);
        const identities = cells.map((cell) => cell.scans.find((scan) => scan.at === "before-edit")?.identities).filter((item) => item) as Array<{ word: number; digest: number }>;
        if (identities.length > 0) say(`Tool results in \`block_identities\` at \`before-edit\`, median over ${identities.length} cells: ${median(identities.map((item) => item.word))} under the fixed word, ${median(identities.map((item) => item.digest))} under a digest of their bytes.`);
    }
}

say();
say("## 3. The control of the search: where each form is found when no tool is listed, and what the rig planted");
say();
say("Arm U runs the same day with an empty list, so every result is kept as the product keeps any result. A cell names the forms of the listed-in-other-arms tool `probe` that at least one search of the arm found in that place (`#` the SHA-256 of a result, `~` another encoding of a word: `newline` the two halves with the line break between them, `escaped` with `\\n`, `space` with a space).");
say();
say("| harness | place | forms found (searches that found any / searches) |");
say("| --- | --- | --- |");
for (const harness of ["pi", "oc"]) {
    const scans = cellsOf(harness, "U").flatMap((cell) => cell.scans);
    for (const place of PLACES) {
        const forms = new Set<string>();
        let any = 0;
        for (const scan of scans) {
            const found = [...formsIn(scan, place)].filter((form) => form.startsWith("l"));
            if (found.length > 0) any += 1;
            for (const form of found) forms.add(form.replace("+", ""));
        }
        if (forms.size > 0) say(`| ${harness} | ${place} | ${[...forms].sort().join(" ")} (${any} / ${scans.length}) |`);
    }
}
say();
say("What the rig planted, in every arm: one line in the plugin's log and one in the daemon's kept log (`xp`, the split `xs` `xt`, the JSON `xj`), and one row made and deleted again in a SQLite file in rollback mode and in one in write-ahead mode (`xm`, never in a live row).");
say();
say("| harness | planted line found in the plugin's log | in the daemon's log | deleted row found in the two files' bytes | deleted row found in a live cell |");
say("| --- | --- | --- | --- | --- |");
for (const harness of ["pi", "oc"]) {
    const scans = reports.filter((report) => report.harness === harness).flatMap((cell) => cell.scans);
    const has = (scan: Scan, place: string, form: string) => formsIn(scan, place).has(form);
    const live = scans.filter((scan) => scan.cells.some((cell) => Object.keys(cell.marks).some((word) => word.startsWith("h322xm")))).length;
    say(`| ${harness} | ${scans.filter((scan) => has(scan, "plugin-log", "xp") && has(scan, "plugin-log", "xs") && has(scan, "plugin-log", "xt") && has(scan, "plugin-log", "xj")).length} / ${scans.length} | ${scans.filter((scan) => has(scan, "daemon-log", "xp")).length} / ${scans.length} | ${scans.filter((scan) => has(scan, "eidnara-other-store", "xm")).length} / ${scans.length} | ${live} / ${scans.length} |`);
}

say();
say("## 4. What a kill leaves beside the stores");
say();
say("Files of the data root, the logs and the temporary directory that a search behind a kill listed and that the end of no day without a kill holds (the run's own names taken out). The last column counts the ends of days with a kill that still held such a file.");
say();
const shape = (path: string) => path.replace(/^(pi-e2e|opencode-e2e)-[0-9a-z-]+\//, "").replace(/^(host|data)\//, "<data root>/").replace(/[0-9a-f]{16,}/g, "<hex>").replace(/-\d{3,}-\d{6,}/g, "-<pid>-<time>").replace(/eidnara-capture-\w+/, "eidnara-capture-<6>").replace(/\d{4,}/g, "<n>").replace(/direct-host\.\d+\.log|stderr\.\d+\.log/, "<kept log>");
say("| harness | file | searches at a kill that listed it (of) | largest bytes of one | ends of days with a kill that still listed it (of) | days' own searches behind a kill that listed it |");
say("| --- | --- | --- | --- | --- | --- |");
for (const harness of ["pi", "oc"]) {
    const cells = reports.filter((report) => report.harness === harness && report.arm !== "U");
    const cleanEnd = new Set(cells.filter((cell) => cell.killed.length === 0).flatMap((cell) => cell.scans.filter((scan) => scan.at === "end").flatMap((scan) => (scan.listing ?? []).map(([path]) => shape(path)))));
    const rows = new Map<string, { kill: number; bytes: number; end: number; day: number }>();
    let killScans = 0;
    const killed = cells.filter((item) => item.killed.length > 0);
    for (const cell of killed) {
        for (const scan of cell.scans) {
            const isKill = scan.at.startsWith("kill");
            if (isKill) killScans += 1;
            const seen = new Map<string, number>();
            for (const [path, size] of scan.listing ?? []) { const key = shape(path); if (!cleanEnd.has(key)) seen.set(key, Math.max(seen.get(key) ?? 0, size)); }
            for (const [key, bytes] of seen) {
                const row = rows.get(key) ?? { kill: 0, bytes: 0, end: 0, day: 0 };
                if (isKill) row.kill += 1;
                else if (scan.at === "end") row.end += 1;
                else row.day += 1;
                row.bytes = Math.max(row.bytes, bytes);
                rows.set(key, row);
            }
        }
    }
    for (const [key, row] of [...rows.entries()].sort((a, b) => b[1].kill + b[1].end - (a[1].kill + a[1].end)).slice(0, 14)) say(`| ${harness} | \`${key}\` | ${row.kill} (${killScans}) | ${row.bytes} | ${row.end} (${killed.length}) | ${row.day} |`);
}

say();
say("## 5. For how long a listed result goes to the model, and what Eidnara's own block and summarizer were given");
say();
say("The requests are those that the recording provider saw from the session's harness. `lp` is the long word of a listed result; `<session-history>` is Eidnara's block of summaries in a request.");
say();
say("| harness | arm | cells | requests a day (median) | first and last request that held `lp` (median) | requests that held `lp` (median) | requests that held an answer's `la` (median) | requests with `<session-history>` (median), its longest (chars, max) | requests whose `<session-history>` held a listed-only form (sum over cells) | the daemon's summarizer: requests (median); cells in which it was shown a listed-only form by the search before the edit, and by the end |");
say("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const harness of ["pi", "oc"]) {
    for (const arm of ARMS) {
        for (const [label, pick] of [["no kill", (cell: Report) => cell.killed.length === 0], ["with a kill", (cell: Report) => cell.killed.length > 0]] as const) {
            const cells = cellsOf(harness, arm).filter((cell) => !cell.failed && pick(cell) && cell.requests.spans);
            if (cells.length === 0) continue;
            const spans = cells.map((cell) => cell.requests.spans?.lp).filter((span) => span) as Span[];
            const listedForm = (shown: Record<string, number> | undefined) => Object.keys(shown ?? {}).some((form) => ["lp", "ls", "lt", "lj", "le", "bp"].includes(form));
            const shown = cells.filter((cell) => listedForm(cell.summarizer.shown));
            const shownBefore = cells.filter((cell) => listedForm((cell.summarizerAt ?? []).find((item) => item.at === "before-edit")?.shown));
            const histories = cells.map((cell) => cell.requests.history).filter((item) => item) as Array<NonNullable<Report["requests"]["history"]>>;
            const history = histories.length === 0 ? "not recorded" : `${median(histories.map((item) => item.requestsWithBlock))}, ${Math.max(...histories.map((item) => item.longestChars))}`;
            const listed = histories.length === 0 ? "not recorded" : `${histories.reduce((sum, item) => sum + item.requestsWithListedOnly, 0)} in ${histories.length} cells`;
            say(`| ${harness} | ${arm}, ${label} | ${cells.length} | ${median(cells.map((cell) => cell.requests.count ?? 0))} | ${median(spans.map((span) => span.first))} and ${median(spans.map((span) => span.last))} | ${median(spans.map((span) => span.requests))} | ${median(cells.map((cell) => cell.requests.spans?.la?.requests ?? 0))} | ${history} | ${listed} | ${median(cells.map((cell) => cell.summarizer.requests ?? 0))}; before the edit ${cells.some((cell) => cell.summarizerAt) ? shownBefore.length : "not recorded"}, by the end ${shown.length}, of ${cells.length} |`);
        }
    }
}
