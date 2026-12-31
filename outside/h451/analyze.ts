// Seat h451's analysis: holds a model of the build's matching against the build's own answers, audits every answer of
// every run against the rule it ran under, and counts what the merge at the cut gives each source.
// Run: bun analyze.ts > table.md
import { existsSync, readFileSync } from "node:fs";
import { matched, terms } from "./corpus-terms";

const root = "/home/tsw/research/outside";
// The corpus by name, as drive.ts takes it.
const corpusName = process.env.H451_CORPUS ?? "corpus";
const runsOf = corpusName === "corpus" ? "runs" : "runs-b";
const ran = (run: string) => existsSync(`${root}/${runsOf}/${run}.jsonl`);
const memories: { name: string; summary: string; rationale: string }[] = JSON.parse(readFileSync(`${root}/${corpusName}/memories.json`, "utf8"));
const records: { key: string; title: string }[] = JSON.parse(readFileSync(`${root}/${corpusName}/records.json`, "utf8"));
const queries: { id: string; words: number; query: string }[] = JSON.parse(readFileSync(`${root}/${corpusName}/queries.json`, "utf8"));
const seeded: { name: string; object_id: string }[] = JSON.parse(readFileSync(`${root}/${corpusName === "corpus" ? "seeded-d1.json" : "seeded-b-d1.json"}`, "utf8"));
const keyOf = new Map(seeded.map((row) => [row.name, row.object_id]));
const lowered = records.map((record) => record.title.toLowerCase());
const PAGE = 100;
const bytes = (a: string, b: string) => Buffer.compare(Buffer.from(a), Buffer.from(b));

type Entry = { source: "memory" | "host_records"; key: string; count: number; own: number };
type Model = { memory: Entry[]; sent: Entry[]; byKey: Map<string, Entry> };
// What the model says of one question: each source's matching records in that source's own order. A memory's own order
// is more terms first, then the newer (the later seeded); the live records' order is the one they were sent in, and
// `own` is the place in it.
function model(query: string): Model {
    const wanted = terms(query);
    const memory: Entry[] = memories
        .map((it, at) => ({ source: "memory" as const, key: keyOf.get(it.name)!, count: matched(wanted, `${it.summary}\n${it.rationale}`), own: -at }))
        .filter((it) => it.count > 0)
        .sort((a, b) => b.count - a.count || a.own - b.own);
    const sent: Entry[] = records
        .filter((_, at) => wanted.some((term) => lowered[at].includes(term)))
        .slice(0, PAGE)
        .map((it, at) => ({ source: "host_records" as const, key: it.key, count: matched(wanted, it.title), own: at }));
    const byKey = new Map([...memory, ...sent].map((it) => [`${it.source} ${it.key}`, it]));
    return { memory, sent, byKey };
}
type Rule = "tip" | "sources" | "round-robin" | "least-served";
// The live records in the order a rule gives them: more terms first; then the lower key (the tip) or the order sent.
const live = (m: Model, rule: Rule) => [...m.sent].sort((a, b) => b.count - a.count || (rule === "tip" ? bytes(a.key, b.key) : a.own - b.own));
// The one list a rule gives, for the sources in the order `first` names.
function merge(m: Model, rule: Rule, first: "memory" | "host_records"): Entry[] {
    const lists = { memory: m.memory, host_records: live(m, rule) };
    const place = (it: Entry) => (it.source === first ? 0 : 1);
    const turn = new Map<Entry, number>();
    for (const list of [lists.memory, lists.host_records]) {
        const seen = new Map<number, number>();
        for (const it of list) {
            seen.set(it.count, (seen.get(it.count) ?? 0) + 1);
            turn.set(it, seen.get(it.count)!);
        }
    }
    const all = [...lists.memory, ...lists.host_records];
    if (rule === "tip") return all.sort((a, b) => b.count - a.count || (a.source === b.source ? 0 : a.source === "memory" ? -1 : 1));
    if (rule === "sources") return all.sort((a, b) => b.count - a.count || place(a) - place(b));
    if (rule === "least-served") {
        // Record by record, the next one of the source with the fewest places so far, the earlier source of two.
        const list: Entry[] = [];
        const served = { memory: 0, host_records: 0 };
        for (const count of [...new Set(all.map((it) => it.count))].sort((a, b) => b - a)) {
            const queues = { memory: lists.memory.filter((it) => it.count === count), host_records: lists.host_records.filter((it) => it.count === count) };
            const next = { memory: 0, host_records: 0 };
            for (;;) {
                const open = (["memory", "host_records"] as const).filter((source) => next[source] < queues[source].length);
                if (open.length === 0) break;
                open.sort((a, b) => served[a] - served[b] || (a === first ? -1 : 1));
                const source = open[0];
                list.push(queues[source][next[source]++]);
                served[source] += 1;
            }
        }
        return list;
    }
    return all.sort((a, b) => b.count - a.count || turn.get(a)! - turn.get(b)! || place(a) - place(b));
}

type Line = { q: string; limit: number; order: "mh" | "hm" | "m" | "h"; sent: number; ms: number; answer: any };
function load(run: string): { lines: Line[]; micros: Map<string, number> } {
    const lines = readFileSync(`${root}/${runsOf}/${run}.jsonl`, "utf8").split("\n").filter((line) => line.length > 0).slice(1).map((line) => JSON.parse(line) as Line);
    const micros = new Map<string, number>();
    for (const line of readFileSync(`${root}/${runsOf}/${run}.stderr`, "utf8").split("\n")) {
        if (!line.startsWith("{")) continue;
        const event = JSON.parse(line);
        if (event.event === "answered" && typeof event.duration_us === "number") micros.set(event.request_id, event.duration_us);
    }
    return { lines, micros };
}
const models = new Map(queries.map((query) => [query.id, model(query.query)]));
const wordsOf = new Map(queries.map((query) => [query.id, query.words]));
const names = (results: any[]) => results.map((it) => `${it.source} ${it.key}`);
const out: string[] = [];
const say = (line = "") => out.push(line);

// 1. The model against the build: each source asked alone at the largest limit must answer the model's first 32.
say("## 1. The model held against the build's own answers");
say();
say("| run | Finds of `memory` alone | equal to the model | Finds of `host_records` alone | equal to the model |");
say("| --- | --- | --- | --- | --- |");
for (const run of ["tip-a", "tip-b", "proto-tip"]) {
    const { lines } = load(run);
    let [m, mOk, h, hOk] = [0, 0, 0, 0];
    for (const line of lines) {
        const it = models.get(line.q)!;
        const got = names(line.answer.results).join("|");
        if (line.order === "m") {
            m += 1;
            if (got === it.memory.slice(0, 32).map((e) => `memory ${e.key}`).join("|")) mOk += 1;
        } else if (line.order === "h") {
            h += 1;
            if (got === live(it, "tip").slice(0, 32).map((e) => `host_records ${e.key}`).join("|")) hOk += 1;
        }
    }
    say(`| ${run} | ${m} | ${mOk} | ${h} | ${hOk} |`);
}

// 2. Every spanning answer of every run against the list its rule gives, and what each source got of the cut.
type Cell = { finds: number; exact: number; reports: number; both: number; one: number; liveOut: number; memoryOut: number; liveFirst: number; liveFirstIn: number; place: number[] };
const cell = (): Cell => ({ finds: 0, exact: 0, reports: 0, both: 0, one: 0, liveOut: 0, memoryOut: 0, liveFirst: 0, liveFirstIn: 0, place: [] });
const RUNS: [string, Rule][] = [["tip-a", "tip"], ["tip-b", "tip"], ["proto-tip", "tip"], ["proto-sources", "sources"], ["proto-rr-a", "round-robin"], ["proto-rr-b", "round-robin"], ["proto-ls-a", "least-served"], ["proto-ls-b", "least-served"]];
const cells = new Map<string, Cell>();
const at = (key: string) => cells.get(key) ?? (cells.set(key, cell()), cells.get(key)!);
const answers = new Map<string, Map<string, string>>();
const violations: string[] = [];
for (const [run, rule] of RUNS) {
    const { lines } = load(run);
    const held = new Map<string, string>();
    answers.set(run, held);
    for (const line of lines) {
        if (line.order !== "mh" && line.order !== "hm") continue;
        const it = models.get(line.q)!;
        const results: any[] = line.answer.results;
        held.set(`${line.q} ${line.limit} ${line.order}`, JSON.stringify(results));
        const expected = merge(it, rule, line.order === "mh" ? "memory" : "host_records").slice(0, line.limit);
        const isExact = names(results).join("|") === expected.map((e) => `${e.source} ${e.key}`).join("|");
        const counts = results.map((r) => it.byKey.get(`${r.source} ${r.key}`)?.count ?? 0);
        // The audit that needs no rule: no more than the limit, no record that holds no term, more terms first, every
        // place filled while a matching record is left, each revision as sent.
        const total = it.memory.length + it.sent.filter((e) => e.count > 0).length;
        const sound = results.length === Math.min(line.limit, total) && counts.every((c) => c > 0) && counts.every((c, i) => i === 0 || counts[i - 1] >= c) && results.every((r) => r.revision === 1);
        if (!isExact || !sound) violations.push(`${run} ${line.q} limit ${line.limit} ${line.order}: exact ${isExact}, sound ${sound}`);
        const reports: any[] = line.answer.sources;
        const isWhole = reports.length === 2 && reports.every((r) => r.outcome === "complete" && r.freshness === "current");
        const floor = counts.length > 0 ? counts[counts.length - 1] : 0;
        const memoryAtFloor = it.memory.filter((e) => e.count >= floor).length;
        const liveAtFloor = it.sent.filter((e) => e.count >= floor).length;
        const ofMemory = results.filter((r) => r.source === "memory").length;
        const ofLive = results.length - ofMemory;
        const best = live(it, "sources")[0];
        for (const key of [`${run}|${line.limit}|all`, `${run}|${line.limit}|${wordsOf.get(line.q)}`, `${run}|${line.limit}|${line.order}`]) {
            const c = at(key);
            c.finds += 1;
            c.exact += isExact && sound ? 1 : 0;
            c.reports += isWhole ? 1 : 0;
            if (results.length > 0 && memoryAtFloor > 0 && liveAtFloor > 0) {
                c.both += 1;
                if (ofMemory === 0 || ofLive === 0) c.one += 1;
                if (ofLive === 0) c.liveOut += 1;
                if (ofMemory === 0) c.memoryOut += 1;
            }
            if (best && best.count > 0) {
                c.liveFirst += 1;
                const where = results.findIndex((r) => r.source === "host_records" && r.key === best.key);
                if (where >= 0) {
                    c.liveFirstIn += 1;
                    c.place.push(where + 1);
                }
            }
        }
    }
}

const pct = (n: number, of: number) => (of === 0 ? "n/a" : `${((100 * n) / of).toFixed(1)}%`);
const median = (list: number[]) => (list.length === 0 ? NaN : [...list].sort((a, b) => a - b)[Math.floor((list.length - 1) / 2)]);
const quantile = (list: number[], q: number) => [...list].sort((a, b) => a - b)[Math.min(list.length - 1, Math.floor(q * list.length))];
const LIMITS = [1, 2, 5, 10, 32];
say();
say("## 2. What each source got of the cut, by run and limit (both orders of `sources`, all questions)");
say();
say("`both hold` counts the Finds in which each source holds a record with at least as many of the question's terms as the answer's last result. `one source alone` counts those of them whose answer holds results of one source only.");
say();
say("| run | rule | limit | Finds | equal to the rule's list and sound | both reports `complete`, `current` | both hold | one source alone | no live record | no memory | the live source's first record of its most terms is a result | its median place |");
say("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const [run, rule] of RUNS) {
    for (const limit of LIMITS) {
        const c = at(`${run}|${limit}|all`);
        say(`| ${run} | ${rule} | ${limit} | ${c.finds} | ${c.exact} | ${c.reports} | ${c.both} | ${c.one} (${pct(c.one, c.both)}) | ${c.liveOut} (${pct(c.liveOut, c.both)}) | ${c.memoryOut} (${pct(c.memoryOut, c.both)}) | ${c.liveFirstIn} of ${c.liveFirst} (${pct(c.liveFirstIn, c.liveFirst)}) | ${median(c.place)} |`);
    }
}
say();
say(`Answers that are not their rule's list or break the audit: ${violations.length}.`);
for (const line of violations.slice(0, 20)) say(`- ${line}`);
say();
say("## 3. The same by the words of the question (limits 5 and 10) and by the order of `sources`");
say();
say("| run | limit | words | Finds | both hold | one source alone | no live record | no memory |");
say("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const run of ["tip-a", "proto-sources", "proto-rr-a", "proto-ls-a"]) {
    for (const limit of [5, 10]) {
        for (const words of [1, 2, 3, 4]) {
            const c = at(`${run}|${limit}|${words}`);
            say(`| ${run} | ${limit} | ${words} | ${c.finds} | ${c.both} | ${c.one} (${pct(c.one, c.both)}) | ${c.liveOut} | ${c.memoryOut} |`);
        }
    }
}
say();
say("| run | limit | `sources` | Finds | both hold | one source alone | no live record | no memory |");
say("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const run of ["tip-a", "proto-sources", "proto-rr-a", "proto-ls-a"]) {
    for (const limit of [2, 5, 10, 32]) {
        for (const order of ["mh", "hm"]) {
            const c = at(`${run}|${limit}|${order}`);
            say(`| ${run} | ${limit} | ${order === "mh" ? "memory, host_records" : "host_records, memory"} | ${c.finds} | ${c.both} | ${c.one} (${pct(c.one, c.both)}) | ${c.liveOut} | ${c.memoryOut} |`);
        }
    }
}

// 4. Equal runs, and what the order of `sources` changes.
say();
say("## 4. Runs against each other");
say();
const differ = (a: string, b: string) => [...answers.get(a)!].filter(([key, value]) => answers.get(b)!.get(key) !== value).length;
say(`- tip-a against tip-b (the tip's build twice): ${differ("tip-a", "tip-b")} of ${answers.get("tip-a")!.size} answers differ in their results.`);
say(`- proto-tip against tip-a (the prototype's build with no variable against the tip's build): ${differ("proto-tip", "tip-a")} differ.`);
say(`- proto-rr-a against proto-rr-b (round-robin twice): ${differ("proto-rr-a", "proto-rr-b")} differ.`);
say(`- proto-ls-a against proto-ls-b (least-served twice): ${differ("proto-ls-a", "proto-ls-b")} differ.`);
say(`- proto-sources against tip-a: ${differ("proto-sources", "tip-a")} differ; proto-rr-a against tip-a: ${differ("proto-rr-a", "tip-a")} differ; proto-ls-a against tip-a: ${differ("proto-ls-a", "tip-a")} differ; proto-ls-a against proto-rr-a: ${differ("proto-ls-a", "proto-rr-a")} differ.`);
for (const run of ["tip-a", "proto-sources", "proto-rr-a", "proto-ls-a"]) {
    const held = answers.get(run)!;
    let [pairs, moved] = [0, 0];
    for (const [key, value] of held) {
        if (!key.endsWith(" mh")) continue;
        pairs += 1;
        if (held.get(`${key.slice(0, -3)} hm`) !== value) moved += 1;
    }
    say(`- ${run}: the order of \`sources\` changes the results of ${moved} of ${pairs} pairs of Finds.`);
}

// 5. How many records of each source hold the most terms of a question: why the cut meets ties.
say();
say("## 5. The ties the cut meets");
say();
say("| words | questions | memories that hold the most terms held by any memory (median, 90th, most) | live records sent that hold the most terms held by any (median, 90th, most) | questions in which both sources' best records hold equally many terms |");
say("| --- | --- | --- | --- | --- |");
for (const words of [1, 2, 3, 4]) {
    const [ofMemory, ofLive]: number[][] = [[], []];
    let [asked, level] = [0, 0];
    for (const query of queries) {
        if (query.words !== words) continue;
        asked += 1;
        const it = models.get(query.id)!;
        const topMemory = it.memory[0]?.count ?? 0;
        const topLive = Math.max(0, ...it.sent.map((e) => e.count));
        ofMemory.push(it.memory.filter((e) => e.count === topMemory).length);
        ofLive.push(it.sent.filter((e) => e.count === topLive && topLive > 0).length);
        if (topMemory > 0 && topMemory === topLive) level += 1;
    }
    say(`| ${words} | ${asked} | ${median(ofMemory)}, ${quantile(ofMemory, 0.9)}, ${Math.max(...ofMemory)} | ${median(ofLive)}, ${quantile(ofLive, 0.9)}, ${Math.max(...ofLive)} | ${level} (${pct(level, asked)}) |`);
}

// 6. The time of a spanning Find as the gateway's own log gives it (`duration_us`), by run.
say();
say("## 6. The time of a spanning Find, from the gateway's log (`duration_us`)");
say();
say("| run | Finds | median | 95th | 99th | mean |");
say("| --- | --- | --- | --- | --- | --- |");
for (const [run] of RUNS) {
    const { lines, micros } = load(run);
    const times = lines.filter((line) => line.order === "mh" || line.order === "hm").map((line) => micros.get(line.answer.request_id)).filter((us): us is number => us !== undefined);
    const mean = times.reduce((sum, us) => sum + us, 0) / times.length;
    say(`| ${run} | ${times.length} | ${median(times)} us | ${quantile(times, 0.95)} us | ${quantile(times, 0.99)} us | ${mean.toFixed(0)} us |`);
}

// 6b. The time by how many memories stand in the answer, since each memory of the cut has its key looked up.
say();
say("The same by the count of memories among the results, limit 32 alone (a memory in the cut has its key looked up at the daemon; a live record costs no call):");
say();
say("| run | memories among the results | Finds | median |");
say("| --- | --- | --- | --- |");
for (const run of ["tip-a", "tip-b", "proto-ls-a"]) {
    const { lines, micros } = load(run);
    const groups = new Map<string, number[]>();
    for (const line of lines) {
        if ((line.order !== "mh" && line.order !== "hm") || line.limit !== 32) continue;
        const ofMemory = (line.answer.results as any[]).filter((r) => r.source === "memory").length;
        const group = ofMemory === 0 ? "0" : ofMemory <= 4 ? "1 to 4" : ofMemory <= 16 ? "5 to 16" : "17 to 32";
        const us = micros.get(line.answer.request_id);
        if (us !== undefined) groups.set(group, [...(groups.get(group) ?? []), us]);
    }
    for (const group of ["0", "1 to 4", "5 to 16", "17 to 32"]) say(`| ${run} | ${group} | ${groups.get(group)?.length ?? 0} | ${median(groups.get(group) ?? [])} us |`);
}

// 6c. Three rounds of one gateway of each kind against one daemon, one behind another, so drift meets each alike.
say();
say("Three rounds on one daemon (the prototype's build), each round the tip's gateway, then the prototype's gateway with no variable, then with `least-served`:");
say();
say("| round | the tip's gateway, median (95th) | the prototype's, no variable | the prototype's, least-served |");
say("| --- | --- | --- | --- |");
for (const round of ran("time-1-tipgw") ? [1, 2, 3] : []) {
    const of = (run: string) => {
        const { lines, micros } = load(run);
        const times = lines.map((line) => micros.get(line.answer.request_id)).filter((us): us is number => us !== undefined);
        return `${median(times)} us (${quantile(times, 0.95)} us)`;
    };
    say(`| ${round} | ${of(`time-${round}-tipgw`)} | ${of(`time-${round}-proto-tip`)} | ${of(`time-${round}-proto-ls`)} |`);
}

// 6d. A binding of version 1 under the prototype's rule: the results must be the tip's.
if (ran("v1-tipgw"))
{
    const [a, b] = [load("v1-tipgw").lines, load("v1-proto-ls").lines];
    const same = a.filter((line, at) => names(line.answer.results).join("|") === names(b[at].answer.results).join("|")).length;
    const carried = [...a, ...b].filter((line) => (line.answer.results as any[]).some((r) => r.provenance !== undefined)).length;
    say();
    say(`A binding of version 1 alone: the tip's gateway and the prototype's gateway under \`least-served\` give the same results in the same order in ${same} of ${a.length} Finds; ${carried} answers carry a \`provenance\`.`);
}

// 7. A host that asks each source alone and merges by rank, since an answer carries no count of terms.
say();
say("## 7. A host's own merge of two Finds of one source each, by rank alone (run tip-a, each source at limit 32)");
say();
say("`out of order` counts the questions whose merged list, cut at the limit, holds a record with fewer of the question's terms ahead of one with more. `loses` counts those whose cut leaves out a record with more terms than one it keeps. The counts of terms are the model's, which no answer carries.");
say();
say("| the host's merge | limit | questions of two to four words with records of both sources | out of order | loses a record with more terms |");
say("| --- | --- | --- | --- | --- |");
const zip = (a: Entry[], b: Entry[]) => {
    const list: Entry[] = [];
    for (let i = 0; i < Math.max(a.length, b.length); i++) {
        if (i < a.length) list.push(a[i]);
        if (i < b.length) list.push(b[i]);
    }
    return list;
};
const perSource = load("tip-a").lines;
const alone = new Map<string, Entry[]>();
for (const line of perSource) {
    if (line.order !== "m" && line.order !== "h") continue;
    const it = models.get(line.q)!;
    alone.set(`${line.q} ${line.order}`, (line.answer.results as any[]).map((r) => it.byKey.get(`${r.source} ${r.key}`)!));
}
const MERGES: [string, (m: Entry[], h: Entry[]) => Entry[]][] = [
    ["one of each in turn, memory first (also reciprocal rank fusion of two lists)", (m, h) => zip(m, h)],
    ["one of each in turn, live first", (m, h) => zip(h, m)],
    ["all memories, then the live records", (m, h) => [...m, ...h]],
    ["by the count of terms, then in turn (needs the count)", (m, h) => zip(m, h).sort((a, b) => b.count - a.count)],
];
for (const [name, merged] of MERGES) {
    for (const limit of [5, 10, 32]) {
        let [asked, disorder, loses] = [0, 0, 0];
        for (const query of queries) {
            const [m, h] = [alone.get(`${query.id} m`)!, alone.get(`${query.id} h`)!];
            // A question of one word has one count of terms, so no merge of it can be out of order: it is left out here.
            if (query.words < 2 || m.length === 0 || h.length === 0) continue;
            asked += 1;
            const list = merged(m, h);
            const cut = list.slice(0, limit);
            if (cut.some((e, i) => i > 0 && cut[i - 1].count < e.count)) disorder += 1;
            const least = Math.min(...cut.map((e) => e.count));
            if (list.slice(limit).some((e) => e.count > least)) loses += 1;
        }
        say(`| ${name} | ${limit} | ${asked} | ${disorder} (${pct(disorder, asked)}) | ${loses} (${pct(loses, asked)}) |`);
    }
}

// 8. The part the order sent plays: the same page of live records sent in the opposite order.
if (ran("rev-tipgw")) {
    const same = (a: string, b: string) => {
        const [x, y] = [load(a).lines, load(b).lines.filter((line) => line.order === "mh" || line.order === "hm")];
        return `${x.filter((line, at) => names(line.answer.results).join("|") === names(y[at].answer.results).join("|")).length} of ${x.length}`;
    };
    say();
    say("## 8. The same live records sent in the opposite order");
    say();
    say(`- The tip's gateway, version 2 (rev-tipgw against tip-a): the same results in the same order in ${same("rev-tipgw", "tip-a")} Finds.`);
    say(`- The tip's gateway, version 1 (rev-v1-tipgw against v1-tipgw): ${same("rev-v1-tipgw", "v1-tipgw")}.`);
    say(`- The prototype under least-served (rev-proto-ls against proto-ls-a): ${same("rev-proto-ls", "proto-ls-a")}.`);
    const v1 = load("v1-tipgw").lines;
    let [pairs, moved] = [0, 0];
    for (let at = 0; at + 1 < v1.length; at += 2) {
        pairs += 1;
        if (names(v1[at].answer.results).join("|") !== names(v1[at + 1].answer.results).join("|")) moved += 1;
    }
    say(`- The tip's gateway, version 1 (v1-tipgw): the order of \`sources\` changes the results of ${moved} of ${pairs} pairs of Finds.`);
}

// 9. What the host's page left out, beside the word the report reads.
{
    let [cut, most] = [0, 0];
    for (const query of queries) {
        const wanted = terms(query.query);
        const held = lowered.filter((title) => wanted.some((term) => title.includes(term))).length;
        if (held > PAGE) cut += 1;
        most = Math.max(most, held);
    }
    const { lines } = load("tip-a");
    const spanning = lines.filter((line) => line.order === "mh" || line.order === "hm");
    const whole = spanning.filter((line) => (line.answer.sources as any[]).some((r) => r.source === "host_records" && r.outcome === "complete" && r.freshness === "current")).length;
    const words = new Map<string, number>();
    for (const line of spanning) for (const report of line.answer.sources as any[]) words.set(`${report.source} ${report.outcome} ${report.freshness}`, (words.get(`${report.source} ${report.outcome} ${report.freshness}`) ?? 0) + 1);
    say();
    say("## 9. The host's page and the report's words (run tip-a)");
    say();
    say(`- Questions for which the tracker holds more records with a word of the question than the page of ${PAGE} that the host sends: ${cut} of ${queries.length} (the most held: ${most} of ${records.length}).`);
    say(`- Spanning Finds whose report of \`host_records\` reads \`complete\`, \`current\`: ${whole} of ${spanning.length}.`);
    say(`- The reports of all spanning Finds, by source, outcome and freshness: ${[...words].map(([word, count]) => `${word}: ${count}`).join("; ")}.`);
}

// 10. What each stream holds of the cut on average, and whether its own first record stands in it.
say();
say("## 10. The places each source gets, and each source's own first record");
say();
say("Over the Finds in which both sources hold a record with a term of the question. `first` is the source's first record of its most terms, in its own order.");
say();
say("| run | limit | Finds | memories a Find, mean | live records a Find, mean | the memory's first is a result | the live source's first is a result |");
say("| --- | --- | --- | --- | --- | --- | --- |");
for (const run of ["tip-a", "proto-sources", "proto-rr-a", "proto-ls-a"]) {
    const { lines } = load(run);
    for (const limit of LIMITS) {
        let [finds, ofMemory, ofLive, memoryFirst, liveFirst] = [0, 0, 0, 0, 0];
        for (const line of lines) {
            if ((line.order !== "mh" && line.order !== "hm") || line.limit !== limit) continue;
            const it = models.get(line.q)!;
            const sentLive = live(it, "sources");
            if (it.memory.length === 0 || sentLive.length === 0 || sentLive[0].count === 0) continue;
            finds += 1;
            const results: any[] = line.answer.results;
            const m = results.filter((r) => r.source === "memory").length;
            ofMemory += m;
            ofLive += results.length - m;
            if (results.some((r) => r.source === "memory" && r.key === it.memory[0].key)) memoryFirst += 1;
            if (results.some((r) => r.source === "host_records" && r.key === sentLive[0].key)) liveFirst += 1;
        }
        say(`| ${run} | ${limit} | ${finds} | ${(ofMemory / finds).toFixed(2)} | ${(ofLive / finds).toFixed(2)} | ${memoryFirst} (${pct(memoryFirst, finds)}) | ${liveFirst} (${pct(liveFirst, finds)}) |`);
    }
}
console.log(out.join("\n"));
