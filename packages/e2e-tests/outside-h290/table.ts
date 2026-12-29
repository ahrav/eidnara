/**
 * Outside seat h290: the table of the day, one line a variant, for one harness and one age.
 *   bun outside-h290/table.ts <runs root> <opencode|pi> [aged|fresh]
 * Each figure is the mean of the variant's runs; behind it stands its difference from the mean of the runs of `base`,
 * and a `~` where the variant's own runs lie inside the range of the base runs.
 */
import { spawnSync } from "node:child_process";
import { join } from "node:path";

const [root = "", harness = "opencode", age = "aged"] = process.argv.slice(2);
const printed = spawnSync(process.execPath, [join(import.meta.dir, "sum.ts"), root], { maxBuffer: 64 * 1024 * 1024 });
if (printed.status !== 0) throw new Error(printed.stderr.toString());
const [head = "", ...lines] = printed.stdout.toString().split("\n").filter(Boolean);
const names = head.split("\t");
const rows = lines
    .map((line) => Object.fromEntries(line.split("\t").map((cell, i) => [names[i], cell])) as Record<string, string>)
    .filter((row) => row.harness === harness && row.age === age);

const num = (row: Record<string, string>, field: string) => Number(row[field] ?? "");
/** Every byte that the day sent to a model: the agent's requests of the history and of the tasks, and the product's own calls. */
const derived: Record<string, (row: Record<string, string>) => number> = {
    sent_bytes: (row) => num(row, "work_bytes") + num(row, "main_bytes") + num(row, "capture_bytes") + num(row, "summarizer_bytes") + num(row, "judging_bytes"),
    product_calls: (row) => num(row, "capture_calls") + num(row, "summarizer_calls") + num(row, "classifier_calls") + num(row, "judging_calls") + num(row, "other_calls"),
    new_chars: (row) => num(row, "cache_chars") - num(row, "cache_same"),
};
const value = (row: Record<string, string>, field: string) => (derived[field] ? derived[field](row) : num(row, field));
const FIELDS = [
    "task_tok_in",
    "work_bytes",
    "sent_bytes",
    "product_calls",
    "summarizer_calls",
    "turn_ms",
    "p50",
    "daemon_cpu_ms",
    "store_file",
    "disk_eidnara",
    "plugin_log",
    "new_chars",
];
const variants = [...new Set(rows.map((row) => row.variant as string))];
const base = rows.filter((row) => row.variant === "base");
const mean = (list: number[]) => list.reduce((a, b) => a + b, 0) / Math.max(1, list.length);
const baseOf = (field: string) => base.map((row) => value(row, field));

console.log(["variant", "runs", "correct", "stored", "queue", "offered", "hint", ...FIELDS].join("\t"));
for (const variant of variants) {
    const mine = rows.filter((row) => row.variant === variant);
    const cells = FIELDS.map((field) => {
        const values = mine.map((row) => value(row, field));
        const m = mean(values);
        if (variant === "base") return `${Math.round(m)} [${Math.min(...values)}..${Math.max(...values)}]`;
        const [low, high] = [Math.min(...baseOf(field)), Math.max(...baseOf(field))];
        const inside = values.every((v) => v >= low && v <= high);
        const diff = m - mean(baseOf(field));
        const share = mean(baseOf(field)) === 0 ? "" : ` ${((100 * diff) / mean(baseOf(field))).toFixed(1)}%`;
        return inside ? `${Math.round(m)} ~` : `${Math.round(m)} (${diff >= 0 ? "+" : ""}${Math.round(diff)}${share})`;
    });
    const words = (field: string) => [...new Set(mine.map((row) => row[field]))].join("|");
    console.log([variant, mine.length, words("correct"), words("stored"), words("queue"), words("offered"), words("main_hint"), ...cells].join("\t"));
}
