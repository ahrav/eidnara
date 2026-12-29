// Seat h255: bun events.ts R NAME [OFF]... counts for a run: folds and captures that failed or were passed over, passes that
// were not applied, the notices a person saw, and the time the person waited beside the same turns without Eidnara.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { rows } from "./table.ts";

type Any = Record<string, any>;
const [R, ...pairs] = process.argv.slice(2) as [string, ...string[]];
const read = (path: string): string => (existsSync(path) ? readFileSync(path, "utf8") : "");
const round = (value: number, digits = 1): number => Math.round(value * 10 ** digits) / 10 ** digits;
for (const pair of pairs) {
    const [name, off] = pair.split(":") as [string, string | undefined];
    const root = join(R, name);
    const turns = rows<Any>(root, "turns.jsonl");
    const requests = rows<Any>(root, "requests.jsonl");
    const calls = rows<Any>(root, "calls.jsonl");
    const starts = turns.map(({ turn, at }) => [at as number, turn as number] as const);
    const turnAt = (at: number): number => {
        let found = 0;
        for (const [from, turn] of starts) if (from <= at) found = turn;
        return found;
    };
    const harness = name.includes("-pi-") ? "pi" : "oc";
    const daemon = read(join(root, "out/eidnara.log")) || read(join(root, "d/.eidnara-coordination/eidnara.log"));
    const plugin = read(join(root, `logs/plugin-${harness}.log.1`)) + read(join(root, `logs/plugin-${harness}.log`));
    const failed = daemon.split("\n").filter((line) => /firing failed|capture.*failed|publish.*(failed|refused)|withheld/.test(line) && !line.includes("pass-timing"));
    const passes = plugin.split("\n").filter((line) => line.includes("rust pass:"));
    const notApplied = passes.filter((line) => line.includes("applied=false"));
    const timeOf = (line: string): number => Date.parse(/\d{4}-\d\d-\d\dT[\d:.]+Z/.exec(line)?.[0] ?? "");
    const store = join(root, "d/eidnara/context/store.db");
    const sql = (text: string): string => spawnSync("sqlite3", ["-readonly", "-cmd", ".timeout 5000", store, text], { encoding: "utf8" }).stdout.trim();
    const bust = requests.filter(({ bytes, same, turn }) => bytes - same > 60_000 && turn > 0);
    console.log(`\n## ${name}`);
    console.log(`turns ${turns.length}, in error ${turns.filter(({ error }) => error).length}, answered short of their steps ${turns.filter(({ answered, steps }) => answered < steps).length}; requests ${requests.length}, refused as too long ${requests.filter(({ status }) => status !== 200).length}, largest ${Math.max(...requests.map(({ tokens }) => tokens))} tokens`);
    console.log(`summary runs ${calls.filter(({ caller }) => caller === "history_summarizer").length}, of them without a chunk ${calls.filter(({ caller, segments }) => caller === "history_summarizer" && !segments).length}; extractions ${calls.filter(({ caller }) => caller === "memory_capture").length}, corrections the extractor could not place ${calls.filter(({ missed }) => missed).length}; other calls ${calls.filter(({ caller }) => !["history_summarizer", "memory_capture", "title", "native_compaction"].includes(caller)).length}`);
    console.log(`passes ${passes.length}, not applied ${notApplied.length} at turns ${[...new Set(notApplied.map((line) => turnAt(timeOf(line))))].join(",")}`);
    const kinds = new Map<string, number[]>();
    for (const line of failed) {
        const kind = line.replace(/^\S+ /, "").replace(/[0-9a-f]{8,}(-[0-9a-f]+)*/g, "#").replace(/\d+/g, "#").slice(0, 150);
        kinds.set(kind, [...(kinds.get(kind) ?? []), turnAt(timeOf(line))]);
    }
    for (const [kind, at] of kinds) console.log(`  daemon: ${at.length} x ${kind} (turns ${[...new Set(at)].slice(0, 12).join(",")})`);
    if (existsSync(store)) console.log(`capture queue: ${sql("select count(*)||' jobs, stored '||sum(commit_seq is not null)||', given up '||sum(abandoned_at_ms is not null)||', failed once or more '||sum(failures>0) from memory_capture_jobs")}`);
    console.log(`rewrites of more than 60 KB: ${bust.length}, ${round(bust.reduce((sum, { bytes, same }) => sum + bytes - same, 0) / 1e6)} MB of ${round(requests.reduce((sum, { bytes, same }) => sum + bytes - same, 0) / 1e6)} MB that no cache holds`);
    for (const row of rows<Any>(root, "notices.jsonl")) console.log(`  notice at turn ${row.turn}: ${String(row.text).slice(0, 260)}`);
    if (!off) continue;
    const without = new Map(rows<Any>(join(R, off), "turns.jsonl").filter(({ kind }) => kind !== "probe").map(({ turn, ms }) => [turn, ms as number]));
    const both = turns.filter(({ kind, turn }) => kind !== "probe" && without.has(turn));
    const more = both.map(({ turn, ms, settle }) => ({ turn, more: ms + settle - (without.get(turn) as number) }));
    const total = more.reduce((sum, row) => sum + row.more, 0);
    const part = (from: number, to: number): string => {
        const held = more.filter(({ turn }) => turn > from && turn <= to).map((row) => row.more).sort((a, b) => a - b);
        return held.length > 0 ? `${from + 1}-${to}: ${Math.round(held[Math.floor(held.length / 2)] as number)} ms at the median` : "";
    };
    console.log(`the person's added wait over ${both.length} turns: ${round(total / 1000)} s; ${[part(0, 500), part(500, 1000), part(1000, 1500), part(1500, 2000)].filter(Boolean).join("; ")}; turns slowed by more than 1 s: ${more.filter((row) => row.more > 1000).map(({ turn, more: by }) => `${turn} (${Math.round(by)} ms)`).join(", ") || "none"}`);
}
