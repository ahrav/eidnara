// Seat h191: the meter's lines of one run's window as the calls of each task, with their owner, for
// `crates/eval-core/examples/h191_scores.rs`. A task is one turn of the script: the harness's own call opens it,
// and every call of the product that the meter saw before the next turn's call belongs to it.
//   bun outside-h191/meter-to-calls.ts <meter log> <window start> <window end> > calls-by-task.json
import { readFileSync } from "node:fs";

const [log, from, to] = process.argv.slice(2) as [string, string, string];
const PRODUCT = new Set([
    "capture_extraction",
    "capture_statement_reading",
    "capture_change_reading",
    "judging_run_sorting",
    "memory_classifier",
    "session_review",
    "context_researcher",
    "history_summarizer_fold",
]);
interface Line {
    ts: string;
    purpose?: string;
    status?: number;
    inputTokens: number | null;
    outputTokens: number | null;
    statesUsage?: boolean;
    ms?: number;
}
const lines = readFileSync(log, "utf8")
    .split("\n")
    .filter((line) => line.length > 0)
    .map((line) => JSON.parse(line) as Line)
    .filter((line) => line.ts >= from && line.ts <= `${to.slice(0, 19)}.999Z` && line.purpose !== undefined);
const tasks: Array<{ task: string; elapsed_ms: number; model_calls: unknown[] }> = [];
for (const line of lines) {
    const owner = PRODUCT.has(line.purpose as string) ? "product" : "harness";
    if (line.purpose === "harness_turn" || tasks.length === 0)
        tasks.push({ task: `turn-${tasks.length + 1}`, elapsed_ms: 0, model_calls: [] });
    // A figure the answer did not state never arrived: null, and no zero.
    const stated = line.status === 200 && line.statesUsage !== false;
    (tasks.at(-1) as { model_calls: unknown[] }).model_calls.push({
        owner,
        tokens_in: stated ? line.inputTokens : null,
        cache_read: stated ? 0 : null,
        cache_write: stated ? 0 : null,
        tokens_out: stated ? line.outputTokens : null,
        elapsed_ms: line.ms ?? 0,
    });
}
console.log(JSON.stringify(tasks));
