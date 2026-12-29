/**
 * Outside seat h283: each planted run against the baselines, one line a run, means and age: a score that stands
 * inside the range of the baselines is `=`, another is the figure with its distance from the nearer end of that range.
 *
 *   bun outside-h283/deltas.ts <runs directory>
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2] ?? "";
type Scores = Record<string, any>;
const figures = (s: Scores): Record<string, number> => {
    const p = (at: number) => s.latency.percentiles.find((x: { p: number }) => x.p === at)?.value;
    const index = s.index_upkeep?.index;
    const lost = s.lost;
    return {
        correct: s.correctness.numerator,
        missed: s.missed_evidence.numerator,
        stale: s.stale_answers.numerator,
        dup: s.duplicate_actions,
        "lost.capture": lost.capture,
        "lost.retrieval": lost.retrieval,
        "lost.selection": lost.selection,
        "lost.model_input": lost.model_input,
        "lost.final_action": lost.final_action,
        "lost.indeterminate": lost.indeterminate,
        p50: p(50),
        p95: p(95),
        model_calls: s.calls.model_calls,
        tool_calls: s.calls.tool_calls,
        tokens_in: s.tokens.tokens_in,
        tokens_out: s.tokens.tokens_out,
        upkeep_tokens_in: s.upkeep_tokens?.tokens_in ?? Number.NaN,
        store_bytes: index ? index.store.file + index.store.wal + index.store.shm : (s.index_upkeep?.log?.bytes ?? Number.NaN),
        file: index?.store.file ?? Number.NaN,
        wal: index?.store.wal ?? Number.NaN,
        processor_ms: index?.processor_ms ?? Number.NaN,
        product_calls: index?.product_calls ?? Number.NaN,
    };
};
const runs = readdirSync(root)
    .filter((run) => existsSync(join(root, run, "scores.json")))
    .sort();
const read = (run: string): Scores[] => JSON.parse(readFileSync(join(root, run, "scores.json"), "utf8")).scores;
const base = runs.filter((run) => run.startsWith("base-"));
const range = new Map<string, Record<string, [number, number]>>();
for (const run of base) {
    for (const s of read(run)) {
        const key = `${s.age} ${s.means}`;
        const held = range.get(key) ?? {};
        for (const [name, value] of Object.entries(figures(s))) {
            const [low, high] = held[name] ?? [value, value];
            held[name] = [Math.min(low, value), Math.max(high, value)];
        }
        range.set(key, held);
    }
}
for (const [key, held] of range) {
    const spread = Object.entries(held)
        .filter(([, [low, high]]) => low !== high)
        .map(([name, [low, high]]) => `${name} ${low}..${high}`);
    console.log(`baselines (${base.length})\t${key}\tspread: ${spread.join(", ") || "none"}`);
}
for (const run of runs.filter((run) => !run.startsWith("base-"))) {
    for (const s of read(run)) {
        const held = range.get(`${s.age} ${s.means}`) ?? {};
        const moved = Object.entries(figures(s)).flatMap(([name, value]) => {
            const [low, high] = held[name] ?? [value, value];
            if (Number.isNaN(value) || (value >= low && value <= high)) return [];
            const by = value < low ? value - low : value - high;
            return [`${name} ${value} (${by > 0 ? "+" : ""}${by})`];
        });
        console.log(`${run}\t${s.age} ${s.means}\t${moved.join(", ") || "="}`);
    }
}
