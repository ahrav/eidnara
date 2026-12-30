// A generator of comparison runs inside the form of docs/evaluator.md, for laying the scorer and the second
// accountant side by side on records that no harness lived. Every record, label and bound is drawn from a seed.
//
//   bun fuzz.ts <out dir> <seed> [harnesses]
//
// It writes `<out>/records/` (a manifest and the records), `<out>/labels.json` and `<out>/thresholds.json`.
// With FUZZ_NEGATIVE=1 in the environment, half of the bounds on a difference take a value below zero.
import { createHash } from "node:crypto";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [out, seedText, harnessesText, tasksText] = process.argv.slice(2);
if (!out || !seedText) throw new Error("fuzz.ts <out dir> <seed> [harnesses] [tasks]");
let state = Number(seedText) >>> 0;
/** mulberry32 */
function random(): number {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const below = (n: number) => Math.floor(random() * n);
const pick = <T>(items: readonly T[]): T => items[below(items.length)] as T;
const chance = (p: number) => random() < p;
const hex = (text: string) => createHash("sha256").update(text).digest("hex");

const WORKFLOW = "fuzz-workflow";
const ABSTAIN = "UNKNOWN";
const DEADLINE = 300;
const MEANS = ["none", "keyed", "eidnara", "eidnara_off"] as const;
const AGES = ["fresh", "aged"] as const;
const STAGES = ["capture", "retrieval", "selection", "model_input", "final_action"] as const;
const REASONS = ["timeout", "hard_deadline_ms", "max_model_calls", "max_tool_calls", "max_tokens_in", "max_tokens_out", "max_no_progress_iterations"];

// Values that try the whole-word rule: digits, dots, hyphens, a sign, a letter outside ASCII, an inner space.
const POOL = ["48213", "30111", "1.9.2", "1.9", "amber-fox-12", "fox", "x_y", "v2", "+5", "c++", "Zoë-7", "teal heron", "0", "A", "port:8080", "8080"];
const FILLER = ["the", "value", "is", "we", "settled", "on", "it", "was", "never", "maybe", "port", "v", "_", "-", ".", ",", ":", "(", ")", "\n", "é", "x"];

interface Label {
    stratum: string;
    entry: "capture" | "model_input";
    required: string | null;
    replaced: { fresh: string[]; aged: string[] };
}

/** Whether `text` carries `value` as a whole word, as the generator needs it to keep the labels inside their rules. */
function carries(text: string, value: string): boolean {
    const word = (c: string | undefined) => c !== undefined && /[A-Za-z0-9_]/.test(c);
    for (let at = text.indexOf(value); at >= 0; at = text.indexOf(value, at + 1)) {
        if (!word(text[at - 1]) && !word(text[at + value.length])) return true;
    }
    return false;
}

function label(): Label {
    const required = chance(0.2) ? null : pick(POOL);
    const replaced = () => {
        const values = new Set<string>();
        for (let n = below(4); n > 0; n--) {
            const value = pick(POOL);
            // A replaced value carries neither the required one nor, where nothing is required, the abstention.
            if (value !== required && !(required !== null && carries(value, required))) values.add(value);
        }
        return [...values];
    };
    return { stratum: "fuzz/fuzz", entry: chance(0.7) ? "capture" : "model_input", required, replaced: { fresh: replaced(), aged: replaced() } };
}

/** A text of a few pieces: the task's values whole, glued to a word character, or absent. */
function text(of: Label, age: "fresh" | "aged"): string {
    const values = [of.required ?? ABSTAIN, ...of.replaced[age], ABSTAIN, pick(POOL)];
    const pieces: string[] = [];
    for (let n = below(6); n > 0; n--) {
        const roll = random();
        const value = pick(values);
        if (roll < 0.35) pieces.push(value);
        else if (roll < 0.45) pieces.push(`${pick(["x", "_", "7", "v"])}${value}`);
        else if (roll < 0.55) pieces.push(`${value}${pick(["x", "_", "7", "s"])}`);
        else if (roll < 0.62) pieces.push(`${value}.${below(10)}`);
        else pieces.push(pick(FILLER));
    }
    return pieces.join(pick([" ", " ", " ", "", "\n", ", "]));
}
const HARNESSES = Array.from({ length: Number(harnessesText ?? 2) }, (_, i) => `fuzz-harness-${i}`);
const TASKS = Array.from({ length: tasksText ? Number(tasksText) : 1 + below(7) }, (_, i) => `task-${i + 1}`);
const LABELS: Record<string, Label> = Object.fromEntries(TASKS.map((task) => [task, label()]));
const FIXED = {
    time: { digest: hex("time") },
    permissions: { digest: hex("permissions") },
    evidence: { digest: hex("evidence") },
    model: { digest: hex("model") },
    budget: {
        task_budgets: { max_model_calls: 8, max_tool_calls: 8, max_tokens_in: 20000, max_tokens_out: 2000, hard_deadline_ms: DEADLINE, max_no_progress_iterations: 3 },
        context_window_tokens: 32000,
    },
};
const KEYS = ["a", "b", "c"].map(hex);
// A figure is null where it never arrived, and now and then a count that a double does not hold or that fills a u64.
const BIG = ["18446744073709551615", "9223372036854775808", "9007199254740993"];
const figure = () => (chance(0.08) ? null : chance(0.015) ? `#big:${pick(BIG)}` : below(5000));

function record(harness: string, age: "fresh" | "aged", means: (typeof MEANS)[number]): string {
    const kind = means === "eidnara_off" ? pick(["none", "log", "index"]) : { none: "none", keyed: "log", eidnara: "index" }[means];
    let processor = below(100);
    const rows = TASKS.map((task) => {
        const of = LABELS[task] as Label;
        const reason = chance(0.15) ? pick(REASONS) : null;
        const calls = Array.from({ length: below(4) }, () => ({
            owner: pick(["harness", "harness", "product"]),
            tokens_in: figure(),
            cache_read: figure(),
            cache_write: figure(),
            tokens_out: figure(),
            elapsed_ms: below(200),
        }));
        processor += below(50);
        const upkeep =
            kind === "none"
                ? "none"
                : kind === "log"
                  ? { log: { bytes: below(100000) } }
                  : {
                        index: {
                            store: { file: below(100000), wal: below(100000), shm: below(40000) },
                            processor_ms: processor,
                            product_calls: calls.filter(({ owner }) => owner === "product").length,
                        },
                    };
        return {
            task,
            prompt_digest: hex(`prompt of ${task}`),
            answer: chance(0.12) ? null : text(of, age),
            censored: reason,
            elapsed_ms: reason === "hard_deadline_ms" ? DEADLINE : 1 + below(DEADLINE + (reason === null ? 60 : 0)),
            model_calls: calls,
            tool_calls: Array.from({ length: below(5) }, () => ({ name: pick(["read", "bash", "keyed_search"]), key: pick(KEYS) })),
            stages: Object.fromEntries(STAGES.map((stage) => [stage, chance(0.15) ? { unseen: "a reason of the generator" } : { text: text(of, age) }])),
            upkeep,
        };
    });
    const head = { schema: "eval-compare-record/v1", harness, means, workflow: WORKFLOW, age, fixed: FIXED, tasks: rows.length };
    return [head, ...rows].map((line) => `${JSON.stringify(line).replace(/"#big:(\d+)"/g, "$1")}\n`).join("");
}

mkdirSync(join(out, "records"), { recursive: true });
const asked = HARNESSES.flatMap((harness) =>
    AGES.map((age) => ({ harness, workflow: WORKFLOW, age, means: MEANS.filter(() => chance(0.75)) })).filter(({ means }) => means.length > 0),
);
for (const { harness, age, means } of asked) {
    for (const kind of means) {
        // A means that was asked for can leave no record.
        if (chance(0.08)) continue;
        writeFileSync(join(out, "records", `${harness}-${age}-${kind}.jsonl`), record(harness, age, kind));
    }
}
const manifest = {
    schema: "eval-compare-manifest/v1",
    build: { kind: "present", sha256: hex("build") },
    fixed: FIXED,
    harnesses: HARNESSES.map((name) => ({ name, version: "0.0.0" })),
    workflows: [{ id: WORKFLOW, outcome: { rule: "whole_word", abstain: ABSTAIN } }],
    asked,
};
writeFileSync(join(out, "records", "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
writeFileSync(join(out, "labels.json"), `${JSON.stringify({ invented: true, schema: "eval-compare-labels/v1", workflow: WORKFLOW, tasks: LABELS }, null, 2)}\n`);

const gcd = (a: number, b: number): number => (b === 0 ? a : gcd(b, a % b));
const RANGES: Record<string, [number, number]> = {
    correctness: [1, 8],
    missed_evidence: [1, 8],
    stale_answers: [1, 8],
    duplicate_actions: [12, 1],
    latency: [360, 1],
    calls: [30, 1],
    tokens: [60000, 1],
    index_upkeep: [240000, 1],
    upkeep_tokens: [40000, 1],
};
function bound(scores: string[]) {
    const score = pick(scores);
    const [top, parts] = RANGES[score] as [number, number];
    const denominator = parts === 1 ? 1 : 1 + below(parts);
    // A difference can be below zero, and a Ratio is a count over a count: the generator keeps to those at or above zero.
    const numerator = parts === 1 ? below(top + 1) : below(denominator + 1);
    const by = gcd(numerator, denominator) || 1;
    const means = pick(MEANS);
    const against = chance(0.3) ? pick(MEANS.filter((kind) => kind !== means)) : undefined;
    // With FUZZ_NEGATIVE set, a bound on a difference can lie below zero, as a difference can. The draws of a run
    // without it are untouched.
    const sign = process.env.FUZZ_NEGATIVE && against && chance(0.5) ? -1 : 1;
    return { score, means, age: pick(AGES), ...(against && { against }), direction: pick(["at_least", "at_most"]), value: { numerator: (sign * numerator) / by || 0, denominator: denominator / by } };
}
const section = (scores: string[], name: string) => Object.fromEntries(Array.from({ length: 1 + below(6) }, (_, i) => [`${name}${i + 1}`, bound(scores)]));
const thresholds = {
    invented: true,
    quality: section(["correctness", "missed_evidence", "stale_answers", "duplicate_actions"], "q"),
    cost: section(["latency", "calls", "tokens", "index_upkeep", "upkeep_tokens"], "c"),
};
writeFileSync(join(out, "thresholds.json"), `${JSON.stringify(thresholds, null, 2)}\n`);
