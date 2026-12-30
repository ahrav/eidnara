// Laws 26 to 28: several people against a model of who sees what, the host's records in another order, and the
// letter case of the stored text.
import { type Ans, type Case, eq, FILLER, genQuery, genStore, type Law, type Road, show } from "./frame";
import { Rng, STOP } from "./gen";
import { base } from "./laws1";
import { asciiTerms, held, type Op, type Store } from "./world";

const filler = (rng: Rng, n: number) => Array.from({ length: n }, () => rng.pick(FILLER)).join(" ");

/** The statements with a writer for some records: shared in a person's name, or that person's own. */
function people(rng: Rng, ops: Op[]): Op[] {
    return ops.map((op) => {
        if (op.t !== "put" || rng.chance(0.5)) return op;
        return { t: "put", rec: { ...op.rec, author: rng.pick(["p-a", "p-b"]), own: rng.chance(0.6) } };
    });
}

/** What the documents give a reader of `principal`: the visible records that hold a term, by terms held and then newest first. */
function model(s: Store, terms: string[], principal: string, version: number): string[] {
    return s
        .live()
        .filter((rec) => held(rec, terms) > 0 && (!rec.own || (version === 2 && rec.author === principal)))
        .sort((x, y) => held(y, terms) - held(x, terms) || y.touched - x.touched)
        .slice(0, 32)
        .map((rec) => rec.name);
}

const flip = (rng: Rng, s: string) => [...s].map((ch) => (/[a-z]/.test(ch) && rng.chance(0.4) ? ch.toUpperCase() : ch)).join("");

export const LAWS_D: Law[] = [
    {
        id: "L26-people-model",
        title: "each reader is answered the shared records and her own, by terms held and then newest first, and version 1 none of anybody's own",
        doc: 'Version 2 "keeps a record that is one principal\'s own from every binding of another principal and from every version 1 binding"; default branch\'s build: "a record that holds more distinct terms stands first; of records that hold equally many ... the newest first"',
        roads: ["gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            c.ops = people(rng, c.ops);
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const terms = asciiTerms(c.q, STOP);
            for (const [principal, road, version] of [["p-a", "gw2", 2], ["p-b", "gw2", 2], ["p-a", "gw1", 1]] as [string, Road, number][]) {
                const a = await ctx.ask(s, c.q, 32, { principal, road });
                const want = model(s, terms, principal, version);
                if (!eq(a.names, want)) return `${principal} under version ${version} asked ${JSON.stringify(c.q)}: got ${show(a)}; the model gives [${want.join(",")}]`;
            }
            return null;
        },
    },
    {
        id: "L27-host-records-order",
        title: "the order of the host's records in the request, and under version 1 the order of the sources, changes no answer; a result returns the key and the revision as sent",
        doc: 'Default branch\'s build: "Under version 1 the order of the request\'s `sources` and `candidates` plays no part."; Records the host owns: "a result returns both as they were sent"',
        roads: ["gw1", "gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            const asked = c.x?.asked as string[];
            const candidates = Array.from({ length: rng.int(2, 9) }, (_, at) => ({ source: "host_records", key: `c${rng.int(0, 99)}-${at}`, revision: rng.int(0, 9007199254740991), fields: [`${filler(rng, 2)} ${rng.chance(0.8) ? rng.pick(asked) : ""}`, rng.chance(0.4) ? rng.pick(asked) : filler(rng, 1)] }));
            c.x = { ...c.x, candidates, shuffled: rng.shuffle(candidates) };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const first = await ctx.ask(s, c.q, c.k, { sources: ["memory", "host_records"], candidates: c.x?.candidates });
            const other = await ctx.ask(s, c.q, c.k, { sources: ctx.road === "gw1" ? ["host_records", "memory"] : ["memory", "host_records"], candidates: c.x?.shuffled });
            if (!eq(first.names, other.names) || !eq(first.revs, other.revs)) return `as written ${show(first)}; in another order ${show(other)}`;
            const sent = new Map((c.x?.candidates as { key: string; revision: number }[]).map((candidate) => [`host_records:${candidate.key}`, candidate.revision]));
            const wrong = first.names.find((name, at) => first.sources[at] === "host_records" && sent.get(name) !== first.revs[at]);
            return wrong ? `${wrong} came back with another revision: ${show(first)} ${JSON.stringify(first.revs)}` : null;
        },
    },
    {
        id: "L28-text-letter-case",
        title: "the same statements with their ASCII letters in another case answer the same",
        doc: 'Find, Matching: "holds the term, compared without regard to ASCII letter case"',
        roads: ["gw1", "gw2", "tool", "oc", "pi"],
        gen(rng, size) {
            const g = genStore(rng, size, { scripts: false, churn: true });
            return { ops: g.ops, q: genQuery(rng, g.asked), k: rng.pick([3, 10, 32]), x: { asked: g.asked, flip: rng.int(1, 1 << 30) } };
        },
        async check(ctx, c) {
            const rng = new Rng(c.x?.flip);
            const upper = c.ops.map((op): Op => (op.t === "put" ? { ...op, rec: { ...op.rec, summary: flip(rng, op.rec.summary), rationale: flip(rng, op.rec.rationale) } } : op.t === "correct" ? { ...op, summary: flip(rng, op.summary), rationale: flip(rng, op.rationale) } : op));
            const answers: Ans[] = [];
            for (const ops of [c.ops, upper]) answers.push(await ctx.ask(ctx.store(ops), c.q, c.k));
            return eq((answers[0] as Ans).names, (answers[1] as Ans).names) ? null : `as written ${show(answers[0] as Ans)}; in another case ${show(answers[1] as Ans)}`;
        },
    },
    {
        id: "L29-text-separators",
        title: "the same statements with other separators between their words (line feeds, tabs, quotes, backslashes, dashes) answer the same",
        doc: 'Find, Matching: "A record of `memory` matches a term exactly where its `summary` or its `rationale`, as Read answers them, holds the term"',
        roads: ["gw1", "gw2", "tool", "oc", "pi"],
        gen(rng, size) {
            const g = genStore(rng, size, { scripts: false, churn: true });
            return { ops: g.ops, q: genQuery(rng, g.asked), k: rng.pick([3, 10, 32]), x: { asked: g.asked, flip: rng.int(1, 1 << 30) } };
        },
        async check(ctx, c) {
            const rng = new Rng(c.x?.flip);
            const seps = ["\n", "\t", "  ", ", ", ' "', "\\", "/", "-", ".", "\u00a0", "\u2028", "\r\n", "\\n", '\\"', "\u0001", "; "];
            const other = (s: string) => s.split(" ").join(rng.pick(seps));
            const second = c.ops.map((op): Op => (op.t === "put" && op.rec.cat !== "REJECTED_APPROACH" ? { ...op, rec: { ...op.rec, summary: other(op.rec.summary), rationale: other(op.rec.rationale) } } : op.t === "correct" ? { ...op, summary: other(op.summary), rationale: other(op.rationale) } : op));
            const answers: Ans[] = [];
            for (const ops of [c.ops, second]) answers.push(await ctx.ask(ctx.store(ops), c.q, c.k));
            return eq((answers[0] as Ans).names, (answers[1] as Ans).names) ? null : `as written ${show(answers[0] as Ans)}; with other separators ${show(answers[1] as Ans)}`;
        },
    },
    {
        id: "L30-unheld-words",
        title: "words that no record holds, added behind a question's words, change no answer (1 to 200 of them, past the bound of 40 terms of the build's matcher)",
        doc: "expected (default branch's build: \"a record that holds more distinct terms stands first\"; a term that no record holds adds to no count)",
        roads: ["gw1", "gw2", "tool", "oc", "pi"],
        gen(rng, size) {
            const c = base(rng, size);
            const junk = Array.from({ length: rng.pick([1, 5, 20, 38, 39, 40, 45, 200]) }, (_, at) => `qx${at}z${rng.int(10, 99)}`);
            c.x = { ...c.x, q2: `${c.q} ${junk.join(" ")}` };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const first = await ctx.ask(s, c.q, c.k);
            const other = await ctx.ask(s, c.x?.q2, c.k);
            return eq(first.names, other.names) && first.reports === other.reports ? null : `${JSON.stringify(c.q)} gives ${show(first)}; with ${(c.x?.q2 as string).split(" ").length} words ${show(other)}`;
        },
    },
];
