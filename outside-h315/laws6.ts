// Laws 34 to 36: every id leads to the content, what a Find says of a writer is what a Read says, and a restart.
import { type Ans, type Case, eq, type Law, type Road, ROADS, show } from "./frame";
import type { Rng } from "./gen";
import { base } from "./laws1";
import type { Op } from "./world";

const GATEWAYS: readonly Road[] = ["gw1", "gw2", "tool"];

function people(rng: Rng, ops: Op[]): Op[] {
    return ops.map((op) => (op.t !== "put" || rng.chance(0.5) ? op : { t: "put", rec: { ...op.rec, author: rng.pick(["p-a", "p-b"]), own: rng.chance(0.6) } }));
}

export const LAWS_F: Law[] = [
    {
        id: "L34-every-id-leads-to-the-content",
        title: "each id and revision that the store gave for a live record leads by Read to its content, at once or through one `changed`; each of a retired record reads `missing`",
        doc: 'Keys and revisions: "Read of the old pair answers `changed` with the same key and the new revision, and content is answered only for the current pair"; "A retirement ... Read of its key answers `missing`"; for the id of a later version as a key: expected',
        roads: GATEWAYS,
        gen: (rng, size) => base(rng, Math.min(size, 40)),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            for (const rec of [...s.recs.values()].slice(0, 16)) {
                for (const [at, id] of rec.ids.entries()) {
                    for (const revision of new Set([at + 1, rec.revision])) {
                        const read = await ctx.read(s, id, revision);
                        const what = `${rec.name} (${rec.ids.length} version(s), ${rec.retired ? "retired" : "live"}) read by the id of version ${at + 1} at revision ${revision}`;
                        if (rec.retired) {
                            if (read.outcome !== "missing") return `${what} answers ${JSON.stringify(read).slice(0, 200)}`;
                            continue;
                        }
                        const current = at === 0 && revision === rec.revision;
                        if (current ? read.outcome !== "content" : read.outcome !== "changed") return `${what} answers ${JSON.stringify(read).slice(0, 200)}`;
                        if (current) continue;
                        if (read.key !== rec.key || read.revision !== rec.revision) return `${what} is sent to ${read.key}@${read.revision}, and the record is ${rec.key}@${rec.revision}`;
                        const next = await ctx.read(s, read.key as string, read.revision as number);
                        if (next.outcome !== "content" || (next.content as { summary: string }).summary !== rec.summary) return `${what}: the pair that \`changed\` names reads ${JSON.stringify(next).slice(0, 200)}`;
                    }
                }
            }
            return null;
        },
    },
    {
        id: "L35-writer-in-find-and-read",
        title: "under version 2 a result's `scope`, `author` and `applies_to` are those that a Read of it answers, and those the record was written with",
        doc: 'Find\'s answer, `provenance`: "the members `scope`, `author` and `applies_to` of Read\'s `provenance`, by the rules given there"; Read: "A provider answers each as stored"',
        roads: ["gw2"],
        gen(rng, size) {
            const c = base(rng, size);
            c.ops = people(rng, c.ops);
            return c;
        },
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            for (const principal of ["p-a", "p-b"]) {
                const a = await ctx.ask(s, c.q, 32, { principal });
                for (const [at, result] of (a.raw as { results: { key: string; revision: number; provenance: Record<string, string> } }).results.entries()) {
                    const rec = s.recs.get(a.names[at] as string);
                    const said = result.provenance;
                    const want = { scope: rec?.own ? "principal" : "workspace", ...(rec?.author ? { author: rec.author } : {}) };
                    if (said.scope !== want.scope || said.author !== want.author) return `${a.names[at]} written as ${JSON.stringify(want)} is found by ${principal} as ${JSON.stringify(said)}`;
                    const read = await ctx.read(s, result.key, result.revision, { principal });
                    const told = (read.provenance ?? {}) as Record<string, string>;
                    if (read.outcome !== "content" || told.scope !== said.scope || told.author !== said.author || told.applies_to !== said.applies_to) return `${a.names[at]}: Find says ${JSON.stringify(said)}; Read says ${JSON.stringify(read).slice(0, 300)}`;
                    if (said.applies_to !== undefined) ctx.note(`applies_to ${said.applies_to} on a record written ${JSON.stringify(want)}`);
                }
            }
            return null;
        },
    },
    {
        id: "L36-restart",
        title: "a restart of the daemon changes no answer: the same keys, revisions and cautions in the same order",
        doc: 'Keys and revisions: "a key and revision pair outlives a restart of the host, the gateway and the daemon within one store"; Find, Ranking: "within one build equal records ranked, query and limit ... give equal results in equal order"',
        roads: ROADS,
        gen: (rng, size) => base(rng, size, { anti: true }),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, c.k);
            await ctx.restart();
            let after: Ans | undefined;
            for (const until = Date.now() + 20_000; Date.now() < until; await Bun.sleep(100)) {
                try {
                    after = await ctx.ask(s, c.q, c.k);
                    if (after.complete) break;
                } catch (error) {
                    if (Date.now() + 200 > until) throw error;
                }
                await ctx.close();
            }
            if (!after) return "no answer behind the restart";
            return eq(before.names, after.names) && eq(before.revs, after.revs) && eq(before.labels, after.labels) && before.reports === after.reports ? null : `before ${show(before)}; behind the restart ${show(after)}`;
        },
    },
];
