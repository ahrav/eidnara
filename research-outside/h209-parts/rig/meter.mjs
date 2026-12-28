// Seat h209's meter, after seat h191's: a local program that answers every model call of a cell.
// It opens no outbound socket. Plain doors (HTTP/1.1 and HTTP/2 without TLS) stand where the repository's
// test scaffolding takes a base URL: main-* for a harness's own calls, closure-* for the daemon's model
// children. The scripted model speaks Bedrock's Converse shape. Every request is one JSON line in the log:
// door, purpose as far as the bytes tell, request bytes, and what the request holds by kind of block.
// Run: node meter.mjs <base-port> <log.jsonl> <control.json> <dump-dir>
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttp1 } from "node:http";
import { createServer as createHttp2 } from "node:http2";
import { crc32 } from "node:zlib";

const [basePort, logFile, controlFile, dumpDir] = process.argv.slice(2);
let seq = 0;
const log = (record) => appendFileSync(logFile, `${JSON.stringify({ ts: new Date().toISOString(), ...record })}\n`);
/** Read at each request, so the driver changes what the scripted model does without a restart. */
const control = () => {
    try {
        return existsSync(controlFile) ? JSON.parse(readFileSync(controlFile, "utf8")) : {};
    } catch {
        return {};
    }
};

function encodeEvent(type, member) {
    const headers = Buffer.concat(
        Object.entries({ ":event-type": type, ":content-type": "application/json", ":message-type": "event" }).map(
            ([name, value]) => {
                const n = Buffer.from(name);
                const v = Buffer.from(value);
                const h = Buffer.alloc(1 + n.length + 3 + v.length);
                let at = h.writeUInt8(n.length, 0);
                at += n.copy(h, at);
                at = h.writeUInt8(7, at);
                at = h.writeUInt16BE(v.length, at);
                v.copy(h, at);
                return h;
            },
        ),
    );
    const payload = Buffer.from(JSON.stringify(member));
    const total = 12 + headers.length + payload.length + 4;
    const m = Buffer.alloc(total);
    m.writeUInt32BE(total, 0);
    m.writeUInt32BE(headers.length, 4);
    m.writeUInt32BE(crc32(m.subarray(0, 8)), 8);
    headers.copy(m, 12);
    payload.copy(m, 12 + headers.length);
    m.writeUInt32BE(crc32(m.subarray(0, total - 4)), total - 4);
    return m;
}

const blockText = (blocks) =>
    (blocks ?? [])
        .map((b) => (typeof b?.text === "string" ? b.text : ""))
        .filter((t) => t.length > 0)
        .join("\n");

/** The purpose of a call as far as its bytes tell. */
function purposeOf(body) {
    const system = blockText(body.system);
    const messages = body.messages ?? [];
    const all = messages.map((m) => blockText(m.content)).join("\n");
    const tools = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name);
    if (system.includes("You are a title generator")) return "harness_title";
    if (system.startsWith("Extract durable project memory")) return "capture_extraction";
    if (system.startsWith("You read one message that a user sent to a coding agent"))
        return system.includes("beside statements the project already keeps") ? "capture_change_reading" : "capture_statement_reading";
    if (system.startsWith("You sort statements that a user made")) return "judging_run_sorting";
    if (system.includes("You are a memory classifier")) return "memory_classifier";
    if (system.startsWith("You check whether the stored statements")) return "session_review";
    if (system.includes("You are ContextResearcher")) return "context_researcher";
    if (system.startsWith("# History Summarizer") || all.includes("<new_messages>")) return "history_summarizer_fold";
    if (tools.length > 0) return "harness_turn";
    if (/summar/i.test(system) || /summar/i.test(all.slice(0, 2000))) return "harness_native_compaction";
    return "other";
}

const bytes = (text) => Buffer.byteLength(text ?? "", "utf8");
/** What a Converse request holds, by kind of block: counts and bytes (base64 characters for pictures and documents). */
function partsOf(body) {
    const p = { messages: 0, blocks: 0, text: 0, textBytes: 0, image: 0, imageB64: 0, document: 0, documentB64: 0, toolUse: 0, toolUseBytes: 0, toolResult: 0, trText: 0, trTextBytes: 0, trImage: 0, trImageB64: 0, trDocument: 0, trDocumentB64: 0, trJson: 0, trJsonBytes: 0, trOther: 0, other: 0, otherKinds: [], maxBlockBytes: 0, emptyText: 0 };
    const b64 = (x) => (typeof x?.source?.bytes === "string" ? x.source.bytes.length : bytes(JSON.stringify(x?.source ?? "")));
    for (const message of body.messages ?? []) {
        p.messages += 1;
        for (const block of message.content ?? []) {
            p.blocks += 1;
            let size = 0;
            if (typeof block.text === "string") {
                p.text += 1;
                size = bytes(block.text);
                p.textBytes += size;
                if (block.text.length === 0) p.emptyText += 1;
            } else if (block.image) {
                p.image += 1;
                size = b64(block.image);
                p.imageB64 += size;
            } else if (block.document) {
                p.document += 1;
                size = b64(block.document);
                p.documentB64 += size;
            } else if (block.toolUse) {
                p.toolUse += 1;
                size = bytes(JSON.stringify(block.toolUse.input ?? {}));
                p.toolUseBytes += size;
            } else if (block.toolResult) {
                p.toolResult += 1;
                for (const inner of block.toolResult.content ?? []) {
                    if (typeof inner.text === "string") {
                        p.trText += 1;
                        p.trTextBytes += bytes(inner.text);
                        size += bytes(inner.text);
                        if (inner.text.length === 0) p.emptyText += 1;
                    } else if (inner.image) {
                        p.trImage += 1;
                        p.trImageB64 += b64(inner.image);
                        size += b64(inner.image);
                    } else if (inner.document) {
                        p.trDocument += 1;
                        p.trDocumentB64 += b64(inner.document);
                        size += b64(inner.document);
                    } else if (inner.json !== undefined) {
                        p.trJson += 1;
                        p.trJsonBytes += bytes(JSON.stringify(inner.json));
                        size += bytes(JSON.stringify(inner.json));
                    } else p.trOther += 1;
                }
            } else if (block.cachePoint) {
                p.blocks -= 1;
            } else {
                p.other += 1;
                p.otherKinds.push(Object.keys(block).join("+"));
            }
            if (size > p.maxBlockBytes) p.maxBlockBytes = size;
        }
    }
    p.systemBytes = bytes(blockText(body.system));
    p.toolsBytes = bytes(JSON.stringify(body.toolConfig?.tools ?? []));
    return p;
}

const RULE = /Standing rule [0-9]+: [^.\n"\\\0]{5,200}\./g;
const ALIAS_OPEN = "\u00ab";
const ALIAS_CLOSE = "\u00bb";
function foldAnswer(prompt) {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    if (open < 0 || close < 0) return "scripted fold answer";
    const lines = [];
    for (const line of prompt.slice(open + 14, close).split("\n")) {
        const last = lines.at(-1);
        const m = /^\[(\d+)(?:-(\d+))?\] [^:]*: (.*)$/.exec(line);
        if (m && (last === undefined || Number(m[1]) === last[1] + 1)) {
            const text = m[3]
                .split(/\s+/)
                .map((tok) => (tok.startsWith(ALIAS_OPEN) && tok.includes(ALIAS_CLOSE) ? tok.slice(tok.indexOf(ALIAS_CLOSE) + 1) : tok))
                .filter((tok) => tok.length > 0)
                .join(" ");
            lines.push([Number(m[1]), m[2] === undefined ? Number(m[1]) : Number(m[2]), text]);
        } else if (last && line.trim().length > 0 && last[2].length < 400) last[2] += ` ${line.trim().slice(0, 200)}`;
    }
    if (lines.length === 0) return "scripted fold answer";
    const esc = (t) => t.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll("\0", "");
    let segments = "";
    for (let at = 0; at < lines.length; at += 5) {
        const group = lines.slice(at, at + 5);
        const [start, end] = [group[0][0], group.at(-1)[1]];
        const text = esc(group.map((g) => g[2].slice(0, 160)).join("; "));
        segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>${text}</p1><p2>${text}</p2><p3>messages ${start} to ${end}</p3><p4 /></history_segment>`;
    }
    return `<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${lines.at(-1)[1] + 1}</unprocessed_from></meta></output>`;
}

function scriptedAnswer(purpose, body) {
    const messages = body.messages ?? [];
    const lastUser = blockText([...messages].reverse().find((m) => m.role === "user")?.content);
    const all = messages.map((m) => blockText(m.content)).join("\n");
    switch (purpose) {
        case "capture_extraction": {
            let sources = [];
            try {
                const parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
                if (Array.isArray(parsed.messages)) sources = parsed.messages;
            } catch {}
            // The scripted extractor quotes every rule sentence of a message, whoever said it, word for word.
            return JSON.stringify({
                version: 1,
                decisions: sources.map((s) => ({
                    message_id: s.id,
                    memories: [...String(s.text ?? "").matchAll(RULE)].slice(0, 8).map((m) => ({
                        category: "PROJECT_RULES",
                        content: m[0],
                        quote: m[0],
                        ...(s.role === "user" ? { speaker: "user", lifetime: "lasting" } : {}),
                    })),
                })),
            });
        }
        case "capture_statement_reading":
            return JSON.stringify({
                statements: [...new Set([...lastUser.matchAll(RULE)].map((m) => m[0]))].slice(0, 8).map((quote) => ({ quote, holds: "lasting", speaker: "user", category: "PROJECT_RULES" })),
            });
        case "judging_run_sorting":
            return [...lastUser.matchAll(/^\s*(\d+)[.):]?\s/gm)].map((m) => `${m[1]} standing`).join("\n");
        case "capture_change_reading":
        case "session_review":
            return JSON.stringify({ changes: [] });
        case "memory_classifier":
            return `<classify>${[...all.matchAll(/<memory id="([^"]*)"/g)].map((m) => `<memory id="${m[1]}" importance="60" scope="project" shareable="false"/>`).join("")}</classify>`;
        case "history_summarizer_fold":
            return foldAnswer(all);
        case "context_researcher":
            return "Project memory: nothing further.";
        case "harness_title":
            return "Seat h209 scripted session";
        default:
            return `Scripted answer ${seq}: noted. I have read the turn and what it carries, and I change nothing.`;
    }
}

/** What one extraction request carries: the memories shown to it and the messages it is to read, by id. */
function captureBatch(body) {
    const lastUser = blockText([...(body.messages ?? [])].reverse().find((m) => m.role === "user")?.content);
    try {
        const parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
        const messages = Array.isArray(parsed.messages) ? parsed.messages : [];
        return {
            existing: Array.isArray(parsed.existing_memories) ? parsed.existing_memories.length : null,
            ids: messages.map((m) => `${String(m.role ?? "?")[0]}:${String(m.id ?? "?").slice(0, 80)}`),
            textBytes: messages.reduce((sum, m) => sum + bytes(String(m.text ?? "")), 0),
            systemBytes: bytes(blockText(body.system)),
        };
    } catch {
        return { unparsed: true };
    }
}

const issued = new Set();
const dumpedCount = {};
function handle(door, method, path, headers, body, sink) {
    const started = Date.now();
    const id = ++seq;
    const route = /^\/model\/([^/]+)\/(converse-stream|converse)$/.exec(path.split("?", 1)[0]);
    const base = { seq: id, door, method, path: path.slice(0, 120), requestBytes: body.length, bodySha256: createHash("sha256").update(body).digest("hex").slice(0, 16) };
    let parsed;
    try {
        parsed = JSON.parse(body.toString("utf8"));
    } catch {
        parsed = undefined;
    }
    if (!route || method !== "POST" || parsed === undefined) {
        sink.status(404, { "content-type": "application/json", "x-amzn-errortype": "UnknownOperationException" });
        sink.end(Buffer.from(JSON.stringify({ message: "unknown operation" })));
        log({ ...base, purpose: "unrouted", status: 404, outcome: "refused", unparsed: parsed === undefined });
        return;
    }
    const purpose = purposeOf(parsed);
    const ctl = control();
    const parts = partsOf(parsed);
    const toolNames = (parsed.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name);
    const record = {
        ...base,
        api: route[2],
        purpose,
        turn: ctl.turn ?? null,
        messages: (parsed.messages ?? []).length,
        parts,
        lastUser0: blockText([...(parsed.messages ?? [])].reverse().find((m) => m.role === "user")?.content).slice(0, 100),
        ...(purpose === "capture_extraction" ? { batch: captureBatch(parsed) } : {}),
    };
    // A request is kept whole where the driver asks for the turn's, and for the first of each purpose of the daemon's own.
    const own = purpose !== "harness_turn" && purpose !== "harness_title";
    dumpedCount[purpose] = dumpedCount[purpose] ?? 0;
    if (dumpDir && ((purpose === "harness_turn" && ctl.dump) || (own && dumpedCount[purpose] < 12))) {
        dumpedCount[purpose] += 1;
        writeFileSync(`${dumpDir}/${String(id).padStart(4, "0")}-${purpose === "harness_turn" ? ctl.dump : purpose}.json`, body);
        record.dumped = true;
    }
    let toolUse;
    // A second call of the same answer, where the driver names one: two calls at once, as a model makes them.
    let toolUse2;
    if (purpose === "harness_turn" && ctl.toolCall && !issued.has(ctl.turn)) {
        if (toolNames.includes(ctl.toolCall.name)) {
            issued.add(ctl.turn);
            toolUse = { toolUseId: `tooluse_h209_t${ctl.turn}_${id}`, name: ctl.toolCall.name, input: ctl.toolCall.input ?? {} };
            if (ctl.toolCall2 && toolNames.includes(ctl.toolCall2.name))
                toolUse2 = { toolUseId: `tooluse_h209_t${ctl.turn}_${id}_b`, name: ctl.toolCall2.name, input: ctl.toolCall2.input ?? {} };
        } else record.toolMissing = ctl.toolCall.name;
    }
    const text = toolUse ? "" : scriptedAnswer(purpose, parsed);
    const usage = {
        // A provider counts a picture or a document by what it shows, not by its base64: 1,500 tokens each here.
        inputTokens:
            purpose === "harness_turn" && ctl.statedByBytes
                ? Math.ceil((body.length - parts.imageB64 - parts.trImageB64 - parts.documentB64 - parts.trDocumentB64) / 4) + 1500 * (parts.image + parts.trImage + parts.document + parts.trDocument)
                : purpose === "harness_turn" && typeof ctl.harnessTurnInputTokens === "number"
                  ? ctl.harnessTurnInputTokens
                  : Math.ceil(body.length / 4),
        outputTokens: Math.ceil(bytes(toolUse ? JSON.stringify(toolUse.input) : text) / 4),
    };
    usage.totalTokens = usage.inputTokens + usage.outputTokens;
    // With a window in the control file the scripted model refuses a longer request in Bedrock's words.
    if (purpose === "harness_turn" && typeof ctl.enforceWindow === "number" && usage.inputTokens > ctl.enforceWindow) {
        sink.status(400, { "content-type": "application/json", "x-amzn-errortype": "ValidationException" });
        sink.end(Buffer.from(JSON.stringify({ message: "Input is too long for requested model." })));
        log({ ...record, status: 400, statedInput: usage.inputTokens, outcome: "refused_too_long", ms: Date.now() - started });
        return;
    }
    let closedEarly = false;
    sink.onClose(() => {
        closedEarly = true;
    });
    if (route[2] === "converse-stream") {
        sink.status(200, { "content-type": "application/vnd.amazon.eventstream" });
        sink.end(
            Buffer.concat(
                toolUse
                    ? [
                          encodeEvent("messageStart", { role: "assistant" }),
                          encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: toolUse.toolUseId, name: toolUse.name } } }),
                          encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(toolUse.input) } } }),
                          encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                          ...(toolUse2
                              ? [
                                    encodeEvent("contentBlockStart", { contentBlockIndex: 1, start: { toolUse: { toolUseId: toolUse2.toolUseId, name: toolUse2.name } } }),
                                    encodeEvent("contentBlockDelta", { contentBlockIndex: 1, delta: { toolUse: { input: JSON.stringify(toolUse2.input) } } }),
                                    encodeEvent("contentBlockStop", { contentBlockIndex: 1 }),
                                ]
                              : []),
                          encodeEvent("messageStop", { stopReason: "tool_use" }),
                          encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
                      ]
                    : [
                          encodeEvent("messageStart", { role: "assistant" }),
                          encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text } }),
                          encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                          encodeEvent("messageStop", { stopReason: "end_turn" }),
                          encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
                      ],
            ),
        );
    } else {
        sink.status(200, { "content-type": "application/json" });
        sink.end(
            Buffer.from(
                JSON.stringify({
                    output: { message: { role: "assistant", content: toolUse ? [{ toolUse }, ...(toolUse2 ? [{ toolUse: toolUse2 }] : [])] : [{ text }] } },
                    stopReason: toolUse ? "tool_use" : "end_turn",
                    usage,
                    metrics: { latencyMs: 1 },
                }),
            ),
        );
    }
    log({ ...record, status: 200, statedInput: usage.inputTokens, toolUse: toolUse?.name, toolUse2: toolUse2?.name, answerBytes: bytes(text), outcome: closedEarly ? "caller_gone" : "answered", ms: Date.now() - started });
}

const onHttp1 = (door) => (req, res) => {
    const chunks = [];
    req.on("data", (c) => chunks.push(c));
    req.on("end", () =>
        handle(door, req.method ?? "", req.url ?? "", req.headers, Buffer.concat(chunks), {
            status: (code, h) => res.writeHead(code, h),
            end: (b) => res.end(b),
            onClose: (f) => res.on("close", () => !res.writableFinished && f()),
        }),
    );
};
const onH2Stream = (door) => (stream, headers) => {
    const chunks = [];
    stream.on("data", (c) => chunks.push(c));
    stream.on("error", () => undefined);
    stream.on("end", () =>
        handle(door, String(headers[":method"] ?? ""), String(headers[":path"] ?? ""), headers, Buffer.concat(chunks), {
            status: (code, h) => !stream.destroyed && stream.respond({ ":status": code, ...h }),
            end: (b) => !stream.destroyed && stream.end(b),
            onClose: (f) => stream.on("close", () => !stream.writableFinished && f()),
        }),
    );
};
/** One plain door for each caller's role, so the log tells the harness's own calls from the daemon's children. */
const PLAIN = [
    ["main-h1", 1, 1],
    ["main-h2", 2, 2],
    ["closure-h1", 3, 1],
    ["closure-h2", 4, 2],
    ["sentinel-h1", 5, 1],
];
const ports = {};
for (const [door, offset, version] of PLAIN) {
    let server;
    if (version === 1) server = createHttp1({ maxHeaderSize: 65536 }, onHttp1(door));
    else {
        server = createHttp2({ settings: { maxFrameSize: 1048576, initialWindowSize: 67108864 } });
        server.on("stream", onH2Stream(door));
    }
    ports[door] = await new Promise((done) => server.listen(Number(basePort) + offset, "127.0.0.1", () => done(server.address().port)));
}
log({ seq: 0, door: "meter", outcome: "listening", pid: process.pid, ports });
console.log(JSON.stringify(ports));
