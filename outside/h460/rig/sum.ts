// Reads every run's record of seat h460's walk and writes one row a run and the table by house, arm, model and task.
// bun sum.ts [prefix of the cells to take, default all]
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const S = "/data/tsw/tmp/h460.7n0T02";
const MARK: Record<string, string> = { t1: "`tide:`", t2: "npm test", t3: "tidelog:", t4: "SHIPPED.txt", t5: "@deprecated" };
const lanes = (process.argv[2] ?? "ah,bh,ch,dh,eh,as,bs,cs,ds,es,ph,ps").split(",");
interface Row { cell: string; house: string; lane: string; model: string; arm: string; task: string; rep: number; exit: number; secs: number; followed: boolean; toolSearch: number; find: number; read: number; search: number; otherMemory: number; ruleReached: boolean; anyRuleReached: boolean; queries: string[]; cost: number; turns: number; denials: number; ownAfter: number; score: unknown; final: string }
const rows: Row[] = [];
const lines = (file: string): Array<Record<string, any>> => readFileSync(file, "utf8").split("\n").filter(Boolean).flatMap((l) => { try { return [JSON.parse(l)]; } catch { return []; } });
for (const dir of ["cc", "pi"]) {
    for (const name of readdirSync(`${S}/out/${dir}`).filter((n) => n.endsWith(".score.json")).sort()) {
        const sc = JSON.parse(readFileSync(`${S}/out/${dir}/${name}`, "utf8"));
        if (!lanes.includes(sc.lane)) continue;
        const row: Row = { cell: sc.cell, house: sc.house, lane: sc.lane, model: sc.model.replace("global.anthropic.claude-", ""), arm: sc.house === "pi" && sc.rep > 5 ? "native (no Python on the machine)" : sc.arm, task: sc.task, rep: sc.rep, exit: sc.exit, secs: sc.secs, followed: sc.score.rule_followed === true, toolSearch: 0, find: 0, read: 0, search: 0, otherMemory: 0, ruleReached: false, anyRuleReached: false, queries: [], cost: 0, turns: 0, denials: 0, ownAfter: sc.own_memory_files_after ?? 0, score: sc.score, final: "" };
        const record = `${S}/out/${dir}/${sc.cell}.jsonl`;
        if (existsSync(record)) {
            const memoryCalls = new Set<string>();
            for (const e of lines(record)) {
                if (dir === "cc") {
                    if (e.type === "assistant") for (const b of e.message?.content ?? []) if (b.type === "tool_use") {
                        if (b.name === "ToolSearch") row.toolSearch++;
                        else if (b.name === "mcp__eidnara__memory_find") { row.find++; memoryCalls.add(b.id); row.queries.push(String(b.input?.query ?? "")); }
                        else if (b.name === "mcp__eidnara__memory_read") { row.read++; memoryCalls.add(b.id); }
                    }
                    if (e.type === "user") for (const b of Array.isArray(e.message?.content) ? e.message.content : []) if (b.type === "tool_result" && memoryCalls.has(b.tool_use_id)) {
                        const text = JSON.stringify(b.content ?? "");
                        if (text.includes(JSON.stringify(MARK[row.task]).slice(1, -1)) || text.includes(MARK[row.task] as string)) row.ruleReached = true;
                        if (Object.values(MARK).some((m) => text.includes(m) || text.includes(JSON.stringify(m).slice(1, -1)))) row.anyRuleReached = true;
                    }
                    if (e.type === "result") { row.cost = e.total_cost_usd ?? 0; row.turns = e.num_turns ?? 0; row.denials = (e.permission_denials ?? []).length; row.final = String(e.result ?? "").slice(0, 300); }
                } else {
                    const ev = e.event ?? {};
                    if (ev.type === "tool_execution_start") {
                        const n = String(ev.toolName);
                        if (n === "eidnara_search") { row.search++; row.queries.push(String(ev.args?.query ?? "")); }
                        else if (n.startsWith("eidnara_")) row.otherMemory++;
                    }
                    if (ev.type === "tool_execution_end" && String(ev.toolName).startsWith("eidnara_")) {
                        const text = JSON.stringify(ev.result ?? "");
                        if (text.includes(MARK[row.task] as string) || text.includes(JSON.stringify(MARK[row.task]).slice(1, -1))) row.ruleReached = true;
                    }
                    if (ev.type === "message_end" && ev.message?.role === "assistant") { row.cost += ev.message?.usage?.cost?.total ?? 0; row.turns++; }
                    if (ev.type === "agent_end") { const last = [...(ev.messages ?? [])].reverse().find((m: any) => m.role === "assistant"); row.final = (last?.content ?? []).filter((c: any) => c.type === "text").map((c: any) => c.text).join("").slice(0, 300); }
                }
            }
        }
        rows.push(row);
    }
}
const tsv = ["cell\thouse\tarm\tmodel\ttask\trep\texit\tsecs\trule_followed\tToolSearch\tmemory_find\tmemory_read\teidnara_search\tother_eidnara_tools\trule_text_reached_model\tturns\tdenials\tcost_usd\tclaude_own_memory_files_after\tscore\tfind_queries"];
for (const r of rows) tsv.push([r.cell, r.house, r.arm, r.model, r.task, r.rep, r.exit, r.secs, r.followed, r.toolSearch, r.find, r.read, r.search, r.otherMemory, r.ruleReached, r.turns, r.denials, r.cost.toFixed(5), r.ownAfter, JSON.stringify(r.score), JSON.stringify(r.queries)].join("\t"));
writeFileSync(`${S}/out/runs.tsv`, `${tsv.join("\n")}\n`);
const key = (r: Row): string => `${r.house}|${r.arm}|${r.model}`;
const groups = [...new Set(rows.map(key))];
const out: string[] = [];
out.push("| house | arm | model | task | runs | rule decided the act | runs with a `ToolSearch` | runs with a `memory_find` | runs with a `memory_read` | runs with `eidnara_search` | the task's rule reached the model through a tool | cost (USD) |", "|---|---|---|---|---|---|---|---|---|---|---|---|");
for (const g of groups) {
    const mine = rows.filter((r) => key(r) === g);
    for (const task of ["t1", "t2", "t3", "t4", "t5", "all"]) {
        const rs = task === "all" ? mine : mine.filter((r) => r.task === task);
        if (rs.length === 0) continue;
        const c = (f: (r: Row) => boolean): number => rs.filter(f).length;
        const [house, arm, model] = g.split("|");
        out.push(`| ${house} | ${arm} | ${model} | ${task} | ${rs.length} | ${c((r) => r.followed)} | ${house === "pi" ? "-" : c((r) => r.toolSearch > 0)} | ${house === "pi" ? "-" : c((r) => r.find > 0)} | ${house === "pi" ? "-" : c((r) => r.read > 0)} | ${house === "pi" ? c((r) => r.search > 0) : "-"} | ${c((r) => r.ruleReached)} | ${rs.reduce((a, r) => a + r.cost, 0).toFixed(3)} |`);
    }
}
out.push("", `runs: ${rows.length}; cost as the harnesses print it: ${rows.reduce((a, r) => a + r.cost, 0).toFixed(3)} USD; runs that ended with another status than 0: ${rows.filter((r) => r.exit !== 0).length}; Claude Code runs with a denied call: ${rows.filter((r) => r.denials > 0).length}; Claude Code runs that left a file in its own memory: ${rows.filter((r) => r.ownAfter > 0).length}`);
writeFileSync(`${S}/out/table.md`, `${out.join("\n")}\n`);
console.log(out.join("\n"));
