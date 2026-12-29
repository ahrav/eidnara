// Seat h230 (outside, explore, system): writes the laid misses of one run as a record of the comparison of memory
// means (`docs/evaluator.md`, "Comparison of memory means"), from what a driver can read of the product, and the labels
// beside it. Research harness; it lands in no ticket's tree.
//
//   bun outside-h230/evalrecord.ts <control-dir> <out-dir> [--retrieval-by-hand]
//
// A stage's text is what a driver can read at the tip: `capture` is the stored rows of the asking session's project
// (the read behind `/eidnara-memory-mark list`), `selection` the `<project-memory>` block of the request,
// `model_input` the request, `final_action` the answer. `retrieval` is unseen, in the words of the tree's invented
// run. With `--retrieval-by-hand` it holds what the store shows of the pass's candidates: the rows that are visible
// for the block and that another session stated. That is the record a route of the daemon would have to return.

import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [controlDir, outDir, flag] = process.argv.slice(2);
if (!controlDir || !outDir) throw new Error("usage: evalrecord.ts <control-dir> <out-dir> [--retrieval-by-hand]");
const byHand = flag === "--retrieval-by-hand";
const lay = JSON.parse(readFileSync(join(controlDir, "lay.json"), "utf8")) as {
    harness: string;
    misses: Array<{ id: string; topic: string; right: string; question: string; answer: string | null; requestFile: string; askedIn: string }>;
};
const rows = JSON.parse(readFileSync(join(controlDir, "rows.json"), "utf8")) as Record<
    string,
    Array<{ id: string; visibility: string; summary: string; session: string | null }>
>;
const sessions = JSON.parse(readFileSync(join(controlDir, "sessions.json"), "utf8")) as Record<string, string>;
const sha = (text: string): string => createHash("sha256").update(text).digest("hex");
const WORKFLOW = "h230-miss-trace";
const fixed = {
    time: { digest: sha("h230: one sitting, no pace, no gap") },
    permissions: { digest: sha("h230: one workspace, no principal, the harness's own tools") },
    evidence: { digest: sha("h230: forty made-up rules and nine laid misses") },
    model: { digest: sha("h230: the scripted model of drive.ts"), value: "scripted" },
    budget: {
        task_budgets: {
            max_model_calls: 8,
            max_tool_calls: 8,
            max_tokens_in: 200000,
            max_tokens_out: 2000,
            hard_deadline_ms: 180000,
            max_no_progress_iterations: 3,
        },
        context_window_tokens: 30000,
    },
};
const harness = lay.harness;
const manifest = {
    schema: "eval-compare-manifest/v1",
    kind: "development",
    build: { kind: "absent", reason: "a seat's hand-made record of a run of the direct-host fixture" },
    fixed,
    harnesses: [{ name: harness, version: harness === "pi" ? "1.10.0" : "1.19.6" }],
    workflows: [{ id: WORKFLOW, outcome: { rule: "whole_word", abstain: "unknown" } }],
    asked: [{ harness, workflow: WORKFLOW, age: "fresh", means: ["eidnara"] }],
};
const block = (request: { system: string; messages: string }): string => {
    const text = `${request.system}\n${request.messages}`;
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end + "</project-memory>".length);
};
// The table has eight misses; the ninth, on the redaction, has no value that a whole word could carry.
const tasks = lay.misses.filter(({ id }) => id !== "M3x");
const store = { file: 0, wal: 0, shm: 0 };
const lines = tasks.map((miss) => {
    const request = JSON.parse(readFileSync(miss.requestFile, "utf8")) as { system: string; messages: string };
    const stored = rows[miss.askedIn] ?? [];
    const candidates = stored.filter((row) => row.visibility === "visible" && row.session !== sessions[miss.askedIn]);
    return JSON.stringify({
        task: miss.id,
        prompt_digest: sha(miss.question),
        answer: miss.answer,
        censored: null,
        elapsed_ms: 1000,
        model_calls: [{ owner: "harness", tokens_in: null, cache_read: null, cache_write: null, tokens_out: null, elapsed_ms: 1000 }],
        tool_calls: [],
        stages: {
            capture: { text: stored.map((row) => row.summary).join("\n") },
            retrieval: byHand
                ? { text: candidates.map((row) => row.summary).join("\n") }
                : { unseen: "no route returns a pass's candidates" },
            selection: { text: block(request) },
            model_input: { text: `${request.system}\n${request.messages}` },
            final_action: { text: miss.answer ?? "" },
        },
        upkeep: { index: { store, processor_ms: 0, product_calls: 0 } },
    });
});
const head = JSON.stringify({ schema: "eval-compare-record/v1", harness, means: "eidnara", workflow: WORKFLOW, age: "fresh", fixed, tasks: lines.length });
const labels = {
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW,
    tasks: Object.fromEntries(
        tasks.map((miss) => {
            const replaced = miss.id === "M9" ? ["41047"] : [];
            return [miss.id, { stratum: "rule/project", entry: "capture", required: miss.right, replaced: { fresh: replaced, aged: replaced } }];
        }),
    ),
};
mkdirSync(join(outDir, "run"), { recursive: true });
writeFileSync(join(outDir, "run", "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
writeFileSync(join(outDir, "run", `${harness}-eidnara.jsonl`), `${[head, ...lines].join("\n")}\n`);
writeFileSync(join(outDir, "labels.json"), `${JSON.stringify(labels, null, 2)}\n`);
console.log(`${lines.length} tasks; record ${statSync(join(outDir, "run", `${harness}-eidnara.jsonl`)).size} bytes`);
