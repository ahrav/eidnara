// Laws 1 to 11: a second store or a second question derived from the first, and the answers compared.
import { type Case, type Ctx, eq, FILLER, genQuery, genStore, type Law, type Road, ROADS, show, sorted } from "./frame";
import { type Rng, SCRIPTS, STOP } from "./gen";
import { asciiTerms, held, type Op } from "./world";

const LIMITS = [1, 2, 3, 5, 8, 10, 16, 31, 32];

export function base(rng: Rng, size: number, o: { scripts?: boolean; churn?: boolean; anti?: boolean } = {}): Case {
    const g = genStore(rng, size, o);
    return { ops: g.ops, q: genQuery(rng, g.asked), k: rng.pick(LIMITS), x: { asked: g.asked } };
}

/** The names that the statements leave live, in the order of their puts. */
export function liveNames(ops: readonly Op[]): string[] {
    const live: string[] = [];
    for (const op of ops) {
        if (op.t === "put") live.push(op.rec.name);
        else if (op.t === "retire") live.splice(live.indexOf(op.name), 1);
    }
    return live;
}

/** A law of one store and two questions that must ask the same. */
function sameQuestion(id: string, title: string, doc: string, roads: readonly Road[], second: (rng: Rng, q: string, asked: string[]) => string, scripts = false): Law {
    return {
        id,
        title,
        doc,
        roads,
        gen(rng, size) {
            const c = base(rng, size, { scripts });
            if (scripts) c.q = rng.pick(SCRIPTS.filter((word) => c.ops.some((op) => op.t === "put" && op.rec.summary.includes(word))).concat(SCRIPTS[0]));
            c.x = { ...c.x, q2: second(rng, c.q, c.x?.asked) };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const first = await ctx.ask(s, c.q, c.k);
            const other = await ctx.ask(s, c.x?.q2, c.k);
            return eq(first.names, other.names) ? null : `${JSON.stringify(c.q)} gives ${show(first)}; ${JSON.stringify(c.x?.q2)} gives ${show(other)}`;
        },
    };
}

const mixCase = (rng: Rng, q: string) => [...q].map((ch) => (rng.chance(0.5) ? ch.toUpperCase() : ch.toLowerCase())).join("");
const words = (q: string) => q.split(" ").filter(Boolean);

export const LAWS_A: Law[] = [
    {
        id: "L01-irrelevant-insert",
        title: "adding a record that holds no term of the question changes no answer",
        doc: 'Find, Matching: "A record of `memory` that matches no term of the query is no result."',
        roads: ROADS,
        gen(rng, size) {
            const c = base(rng, size);
            c.x = { ...c.x, extra: Array.from({ length: rng.int(1, 6) }, () => rng.pick(FILLER)).join(" ") };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, c.k);
            s.apply([{ t: "put", rec: { name: "extra", cat: "FACT", summary: c.x?.extra, rationale: "" } }]);
            const after = await ctx.ask(s, c.q, c.k);
            return eq(before.names, after.names) && before.reports === after.reports ? null : `before ${show(before)}; after ${show(after)}`;
        },
    },
    {
        id: "L02-write-order",
        title: "the order of writing changes only the order among records that hold equally many terms, newest first",
        doc: 'Default branch\'s build: "a record that holds more distinct terms stands first; of records that hold equally many, memories stand first, the newest first"',
        roads: ROADS,
        gen(rng, size) {
            const c = base(rng, size, { churn: false });
            c.x = { ...c.x, order: rng.shuffle(c.ops.map((_, at) => at)) };
            return c;
        },
        async check(ctx, c) {
            const terms = asciiTerms(c.q, STOP);
            for (const ops of [c.ops, (c.x?.order as number[]).filter((at) => at < c.ops.length).map((at) => c.ops[at] as Op)]) {
                const s = ctx.store(ops);
                const a = await ctx.ask(s, c.q, 32);
                const all = s.live().filter((rec) => held(rec, terms) > 0);
                const want = all.sort((x, y) => held(y, terms) - held(x, terms) || y.touched - x.touched).slice(0, 32).map((rec) => rec.name);
                if (!eq(a.names, want)) return `asked ${JSON.stringify(c.q)}: got ${show(a)}; by terms and age [${want.join(",")}]`;
            }
            return null;
        },
    },
    {
        id: "L03-limit-prefix",
        title: "a smaller limit gives the first results of a larger one, and fewer results than the limit are all there are",
        doc: 'Find, Ranking: "the results are at most `limit` entries, ranked contiguously from the top"; caller\'s action for `complete`: "fewer results in the whole answer than the limit means no other record of the source matched"',
        roads: ROADS,
        gen(rng, size) {
            const c = base(rng, size, { anti: true });
            const [k1, k2] = rng.sample(LIMITS, 2).sort((a, b) => a - b) as [number, number];
            c.x = { ...c.x, k1, k2 };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const small = await ctx.ask(s, c.q, c.x?.k1);
            const large = await ctx.ask(s, c.q, c.x?.k2);
            if (!eq(large.names.slice(0, c.x?.k1), small.names)) return `limit ${c.x?.k1} gives ${show(small)}; limit ${c.x?.k2} gives ${show(large)}`;
            if (small.complete && small.names.length < c.x?.k1 && large.names.length !== small.names.length) return `limit ${c.x?.k1} gave ${small.names.length} with ${small.reports}; limit ${c.x?.k2} gives ${large.names.length}`;
            return null;
        },
    },
    sameQuestion("L04-question-word-order", "a question's words in another order ask the same", "expected (the build ranks by the count of distinct terms held)", ROADS, (rng, q) => rng.shuffle(words(q)).reverse().join(" ")),
    sameQuestion("L05-question-letter-case", "a question in another ASCII letter case asks the same", 'Find, Matching: "holds the term, compared without regard to ASCII letter case"', ROADS, mixCase),
    sameQuestion("L06-question-spaces", "a question with doubled, leading and trailing spaces asks the same", 'Find, No term: "In a query that holds ASCII letters and spaces (U+0020) alone, each term is one whole run of its letters."', ROADS, (rng, q) => `${" ".repeat(rng.int(0, 2))}${words(q).join(" ".repeat(rng.int(2, 4)))}${" ".repeat(rng.int(0, 3))}`),
    sameQuestion("L07-question-other-white-space", "tabs, line feeds and no-break spaces between a question's words ask the same", "expected (which parts of a query count as terms is the provider's)", ROADS, (rng, q) => words(q).join(rng.pick(["\t", "\n", "\u00a0", "\u3000", " \t "]))),
    sameQuestion("L08-question-repeated-word", "a word said twice in a question asks the same", "expected (the build counts distinct terms)", ROADS, (rng, q) => rng.shuffle([...words(q), rng.pick(words(q))]).join(" ")),
    sameQuestion("L09-question-punctuation", "commas, quotes and a question mark around a question's words ask the same", "expected (which parts of a query count as terms is the provider's)", ROADS, (rng, q) => `${words(q).map((word) => (rng.chance(0.5) ? `"${word}"` : word)).join(", ")}?`),
    sameQuestion("L10-omitted-words", "one of the build's 32 omitted words beside a question's words asks the same", 'Release 1 build: "it omits every whole term equal to `an`, `and`, ... when at least one unlisted term is present"', ROADS, (rng, q) => rng.shuffle([...words(q), rng.pick(STOP), rng.pick(STOP)]).join(" ")),
    sameQuestion("L11-letter-case-other-scripts", "a word of another script in the other letter case asks the same", 'expected; Find, Matching leaves it to the provider: "outside ASCII under whatever lowering, case folding or Unicode normalization the provider applies to each side"', ROADS, (rng, q) => (rng.chance(0.7) ? q.toUpperCase() : q.normalize("NFD")), true),
];
