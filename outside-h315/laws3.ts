// Laws 20 to 27: several people, several workspaces, the host's own records, and the roads against each other.
import { type Ans, type Case, type Ctx, eq, FILLER, type Law, type Road, ROADS, show, sorted } from "./frame";
import { type Rng, STOP } from "./gen";
import { base } from "./laws1";
import { asciiTerms, held, type Op, Store } from "./world";

const filler = (rng: Rng, n: number) => Array.from({ length: n }, () => rng.pick(FILLER)).join(" ");
const nameOfOp = (op: Op) => (op.t === "put" ? op.rec.name : op.name);

/** The count of the question's terms that each result holds, greatest first: what two answers of one store must share where they are full. */
function counts(s: Store, a: Ans, terms: string[], other?: Store): number[] {
    return a.names.map((name) => held((s.recs.get(name) ?? other?.recs.get(name)) as { summary: string; rationale: string }, terms)).sort((x, y) => y - x);
}

export const LAWS_C: Law[] = [
    {
        id: "L20-own-record",
        title: "a person's own record is in her answer and changes nothing in a colleague's, nor under version 1",
        doc: 'Version 2 "keeps a record that is one principal\'s own from every binding of another principal and from every version 1 binding"',
        roads: ["gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            c.x = { ...c.x, own: `${filler(rng, 2)} ${c.q.split(" ")[0]} ${filler(rng, 2)}` };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const colleague = await ctx.ask(s, c.q, 32, { principal: "p-b" });
            const old = await ctx.ask(s, c.q, 32, { principal: "p-a", road: "gw1" });
            s.apply([{ t: "put", rec: { name: "own", cat: "FACT", summary: c.x?.own, rationale: "", author: "p-a", own: true } }]);
            const hers = await ctx.ask(s, c.q, 32, { principal: "p-a" });
            const colleagueAfter = await ctx.ask(s, c.q, 32, { principal: "p-b" });
            const oldAfter = await ctx.ask(s, c.q, 32, { principal: "p-a", road: "gw1" });
            if (!eq(colleague.names, colleagueAfter.names)) return `the colleague before ${show(colleague)}; after ${show(colleagueAfter)}`;
            if (!eq(old.names, oldAfter.names)) return `version 1 before ${show(old)}; after ${show(oldAfter)}`;
            if (colleague.names.length >= 31) return null;
            if (!hers.names.includes("own")) return `her own record is not in her answer: ${show(hers)}`;
            return eq(hers.names.filter((name) => name !== "own"), colleague.names) ? null : `hers ${show(hers)}; the colleague's ${show(colleague)}`;
        },
    },
    {
        id: "L21-own-or-shared",
        title: "to its owner a record answers at the same place whether it is her own or shared",
        doc: "expected (Read, provenance: \"neither `author` nor `applies_to` decides who finds or reads the record\"; no sentence gives the scope a part in the order)",
        roads: ["gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            c.x = { ...c.x, own: `${filler(rng, 2)} ${c.q.split(" ")[0]} ${filler(rng, 2)}`, at: rng.int(0, c.ops.length) };
            return c;
        },
        async check(ctx, c) {
            const answers: Ans[] = [];
            for (const own of [false, true]) {
                const put: Op = { t: "put", rec: { name: "hers", cat: "FACT", summary: c.x?.own, rationale: "", author: "p-a", own } };
                const s = ctx.store([...c.ops.slice(0, c.x?.at), put, ...c.ops.slice(c.x?.at)]);
                answers.push(await ctx.ask(s, c.q, c.k, { principal: "p-a" }));
            }
            return eq((answers[0] as Ans).names, (answers[1] as Ans).names) ? null : `shared ${show(answers[0] as Ans)}; her own ${show(answers[1] as Ans)}`;
        },
    },
    {
        id: "L22-split-over-two-workspaces",
        title: "the same statements split over two workspaces that one Find names give the same records as in one",
        doc: 'Find, Matching: "Under version 2 each alias that a `reach` has mapped is a source of memory, and every rule this document gives for a record of `memory` holds for a record of each."',
        roads: ["gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            const side: Record<string, number> = {};
            for (const op of c.ops) if (op.t === "put") side[op.rec.name] = rng.int(0, 1);
            c.x = { ...c.x, side };
            return c;
        },
        async check(ctx, c) {
            const one = ctx.store(c.ops);
            const [left, right] = [new Store(ctx.host, ctx.ws()), new Store(ctx.host, ctx.ws())];
            for (const op of Store.valid(c.ops)) (c.x?.side[nameOfOp(op)] === 1 ? right : left).apply([op]);
            const whole = await ctx.ask(one, c.q, 32);
            const parts = await ctx.ask(left, c.q, 32, { also: [{ alias: "other", store: right }] });
            const terms = asciiTerms(c.q, STOP);
            if (whole.names.length < 32 || parts.names.length < 32) return eq(sorted(whole.names), sorted(parts.names)) ? null : `in one ${show(whole)}; split ${show(parts)}`;
            return eq(counts(one, whole, terms), counts(left, parts, terms, right)) ? null : `the full answers hold other counts of terms: in one ${show(whole)}; split ${show(parts)}`;
        },
    },
    {
        id: "L23-source-left-out",
        title: "a source left out of a Find removes its records and moves no other, and the host's records answer from the request alone",
        doc: 'Records the host owns: "In a Find whose sources all take candidates, the results, their count and their positions come from the request alone"; Find\'s answer: "one report for each requested source"',
        roads: ["gw1", "gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            const asked = c.x?.asked as string[];
            const candidates = Array.from({ length: rng.int(1, 6) }, (_, at) => ({ source: "host_records", key: `c${at}`, revision: at, fields: [`${filler(rng, 2)} ${rng.chance(0.7) ? rng.pick(asked) : ""}`, rng.chance(0.3) ? rng.pick(asked) : filler(rng, 1)] }));
            c.x = { ...c.x, candidates };
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const candidates = c.x?.candidates;
            const both = await ctx.ask(s, c.q, 32, { sources: ["memory", "host_records"], candidates });
            const memory = await ctx.ask(s, c.q, 32, { sources: ["memory"] });
            const hosts = await ctx.ask(s, c.q, 32, { sources: ["host_records"], candidates });
            const empty = await ctx.ask(ctx.store([]), c.q, 32, { sources: ["host_records"], candidates });
            if (!eq(hosts.names, empty.names)) return `the host's records beside a full store ${show(hosts)}; beside an empty one ${show(empty)}`;
            if (both.names.length >= 32) return null;
            const of = (source: string) => both.names.filter((_, at) => both.sources[at] === source);
            if (!eq(of("memory"), memory.names)) return `both sources ${show(both)}; memory alone ${show(memory)}`;
            return eq(of("host_records"), hosts.names) ? null : `both sources ${show(both)}; the host's records alone ${show(hosts)}`;
        },
    },
    {
        id: "L24-versions-and-tool-mode-agree",
        title: "version 1, version 2 and the tool mode answer the same keys and revisions in the same order",
        doc: '"What this document says with no version, or of version 1, holds for version 2 too"; tool mode: "every rule on Bind\'s values and on what a Find or a Read answers holds in both"',
        roads: ["gw2"],
        gen: (rng, size) => base(rng, size, { anti: true }),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const answers: Ans[] = [];
            for (const road of ["gw1", "gw2", "tool"] as Road[]) answers.push(await ctx.ask(s, c.q, c.k, { road }));
            const [v1, v2, tool] = answers as [Ans, Ans, Ans];
            const same = (a: Ans, b: Ans) => eq(a.names, b.names) && eq(a.revs, b.revs) && a.reports === b.reports;
            return same(v1, v2) && same(v1, tool) ? null : `version 1 ${show(v1)}; version 2 ${show(v2)}; tool mode ${show(tool)}`;
        },
    },
    {
        id: "L25-roads-agree",
        title: "the gateway, the tool mode and the two plugins' search agree on which records a question finds",
        doc: "expected (the contract leaves the terms to each provider; README, tool mode: \"Under either id their list, a search and a `get` of `eidnara_memory` answer for the newest version\")",
        roads: ["oc"],
        gen(rng, size) {
            const c = base(rng, size, { scripts: rng.chance(0.5) });
            if (rng.chance(0.3)) c.q = `${c.q} ${rng.pick(STOP)}`;
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const answers = new Map<Road, Ans>();
            for (const road of ROADS) answers.set(road, await ctx.ask(s, c.q, 32, { road }));
            const first = answers.get("gw1") as Ans;
            if ([...answers.values()].some((a) => a.names.length >= 32)) return null;
            for (const [road, a] of answers) {
                if (!eq(sorted(a.names), sorted(first.names))) return `${JSON.stringify(c.q)}: gw1 ${show(first)}; ${road} ${show(a)}`;
                if (!eq(a.names, first.names)) ctx.note(`order differs on ${road}: gw1 [${first.names.join(",")}] ${road} [${a.names.join(",")}]`);
            }
            return null;
        },
    },
];
