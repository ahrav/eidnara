// Seat h191's meter: a local program that stands in the way of every model call of a run.
// It opens no outbound socket. Doors:
//   proxy door     CONNECT host:443 of an answered host is ended here over TLS (own CA) and answered
//                  by the scripted model below; every other host and every plain proxy request is
//                  refused with 403 and logged.
//   plain doors    HTTP/1.1 and HTTP/2 without TLS, for the places where the repository's test
//                  scaffolding takes a base URL for the daemon's model children.
// Every request is one JSON line in the log: door, host, path, model, purpose as far as the bytes
// tell, request bytes and their SHA-256 (a resend shows as a second line of one hash), the usage
// the scripted answer states, and whether the caller was still there when the answer ended.
// Run: node meter.mjs <proxy-port> <dir with leaf.pem leaf.key> <log.jsonl> <control.json>
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttp1 } from "node:http";
import { createSecureServer, createServer as createHttp2 } from "node:http2";
import { connect, createServer as createTcp } from "node:net";
import { crc32 } from "node:zlib";

const [proxyPort, certDir, logFile, controlFile] = process.argv.slice(2);
const ANSWERED = /^bedrock-runtime(-fips)?\.[a-z0-9-]+\.amazonaws\.com$/;
let seq = 0;
const log = (record) => appendFileSync(logFile, `${JSON.stringify({ ts: new Date().toISOString(), ...record })}\n`);
/** Read at each request, so a run can change what the scripted model does without a restart. */
const control = (door) => {
    // The door behind the comparison's gateways has a file of its own, so two runs do not move each other's model.
    const file = door.startsWith("provider") ? `${controlFile}.provider` : controlFile;
    try {
        return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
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
        return system.includes("beside statements the project already keeps")
            ? "capture_change_reading"
            : "capture_statement_reading";
    if (system.startsWith("You sort statements that a user made")) return "judging_run_sorting";
    if (system.includes("You are a memory classifier")) return "memory_classifier";
    if (system.startsWith("You check whether the stored statements")) return "session_review";
    if (system.includes("You are ContextResearcher")) return "context_researcher";
    if (system.startsWith("# History Summarizer") || all.includes("<new_messages>")) return "history_summarizer_fold";
    if (tools.length > 0) return "harness_turn";
    if (/summar/i.test(system) || /summar/i.test(all.slice(0, 2000))) return "harness_native_compaction";
    return "other";
}

const RULE = /Standing rule [0-9]+: [A-Za-z0-9 ,'-]+\./g;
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
        } else if (last && line.trim().length > 0) last[2] += ` ${line.trim()}`;
    }
    if (lines.length === 0) return "scripted fold answer";
    const esc = (t) => t.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    let segments = "";
    for (let at = 0; at < lines.length; at += 5) {
        const group = lines.slice(at, at + 5);
        const [start, end] = [group[0][0], group.at(-1)[1]];
        const text = esc(group.map((g) => g[2].slice(0, 160)).join("; "));
        segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>${text}</p1><p2>${text}</p2><p3>messages ${start} to ${end}</p3><p4 /></history_segment>`;
    }
    return `<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${lines.at(-1)[1] + 1}</unprocessed_from></meta></output>`;
}
/** The prefixes a request marks for the provider's cache, in Bedrock's order: tools, system, messages. */
function cachePrefixes(body) {
    const prefixes = [];
    let all = "";
    const walk = (blocks) => {
        for (const block of blocks ?? []) {
            if (block?.cachePoint) prefixes.push(all);
            else all += JSON.stringify(block);
        }
    };
    walk(body.toolConfig?.tools);
    walk(body.system);
    for (const message of body.messages ?? []) {
        all += message.role;
        walk(message.content);
    }
    return { prefixes, all };
}
const cacheStore = new Map();
/**
 * What a provider with a prompt cache would state of `total` input tokens: the longest marked prefix it still
 * holds is read, the rest up to the last mark is written, and what stands behind the last mark is plain input.
 * `rule` is { lifetimeMs, minTokens }; a prefix under the minimum is not cached. `scope` keeps runs apart.
 */
function cacheSplit(body, total, rule, scope) {
    const { prefixes, all } = cachePrefixes(body);
    const scale = total / Math.max(1, Buffer.byteLength(all));
    const tokens = (prefix) => Math.floor(Buffer.byteLength(prefix) * scale);
    const key = (prefix) => `${scope}:${createHash("sha256").update(prefix).digest("hex")}`;
    const min = rule.minTokens ?? 1024;
    const now = Date.now();
    let read = 0;
    for (const prefix of prefixes) {
        if (tokens(prefix) >= min && (cacheStore.get(key(prefix)) ?? 0) > now) read = tokens(prefix);
    }
    const last = prefixes.length > 0 ? tokens(prefixes.at(-1)) : 0;
    const write = last >= min ? Math.max(0, last - read) : 0;
    for (const prefix of prefixes) {
        if (tokens(prefix) >= min) cacheStore.set(key(prefix), now + (rule.lifetimeMs ?? 300_000));
    }
    return { read, write, input: total - read - write };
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
            return JSON.stringify({
                version: 1,
                decisions: sources.map((s) => ({
                    message_id: s.id,
                    memories:
                        s.role === "user"
                            ? [...String(s.text ?? "").matchAll(RULE)].map((m) => ({
                                  category: "PROJECT_RULES",
                                  content: m[0],
                                  quote: m[0],
                                  speaker: "user",
                              }))
                            : [],
                })),
            });
        }
        case "capture_statement_reading":
            return JSON.stringify({
                statements: [...new Set([...lastUser.matchAll(RULE)].map((m) => m[0]))].map((quote) => ({
                    quote,
                    holds: "lasting",
                    speaker: "user",
                    category: "PROJECT_RULES",
                })),
            });
        case "judging_run_sorting":
            // One line a numbered statement: its number, a space, and the kind.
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
            return "Seat h191 scripted session";
        default:
            return `Scripted answer ${seq}: noted.`;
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
            ids: messages.map((m) => `${String(m.role ?? "?")[0]}:${String(m.id ?? "?")}`),
            textBytes: messages.reduce((sum, m) => sum + Buffer.byteLength(String(m.text ?? "")), 0),
            systemBytes: Buffer.byteLength(blockText(body.system)),
        };
    } catch {
        return { unparsed: true };
    }
}

function handle(door, method, path, headers, body, sink) {
    const started = Date.now();
    const id = ++seq;
    const host = headers.host ?? headers[":authority"] ?? "";
    const route = /^\/model\/([^/]+)\/(converse-stream|converse)$/.exec(path.split("?", 1)[0]);
    const base = {
        seq: id,
        door,
        host,
        method,
        path: path.slice(0, 160),
        userAgent: (headers["user-agent"] ?? "").slice(0, 80),
        requestBytes: body.length,
        // How many cache points the request marks for the provider (Bedrock's `cachePoint` blocks).
        cachePoints: body.toString("utf8").split('"cachePoint"').length - 1,
        bodySha256: createHash("sha256").update(body).digest("hex").slice(0, 16),
    };
    let parsed;
    try {
        parsed = JSON.parse(body.toString("utf8"));
    } catch {
        parsed = undefined;
    }
    if (!route || method !== "POST" || parsed === undefined) {
        sink.status(404, { "content-type": "application/json", "x-amzn-errortype": "UnknownOperationException" });
        sink.end(Buffer.from(JSON.stringify({ message: "unknown operation" })));
        log({ ...base, purpose: "unrouted", status: 404, inputTokens: null, outputTokens: null, outcome: "refused", ms: 0 });
        return;
    }
    const purpose = purposeOf(parsed);
    const ctl = control(door);
    const failRule = ctl.fail?.[purpose];
    const seenKey = `${purpose}`;
    served[seenKey] = (served[seenKey] ?? 0) + 1;
    const record = {
        ...base,
        model: decodeURIComponent(route[1]),
        api: route[2],
        purpose,
        nthOfPurpose: served[seenKey],
        system0: blockText(parsed.system).slice(0, 60),
        lastUser0: blockText([...(parsed.messages ?? [])].reverse().find((m) => m.role === "user")?.content).slice(0, 80),
        messages: (parsed.messages ?? []).length,
        ...(purpose === "capture_extraction" ? { batch: captureBatch(parsed) } : {}),
    };
    if (failRule && (failed[seenKey] ?? 0) < (failRule.times ?? 1)) {
        failed[seenKey] = (failed[seenKey] ?? 0) + 1;
        const status = failRule.status ?? 429;
        sink.status(status, { "content-type": "application/json", "x-amzn-errortype": failRule.type ?? "ThrottlingException" });
        sink.end(Buffer.from(JSON.stringify({ message: failRule.message ?? "Too many requests, please wait before trying again." })));
        log({ ...record, status, inputTokens: 0, outputTokens: 0, outcome: "scripted_failure", ms: Date.now() - started });
        return;
    }
    // With METER_DUMP_DIR set, the first request of each door and purpose is kept whole, to read its shape.
    const dumpKey = `${door}.${purpose}`;
    if (process.env.METER_DUMP_DIR && !dumped.has(dumpKey)) {
        dumped.add(dumpKey);
        writeFileSync(`${process.env.METER_DUMP_DIR}/${dumpKey}.json`, body);
    }
    const text = scriptedAnswer(purpose, parsed);
    const usage = {
        inputTokens: purpose === "harness_turn" && typeof ctl.harnessTurnInputTokens === "number" ? ctl.harnessTurnInputTokens : Math.ceil(body.length / 4),
        outputTokens: Math.ceil(Buffer.byteLength(text) / 4),
    };
    // With a cache rule the answer states the split a provider with a prompt cache would state.
    const split = ctl.cache ? cacheSplit(parsed, usage.inputTokens, ctl.cache, ctl.run ?? "") : null;
    if (split) {
        usage.inputTokens = split.input;
        usage.cacheReadInputTokens = split.read;
        usage.cacheWriteInputTokens = split.write;
    }
    usage.totalTokens = usage.inputTokens + (split ? split.read + split.write : 0) + usage.outputTokens;
    const cached = split ? { cacheRead: split.read, cacheWrite: split.write } : {};
    const statesUsage = !(ctl.omitUsage ?? []).includes(purpose);
    // A hold is a number of milliseconds, or { ms, times } where the first calls alone of the purpose are held.
    const holdRule = ctl.hold?.[purpose];
    const holdLimited = typeof holdRule === "object" && holdRule !== null;
    const holdNow = holdLimited ? (held[seenKey] ?? 0) < (holdRule.times ?? 1) : true;
    if (holdLimited && holdNow) held[seenKey] = (held[seenKey] ?? 0) + 1;
    const holdMs = holdNow ? (holdLimited ? holdRule.ms : (holdRule ?? 0)) : 0;
    const stallMs = route[2] === "converse-stream" ? (ctl.stallMidStream?.[purpose] ?? 0) : 0;
    if (stallMs > 0) {
        let gone = false;
        sink.onClose(() => {
            gone = true;
        });
        sink.status(200, { "content-type": "application/vnd.amazon.eventstream" });
        sink.write(
            Buffer.concat([
                encodeEvent("messageStart", { role: "assistant" }),
                encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: text.slice(0, Math.ceil(text.length / 2)) } }),
            ]),
        );
        setTimeout(() => {
            const outcome = gone ? "caller_gone_mid_stream" : "answered_after_stall";
            if (!gone)
                sink.end(
                    Buffer.concat([
                        encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: text.slice(Math.ceil(text.length / 2)) } }),
                        encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                        encodeEvent("messageStop", { stopReason: "end_turn" }),
                        encodeEvent("metadata", { usage, metrics: { latencyMs: stallMs } }),
                    ]),
                );
            log({ ...record, status: 200, inputTokens: usage.inputTokens, outputTokens: usage.outputTokens, ...cached, statesUsage: !gone, stalledMs: stallMs, outcome, ms: Date.now() - started });
        }, stallMs);
        return;
    }
    let closedEarly = false;
    sink.onClose(() => {
        closedEarly = true;
    });
    const finish = () => {
        if (closedEarly) {
            log({ ...record, status: 200, inputTokens: usage.inputTokens, outputTokens: usage.outputTokens, ...cached, statesUsage, heldMs: holdMs, outcome: "caller_gone_before_answer", ms: Date.now() - started });
            return;
        }
        if (route[2] === "converse-stream") {
            sink.status(200, { "content-type": "application/vnd.amazon.eventstream" });
            sink.end(
                Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text } }),
                    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                    encodeEvent("messageStop", { stopReason: "end_turn" }),
                    encodeEvent("metadata", statesUsage ? { usage, metrics: { latencyMs: 1 } } : { metrics: { latencyMs: 1 } }),
                ]),
            );
        } else {
            sink.status(200, { "content-type": "application/json" });
            sink.end(
                Buffer.from(
                    JSON.stringify({
                        output: { message: { role: "assistant", content: [{ text }] } },
                        stopReason: "end_turn",
                        ...(statesUsage ? { usage } : {}),
                        metrics: { latencyMs: 1 },
                    }),
                ),
            );
        }
        log({ ...record, status: 200, inputTokens: usage.inputTokens, outputTokens: usage.outputTokens, ...cached, statesUsage, heldMs: holdMs, outcome: "answered", ms: Date.now() - started });
    };
    if (holdMs > 0) setTimeout(finish, holdMs);
    else finish();
}
const dumped = new Set();
const served = {};
const failed = {};
const held = {};

const onHttp1 = (door) => (req, res) => {
    const chunks = [];
    req.on("data", (c) => chunks.push(c));
    req.on("end", () =>
        handle(door, req.method ?? "", req.url ?? "", req.headers, Buffer.concat(chunks), {
            status: (code, h) => res.writeHead(code, h),
            write: (b) => res.write(b),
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
            write: (b) => !stream.destroyed && stream.write(b),
            end: (b) => !stream.destroyed && stream.end(b),
            onClose: (f) => stream.on("close", () => !stream.writableFinished && f()),
        }),
    );
};

const tls = createSecureServer(
    { key: readFileSync(`${certDir}/leaf.key`), cert: readFileSync(`${certDir}/leaf.pem`), allowHTTP1: true },
    (req, res) => {
        if (req.httpVersionMajor === 2) return;
        onHttp1("proxy-tls-h1")(req, res);
    },
);
tls.on("stream", onH2Stream("proxy-tls-h2"));
/** One plain door for each caller's role, so the log tells the harness's own calls from the daemon's children. */
const PLAIN = [
    ["main-h1", 1, 1],
    ["main-h2", 2, 2],
    ["closure-h1", 3, 1],
    ["closure-h2", 4, 2],
    ["sentinel-h1", 5, 1],
    ["provider-h2", 6, 2],
];
const plain = PLAIN.map(([door, offset, version]) => {
    if (version === 1) return [door, offset, createHttp1(onHttp1(door))];
    const server = createHttp2();
    server.on("stream", onH2Stream(door));
    return [door, offset, server];
});

const proxy = createTcp((client) => {
    client.on("error", () => client.destroy());
    let head = Buffer.alloc(0);
    const read = (chunk) => {
        head = Buffer.concat([head, chunk]);
        const end = head.indexOf("\r\n\r\n");
        if (end < 0 && head.length < 16384) return;
        client.off("data", read);
        client.pause();
        const line = head.toString("latin1").split("\r\n", 1)[0] ?? "";
        const [, host = "", port = ""] = /^CONNECT ([^\s:]+):(\d+) /.exec(line) ?? [];
        if (!(ANSWERED.test(host) && port === "443")) {
            log({ seq: ++seq, door: "proxy", outcome: "refused_host", line: line.slice(0, 200), host });
            client.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
            return;
        }
        const target = connect(tls.address().port, "127.0.0.1");
        target.on("error", () => client.destroy());
        client.on("close", () => target.destroy());
        target.on("close", () => client.destroy());
        target.once("connect", () => {
            client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
            target.write(head.subarray(end + 4));
            client.pipe(target);
            target.pipe(client);
        });
    };
    client.on("data", read);
});

const listen = (server, port) => new Promise((done) => server.listen(port, "127.0.0.1", () => done(server.address().port)));
const ports = { proxy: await listen(proxy, Number(proxyPort)), tls: await listen(tls, 0) };
for (const [door, offset, server] of plain) ports[door] = await listen(server, Number(proxyPort) + offset);
log({ seq: 0, door: "meter", outcome: "listening", pid: process.pid, ports });
console.log(JSON.stringify(ports));
