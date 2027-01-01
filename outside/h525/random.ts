// Seat h525: the rules on made-up records that were not picked by hand. Each case has words of its own (so that no
// other case's reference and no memory holds them), 6 to 12 records, an index handed in at an earlier state (a record
// may be missing from it, or stand in it with other metadata than it has now, also with more of the question's words
// than it has now), a live state (a record may be gone), and the set that the host sends live for the case's
// questions, with a candidate of no field for some of the records it knows gone. Two questions a case, both orders of
// the two host sources, one limit a question.
// For every Find this program has the target (each record once: by its candidate where the host sent one, else by its
// reference; a candidate with no field is no result and masks its reference) and the tip's rule, both by its own model.
// On the tip's gateway it asks the plain Find (held against the model of the tip), the host's rule (twice the limit,
// the references of sent keys dropped, cut), then hands in again each sent record whose metadata changed and asks the
// host's rule once more, with the reference of each record it knows gone retired too. On the prototype's gateway it
// asks the plain Find.
// Run: bun random.ts <run name> <program> <principal> <cases> <seed> [NAME=VALUE ...]
import { mkdirSync, writeFileSync } from "node:fs";
import { Gateway, HOME, count } from "./lib";

const [run, program, principal, casesText, seedText, ...rest] = process.argv.slice(2);
if (!run || !program || !principal || !casesText || !seedText) throw new Error("usage: bun random.ts <run name> <program> <principal> <cases> <seed> [NAME=VALUE ...]");
const extra = Object.fromEntries(rest.filter((word) => word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const shadow = extra.EIDNARA_PROTOTYPE_SHADOW !== undefined;
let state = Number(seedText) >>> 0;
const random = () => { state = (state + 0x6d2b79f5) >>> 0; let t = state; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const chance = (p: number) => random() < p;
const pick = <T>(list: T[]) => list[Math.floor(random() * list.length)];
const some = <T>(list: T[], p: number) => list.filter(() => chance(p));

const gateway = new Gateway(program, extra);
const bound = await gateway.bind(principal, `${principal}-${run}`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const handle: string = bound.handle;
let asked = 0, wrote = 0;
type Entry = { tag: string; matched: number; kind: number; key: string };
type Sent = { key: string; revision: number; fields: string[] };
const byKey = (a: Entry, b: Entry) => b.matched - a.matched || (a.key < b.key ? -1 : a.key > b.key ? 1 : 0);
// The model's list: the candidates and the references, each cut at `ask`, then one list by count and the source's place.
function ranked(terms: string[], sent: Sent[], refs: Sent[], refsFirst: boolean, ask: number): string[] {
    const of = (list: Sent[], letter: string, kind: number) => list.map((one) => ({ tag: `${letter}:${one.key}@${one.revision}`, matched: count(one.fields, terms), kind, key: one.key })).filter((entry) => entry.matched > 0).sort(byKey).slice(0, ask);
    const hosted = [...of(sent, "h", refsFirst ? 2 : 1), ...of(refs, "r", refsFirst ? 1 : 2)];
    hosted.forEach((entry, at) => ((entry as any).at = at));
    return hosted.sort((a, b) => b.matched - a.matched || a.kind - b.kind || (a as any).at - (b as any).at).slice(0, ask).map((entry) => entry.tag);
}
async function find(query: string, sources: string[], limit: number, sent: Sent[]): Promise<string[]> {
    const [got] = await gateway.send({ find: { request_id: `f${++asked}`, handle, query, sources, limit, deadline_ms: 5000, candidates: sent.map((one) => ({ source: "host_records", ...one })) } });
    if (!Array.isArray(got.results)) throw new Error(JSON.stringify(got).slice(0, 300));
    if (got.results.some((result: any) => result.source === "memory")) throw new Error("a memory holds a word of a case");
    return got.results.map((result: any) => `${result.source === "host_records" ? "h" : "r"}:${result.key}@${result.revision}`);
}
async function refer(key: string, revision: number, order: number, fields: string[]) {
    const [got] = await gateway.send({ write: { request_id: `w${++wrote}`, handle, source: "host_references", write_id: `${principal}-${key}-${order}`, deadline_ms: 5000, refer: { key, revision, order, fields } } });
    if (got.outcome !== "written") throw new Error(`${key}: ${JSON.stringify(got)}`);
}
const same = (a: string[], b: string[]) => a.length === b.length && a.every((tag, at) => tag === b[at]);
const tally = { cases: 0, finds: 0, plainAsModel: 0, plainAsTarget: 0, plainTwice: 0, rule: 0, ruleAsTarget: 0, ruleLiveFirst: 0, ruleLiveFirstAsTarget: 0, again: 0, againAsTarget: 0, againLiveFirst: 0, againLiveFirstAsTarget: 0, handIns: 0, handInsAgain: 0, retires: 0 };
const lines: string[] = [];
for (let c = 0; c < Number(casesText); c++) {
    const words = [0, 1, 2, 3, 4].map((i) => `c${c}z${i}z`);
    const keys = Array.from({ length: 6 + Math.floor(random() * 7) }, (_, j) => `r${c}/${j}`);
    const text = () => { const held = some(words, 0.45); return held.length > 0 ? held.join(" ") : pick(words); };
    // The index as handed in, and the remote now.
    const index = new Map<string, Sent>();
    const now = new Map<string, { revision: number; meta: string[]; content: string[] }>();
    for (const key of keys) {
        const old = [text()];
        if (chance(0.75)) index.set(key, { key, revision: 1, fields: old });
        if (chance(0.85)) {
            const changed = chance(0.4);
            now.set(key, { revision: changed ? 2 : 1, meta: changed ? [text()] : old, content: chance(0.6) ? [text()] : [] });
        }
    }
    for (const reference of index.values()) { await refer(reference.key, reference.revision, 1, reference.fields); tally.handIns += 1; }
    // What the host sends: most of the live records, and a marker for some of the gone ones that its index holds.
    const sent: Sent[] = [];
    for (const key of keys) {
        const record = now.get(key);
        if (record && chance(0.7)) sent.push({ key, revision: record.revision, fields: [...record.meta, ...record.content] });
        else if (!record && index.has(key) && chance(0.5)) sent.push({ key, revision: index.get(key)!.revision, fields: [] });
    }
    const sentKeys = new Set(sent.map((one) => one.key));
    const asks = [0, 1].flatMap(() => { const query = some(words, 0.5).join(" ") || pick(words); const limit = pick([1, 2, 3, 5, 8]); return [false, true].map((refsFirst) => ({ query, limit, refsFirst })); });
    const terms = (query: string) => query.split(" ");
    const sources = (refsFirst: boolean) => (refsFirst ? ["memory", "host_references", "host_records"] : ["memory", "host_records", "host_references"]);
    const target = (ask: { query: string; limit: number; refsFirst: boolean }, refs: Sent[]) => ranked(terms(ask.query), sent, refs.filter((one) => !sentKeys.has(one.key)), ask.refsFirst, ask.limit);
    const cut = (answer: string[], limit: number) => answer.filter((tag) => !(tag.startsWith("r:") && sentKeys.has(tag.slice(2, tag.lastIndexOf("@"))))).slice(0, limit);
    for (const ask of asks) {
        const refs = [...index.values()];
        const plain = await find(ask.query, sources(ask.refsFirst), ask.limit, sent);
        const wanted = target(ask, refs);
        tally.finds += 1;
        tally.plainAsModel += same(plain, ranked(terms(ask.query), sent, shadow ? refs.filter((one) => !sentKeys.has(one.key)) : refs, ask.refsFirst, ask.limit)) ? 1 : 0;
        tally.plainAsTarget += same(plain, wanted) ? 1 : 0;
        const hostKeys = plain.map((tag) => tag.slice(2, tag.lastIndexOf("@")));
        tally.plainTwice += new Set(hostKeys).size !== hostKeys.length ? 1 : 0;
        let ruled: string[] | null = null;
        if (!shadow && 2 * ask.limit <= 32) {
            ruled = cut(await find(ask.query, sources(ask.refsFirst), 2 * ask.limit, sent), ask.limit);
            tally.rule += 1;
            tally.ruleAsTarget += same(ruled, wanted) ? 1 : 0;
            if (!ask.refsFirst) { tally.ruleLiveFirst += 1; tally.ruleLiveFirstAsTarget += same(ruled, wanted) ? 1 : 0; }
        }
        lines.push(JSON.stringify({ c, ...ask, sent: sent.length, refs: refs.length, plain, ruled, target: wanted }));
    }
    if (!shadow) {
        // The contract's duties: each sent record whose handed-in fields no longer hold is handed in again, and the
        // reference of each record that the host knows gone is retired.
        for (const one of sent) {
            const held = index.get(one.key), record = now.get(one.key);
            if (held && !record) {
                const [got] = await gateway.send({ write: { request_id: `w${++wrote}`, handle, source: "host_references", write_id: `${principal}-${one.key}-retire`, deadline_ms: 5000, retire: { key: one.key, revision: held.revision } } });
                if (got.outcome !== "written") throw new Error(`${one.key}: ${JSON.stringify(got)}`);
                index.delete(one.key);
                tally.retires += 1;
                continue;
            }
            if (!held || !record || (held.fields.length === record.meta.length && held.fields.every((field, at) => field === record.meta[at]))) continue;
            await refer(one.key, record.revision, 2, record.meta);
            index.set(one.key, { key: one.key, revision: record.revision, fields: record.meta });
            tally.handInsAgain += 1;
        }
        for (const ask of asks) {
            const ruled = cut(await find(ask.query, sources(ask.refsFirst), 2 * ask.limit, sent), ask.limit);
            const wanted = target(ask, [...index.values()]);
            tally.again += 1;
            tally.againAsTarget += same(ruled, wanted) ? 1 : 0;
            if (!ask.refsFirst) { tally.againLiveFirst += 1; tally.againLiveFirstAsTarget += same(ruled, wanted) ? 1 : 0; }
            lines.push(JSON.stringify({ c, ...ask, behind_the_hand_in: true, ruled, target: wanted }));
        }
    }
    tally.cases += 1;
}
await gateway.end();
mkdirSync(`${HOME}/runs`, { recursive: true });
writeFileSync(`${HOME}/runs/${run}.jsonl`, `${JSON.stringify({ run, program, env: extra, principal, cases: Number(casesText), seed: Number(seedText) })}\n${lines.join("\n")}\n`);
console.log(`${run}: ${JSON.stringify(tally)}`);
