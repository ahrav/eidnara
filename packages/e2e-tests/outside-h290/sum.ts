/**
 * Outside seat h290: one line a run and age, from what the day's runs left.
 *   bun outside-h290/sum.ts <runs root> [--deltas]
 * With --deltas: each variant against the range of the runs of the variant `base` of its harness and age.
 */
import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2] ?? "";
const lines = (path: string) => (existsSync(path) ? readFileSync(path, "utf8").split("\n").filter(Boolean) : []);
const rows = (path: string) => lines(path).map((line) => JSON.parse(line) as Record<string, any>);

interface Row {
    run: string;
    harness: string;
    variant: string;
    age: string;
    [field: string]: string | number;
}

const out: Row[] = [];
for (const line of lines(join(root, "map.tsv"))) {
    const [run, harness, variant] = line.split("\t") as [string, string, string];
    const dir = join(root, "r", run);
    const side = `${dir}.side`;
    if (!existsSync(join(dir, "run.json"))) continue;
    const meta = JSON.parse(readFileSync(join(dir, "run.json"), "utf8"));
    if (meta.failure !== null) {
        out.push({ run, harness, variant, age: "-", failure: String(meta.failure).slice(0, 200) });
        continue;
    }
    const scores = JSON.parse(readFileSync(join(dir, "scores.json"), "utf8")).scores as Record<string, any>[];
    const turns = rows(join(side, "turns.jsonl"));
    const calls = rows(join(side, "calls.jsonl"));
    const disk = rows(join(side, "disk.jsonl"));
    const offered = rows(join(side, "offered.jsonl"));
    const cache = rows(join(side, "cache.jsonl"));
    for (const score of scores) {
        const age = score.age as string;
        const report = (meta.reports as Record<string, any>[]).find((r) => r.age === age) ?? {};
        const mine = turns.filter((t) => String(t.arm).includes(`-${age}-`));
        // The calls of an arm are those between its first turn's start and the next arm's.
        const first = mine[0];
        const start = first?.ts === undefined ? undefined : first.ts - first.ms - 1500;
        const others = turns.filter((t) => !String(t.arm).includes(`-${age}-`) && t.ts !== undefined);
        const next = others.find((t) => start !== undefined && t.ts > (mine.at(-1)?.ts ?? 0));
        const end = next ? next.ts - next.ms - 1500 : Number.POSITIVE_INFINITY;
        const armCalls = start === undefined ? [] : calls.filter((c) => c.ts >= start && c.ts < end);
        const kinds = (kind: string) => armCalls.filter((c) => c.caller === kind);
        const sum = (list: Record<string, any>[], of: string) => list.reduce((n, c) => n + (c[of] ?? 0), 0);
        const lastDisk = disk.filter((d) => String(d.arm).includes(`-${age}-`)).at(-1) ?? {};
        const main = kinds("main");
        const upkeep = score.index_upkeep?.index;
        const p = (q: number) => score.latency.percentiles.find((x: any) => x.p === q)?.value ?? "";
        const records = lines(join(dir, "records", `invented-harness-${age}-${score.means}.jsonl`)).map((l) => JSON.parse(l));
        const tasks = records.slice(1);
        out.push({
            run,
            harness,
            variant,
            age,
            means: score.means,
            correct: `${score.correctness.numerator}/${score.correctness.denominator}`,
            missed: `${score.missed_evidence.numerator}/${score.missed_evidence.denominator}`,
            stale: `${score.stale_answers.numerator}/${score.stale_answers.denominator}`,
            answers: tasks.map((t) => t.answer ?? "(none)").join(","),
            lost: Object.values(score.lost).join(","),
            p50: p(50),
            p95: p(95),
            task_ms: tasks.reduce((n, t) => n + t.elapsed_ms, 0),
            turn_ms: sum(mine, "ms"),
            turns: mine.length,
            task_model_calls: score.calls.model_calls,
            task_tool_calls: score.calls.tool_calls,
            task_tok_in: score.tokens.tokens_in,
            task_tok_out: score.tokens.tokens_out,
            upkeep_tok_in: score.upkeep_tokens?.tokens_in ?? "",
            upkeep_tok_out: score.upkeep_tokens?.tokens_out ?? "",
            work_requests: report.workRequests ?? "",
            work_bytes: report.workBytes ?? "",
            work_tokens: report.workTokens ?? "",
            work_product_calls: report.workProductCalls ?? "",
            main_calls: main.length,
            main_bytes: sum(main, "bytes"),
            main_system: main[0]?.system ?? "",
            main_tools: main[0]?.tools ?? "",
            main_first_messages: main[0]?.messages ?? "",
            main_memory_block: main.filter((c) => c.memoryBlock).length,
            main_docs_block: main.filter((c) => c.docsBlock).length,
            main_hint: main.filter((c) => c.searchHint).length,
            hint_bytes: Math.max(0, ...main.map((c) => c.hintBytes ?? 0)),
            memory_block_bytes: Math.max(0, ...main.map((c) => c.memoryBytes ?? 0)),
            docs_block_bytes: Math.max(0, ...main.map((c) => c.docsBytes ?? 0)),
            history_block_bytes: Math.max(0, ...main.map((c) => c.historyBytes ?? 0)),
            gap_markers: Math.max(0, ...main.map((c) => c.gapMarkers ?? 0)),
            capture_calls: kinds("memory_capture").length,
            capture_bytes: sum(kinds("memory_capture"), "bytes"),
            summarizer_calls: kinds("history_summarizer").length,
            summarizer_bytes: sum(kinds("history_summarizer"), "bytes"),
            classifier_calls: kinds("memory_classifier").length,
            judging_calls: kinds("judging").length,
            judging_bytes: sum(kinds("judging"), "bytes"),
            title_calls: kinds("title").length,
            other_calls: armCalls.length - main.length - kinds("memory_capture").length - kinds("history_summarizer").length - kinds("memory_classifier").length - kinds("judging").length - kinds("title").length,
            store_file: upkeep?.store.file ?? "",
            store_wal: upkeep?.store.wal ?? "",
            daemon_cpu_ms: upkeep?.processor_ms ?? "",
            disk_eidnara: lastDisk.disk?.eidnara ?? "",
            disk_harness: lastDisk.disk?.harness ?? "",
            queue: lastDisk.queue ? `${lastDisk.queue.completed ?? "?"}/${lastDisk.queue.failed ?? "?"}/${lastDisk.queue.pending ?? "?"}` : "",
            stored: records[0]?.run?.stored_memories?.count ?? "",
            cache_requests: cache.filter((c) => String(c.arm).includes(`-${age}-`)).length,
            cache_chars: sum(cache.filter((c) => String(c.arm).includes(`-${age}-`)), "chars"),
            cache_same: sum(cache.filter((c) => String(c.arm).includes(`-${age}-`)), "same"),
            plugin_log: existsSync(join(side, `0-${age}-${score.means}.plugin.log`)) ? statSync(join(side, `0-${age}-${score.means}.plugin.log`)).size : 0,
            offered: (offered.find((o) => String(o.arm).includes(`-${age}-`))?.offered ?? "").split(",").filter(Boolean).length,
            seconds: meta.seconds,
        });
    }
}

const fields = [...new Set(out.flatMap((row) => Object.keys(row)))];
if (!process.argv.includes("--deltas")) {
    console.log(fields.join("\t"));
    for (const row of out) console.log(fields.map((f) => row[f] ?? "").join("\t"));
} else {
    const numeric = fields.filter((f) => out.some((row) => typeof row[f] === "number"));
    const wordy = ["correct", "missed", "stale", "answers", "lost", "queue"];
    for (const harness of [...new Set(out.map((r) => r.harness))]) {
        for (const age of ["fresh", "aged"]) {
            const base = out.filter((r) => r.harness === harness && r.age === age && r.variant === "base");
            if (base.length === 0) continue;
            const range = (f: string) => {
                const values = base.map((r) => r[f]).filter((v): v is number => typeof v === "number");
                return [Math.min(...values), Math.max(...values)] as const;
            };
            console.log(`# ${harness} ${age}: base range over ${base.length} runs (${base.map((r) => r.run).join(",")})`);
            console.log(`base\t${numeric.map((f) => `${f} ${range(f).join("..")}`).join("; ")}; ${wordy.map((f) => `${f} ${[...new Set(base.map((r) => r[f]))].join("|")}`).join("; ")}`);
            for (const row of out.filter((r) => r.harness === harness && r.age === age && r.variant !== "base")) {
                const moved: string[] = [];
                for (const f of wordy) if (!base.some((b) => b[f] === row[f])) moved.push(`${f} ${row[f]} (base ${base[0]?.[f]})`);
                for (const f of numeric) {
                    const value = row[f];
                    if (typeof value !== "number") continue;
                    const [low, high] = range(f);
                    if (value < low) moved.push(`${f} ${value} (${value - low})`);
                    else if (value > high) moved.push(`${f} ${value} (+${value - high})`);
                }
                console.log(`${row.run} ${row.variant}\t${moved.length ? moved.join("; ") : "nothing outside the base range"}`);
            }
        }
    }
}
