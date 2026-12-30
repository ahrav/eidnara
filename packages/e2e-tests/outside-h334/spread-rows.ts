/**
 * Reads the records of several runs of one comparison row by row: for each task of each arm the time, the calls, the
 * tokens, the upkeep's readings, the answer and a digest of each stage's text, and says how many values each has over
 * the runs. Seat h334 (explore, system).
 *
 * Run: bun outside-h334/spread-rows.ts <out.tsv> <run dir> [<run dir> ...]
 *
 * The long table goes to <out.tsv>, one line a run and task. The summary goes to the standard output: one line for each
 * arm, task and member, with the least, the median and the greatest of a number and the count of distinct values.
 * A stage's text is digested with the run's own directory replaced by `<run>`, since each run has its own.
 */
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { median } from "./spread-table";

const [outFile, ...dirs] = process.argv.slice(2);
if (!outFile || dirs.length === 0) throw new Error("spread-rows.ts <out.tsv> <run dir> [<run dir> ...]");

const sha = (text: string) => createHash("sha256").update(text).digest("hex").slice(0, 12);
const sum = (values: (number | null)[]) => values.reduce<number>((all, value) => all + (value ?? 0), 0);

interface Line {
    run: string;
    age: string;
    means: string;
    task: string;
    members: Record<string, number | string>;
}

const lines: Line[] = [];
for (const dir of dirs) {
    const records = join(dir, "records");
    for (const name of readdirSync(records).filter((file) => file.endsWith(".jsonl")).sort()) {
        const [head, ...rows] = readFileSync(join(records, name), "utf8")
            .split("\n")
            .filter(Boolean)
            .map((line) => JSON.parse(line));
        const turns = head.run?.work_turns?.turns ?? [];
        lines.push({
            run: basename(dir),
            age: head.age,
            means: head.means,
            task: "(head)",
            members: {
                work_requests: sum(turns.map((turn: any) => turn.requests)),
                work_request_bytes: sum(turns.map((turn: any) => turn.request_bytes)),
                work_input_tokens: sum(turns.map((turn: any) => turn.input_tokens)),
                stored_memories: head.run?.stored_memories?.count ?? "-",
                fused_searches: JSON.stringify(head.run?.fused_searches ?? "-"),
                fixed_digests: sha(JSON.stringify(head.fixed)),
            },
        });
        for (const row of rows) {
            const own = (owner: string) => row.model_calls.filter((call: any) => call.owner === owner);
            const [harness, product] = [own("harness"), own("product")];
            const index = row.upkeep?.index;
            const stage = (of: string) => {
                const { text, unseen } = row.stages[of];
                if (text === undefined) return `unseen: ${unseen}`;
                return `${text.length}:${sha(text.replaceAll(dir, "<run>"))}`;
            };
            lines.push({
                run: basename(dir),
                age: head.age,
                means: head.means,
                task: row.task,
                members: {
                    elapsed_ms: row.elapsed_ms,
                    answer: String(row.answer),
                    censored: String(row.censored),
                    harness_calls: harness.length,
                    harness_tokens_in: sum(harness.flatMap((call: any) => [call.tokens_in, call.cache_read, call.cache_write])),
                    harness_tokens_in_each: harness.map((call: any) => call.tokens_in).join(","),
                    harness_tokens_out: sum(harness.map((call: any) => call.tokens_out)),
                    harness_call_ms: sum(harness.map((call: any) => call.elapsed_ms)),
                    product_calls: product.length,
                    product_tokens_in: sum(product.flatMap((call: any) => [call.tokens_in, call.cache_read, call.cache_write])),
                    product_tokens_out: sum(product.map((call: any) => call.tokens_out)),
                    tool_calls: row.tool_calls.map((call: any) => `${call.name}:${call.key.slice(0, 8)}`).join(",") || "-",
                    store_file: index?.store.file ?? row.upkeep?.log?.bytes ?? "-",
                    store_wal: index?.store.wal ?? "-",
                    store_shm: index?.store.shm ?? "-",
                    processor_ms: index?.processor_ms ?? "-",
                    stage_capture: stage("capture"),
                    stage_retrieval: stage("retrieval"),
                    stage_selection: stage("selection"),
                    stage_model_input: stage("model_input"),
                    stage_final_action: stage("final_action"),
                },
            });
        }
    }
}

const names = [...new Set(lines.flatMap((line) => Object.keys(line.members)))];
writeFileSync(
    outFile,
    [
        ["run", "age", "means", "task", ...names].join("\t"),
        ...lines.map((line) => [line.run, line.age, line.means, line.task, ...names.map((name) => line.members[name] ?? "")].join("\t")),
    ].join("\n") + "\n",
);

const keys = [...new Set(lines.map(({ age, means, task }) => `${age}\t${means}\t${task}`))];
console.log(["age", "means", "task", "member", "runs", "least", "median", "greatest", "values"].join("\t"));
for (const key of keys) {
    const of = lines.filter(({ age, means, task }) => `${age}\t${means}\t${task}` === key);
    for (const name of Object.keys((of[0] as Line).members)) {
        const values = of.map((line) => line.members[name] as number | string);
        const distinct = new Set(values).size;
        if (values.every((value) => typeof value === "number")) {
            const numbers = values as number[];
            console.log([key, name, values.length, Math.min(...numbers), median(numbers), Math.max(...numbers), distinct].join("\t"));
        } else {
            const first = String(values[0]);
            console.log([key, name, values.length, first.slice(0, 60), "", "", distinct].join("\t"));
        }
    }
}
