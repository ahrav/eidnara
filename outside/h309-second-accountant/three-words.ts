// Every row that the driver can write for an arm with Eidnara and a miss whose label enters at capture, scored by
// compare-score: which words the row `lost` of the report can hold. The driver writes `retrieval` as unseen, the
// block (`selection`) is a part of the request (`model_input`), and both are unseen where no request was seen.
//
//   bun three-words.ts <out dir>   then   eval_runner compare-score --run <out>/records --labels <out>/labels.json --out <out>/scores.json
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const out = process.argv[2] as string;
const hex = (text: string) => createHash("sha256").update(text).digest("hex");
const VALUE = "77102";
const seen = (carries: boolean) => ({ text: carries ? `it is ${VALUE}` : "nothing of it" });
const unseen = { unseen: "not seen" };
const fixed = {
    time: { digest: hex("t") },
    permissions: { digest: hex("p") },
    evidence: { digest: hex("e") },
    model: { digest: hex("m") },
    budget: { task_budgets: { max_model_calls: 8, max_tool_calls: 8, max_tokens_in: 1, max_tokens_out: 1, hard_deadline_ms: 300, max_no_progress_iterations: 3 }, context_window_tokens: 1 },
};
const rows: { name: string; stages: object; answer: string | null; censored: string | null }[] = [];
for (const capture of [true, false]) {
    for (const request of ["block carries", "block lacks, request carries", "block lacks, request lacks", "no request seen"]) {
        for (const action of ["answer lacks", "stopped at the deadline"]) {
            const selection = request === "no request seen" ? unseen : seen(request === "block carries");
            const input = request === "no request seen" ? unseen : seen(request !== "block lacks, request lacks");
            rows.push({
                name: `capture ${capture ? "carries" : "lacks"}; ${request}; ${action}`,
                stages: { capture: seen(capture), retrieval: unseen, selection, model_input: input, final_action: action === "answer lacks" ? seen(false) : unseen },
                answer: action === "answer lacks" ? "nothing of it" : null,
                censored: action === "answer lacks" ? null : "hard_deadline_ms",
            });
        }
    }
}
mkdirSync(join(out, "records"), { recursive: true });
const harnesses = rows.map((_, i) => `row-${String(i).padStart(2, "0")}`);
for (const [i, row] of rows.entries()) {
    const head = { schema: "eval-compare-record/v1", harness: harnesses[i], means: "eidnara", workflow: "w", age: "fresh", fixed, tasks: 1 };
    const line = { task: "t", prompt_digest: hex("q"), answer: row.answer, censored: row.censored, elapsed_ms: row.censored ? 300 : 5, model_calls: [], tool_calls: [], stages: row.stages, upkeep: { index: { store: { file: 1, wal: 0, shm: 0 }, processor_ms: 1, product_calls: 0 } } };
    writeFileSync(join(out, "records", `${harnesses[i]}.jsonl`), `${JSON.stringify(head)}\n${JSON.stringify(line)}\n`);
}
const manifest = {
    schema: "eval-compare-manifest/v1",
    build: { kind: "present", sha256: hex("b") },
    fixed,
    harnesses: harnesses.map((name) => ({ name, version: "0" })),
    workflows: [{ id: "w", outcome: { rule: "whole_word", abstain: "UNKNOWN" } }],
    asked: harnesses.map((harness) => ({ harness, workflow: "w", age: "fresh", means: ["eidnara"] })),
};
writeFileSync(join(out, "records/manifest.json"), JSON.stringify(manifest));
writeFileSync(join(out, "labels.json"), JSON.stringify({ invented: true, schema: "eval-compare-labels/v1", workflow: "w", tasks: { t: { stratum: "a/b", entry: "capture", required: VALUE, replaced: { fresh: [], aged: [] } } } }));
writeFileSync(join(out, "names.json"), JSON.stringify(Object.fromEntries(rows.map((row, i) => [harnesses[i], row.name]))));
