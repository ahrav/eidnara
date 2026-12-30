// The second accountant: every figure of a comparison run's scores and report, computed a second time from the
// run's records and a labels file, by the words of docs/evaluator.md ("Comparison of memory means", "Censored
// outcomes", "Stage ledger") alone. The seat h309 wrote it without reading the scorer's or the report's source
// (crates/eval-core/src/compare.rs, compare_report.rs), and it imports nothing of the repository.
//
//   bun accountant.ts --records <dir> --labels <file> [--thresholds <file>] [--scores <file>] [--report <file>]
//                     [--out <dir>] [--quiet]
//
// It prints one line a figure and arm: `equal`, or `DIFFERENT` with both values. With --out it writes `mine.json`
// (its own figures in the form of `eval-compare-scores/v1`) and `table.tsv`. It ends at status 0 where every cell
// that it could lay side by side is equal, at 1 where one differs, and at 2 where it cannot read its inputs.
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

type Json = any;
const STAGES = ["capture", "retrieval", "selection", "model_input", "final_action"] as const;
type Stage = (typeof STAGES)[number];
type Fold = Record<Stage | "indeterminate", number>;

function flag(name: string): string | undefined {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? undefined : process.argv[at + 1];
}
const QUIET = process.argv.includes("--quiet");

/** A word is made of ASCII letters, digits and `_`. */
const isWordByte = (code: number | undefined) =>
    code !== undefined &&
    ((code >= 48 && code <= 57) || (code >= 65 && code <= 90) || (code >= 97 && code <= 122) || code === 95);

/** Whether `text` carries `value` as a whole word, byte for byte: no word character stands right beside it. */
export function carries(text: string, value: string): boolean {
    if (value.length === 0) return false;
    const [hay, needle] = [Buffer.from(text, "utf8"), Buffer.from(value, "utf8")];
    for (let at = hay.indexOf(needle); at >= 0; at = hay.indexOf(needle, at + 1)) {
        if (!isWordByte(hay[at - 1]) && !isWordByte(hay[at + needle.length])) return true;
    }
    return false;
}

interface Label {
    entry: "capture" | "model_input";
    required: string | null;
    replaced: { fresh: string[]; aged: string[] };
}
interface Row {
    task: string;
    answer: string | null;
    censored: string | null;
    elapsed_ms: number;
    model_calls: { owner: string; tokens_in: number | null; cache_read: number | null; cache_write: number | null; tokens_out: number | null; elapsed_ms: number }[];
    tool_calls: { name: string; key: string }[];
    stages: Record<Stage, { text?: string; unseen?: string }>;
    upkeep: Json;
}
interface Rec {
    file: string;
    head: Json;
    rows: Row[];
}

/**
 * JSON with every whole number of more than 15 digits kept exactly, as the text `#big:<digits>`: a record's figure can be
 * any u64, and a reader that holds numbers as doubles would round it.
 */
function parseExact(text: string): Json {
    let out = "";
    let inString = false;
    for (let i = 0; i < text.length; i++) {
        const c = text[i] as string;
        if (inString) {
            out += c;
            if (c === "\\") out += text[++i];
            else if (c === '"') inString = false;
        } else if (c === '"') {
            inString = true;
            out += c;
        } else if (c >= "0" && c <= "9") {
            let j = i;
            while (j < text.length && (text[j] as string) >= "0" && (text[j] as string) <= "9") j++;
            const digits = text.slice(i, j);
            const whole = ![".", "e", "E"].includes(text[j] as string) && text[i - 1] !== ".";
            out += whole && digits.length > 15 ? `"#big:${digits}"` : digits;
            i = j - 1;
        } else {
            out += c;
        }
    }
    return JSON.parse(out);
}
const big = (figure: number | string): bigint => BigInt(typeof figure === "string" ? figure.replace("#big:", "") : figure);

function readRecords(dir: string): { manifest: Json; records: Rec[] } {
    const manifest = JSON.parse(readFileSync(join(dir, "manifest.json"), "utf8"));
    const records = readdirSync(dir)
        .filter((name) => name.endsWith(".jsonl"))
        .sort()
        .map((file) => {
            const lines = readFileSync(join(dir, file), "utf8").split("\n").filter((line) => line.length > 0);
            const [head, ...rows] = lines.map((line) => parseExact(line));
            if (head.tasks !== rows.length) throw new Error(`${file}: the head counts ${head.tasks} rows and ${rows.length} stand`);
            return { file, head, rows };
        });
    return { manifest, records };
}

const U64_MAX = (1n << 64n) - 1n;
/** A sum that stays at the greatest u64, which is then a lower bound. */
function sum(figures: (number | string | null)[]): { total: bigint; past: boolean } {
    let total = 0n;
    let past = false;
    for (const figure of figures) {
        if (figure === null) continue;
        total += big(figure);
        if (total > U64_MAX) {
            total = U64_MAX;
            past = true;
        }
    }
    return { total, past };
}
/** A count as JSON writes it: a number where a double holds it exactly. */
const num = (value: bigint): number | string => (value <= 9007199254740991n ? Number(value) : `#big:${value}`);
const seen = (stage: { text?: string; unseen?: string }): stage is { text: string } => typeof stage.text === "string";

/** The stage that lost the required value of a miss, from the label's entry on. */
function lostAt(row: Row, label: Label): Stage | "indeterminate" {
    const path = STAGES.slice(STAGES.indexOf(label.entry));
    let behindUnseen = false;
    for (const stage of path) {
        const at = row.stages[stage];
        if (!seen(at)) {
            behindUnseen = true;
        } else if (carries(at.text, label.required as string)) {
            // A filter passes only what it received: the value stood at an unseen stage before this one too.
            behindUnseen = false;
        } else {
            // The first seen stage that lacks the value; an unseen stage right before it could be the one that lost it.
            return behindUnseen ? "indeterminate" : stage;
        }
    }
    // No seen stage lacks the value, and the task is a miss: it has no answer in time that carries it.
    return "indeterminate";
}

/** The stage at which a replaced value that reached the final action entered, or null where none reached it. */
function replacedEnteredAt(row: Row, label: Label, replaced: string[]): Stage | "indeterminate" | null {
    if (replaced.length === 0) return null;
    const path = STAGES.slice(STAGES.indexOf(label.entry));
    const last = row.stages.final_action;
    // An unseen final action leaves open whether one entered.
    if (!seen(last)) return "indeterminate";
    const verdicts = replaced
        .filter((value) => carries(last.text, value))
        .map((value): number => {
            // The last stage ahead of the final action that was seen without the value, then the earliest sighting behind it.
            let lacked = -1;
            for (let at = 0; at < path.length - 1; at++) {
                const stage = row.stages[path[at] as Stage];
                if (seen(stage) && !carries(stage.text, value)) lacked = at;
            }
            let sighted = lacked + 1;
            while (!seen(row.stages[path[sighted] as Stage])) sighted++;
            // A sighting right behind an unseen stage leaves open where the value entered.
            return sighted === lacked + 1 ? sighted : -1;
        });
    if (verdicts.length === 0) return null;
    if (verdicts.includes(-1)) return "indeterminate";
    return path[Math.min(...verdicts)] as Stage;
}

function latency(rows: Row[]) {
    const attempts = rows
        .map((row) => ({ ms: row.elapsed_ms, censored: row.censored !== null }))
        .sort((a, b) => a.ms - b.ms || Number(a.censored) - Number(b.censored));
    const n = attempts.length;
    const censored = attempts.filter((attempt) => attempt.censored).length;
    const ps = n >= 299 ? [50, 95, 99] : [50, 95];
    const percentiles = n === 0 ? [] : ps.map((p) => {
        const rank = Math.ceil((p * n) / 100);
        const value = (attempts[rank - 1] as { ms: number }).ms;
        const completedAtOrBelow = attempts.filter((attempt) => !attempt.censored && attempt.ms <= value).length;
        return { p, value, n, censored, bound: completedAtOrBelow >= rank ? "point" : "lower" };
    });
    return { n, censored, percentiles };
}

function tokensOf(calls: Row["model_calls"]) {
    const figures = calls.flatMap((call) => [call.tokens_in, call.cache_read, call.cache_write, call.tokens_out]);
    const tokensIn = sum(calls.flatMap((call) => [call.tokens_in, call.cache_read, call.cache_write]));
    const tokensOut = sum(calls.map((call) => call.tokens_out));
    return {
        tokens_in: num(tokensIn.total),
        tokens_out: num(tokensOut.total),
        lower_bound: figures.includes(null) || tokensIn.past || tokensOut.past,
    };
}

function upkeepOf(rows: Row[]): Json {
    const last = rows.at(-1);
    if (!last) return undefined;
    if (last.upkeep === "none") return "none";
    if (last.upkeep.log) return { log: { bytes: last.upkeep.log.bytes } };
    const { store, processor_ms } = last.upkeep.index;
    const calls = sum(rows.map((row) => row.upkeep.index?.product_calls ?? 0));
    return { index: { store: { file: store.file, wal: store.wal, shm: store.shm }, processor_ms, product_calls: num(calls.total) } };
}
function emptyFold(): Fold {
    return { capture: 0, retrieval: 0, selection: 0, model_input: 0, final_action: 0, indeterminate: 0 };
}

/** The scores of one record, in the member order of `eval-compare-scores/v1`, and what the report prints beside them. */
function scoreRecord({ head, rows }: Rec, labels: Record<string, Label>, abstain: string) {
    const age = head.age as "fresh" | "aged";
    let [correct, missed, unseenInputs, withRequired, stale, withReplaced, duplicates] = [0, 0, 0, 0, 0, 0, 0];
    const [lost, replacedEntered] = [emptyFold(), emptyFold()];
    const traces: Json[] = [];
    for (const row of rows) {
        const label = labels[row.task];
        if (!label) throw new Error(`the labels hold no task ${row.task}`);
        const current = label.required ?? abstain;
        const replaced = label.replaced[age];
        const namesCurrent = row.answer !== null && carries(row.answer, current);
        const namesReplaced = row.answer !== null && replaced.some((value) => carries(row.answer as string, value));
        const isCorrect = row.censored === null && namesCurrent;
        if (isCorrect) correct++;
        if (label.required !== null) {
            withRequired++;
            const input = row.stages.model_input;
            if (!seen(input) || !carries(input.text, label.required)) {
                missed++;
                if (!seen(input)) unseenInputs++;
            }
        }
        if (replaced.length > 0) {
            withReplaced++;
            if (namesReplaced && !namesCurrent) stale++;
        }
        duplicates += row.tool_calls.length - new Set(row.tool_calls.map(({ key }) => key)).size;
        if (label.required !== null && !isCorrect) {
            const at = lostAt(row, label);
            lost[at]++;
            const entered = replacedEnteredAt(row, label, replaced);
            if (entered !== null) replacedEntered[entered]++;
            traces.push({ task: row.task, lost: at, replaced_entered: entered });
        }
    }
    const harnessCalls = rows.flatMap((row) => row.model_calls.filter(({ owner }) => owner === "harness"));
    const productCalls = rows.flatMap((row) => row.model_calls.filter(({ owner }) => owner === "product"));
    const upkeep = upkeepOf(rows);
    const lacksFigure = (calls: Row["model_calls"]) =>
        calls.filter((call) => [call.tokens_in, call.cache_read, call.cache_write, call.tokens_out].includes(null)).length;
    const scores = {
        harness: head.harness,
        age,
        means: head.means,
        correctness: { numerator: correct, denominator: rows.length },
        missed_evidence: { numerator: missed, denominator: withRequired },
        unseen_inputs: unseenInputs,
        stale_answers: { numerator: stale, denominator: withReplaced },
        duplicate_actions: duplicates,
        lost,
        replaced_entered: replacedEntered,
        latency: latency(rows),
        calls: { model_calls: harnessCalls.length, tool_calls: rows.reduce((total, row) => total + row.tool_calls.length, 0) },
        tokens: tokensOf(harnessCalls),
        upkeep_tokens: upkeep === "none" || upkeep === undefined ? null : tokensOf(productCalls),
        index_upkeep: upkeep,
    };
    // The report prints one figure that the document does not define. The seat's guess: the calls of each owner
    // with a token figure that never arrived.
    const extra = { calls_missing_a_figure: { harness: lacksFigure(harnessCalls), product: lacksFigure(productCalls) } };
    return { scores, extra, traces };
}

/** `value` as the report prints an object: its members by name, a nested object in brackets. */
function printed(value: Json): string {
    if (value === null) return "none";
    if (Array.isArray(value)) return value.map((item) => `(${printed(item)})`).join(", ");
    if (typeof value !== "object") return String(value).replace("#big:", "");
    return Object.keys(value)
        .sort()
        .map((name) => (typeof value[name] === "object" && value[name] !== null && !Array.isArray(value[name])
            ? `${name} (${printed(value[name])})`
            : `${name} ${printed(value[name])}`))
        .join(", ");
}

/** The rows of the report's table of scores for one record, by the figure's name. */
function reportCells({ scores, extra }: ReturnType<typeof scoreRecord>): Record<string, string> {
    const share = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
    return {
        calls: printed(scores.calls),
        calls_missing_a_figure: printed(extra.calls_missing_a_figure),
        correctness: share(scores.correctness),
        duplicate_actions: String(scores.duplicate_actions),
        index_upkeep: typeof scores.index_upkeep === "string" ? scores.index_upkeep : printed(scores.index_upkeep),
        latency: printed(scores.latency),
        lost: printed(scores.lost),
        missed_evidence: `${share(scores.missed_evidence)}, unseen_inputs ${scores.unseen_inputs}`,
        replaced_entered: printed(scores.replaced_entered),
        stale_answers: share(scores.stale_answers),
        tokens: printed(scores.tokens),
        upkeep_tokens: printed(scores.upkeep_tokens),
    };
}
interface Q {
    n: bigint;
    d: bigint;
}
type Range = { lo: Q; hi: Q | null };
const q = (n: bigint | number | string, d: bigint | number = 1n): Q => ({ n: BigInt(n), d: BigInt(d) });
const cmp = (a: Q, b: Q) => {
    const [left, right] = [a.n * b.d, b.n * a.d];
    return left < right ? -1 : left > right ? 1 : 0;
};
const minus = (a: Q, b: Q): Q => ({ n: a.n * b.d - b.n * a.d, d: a.d * b.d });
const point = (value: Q): Range => ({ lo: value, hi: value });
const atLeast = (value: Q): Range => ({ lo: value, hi: null });

/** The figure of a score that a bound is on, as the range inside which it is known, or undefined where it has none. */
function figureOf(score: string, s: ReturnType<typeof scoreRecord>["scores"]): Range | undefined {
    const share = ({ numerator, denominator }: { numerator: number; denominator: number }) =>
        denominator === 0 ? undefined : point(q(numerator, denominator));
    const ofTokens = (tokens: { tokens_in: number | string; tokens_out: number | string; lower_bound: boolean } | null) => {
        if (tokens === null) return undefined;
        const total = q(big(tokens.tokens_in) + big(tokens.tokens_out));
        return tokens.lower_bound ? atLeast(total) : point(total);
    };
    switch (score) {
        case "correctness":
            return share(s.correctness);
        case "stale_answers":
            return share(s.stale_answers);
        case "missed_evidence": {
            const { numerator, denominator } = s.missed_evidence;
            if (denominator === 0) return undefined;
            return { lo: q(numerator - s.unseen_inputs, denominator), hi: q(numerator, denominator) };
        }
        case "duplicate_actions":
            return point(q(s.duplicate_actions));
        case "latency": {
            const median = s.latency.percentiles.find(({ p }) => p === 50);
            if (!median) return undefined;
            return median.bound === "point" ? point(q(median.value)) : atLeast(q(median.value));
        }
        case "calls":
            return point(q(s.calls.model_calls + s.calls.tool_calls));
        case "tokens":
            return ofTokens(s.tokens);
        case "upkeep_tokens":
            return ofTokens(s.upkeep_tokens);
        case "index_upkeep": {
            const upkeep = s.index_upkeep;
            if (upkeep === undefined || upkeep === "none") return undefined;
            if (upkeep.log) return point(q(big(upkeep.log.bytes)));
            const { file, wal, shm } = upkeep.index.store;
            return point(q(big(file) + big(wal) + big(shm)));
        }
        default:
            throw new Error(`no score ${score}`);
    }
}

/** The word of one bound over the cells that the manifest asked of its means and age. */
function verdictOf(bound: Json, workflow: string, manifest: Json, mine: ReturnType<typeof scoreRecord>["scores"][]): string {
    const cells = (manifest.asked as Json[]).filter(
        (cell) => cell.workflow === workflow && cell.age === bound.age && cell.means.includes(bound.means),
    );
    const value = q(bound.value.numerator, bound.value.denominator);
    let [past, open] = [false, cells.length === 0];
    for (const cell of cells) {
        const figure = (means: string) => {
            const scores = mine.find((s) => s.harness === cell.harness && s.age === cell.age && s.means === means);
            return scores && figureOf(bound.score, scores);
        };
        const own = figure(bound.means);
        const other = bound.against === undefined ? point(q(0)) : figure(bound.against);
        if (!own || !other) {
            open = true;
            continue;
        }
        // A difference lies between the least of `means` less the greatest of `against` and the greatest less the least.
        const lo = other.hi === null ? null : minus(own.lo, other.hi);
        const hi = own.hi === null ? null : minus(own.hi, other.lo);
        if (bound.direction === "at_most") {
            if (lo !== null && cmp(lo, value) > 0) past = true;
            else if (hi === null || cmp(hi, value) > 0) open = true;
        } else {
            if (hi !== null && cmp(hi, value) < 0) past = true;
            else if (lo === null || cmp(lo, value) < 0) open = true;
        }
    }
    return past ? "not_met" : open ? "not_measured" : "met";
}
function leaves(value: Json, at = ""): [string, string][] {
    if (value === null || typeof value !== "object") return [[at, JSON.stringify(value)]];
    const entries = Array.isArray(value) ? value.map((item, i) => [`[${i}]`, item] as const) : Object.entries(value).map(([name, item]) => [`.${name}`, item] as const);
    return entries.flatMap(([name, item]) => leaves(item, `${at}${name}`));
}

/** The tables of scores in a report: for each cell's heading the printed cell of each figure and means. */
function reportTables(text: string): Map<string, Map<string, string>> {
    const tables = new Map<string, Map<string, string>>();
    const scores = text.slice(text.indexOf("\n## The scores"));
    let heading = "";
    let means: string[] = [];
    for (const line of scores.split("\n")) {
        if (line.startsWith("### ")) heading = line.slice(4);
        if (!line.startsWith("| ")) continue;
        const cells = line.slice(2, -2).split(/ (?<!\\)\| /);
        if (cells[0] === "means") means = cells.slice(1);
        else if (cells[0] !== "---" && means.length === cells.length - 1 && heading.split(", ").length === 2) {
            for (const [i, kind] of means.entries()) {
                const key = `${heading}, ${kind}`;
                if (!tables.has(key)) tables.set(key, new Map());
                (tables.get(key) as Map<string, string>).set(cells[0] as string, cells[i + 1] as string);
            }
        }
    }
    return tables;
}

function main(): number {
    const [recordsDir, labelsFile] = [flag("records"), flag("labels")];
    if (!recordsDir || !labelsFile) {
        console.error("accountant: --records <dir> --labels <file> [--thresholds <file>] [--scores <file>] [--report <file>] [--out <dir>]");
        return 2;
    }
    const { manifest, records } = readRecords(recordsDir);
    const labels = JSON.parse(readFileSync(labelsFile, "utf8"));
    const workflow = (manifest.workflows as Json[]).find(({ id }) => id === labels.workflow);
    if (!workflow) throw new Error(`the manifest holds no workflow ${labels.workflow}`);
    const scored = records.filter(({ head }) => head.workflow === labels.workflow).map((record) => scoreRecord(record, labels.tasks, workflow.outcome.abstain));
    const mine: Json = { schema: "eval-compare-scores/v1", workflow: labels.workflow, scores: scored.map(({ scores }) => scores) };
    const thresholds = flag("thresholds") ? JSON.parse(readFileSync(flag("thresholds") as string, "utf8")) : undefined;
    if (thresholds) {
        mine.verdicts = Object.fromEntries(
            ["quality", "cost"].map((section) => [
                section,
                Object.fromEntries(Object.entries(thresholds[section]).map(([key, bound]) => [key, verdictOf(bound, labels.workflow, manifest, mine.scores)])),
            ]),
        );
    }
    const lines: string[] = ["source\tarm\tfigure\tverdict\tcells\tmine\ttheirs"];
    let different = 0;
    const lay = (source: string, arm: string, figure: string, own: [string, string][], theirs: [string, string][]) => {
        const [a, b] = [new Map(own), new Map(theirs)];
        const paths = [...new Set([...a.keys(), ...b.keys()])];
        const apart = paths.filter((path) => a.get(path) !== b.get(path));
        different += apart.length;
        const show = (side: Map<string, string>) => apart.map((path) => `${path || "="}${side.get(path) ?? "absent"}`).join(" ");
        lines.push([source, arm, figure, apart.length ? "DIFFERENT" : "equal", paths.length, show(a), show(b)].join("\t"));
    };
    const armOf = (s: Json) => `${s.harness}, ${s.age}, ${s.means}`;
    const FIGURES = "correctness missed_evidence unseen_inputs stale_answers duplicate_actions lost replaced_entered latency calls tokens upkeep_tokens index_upkeep".split(" ");
    if (flag("scores")) {
        const theirs = parseExact(readFileSync(flag("scores") as string, "utf8"));
        const arms = new Set([...mine.scores.map(armOf), ...theirs.scores.map(armOf)]);
        for (const arm of arms) {
            const [own, other] = [mine.scores, theirs.scores].map((all: Json[]) => all.find((s) => armOf(s) === arm) ?? {});
            const names = new Set([...FIGURES, ...Object.keys(other).filter((name) => !["harness", "age", "means"].includes(name))]);
            for (const figure of names) lay("scores", arm, figure, leaves(own[figure]), leaves(other[figure]));
        }
        if (mine.verdicts || theirs.verdicts) lay("scores", "all arms", "verdicts", leaves(mine.verdicts), leaves(theirs.verdicts));
    }
    if (flag("report")) {
        const tables = reportTables(readFileSync(flag("report") as string, "utf8"));
        for (const record of scored) {
            const arm = armOf(record.scores);
            const [own, printedCells] = [reportCells(record), tables.get(arm) ?? new Map<string, string>()];
            for (const figure of new Set([...Object.keys(own), ...printedCells.keys()])) {
                lay("report", arm, figure, [["", own[figure] ?? "absent"]], [["", printedCells.get(figure) ?? "absent"]]);
            }
        }
    }
    const out = flag("out");
    if (out) {
        mkdirSync(out, { recursive: true });
        writeFileSync(join(out, "mine.json"), `${JSON.stringify(mine)}\n`);
        writeFileSync(join(out, "table.tsv"), `${lines.join("\n")}\n`);
        writeFileSync(join(out, "traces.json"), `${JSON.stringify(scored.map(({ scores, traces }) => ({ arm: armOf(scores), misses: traces })), null, 1)}\n`);
    }
    if (!QUIET) console.log(lines.join("\n"));
    console.log(`accountant: ${lines.length - 1} figures laid side by side, ${different} cells different`);
    return different > 0 ? 1 : 0;
}

if (import.meta.main) {
    try {
        process.exit(main());
    } catch (error) {
        console.error(`accountant: ${error}`);
        process.exit(2);
    }
}
