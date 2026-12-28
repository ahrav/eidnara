// Seat h209: reads the run directories of cells and writes one record a cell (cells.json), the fields of the table.
//   bun collect.ts <runs-dir> <out.json>
import { Database } from "bun:sqlite";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Tokenizer from "../../../node_modules/ai-tokenizer/dist/index.js";
import * as claudeEncoding from "../../../node_modules/ai-tokenizer/dist/encoding/claude.js";

const [runs, outFile] = process.argv.slice(2);
if (!runs || !outFile) throw new Error("usage: bun collect.ts <runs-dir> <out.json>");
const tokenizer = new Tokenizer({ ...claudeEncoding, stringEncoder: Object.assign(Object.create(null) as Record<string, number>, claudeEncoding.stringEncoder) });
const tok = (text: string): number => (text.length === 0 ? 0 : tokenizer.encode(text, "all").length);
type Json = Record<string, any>;
const readJson = (path: string): any => {
    try {
        return JSON.parse(readFileSync(path, "utf8"));
    } catch {
        return undefined;
    }
};
const lines = (path: string): Json[] => {
    try {
        return readFileSync(path, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
    } catch {
        return [];
    }
};
/** What a request holds beside plain typed text: pictures, documents and tool results, in bytes of the body. */
const partBytes = (p: Json | undefined) => (p ? p.imageB64 + p.documentB64 + p.trTextBytes + p.trImageB64 + p.trDocumentB64 + p.trJsonBytes : null);
const query = (db: Database, sql: string): any[] => {
    try {
        return db.query(sql).all();
    } catch (error) {
        return [{ error: String(error).slice(0, 120) }];
    }
};
/** The tokens of every text of a kept request's messages (typed text and tool results), and the pictures beside. */
function requestTokens(path: string) {
    const body = readJson(path);
    if (!body) return undefined;
    let text = "";
    let pictures = 0;
    let documents = 0;
    for (const m of body.messages ?? [])
        for (const b of m.content ?? []) {
            if (typeof b.text === "string") text += `${b.text}\n`;
            if (b.image) pictures += 1;
            if (b.document) documents += 1;
            for (const inner of b.toolResult?.content ?? []) {
                if (typeof inner.text === "string") text += `${inner.text}\n`;
                if (inner.image) pictures += 1;
                if (inner.document) documents += 1;
            }
        }
    return { textTokens: text.length > 1_500_000 ? null : tok(text), textBytes: Buffer.byteLength(text), pictures, documents };
}

const cells: Json[] = [];
for (const name of readdirSync(runs).sort()) {
    const dir = join(runs, name);
    const m = /^(pi|opencode)-([a-z0-9]+)-(none|on|src)$/.exec(name);
    if (!m) continue;
    const [, harness, kind, arm] = m;
    const meter = lines(join(dir, "meter.jsonl"));
    const turns: Json[] = readJson(join(dir, "turns.json")) ?? [];
    const done = existsSync(join(dir, "driver.log")) && /done$/m.test(readFileSync(join(dir, "driver.log"), "utf8"));
    const main = meter.filter((r) => r.purpose === "harness_turn");
    const lastOf = (turn: number) => main.filter((r) => r.turn === turn).at(-1);
    const at = (turn: number) => {
        const r = lastOf(turn);
        return r ? { requestBytes: r.requestBytes, part: partBytes(r.parts), text: r.parts.textBytes, blocks: r.parts.blocks, messages: r.messages, image: r.parts.image + r.parts.trImage, document: r.parts.document + r.parts.trDocument, toolResult: r.parts.toolResult, emptyText: r.parts.emptyText, other: r.parts.otherKinds } : null;
    };
    const folds = meter.filter((r) => r.purpose === "history_summarizer_fold");
    const captures = meter.filter((r) => r.purpose === "capture_extraction");
    const purposes: Record<string, number> = {};
    for (const r of meter) if (r.purpose) purposes[r.purpose] = (purposes[r.purpose] ?? 0) + 1;
    const dumps = existsSync(join(dir, "dumps")) ? readdirSync(join(dir, "dumps")).sort() : [];
    const dumpOf = (label: string) => dumps.filter((d) => d.endsWith(`-${label}.json`)).at(-1);
    const t04 = dumpOf("t04");
    const t20 = dumpOf("t20");
    // What the search of turn 18 answered: the last tool result of the turn's second request.
    let search: string | undefined;
    const t18 = dumpOf("t18");
    if (t18) {
        const body = readJson(join(dir, "dumps", t18));
        const results = (body?.messages ?? []).flatMap((msg: Json) => (msg.content ?? []).filter((b: Json) => b.toolResult).map((b: Json) => (b.toolResult.content ?? []).map((c: Json) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")));
        search = results.at(-1);
    }
    // What the summarizer was shown: the lines of its prompt that render the part.
    const foldShown: string[] = [];
    let foldPromptBytes = 0;
    for (const d of dumps.filter((x) => x.endsWith("-history_summarizer_fold.json"))) {
        const body = readJson(join(dir, "dumps", d));
        const text = (body?.messages ?? []).map((msg: Json) => (msg.content ?? []).map((b: Json) => b.text ?? "").join("\n")).join("\n");
        foldPromptBytes += Buffer.byteLength(text);
        for (const line of text.split("\n")) if (/\[media:|zq[a-z]*marker|zqsurrogate|zqlatin|h209_|read\b.*h209|\[tool|tool_result|Turn four/.test(line)) foldShown.push(line.slice(0, 260));
    }
    const record: Json = {
        cell: name, harness, kind, arm, done,
        errors: turns.filter((t) => t.error).map((t) => `t${t.turn}: ${String(t.error).slice(0, 240)}`),
        ms: { t4: turns.find((t) => t.turn === 4)?.ms, t5: turns.find((t) => t.turn === 5)?.ms, t3: turns.find((t) => t.turn === 3)?.ms, t15: turns.find((t) => t.turn === 15)?.ms, total: turns.reduce((s, t) => s + (t.ms ?? 0), 0) },
        dataRootT4: turns.find((t) => t.turn === 4)?.dataRootBytesAfter !== undefined ? (turns.find((t) => t.turn === 4)?.dataRootBytesAfter ?? 0) - (turns.find((t) => t.turn === 4)?.dataRootBytesBefore ?? 0) : null,
        req: { t4: at(4), t5: at(5), t13: at(13), t16: at(16), t20: at(20) },
        t4Requests: main.filter((r) => r.turn === 4).map((r) => ({ bytes: r.requestBytes, toolUse: r.toolUse, toolMissing: r.toolMissing })),
        tokens: { t04: t04 ? requestTokens(join(dir, "dumps", t04)) : undefined, t20: t20 ? requestTokens(join(dir, "dumps", t20)) : undefined },
        folds: { count: folds.length, turns: folds.map((f) => f.turn), bytes: folds.map((f) => f.requestBytes), promptBytes: foldPromptBytes, shown: foldShown.slice(0, 12) },
        capture: { calls: captures.length, requestBytes: captures.reduce((s, r) => s + r.requestBytes, 0), batchTextBytes: captures.reduce((s, r) => s + (r.batch?.textBytes ?? 0), 0), maxBatchText: Math.max(0, ...captures.map((r) => r.batch?.textBytes ?? 0)), statedTokens: captures.reduce((s, r) => s + (r.statedInput ?? 0), 0) },
        purposes,
        search: search?.slice(0, 700),
    };
    cells.push(record);
    // The stores, as the cell left them.
    const context = join(dir, "data-root", "eidnara", "context");
    if (existsSync(join(context, "store.db"))) {
        const files: Array<{ file: string; bytes: number }> = readJson(join(dir, "store-files.json")) ?? [];
        const group = (pattern: RegExp) => files.filter((f) => pattern.test(f.file)).reduce((s, f) => s + f.bytes, 0);
        record.store = {
            total: files.reduce((s, f) => s + f.bytes, 0),
            storeDb: group(/context\/store\.db/), kernel: group(/kernel\/kernel\.sqlite/), artifacts: group(/artifacts\/objects/), artifactFiles: files.filter((f) => /artifacts\/objects/.test(f.file)).length,
            maxArtifact: Math.max(0, ...files.filter((f) => /artifacts\/objects/.test(f.file)).map((f) => f.bytes)), log: group(/direct-host\.log/),
        };
        try {
            const kernel = new Database(join(context, "kernel", "kernel.sqlite"), { readonly: true });
            record.evidence = query(kernel, "select media_type, retention_class, retain_until is not null as has_deadline, provider_egress_class, sensitivity_class, count(*) as n, sum(byte_length) as bytes, max(byte_length) as max from evidence_meta group by 1,2,3,4,5");
            record.memories = query(kernel, "select decision_kind as kind, length(decision_payload) as bytes, substr(json_extract(cast(decision_payload as text),'$.summary'),1,300) as summary from decisions where decision_kind not like 'adr_%' order by created_commit_seq");
            record.kernelTables = query(kernel, "select name, sum(pgsize) as bytes from dbstat group by name order by 2 desc limit 5");
            kernel.close();
            const store = new Database(join(context, "store.db"), { readonly: true });
            record.storeTables = query(store, "select name, sum(pgsize) as bytes from dbstat group by name order by 2 desc limit 6");
            record.captureJobs = query(store, "select count(*) as n, sum(commit_seq is not null) as committed, sum(abandoned_at_ms is not null) as abandoned, sum(length(text)) as textLeft, max(attempts) as maxAttempts, group_concat(distinct substr(last_error,1,120)) as errors from memory_capture_jobs")[0];
            record.scans = query(store, "select (select count(*) from field_scans) as fieldScans, (select count(*) from scan_detections) as detections")[0];
            store.close();
        } catch (error) {
            record.storeError = String(error).slice(0, 200);
        }
        const sc = readJson(join(dir, "source-capture.json")) ?? {};
        record.sourceCapture = Object.fromEntries(Object.entries(sc).filter(([, v]) => v !== 0));
        record.captureStatus = readJson(join(dir, "capture-status.json"));
        const status = readJson(join(dir, "session-status.json")) ?? {};
        record.firings = (status.history_summarizer?.recent_firings ?? []).map((f: Json) => ({ reason: f.trigger_reason, input: f.usage?.input_tokens, pct: f.usage?.usage_percentage, outcome: f.outcome?.kind }));
        record.segments = { count: status.history_segment_count, tokens: status.history_segment_tokens };
    }
}
writeFileSync(outFile, JSON.stringify(cells, null, 1));
console.log(`${cells.length} cells -> ${outFile}`);
