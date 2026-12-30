// Laws 12 to 19: one store changed by one statement, or asked in parts.
import { type Case, type Ctx, eq, FILLER, type Law, type Road, ROADS, show, sorted } from "./frame";
import { type Rng, STOP } from "./gen";
import { base, liveNames } from "./laws1";
import { asciiTerms, held, type Op, Store } from "./world";

const GATEWAYS: readonly Road[] = ["gw1", "gw2", "tool"];
const filler = (rng: Rng, n: number) => Array.from({ length: n }, () => rng.pick(FILLER)).join(" ");

/** The last summary and rationale that the statements give `name`. */
function lastText(ops: readonly Op[], name: string): { summary: string; rationale: string } {
    let last = { summary: "", rationale: "" };
    for (const op of ops) {
        if (op.t === "put" && op.rec.name === name) last = { summary: op.rec.summary, rationale: op.rec.rationale };
        if (op.t === "correct" && op.name === name) last = { summary: op.summary, rationale: op.rationale };
    }
    return last;
}

function withTarget(rng: Rng, size: number, o: { scripts?: boolean; churn?: boolean } = {}): Case {
    const c = base(rng, size, o);
    const target = rng.pick(liveNames(c.ops));
    c.keep = [target];
    c.x = { ...c.x, target };
    c.k = 32;
    return c;
}

export const LAWS_B: Law[] = [
    {
        id: "L12-retire-one",
        title: "a retirement takes its record out of the answer and moves no other",
        doc: 'Keys and revisions: "A retirement takes the record out of every answer and leaves its text in the store"',
        roads: ROADS,
        gen: (rng, size) => withTarget(rng, size),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, 32);
            s.apply([{ t: "retire", name: c.x?.target }]);
            const after = await ctx.ask(s, c.q, 32);
            const want = before.names.filter((name) => name !== c.x?.target);
            const got = before.names.length < 32 ? after.names : after.names.slice(0, want.length);
            return eq(got, want) ? null : `retired ${c.x?.target}: before ${show(before)}; after ${show(after)}`;
        },
    },
    {
        id: "L13-corrected-back",
        title: "a record corrected to other words and back answers as at first, but for its revision and its age",
        doc: 'Keys and revisions: "A correction keeps the key and gives the record another revision"',
        roads: ROADS,
        gen(rng, size) {
            const c = withTarget(rng, size);
            c.x = { ...c.x, other: filler(rng, rng.int(1, 5)) };
            return c;
        },
        async check(ctx, c) {
            const target = c.x?.target as string;
            const s = ctx.store(c.ops);
            const first = lastText(c.ops, target);
            const before = await ctx.ask(s, c.q, 32);
            s.apply([{ t: "correct", name: target, summary: c.x?.other, rationale: "" }]);
            const between = await ctx.ask(s, c.q, 32);
            s.apply([{ t: "correct", name: target, ...first }]);
            const after = await ctx.ask(s, c.q, 32);
            if (between.names.includes(target)) return `${target} corrected to words outside the question is still answered: ${show(between)}`;
            if (before.names.length >= 32) return null;
            if (!eq(sorted(before.names), sorted(after.names))) return `before ${show(before)}; after ${show(after)}`;
            const rest = (names: string[]) => names.filter((name) => name !== target);
            if (!eq(rest(before.names), rest(after.names))) return `the others moved: before ${show(before)}; after ${show(after)}`;
            const at = before.names.indexOf(target);
            if (at >= 0 && before.revs.length > 0 && after.revs[after.names.indexOf(target)] !== (before.revs[at] as number) + 2) return `revision ${before.revs[at]} became ${after.revs[after.names.indexOf(target)]}`;
            if (at >= 0 && after.names.indexOf(target) !== at) ctx.note(`corrected-back record moved from place ${at} to ${after.names.indexOf(target)}`);
            return null;
        },
    },
    {
        id: "L14-neighbour-workspace",
        title: "the same statements written into a second workspace change no answer of the first, and answer there as here",
        doc: 'Bind: "Two Binds with different ids that no statement maps share nothing but the memory that a `reach` of either maps"',
        roads: ROADS,
        gen: (rng, size) => base(rng, size),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, c.k);
            const twin = ctx.store(c.ops);
            const after = await ctx.ask(s, c.q, c.k);
            const there = await ctx.ask(twin, c.q, c.k);
            if (!eq(before.names, after.names)) return `before ${show(before)}; after the neighbour's writes ${show(after)}`;
            return eq(before.names, there.names) ? null : `here ${show(before)}; the twin ${show(there)}`;
        },
    },
    {
        id: "L15-terms-union",
        title: "a question of two words finds what either word finds alone, and a record of both words stands ahead of a record of one",
        doc: 'Find, Matching: "A record of `memory` matches a term exactly where its `summary` or its `rationale` ... holds the term"; Ranking: "a record that matches no term of the query never precedes one that matches"',
        roads: ROADS,
        gen(rng, size) {
            const c = base(rng, size);
            const [t1, t2] = rng.sample(c.x?.asked as string[], 2) as [string, string];
            c.q = `${t1} ${t2}`;
            c.x = { ...c.x, t1, t2 };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const both = await ctx.ask(s, c.q, 32);
            const one = await ctx.ask(s, c.x?.t1, 32);
            const two = await ctx.ask(s, c.x?.t2, 32);
            if (both.names.length >= 32 || one.names.length >= 32 || two.names.length >= 32) return null;
            const union = sorted([...new Set([...one.names, ...two.names])]);
            if (!eq(sorted(both.names), union)) return `${c.q}: ${show(both)}; ${c.x?.t1}: ${show(one)}; ${c.x?.t2}: ${show(two)}`;
            const rank = both.names.map((name) => (one.names.includes(name) && two.names.includes(name) ? 2 : 1));
            return rank.every((value, at) => at === 0 || value <= (rank[at - 1] as number)) ? null : `a record of one word stands ahead of a record of both: ${show(both)}`;
        },
    },
    {
        id: "L16-find-then-read",
        title: "each result of a Find reads `content` at its revision, and the text read holds a term of the question",
        doc: 'Find, Matching: "A record of `memory` matches a term exactly where its `summary` or its `rationale`, as Read answers them, holds the term"',
        roads: GATEWAYS,
        gen: (rng, size) => base(rng, size, { anti: true }),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const a = await ctx.ask(s, c.q, c.k);
            const terms = asciiTerms(c.q, STOP);
            for (const result of (a.raw as { results: { key: string; revision: number }[] }).results) {
                const read = await ctx.read(s, result.key, result.revision);
                if (read.outcome !== "content" || read.revision !== result.revision) return `result ${s.nameOf(result.key)}@${result.revision} reads ${JSON.stringify(read).slice(0, 200)}`;
                if (held(read.content as { summary: string; rationale: string }, terms) === 0) return `result ${s.nameOf(result.key)} holds no term of ${JSON.stringify(c.q)}: ${JSON.stringify(read.content).slice(0, 300)}`;
            }
            return null;
        },
    },
    {
        id: "L17-asked-twice",
        title: "the same Find asked twice gives the same answer",
        doc: 'Find, Ranking: "within one build equal records ranked, query and limit ... give equal results in equal order"',
        roads: ROADS,
        gen: (rng, size) => base(rng, size, { anti: true }),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const first = await ctx.ask(s, c.q, c.k);
            const again = await ctx.ask(s, c.q, c.k);
            return eq(first.names, again.names) && eq(first.revs, again.revs) && first.reports === again.reports ? null : `first ${show(first)}; again ${show(again)}`;
        },
    },
    {
        id: "L18-pivot-record",
        title: "a word of a record's own text finds the record",
        doc: 'Find, Matching (as L15); for a word of another script: expected, the provider\'s lowering',
        roads: ROADS,
        gen(rng, size) {
            const c = withTarget(rng, size, { scripts: true });
            const all = lastText(c.ops, c.x?.target).summary.split(/\s+/).filter((word) => word.length >= 1);
            const rare = all.filter((word) => !(FILLER as readonly string[]).includes(word));
            c.q = rng.pick(rare.length > 0 ? rare : all);
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const a = await ctx.ask(s, c.q, 32);
            return a.names.includes(c.x?.target) || a.names.length >= 32 ? null : `${JSON.stringify(c.q)} is a word of ${c.x?.target} and gives ${show(a)}`;
        },
    },
    {
        id: "L19-expiry",
        title: "a rejected approach whose `Expires at` has passed is in no answer, and the same record with a later time is",
        doc: 'Find, Expiry: "Find leaves out a memory of category `REJECTED_APPROACH` whose summary has expired."',
        roads: ROADS,
        gen(rng, size) {
            const c = base(rng, size);
            const word = rng.pick(c.q.split(" "));
            c.x = { ...c.x, body: `Trigger: ${filler(rng, 3)} ${word}\nRejected strategy: ${filler(rng, 3)}\nRejection reason: ${filler(rng, 3)}` };
            c.k = 32;
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, 32);
            s.apply([{ t: "put", rec: { name: "anti", cat: "REJECTED_APPROACH", summary: `${c.x?.body}\nExpires at: 4102444800000`, rationale: "" } }]);
            const live = await ctx.ask(s, c.q, 32);
            s.apply([{ t: "correct", name: "anti", summary: `${c.x?.body}\nExpires at: 1`, rationale: "" }]);
            const expired = await ctx.ask(s, c.q, 32);
            if (expired.names.includes("anti")) return `the expired record is answered: ${show(expired)}`;
            if (before.names.length >= 31) return null;
            if (!live.names.includes("anti")) return `the live record is not answered: ${show(live)}`;
            return eq(expired.names, before.names) ? null : `before ${show(before)}; behind the expiry ${show(expired)}`;
        },
    },
];

export { Store };
