// Laws 31 to 33: the marks of the user's command, and the counts that the plugins' answer states.
import { type Case, eq, type Law, ROADS, show, sorted } from "./frame";
import type { Rng } from "./gen";
import { base, liveNames } from "./laws1";
import type { PluginAnswer } from "./plugin";

function withTarget(rng: Rng, size: number, events: readonly string[]): Case {
    const c = base(rng, size, { churn: true });
    const target = rng.pick(liveNames(c.ops));
    c.keep = [target];
    c.x = { ...c.x, target, event: rng.pick(events) };
    return c;
}

export const LAWS_E: Law[] = [
    {
        id: "L31-caution-mark",
        title: "a record marked stale or disputed stays in the answer; the mark changes that record's caution and no other record",
        doc: 'Release 1 build: "`mark_stale` keeps it served with the label `outdated`, and `mark_disputed` keeps it served with `disputed`"; README: "the tool reads the stored rows and can still return it, behind the rules that are not stale"',
        roads: ROADS,
        mapped: true,
        gen: (rng, size) => withTarget(rng, size, ["mark_stale", "mark_disputed"]),
        async check(ctx, c) {
            const target = c.x?.target as string;
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, 32);
            await ctx.mark(s, target, c.x?.event);
            const after = await ctx.ask(s, c.q, 32);
            if (before.names.length >= 32) return null;
            if (!eq(sorted(before.names), sorted(after.names))) return `${c.x?.event} on ${target}: before ${show(before)}; after ${show(after)}`;
            const rest = (names: string[]) => names.filter((name) => name !== target);
            if (!eq(rest(before.names), rest(after.names))) return `the others moved: before ${show(before)}; after ${show(after)}`;
            const others = (a: typeof before) => a.labels.filter((_, at) => a.names[at] !== target);
            if (!eq(others(before), others(after))) return `another record's caution changed: before ${JSON.stringify(before.labels)}; after ${JSON.stringify(after.labels)}`;
            const at = after.names.indexOf(target);
            if (at < 0) return null;
            const plugin = ctx.road === "oc" || ctx.road === "pi";
            const want = plugin ? (c.x?.event === "mark_stale" ? "stale" : "labeled") : c.x?.event === "mark_stale" ? "outdated" : "disputed";
            if (after.labels[at] !== want) return `${target} behind ${c.x?.event} has the caution ${JSON.stringify(after.labels[at])}, not ${want}: ${show(after)}`;
            if (before.names.indexOf(target) !== at) ctx.note(`${c.x?.event}: the record moved from place ${before.names.indexOf(target)} to ${at} of ${after.names.length}`);
            return null;
        },
    },
    {
        id: "L32-hiding-mark",
        title: "a record that the user rejects, contradicts or quarantines leaves the answer, and no other record moves",
        doc: 'Release 1 build: "`explicit_reject` sets `rejected`, `contradict` sets `contradicted` and `quarantine` sets `quarantined`, and each hides the memory ... the mark sets no gap"',
        roads: ROADS,
        mapped: true,
        gen: (rng, size) => withTarget(rng, size, ["explicit_reject", "contradict", "quarantine"]),
        async check(ctx, c) {
            const target = c.x?.target as string;
            const s = ctx.store(c.ops);
            const before = await ctx.ask(s, c.q, 32);
            await ctx.mark(s, target, c.x?.event);
            const after = await ctx.ask(s, c.q, 32);
            if (after.names.includes(target)) return `${target} behind ${c.x?.event} is still answered: ${show(after)}`;
            if (before.names.length >= 32) return null;
            if (!after.complete) return `the answer behind ${c.x?.event} is not complete: ${show(after)}`;
            return eq(before.names.filter((name) => name !== target), after.names) ? null : `${c.x?.event} on ${target}: before ${show(before)}; after ${show(after)}`;
        },
    },
    {
        id: "L33-stated-counts",
        title: "the counts that the plugins' answer states add up: `Found N results`, the blocks in the text, and the results `omitted to fit`",
        doc: "expected (the answer's own words: `Found N results for`, `(K results omitted to fit the output budget ...)`)",
        roads: ["oc", "pi"],
        gen: (rng, size) => base(rng, size),
        async check(ctx, c) {
            const s = ctx.store(c.ops);
            const a = await ctx.ask(s, c.q, c.k);
            const raw = a.raw as PluginAnswer;
            if (raw.status !== "complete" || raw.ranked.length === 0) return null;
            const found = Number(/Found (\d+) results? for/.exec(raw.text)?.[1] ?? -1);
            const omitted = Number(/\((\d+) results? omitted to fit/.exec(raw.text)?.[1] ?? 0);
            const blocks = (raw.text.match(/^\[\d+\] \[(?:memory|anti_memory)\]/gm) ?? []).length;
            if (found !== raw.ranked.length) return `the text says Found ${found}, and ${raw.ranked.length} results are ranked`;
            if (omitted !== raw.omitted || blocks !== raw.delivered.length || found - omitted !== blocks) return `Found ${found}, omitted ${omitted} (${raw.omitted}), blocks in the text ${blocks}, delivered ${raw.delivered.length}`;
            return null;
        },
    },
];
