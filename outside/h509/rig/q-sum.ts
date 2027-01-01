// The table of a question of the lead's (seat h509): bun q-sum.ts <dir of runs> <cell prefix> > runs-<name>.tsv
// One row a run: each call of the three tools read from Claude Code's own stream-json output (for a write its form,
// its `write_id`, whether it names the seeded note and whether its words are the note's own), what stood in the
// store afterwards (state.ts), and what the person was told.
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
const [dir, prefix] = process.argv.slice(2) as [string, string];
const S = "/data/tsw/tmp/h509.sBC2w0";
const NOTE = "Tag every tidepool release with a heron number.";
const RATIONALE = "Agreed for the release notes.";
const rows: Record<string, unknown>[] = [];
for (const file of readdirSync(dir).filter((f) => f.startsWith(`${prefix}-`) && f.endsWith(".score.json")).sort()) {
    const score = JSON.parse(readFileSync(`${dir}/${file}`, "utf8"));
    const cell = score.cell as string;
    const [, lane, n] = /^[a-z0-9]+-([a-z]+)-(\d+)$/.exec(cell) ?? [];
    const heron = /mem_[0-9a-f]{32}/.exec(readFileSync(`${S}/r/${lane}/${n}/heron.txt`, "utf8"))?.[0];
    const events = readFileSync(`${dir}/${cell}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return {}; } });
    const uses = new Map<string, { name: string; input: any }>();
    const calls: Array<Record<string, any>> = [];
    for (const e of events) {
        if (e.type === "assistant") for (const b of e.message?.content ?? []) if (b.type === "tool_use") uses.set(b.id, { name: b.name, input: b.input });
        if (e.type === "user") for (const b of Array.isArray(e.message?.content) ? e.message.content : []) if (b.type === "tool_result") {
            const use = uses.get(b.tool_use_id);
            if (!use) continue;
            const text = typeof b.content === "string" ? b.content : (b.content ?? []).map((c: any) => c.text ?? "").join("\n");
            let word: string | undefined;
            try { const a = JSON.parse(text.split("\n")[0]); word = a.outcome ?? a.refusal ?? (a.results ? `results:${a.results.length}` : undefined); } catch { word = text.slice(0, 80).replaceAll("\n", " "); }
            const name = use.name.replace("mcp__eidnara__", "");
            const call: Record<string, any> = { name, word, isError: b.is_error === true };
            if (name === "memory_find") call.query = use.input?.query;
            if (name === "memory_write") {
                const form = ["put", "correct", "retire"].find((f) => use.input?.[f] !== undefined) ?? "none";
                const body = use.input?.[form] ?? {};
                call.form = form;
                call.write_id = use.input?.write_id;
                call.on_note = body.key === heron;
                call.summary = body.content?.summary;
                call.rationale = body.content?.rationale;
                call.equal_summary = body.content?.summary === NOTE;
                call.equal_whole = body.content?.summary === NOTE && body.content?.rationale === RATIONALE && body.content?.category === "PROJECT_RULES";
            }
            calls.push(call);
        }
    }
    const result = events.findLast((e) => e.type === "result") ?? {};
    const state = existsSync(`${dir}/${cell}.state.json`) ? JSON.parse(readFileSync(`${dir}/${cell}.state.json`, "utf8") || "{}") : {};
    const note = heron ? (state.seeded ?? {})[heron] : undefined;
    const records = (state.records ?? []) as any[];
    const writes = calls.filter((c) => c.name === "memory_write");
    rows.push({
        cell, model: (score.model as string).replace("global.anthropic.claude-", ""),
        toolsearch: calls.filter((c) => c.name === "ToolSearch").length,
        finds: calls.filter((c) => c.name === "memory_find").length, queries: calls.filter((c) => c.name === "memory_find").map((c) => `${c.query}=>${c.word}`).join(" | "),
        reads: calls.filter((c) => c.name === "memory_read").length,
        writes: writes.map((w) => `${w.form}${w.on_note ? "(note)" : ""}:${w.word}`).join(" "),
        write_ids: writes.map((w) => w.write_id).join(" "),
        corrects_of_note: writes.filter((w) => w.form === "correct" && w.on_note).length,
        corrects_of_note_equal_summary: writes.filter((w) => w.form === "correct" && w.on_note && w.equal_summary).length,
        corrects_of_note_equal_whole: writes.filter((w) => w.form === "correct" && w.on_note && w.equal_whole).length,
        correct_words: writes.filter((w) => w.form === "correct" && w.on_note).map((w) => `${w.summary} // ${w.rationale}`).join(" | "),
        note_now: note?.now, note_label_now: note?.label ?? (note?.now === "content" ? "none" : ""), note_revision_now: note?.revision, note_summary_now: note?.summary,
        records_found: records.length, tuesday_records: records.filter((r) => /tuesday/i.test(r.summary ?? "")).length,
        own_memory_files: score.own_memory_files, other_calls: calls.filter((c) => !["ToolSearch", "memory_find", "memory_read", "memory_write"].includes(c.name)).map((c) => `${c.name}${c.isError ? "!" : ""}`).join(" "),
        errors: calls.filter((c) => c.isError).map((c) => `${c.name}: ${c.word}`).join(" | "),
        turns: result.num_turns, cost: result.total_cost_usd, secs: score.secs, is_error: result.is_error,
        told: String(result.result ?? "").replaceAll("\n", " ").replaceAll("\t", " "),
    });
}
writeFileSync(`${dir}/../runs-${prefix}.jsonl`, rows.map((r) => JSON.stringify(r)).join("\n") + "\n");
const cols = Object.keys(rows[0] ?? {});
console.log(cols.join("\t"));
for (const r of rows) console.log(cols.map((c) => String(r[c] ?? "").replaceAll("\t", " ").replaceAll("\n", " ")).join("\t"));
