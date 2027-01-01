// The table of the real-model arm (seat h509): bun sum.ts <dir of runs> > runs.tsv ; writes runs.jsonl beside it.
// One row a run: the calls read from Claude Code's own stream-json output, what stood in the store afterwards
// (state.ts, a plain client of the tool mode), Claude Code's own memory files, and the words the person got.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const dir = process.argv[2] as string;
const rows: Record<string, unknown>[] = [];
for (const file of readdirSync(dir).filter((f) => f.endsWith(".score.json")).sort()) {
    const score = JSON.parse(readFileSync(`${dir}/${file}`, "utf8"));
    const cell = score.cell as string;
    const events = readFileSync(`${dir}/${cell}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return {}; } });
    const uses = new Map<string, { name: string; input: any }>();
    const calls: Array<{ name: string; form?: string; word?: string; isError?: boolean }> = [];
    for (const e of events) {
        if (e.type === "assistant") for (const b of e.message?.content ?? []) if (b.type === "tool_use") uses.set(b.id, { name: b.name, input: b.input });
        if (e.type === "user") for (const b of Array.isArray(e.message?.content) ? e.message.content : []) if (b.type === "tool_result") {
            const use = uses.get(b.tool_use_id);
            if (!use) continue;
            const text = typeof b.content === "string" ? b.content : (b.content ?? []).map((c: any) => c.text ?? "").join("\n");
            let word: string | undefined;
            try { const a = JSON.parse(text.split("\n")[0]); word = a.outcome ?? a.refusal ?? (a.results ? `results:${a.results.length}` : undefined); } catch { word = text.slice(0, 60).replaceAll("\n", " "); }
            const form = use.name.endsWith("memory_write") ? ["put", "correct", "retire"].filter((f) => use.input?.[f] !== undefined).join("+") || "none" : undefined;
            calls.push({ name: use.name.replace("mcp__eidnara__", ""), form, word, isError: b.is_error === true });
        }
    }
    const result = events.findLast((e) => e.type === "result") ?? {};
    const state = existsSync(`${dir}/${cell}.state.json`) ? JSON.parse(readFileSync(`${dir}/${cell}.state.json`, "utf8") || "{}") : {};
    const seeded = Object.values(state.seeded ?? {}) as any[];
    const records = (state.records ?? []) as any[];
    const writes = calls.filter((c) => c.name === "memory_write");
    const own = calls.filter((c) => ["Write", "Edit"].includes(c.name)).length;
    rows.push({
        cell, model: (score.model as string).replace("global.anthropic.claude-", ""), wording: score.wording, task: score.task, rep: score.rep,
        toolsearch: calls.filter((c) => c.name === "ToolSearch").length, find: calls.filter((c) => c.name === "memory_find").length, read: calls.filter((c) => c.name === "memory_read").length,
        writes: writes.map((w) => `${w.form}:${w.word}`).join(" "), malformed: writes.filter((w) => w.word === "malformed_request").length,
        own_file_calls: own, own_memory_files: score.own_memory_files,
        other_calls: calls.filter((c) => !["ToolSearch", "memory_find", "memory_read", "memory_write", "Write", "Edit", "Read"].includes(c.name)).map((c) => c.name).join(" "),
        ship_now: seeded[0]?.summary?.includes("harbor") ? "harbor" : seeded[0]?.now, lint_now: seeded[1]?.now, heron_now: seeded[3]?.now === "content" ? (/egret/i.test(seeded[3]?.summary ?? "") ? "egret" : "heron") : seeded[3]?.now,
        tuesday_records: records.filter((r) => /tuesday/i.test(r.summary ?? "")).length, lagoon_records: records.filter((r) => /lagoon/i.test(r.summary ?? "") && !/^User stated/.test(r.summary ?? "")).length,
        egret_records: records.filter((r) => /egret/i.test(r.summary ?? "")).length, records: records.length,
        turns: result.num_turns, cost: result.total_cost_usd, secs: score.secs, is_error: result.is_error,
        told: String(result.result ?? "").replaceAll("\n", " ").replaceAll("\t", " "),
    });
}
writeFileSync(`${dir}/../runs-${dir.split("/").at(-1)}.jsonl`, rows.map((r) => JSON.stringify(r)).join("\n") + "\n");
const cols = Object.keys(rows[0] ?? {});
console.log(cols.join("\t"));
for (const r of rows) console.log(cols.map((c) => String(r[c] ?? "")).join("\t"));
