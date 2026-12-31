// Where each run of the tool-only house lost the rule (seat h460): for every Claude Code run, which pointers each
// `memory_find` returned, which the model read, and whether the act followed. Writes out/deep.tsv and out/deep.md.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h460.7n0T02";
const MARK: Record<string, string> = { t1: "`tide:`", t2: "npm test", t3: "tidelog:", t4: "SHIPPED.txt", t5: "@deprecated" };
const lines = (file: string): Array<Record<string, any>> => readFileSync(file, "utf8").split("\n").filter(Boolean).flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } });
const answerOf = (content: unknown): any => {
    try {
        if (typeof content === "string") return JSON.parse(content);
        if (Array.isArray(content) && typeof content[0]?.text === "string") return JSON.parse(content[0].text);
    } catch { /* no JSON answer */ }
    return undefined;
};
interface Run { cell: string; lane: string; arm: string; model: string; task: string; followed: boolean; finds: Array<{ query: string; limit: number; keys: string[] }>; reads: string[]; toolSearch: number; firstMemoryCallAt: number; calls: number }
const runs: Run[] = [];
const ruleOfKey = new Map<string, string>();
for (const name of readdirSync(`${S}/out`).filter((n) => /^keys-.*\.json$/.test(n))) for (const k of JSON.parse(readFileSync(`${S}/out/${name}`, "utf8"))) for (const [task, mark] of Object.entries(MARK)) if (String(k.summary).includes(mark)) ruleOfKey.set(`${name.slice(5, -5)}|${k.key}`, task);
for (const name of readdirSync(`${S}/out/cc`).filter((n) => n.endsWith(".score.json")).sort()) {
    const sc = JSON.parse(readFileSync(`${S}/out/cc/${name}`, "utf8"));
    if (sc.lane === "dev") continue;
    const run: Run = { cell: sc.cell, lane: sc.lane, arm: sc.arm, model: sc.model.replace("global.anthropic.claude-", ""), task: sc.task, followed: sc.score.rule_followed === true, finds: [], reads: [], toolSearch: 0, firstMemoryCallAt: 0, calls: 0 };
    const pending = new Map<string, { kind: "find" | "read"; at: number; key?: string }>();
    for (const e of lines(`${S}/out/cc/${sc.cell}.jsonl`)) {
        if (e.type === "assistant") for (const b of e.message?.content ?? []) if (b.type === "tool_use") {
            run.calls++;
            if (b.name === "ToolSearch") run.toolSearch++;
            if (b.name === "mcp__eidnara__memory_find") { if (!run.firstMemoryCallAt) run.firstMemoryCallAt = run.calls; run.finds.push({ query: String(b.input?.query ?? ""), limit: Number(b.input?.limit ?? 0), keys: [] }); pending.set(b.id, { kind: "find", at: run.finds.length - 1 }); }
            if (b.name === "mcp__eidnara__memory_read") { run.reads.push(String(b.input?.key ?? "")); pending.set(b.id, { kind: "read", at: 0, key: String(b.input?.key ?? "") }); }
        }
        if (e.type === "user") for (const b of Array.isArray(e.message?.content) ? e.message.content : []) if (b.type === "tool_result" && pending.has(b.tool_use_id)) {
            const p = pending.get(b.tool_use_id)!;
            const answer = answerOf(b.content);
            if (p.kind === "find") (run.finds[p.at] as { keys: string[] }).keys = (answer?.results ?? []).map((r: any) => String(r.key));
            else {
                const text = JSON.stringify(answer ?? b.content ?? "");
                for (const [task, mark] of Object.entries(MARK)) if (text.includes(mark) || text.includes(JSON.stringify(mark).slice(1, -1))) ruleOfKey.set(`${sc.lane}|${p.key}`, task);
            }
        }
    }
    runs.push(run);
}
const tsv = ["cell\tarm\tmodel\ttask\trule_followed\twhere\tToolSearch\tfinds\tpointers_returned\tdistinct_pointers\treads\trule_pointer_returned\trule_read\tqueries"];
const where = new Map<string, Record<string, number>>();
for (const r of runs) {
    const ruleKey = [...ruleOfKey.entries()].find(([k, t]) => k.startsWith(`${r.lane}|`) && t === r.task)?.[0].split("|")[1];
    const all = r.finds.flatMap((f) => f.keys);
    const returned = ruleKey !== undefined && all.includes(ruleKey);
    const read = ruleKey !== undefined && r.reads.includes(ruleKey);
    const w = r.followed ? (read ? "followed, rule read" : "followed, rule not read") : r.finds.length === 0 ? "no search" : !returned ? (ruleKey === undefined ? "the rule's key is unknown in this lane" : "searched, the rule's pointer not returned") : !read ? (r.reads.length === 0 ? "pointer returned, no record read" : "pointer returned, other records read") : "rule read, act did not follow";
    const g = `${r.arm}|${r.model}`;
    const bucket = where.get(g) ?? {};
    bucket[w] = (bucket[w] ?? 0) + 1;
    where.set(g, bucket);
    tsv.push([r.cell, r.arm, r.model, r.task, r.followed, w, r.toolSearch, r.finds.length, all.length, new Set(all).size, r.reads.length, returned, read, JSON.stringify(r.finds.map((f) => `${f.query} [limit ${f.limit}: ${f.keys.length}]`))].join("\t"));
}
writeFileSync(`${S}/out/deep.tsv`, `${tsv.join("\n")}\n`);
const cols = ["followed, rule read", "followed, rule not read", "no search", "searched, the rule's pointer not returned", "pointer returned, no record read", "pointer returned, other records read", "rule read, act did not follow", "the rule's key is unknown in this lane"];
const md = [`| arm | model | runs | ${cols.join(" | ")} |`, `|---|---|---|${cols.map(() => "---").join("|")}|`];
for (const [g, bucket] of [...where.entries()].sort()) {
    const [arm, model] = g.split("|");
    md.push(`| ${arm} | ${model} | ${Object.values(bucket).reduce((a, b) => a + b, 0)} | ${cols.map((c) => bucket[c] ?? 0).join(" | ")} |`);
}
const searched = runs.filter((r) => r.finds.length > 0);
const sum = (f: (r: Run) => number): number => searched.reduce((a, r) => a + f(r), 0);
md.push("", `Runs with a search: ${searched.length}; their finds ${sum((r) => r.finds.length)}, pointers returned ${sum((r) => r.finds.flatMap((f) => f.keys).length)}, reads ${sum((r) => r.reads.length)}, tool searches ${sum((r) => r.toolSearch)}.`);
writeFileSync(`${S}/out/deep.md`, `${md.join("\n")}\n`);
console.log(md.join("\n"));
