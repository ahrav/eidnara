// Seat h525's analysis: holds every answer of a run against this program's own model of the build's one ranked list
// (the contract document's rule for this build: more distinct terms first; of equal records the memories first, the
// newest first; then the host's records, the source that stands earlier in the Find's `sources` first, then the lower
// key), and counts what the bet asks: the keys that stand twice, the places that went to second copies, the records
// kept out, the results ranked by fields that no longer hold, and how each road stands against the target answer
// (each record of the remote once: by its live copy where the host sent one in this Find, else by the index's copy).
// Run: bun analyze.ts <index: level|day|week> <run name> [<run name> ...]   (writes to standard output)
import { readFileSync } from "node:fs";
import { HOME, type Copy, copyAt, count, docTerms, liveFields, memories, questions, records } from "./lib";

const [index, ...runs] = process.argv.slice(2);
if (!index || runs.length === 0) throw new Error("usage: bun analyze.ts <index> <run name> [<run name> ...]");
const T1 = Date.parse("2027-01-01T00:00:00Z") / 1000;
const ledger: Record<string, { revision: number; order: number; fields: string[] }> = JSON.parse(readFileSync(`${HOME}/ledger-${index}.json`, "utf8")).ledger;
const seeded: { name: string; object_id: string; revision: number }[] = JSON.parse(readFileSync(`${HOME}/seeded.json`, "utf8"));
const live: Copy[] = records.map((record) => copyAt(record, T1)).filter((copy): copy is Copy => copy !== null);
const fields = live.map(liveFields);
const liveByKey = new Map(live.map((copy, at) => [copy.key, at]));
const references = Object.entries(ledger).map(([key, held]) => ({ key, revision: held.revision, fields: held.fields }));
// A reference is behind where the remote's metadata of its record is no longer what was handed in.
const behind = new Set(references.filter((reference) => {
    const now = live[liveByKey.get(reference.key)!];
    return now.meta.length !== reference.fields.length || now.meta.some((field, at) => field !== reference.fields[at]);
}).map((reference) => reference.key));
const byId = new Map(questions.map((question) => [question.id, question]));

type Entry = { tag: string; matched: number; kind: number; order: number; key: string };
const byKeyOrder = (a: Entry, b: Entry) => b.matched - a.matched || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0);
type Plan = { terms: string[]; mem: Entry[]; page: number[]; refs: Entry[] };
// Whether the run's Finds name `host_references` ahead of `host_records` (the driver's --order=mrh).
let refsFirst = false;
const plans = new Map<string, Plan>();
function plan(q: string, pageSize: number): Plan {
    const known = plans.get(q);
    if (known) return known;
    const terms = docTerms(byId.get(q)!.query);
    const mem: Entry[] = [];
    memories.forEach((memory, at) => {
        const matched = count([memory.summary, memory.rationale], terms);
        if (matched > 0) mem.push({ tag: `m:${seeded[at].object_id}@${seeded[at].revision}`, matched, kind: 0, order: -at, key: "" });
    });
    // Memories: more terms first, then the newest (the one seeded later).
    mem.sort((a, b) => b.matched - a.matched || a.order - b.order);
    const page: number[] = [];
    for (let at = 0; at < live.length && page.length < pageSize; at++) if (count(fields[at], terms) > 0) page.push(at);
    const refs: Entry[] = [];
    for (const reference of references) {
        const matched = count(reference.fields, terms);
        if (matched > 0) refs.push({ tag: `r:${reference.key}@${reference.revision}`, matched, kind: 2, order: 0, key: reference.key });
    }
    refs.sort(byKeyOrder);
    const made = { terms, mem, page, refs };
    plans.set(q, made);
    return made;
}
// The model's answer: the memories, the candidates `sent` (positions in `live`) and the references `refs`, cut at `limit`.
function ranked(made: Plan, sent: number[] | null, refs: Entry[] | null, limit: number): string[] {
    const hosted: Entry[] = [];
    if (sent) {
        const cands: Entry[] = [];
        for (const at of sent) {
            const matched = count(fields[at], made.terms);
            if (matched > 0) cands.push({ tag: `h:${live[at].key}@${live[at].revision}`, matched, kind: 1, order: 0, key: live[at].key });
        }
        cands.sort(byKeyOrder);
        hosted.push(...cands.slice(0, limit));
    }
    if (refs) hosted.push(...refs.slice(0, limit));
    // The host's records: more terms first, then the source that stands earlier (candidates, then references), then the key.
    hosted.sort((a, b) => b.matched - a.matched || (refsFirst ? b.kind - a.kind : a.kind - b.kind));
    const all = [...made.mem.slice(0, limit), ...hosted.slice(0, limit)];
    all.forEach((entry, at) => (entry.order = at));
    return [...all].sort((a, b) => b.matched - a.matched || a.order - b.order).slice(0, limit).map((entry) => entry.tag);
}
const keyOf = (tag: string) => tag.slice(2, tag.lastIndexOf("@"));
const same = (a: string[], b: string[]) => a.length === b.length && a.every((tag, at) => tag === b[at]);

type Row = {
    finds: number; model: number; twice: number; second: number; hostPlaces: number; places: number; distinct: number; wanted: number;
    target: number; keptOut: number; stale: number; staleSent: number; staleAhead: number; staleAlone: number; short: number;
    ms: number[]; bytes: number; cov: Map<string, number>; withPage: number;
};
const fresh = (): Row => ({ finds: 0, model: 0, twice: 0, second: 0, hostPlaces: 0, places: 0, distinct: 0, wanted: 0, target: 0, keptOut: 0, stale: 0, staleSent: 0, staleAhead: 0, staleAlone: 0, short: 0, ms: [], bytes: 0, cov: new Map(), withPage: 0 });
const quantile = (sorted: number[], q: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))];

for (const run of runs) {
    const lines = readFileSync(`${HOME}/runs/${run}.jsonl`, "utf8").trim().split("\n").map((line) => JSON.parse(line));
    const head = lines[0];
    const shadow = head.env.EIDNARA_PROTOTYPE_SHADOW !== undefined;
    refsFirst = head.order === "mrh";
    const table = new Map<string, Row>();
    const firstWrong: string[] = [];
    // By question family, for the Find of all three sources, every limit together: the Finds, those with a key twice,
    // those that lack a record of the target, those with a reference behind whose live copy was sent, and of them
    // those where that reference stands without its live copy.
    const families = new Map<string, number[]>();
    for (const line of lines.slice(1)) {
        const made = plan(line.q, head.page);
        const name = `${line.road}\t${line.limit}`;
        const row = table.get(name) ?? fresh();
        table.set(name, row);
        const sentAll = made.page;
        const sent = line.road === "index" ? null : line.road === "ledger" ? sentAll.filter((at) => {
            const held = ledger[live[at].key];
            return !(held !== undefined && held.fields.length === live[at].meta.length && held.fields.every((field, i) => field === live[at].meta[i]));
        }) : sentAll;
        const sentKeys = new Set((sent ?? []).map((at) => live[at].key));
        const refs = line.road === "live" ? null : made.refs;
        const unshadowed = refs === null ? null : refs.filter((entry) => !sentKeys.has(entry.key));
        // What this gateway should answer by the model: the tip's rule, or the prototype's where its variable is set.
        const expected = ranked(made, sent, shadow ? unshadowed : refs, line.asked);
        // The target of the bet for this question and limit, whatever the road: the whole live page sent, the index's
        // copies of the records that were not sent, each record once.
        const allKeys = new Set(sentAll.map((at) => live[at].key));
        const target = ranked(made, sentAll, made.refs.filter((entry) => !allKeys.has(entry.key)), line.limit);
        let answer: string[] = line.res;
        row.finds += 1;
        row.withPage += sentAll.length > 0 ? 1 : 0;
        if (same(expected, answer)) row.model += 1;
        else if (firstWrong.length < 3) firstWrong.push(`${line.q} ${line.road} ${line.limit}: answered ${answer.join(" ")} | model ${expected.join(" ")}`);
        // The host's own cut of an over-asked answer: the references whose key it sent are dropped, then the limit.
        if (line.road === "overask") answer = answer.filter((tag) => !(tag.startsWith("r:") && sentKeys.has(keyOf(tag)))).slice(0, line.limit);
        const hostTags = answer.filter((tag) => !tag.startsWith("m:"));
        const liveKeys = new Set(hostTags.filter((tag) => tag.startsWith("h:")).map(keyOf));
        const refKeys = hostTags.filter((tag) => tag.startsWith("r:")).map(keyOf);
        const twins = refKeys.filter((key) => liveKeys.has(key));
        row.twice += twins.length > 0 ? 1 : 0;
        row.second += twins.length;
        row.hostPlaces += hostTags.length;
        row.places += answer.length;
        const distinct = new Set(hostTags.map(keyOf));
        row.distinct += distinct.size;
        const wanted = new Set(target.filter((tag) => !tag.startsWith("m:")).map(keyOf));
        row.wanted += wanted.size;
        for (const key of wanted) if (!distinct.has(key)) row.keptOut += 1;
        if (same(target, answer)) row.target += 1;
        if (line.road === "naive") {
            const family = families.get(byId.get(line.q)!.family) ?? [0, 0, 0, 0, 0, 0];
            families.set(byId.get(line.q)!.family, family);
            family[0] += 1;
            family[1] += twins.length > 0 ? 1 : 0;
            family[2] += [...wanted].some((key) => !distinct.has(key)) ? 1 : 0;
            family[5] += same(target, answer) ? 1 : 0;
            const staleHere = answer.filter((tag) => tag.startsWith("r:") && behind.has(keyOf(tag)) && allKeys.has(keyOf(tag)));
            family[3] += staleHere.length > 0 ? 1 : 0;
            family[4] += staleHere.some((tag) => !answer.some((other) => other.startsWith("h:") && keyOf(other) === keyOf(tag))) ? 1 : 0;
        }
        if (answer.length < target.length) row.short += 1;
        // A reference among the results whose record's metadata changed behind the index.
        answer.forEach((tag, at) => {
            if (!tag.startsWith("r:") || !behind.has(keyOf(tag))) return;
            row.stale += 1;
            if (!allKeys.has(keyOf(tag))) return;
            row.staleSent += 1;
            const twin = answer.findIndex((other) => other.startsWith("h:") && keyOf(other) === keyOf(tag));
            if (twin < 0) row.staleAlone += 1;
            else if (twin > at) row.staleAhead += 1;
        });
        row.ms.push(line.ms);
        row.bytes += line.bytes;
        const words = line.cov.join(" ");
        row.cov.set(words, (row.cov.get(words) ?? 0) + 1);
    }
    console.log(`\n## Run \`${run}\`: index \`${index}\` (${references.length} references, ${behind.size} behind the remote's metadata; the remote holds ${live.length} records), ` +
        `page ${head.page}, ${shadow ? "the prototype's gateway with `EIDNARA_PROTOTYPE_SHADOW`" : Object.keys(head.env).length > 0 ? `env ${JSON.stringify(head.env)}` : "no variable"}\n`);
    console.log("| road | limit | Finds | as the model of this gateway | answers with a key twice | places to second copies | host's places | distinct records of the remote | in the target | kept out | equal to the target | references behind among the results | of them with the live copy sent | ahead of it | alone | median ms | 95th ms | bytes a Find |");
    console.log("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (const [name, row] of table) {
        const [road, limit] = name.split("\t");
        row.ms.sort((a, b) => a - b);
        console.log(`| ${road} | ${limit} | ${row.finds} | ${row.model} | ${row.twice} | ${row.second} | ${row.hostPlaces} | ${row.distinct} | ${row.wanted} | ${row.keptOut} | ${row.target} | ${row.stale} | ${row.staleSent} | ${row.staleAhead} | ${row.staleAlone} | ${quantile(row.ms, 0.5).toFixed(2)} | ${quantile(row.ms, 0.95).toFixed(2)} | ${Math.round(row.bytes / row.finds)} |`);
    }
    console.log("\nThe reports, by road (every limit together):\n");
    const reports = new Map<string, Map<string, number>>();
    for (const [name, row] of table) {
        const road = name.split("\t")[0];
        const into = reports.get(road) ?? new Map<string, number>();
        reports.set(road, into);
        for (const [words, times] of row.cov) into.set(words, (into.get(words) ?? 0) + times);
    }
    for (const [road, into] of reports) for (const [words, times] of into) console.log(`- ${road}: ${times} Finds: \`${words}\``);
    if (families.size > 0) {
        console.log("\nThe Find of all three sources by question family, every limit together:\n");
        console.log("| family | Finds | with a key twice | lacking a record of the target | equal to the target | with a reference behind whose live copy was sent | of them with that reference alone |");
        console.log("| --- | ---: | ---: | ---: | ---: | ---: | ---: |");
        for (const [family, n] of families) console.log(`| ${family} | ${n[0]} | ${n[1]} | ${n[2]} | ${n[5]} | ${n[3]} | ${n[4]} |`);
    }
    if (firstWrong.length > 0) console.log(`\nFirst answers off the model:\n${firstWrong.map((line) => `- ${line}`).join("\n")}`);
}
