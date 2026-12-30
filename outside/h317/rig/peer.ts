// A scripted model of the seat's own (h229): a peer that answers Amazon Bedrock's converse-stream
// under Bedrock's public host name, behind a CONNECT proxy, so that Pi, OpenCode and the daemon's own
// model calls reach it with no real provider and no real key. Every request body is written whole to
// one JSONL file per cell (the cell's label is read from PEER/cell at each request).
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "/data/tsw/tmp/h317.Qb7FF2/rig/eventstream";

const DIR = process.argv[2] as string;
const PROXY_PORT = Number(process.argv[3]);
const HOST = "bedrock-runtime.us-east-1.amazonaws.com";
const PASS = ["registry.npmjs.org", "models.opencode.ai", "models.dev"];
mkdirSync(join(DIR, "logs"), { recursive: true });

const keyFile = join(DIR, "key.pem");
const certFile = join(DIR, "cert.pem");
if (!existsSync(certFile)) {
    const made = spawnSync(
        "openssl",
        [
            ...["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"],
            ...["-nodes", "-days", "3", "-keyout", keyFile, "-out", certFile],
            ...["-subj", `/CN=${HOST}`, "-addext", `subjectAltName=DNS:${HOST}`],
        ],
        { encoding: "utf8" },
    );
    if (made.status !== 0) throw new Error(`openssl: ${made.stderr}`);
}

const cell = (): string => {
    try {
        return readFileSync(join(DIR, "cell"), "utf8").trim() || "none";
    } catch {
        return "none";
    }
};
const log = (record: Record<string, unknown>): void => {
    appendFileSync(join(DIR, "logs", `${cell()}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), ...record })}\n`);
};

type Block = { text?: string; toolUse?: { toolUseId: string; name: string; input: unknown }; toolResult?: { toolUseId: string; content?: Array<{ text?: string; json?: unknown }> } };
type Message = { role: string; content?: Block[] };
interface Body {
    system?: Array<{ text?: string }>;
    messages?: Message[];
    toolConfig?: { tools?: Array<{ toolSpec?: { name?: string } }> };
}

const textOf = (blocks: Block[] | undefined): string =>
    (blocks ?? []).map((b) => (typeof b.text === "string" ? b.text : "")).filter(Boolean).join("\n");

// ---- the scripted extractor: what a model that follows the capture instructions returns for this walk ----
// A durable fact of this walk is a sentence of the user's that says where "we deploy from".
const FACT = /\b(always|never)\b/i;
const TOPICS = ["deploy", "prefix", "vendor", "linter", "changelog"];
const topicOf = (text: string): string | undefined => TOPICS.find((w) => text.toLowerCase().includes(w));
function sentences(text: string): string[] {
    // Whole sentences, from the first word to the closing mark, cut at . ! or a line end.
    const out: string[] = [];
    for (const line of text.split("\n")) {
        for (const m of line.matchAll(/[^.!?]+[.!?]+|[^.!?]+$/g)) {
            const s = m[0].trim();
            if (s) out.push(s);
        }
    }
    return out;
}
const branchOf = (text: string): string | undefined => `${topicOf(text) ?? ""}:${/\b(ostrava|plovdiv|zq17|zq99|kestrelbox|quillcheck|brindlemoor)\b/i.exec(text)?.[1]?.toLowerCase() ?? ""}`;

interface Existing { id: string; text?: string; content?: string; quote?: string; can_replace?: boolean; user_statement?: boolean; [k: string]: unknown }
const existingText = (e: Existing): string => String(e.text ?? e.content ?? e.quote ?? JSON.stringify(e));

function captureAnswer(lastUser: string): string {
    let parsed: { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: Existing[] } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        /* an unreadable prompt gets no decisions */
    }
    const existing = parsed.existing_memories ?? [];
    const used = new Set<string>();
    return JSON.stringify({
        version: 1,
        decisions: (parsed.messages ?? []).map((source) => {
            const memories: Record<string, unknown>[] = [];
            if (source.role === "user") {
                for (const quote of sentences(source.text)) {
                    if (!FACT.test(quote) || quote.includes("?")) continue;
                    const branch = branchOf(quote);
                    const about = existing.filter((e) => FACT.test(existingText(e)) && topicOf(existingText(e)) === topicOf(quote));
                    // The same value already held as the user's statement: nothing to emit.
                    if (about.some((e) => e.user_statement === true && branchOf(existingText(e)) === branch)) continue;
                    const memory: Record<string, unknown> = {
                        category: "PROJECT_RULES",
                        content: quote,
                        quote,
                        lifetime: "lasting",
                        speaker: "user",
                    };
                    const old = about.filter((e) => e.can_replace === true && branchOf(existingText(e)) !== branch && !used.has(e.id));
                    const same = about.find((e) => branchOf(existingText(e)) === branch);
                    if (existsSync(join(DIR, "noreplace"))) {
                        /* the model names no stored rule */
                    } else if (old.length > 0) {
                        memory.replaces = (old[0] as Existing).id;
                        if (old.length > 1) memory.also_replaces = old.slice(1).map((e) => e.id);
                        for (const e of old) used.add(e.id);
                    } else if (same) memory.duplicate_of = same.id;
                    memories.push(memory);
                }
            }
            return { message_id: source.id, memories };
        }),
    });
}

function changeAnswer(lastUser: string): string {
    let parsed: { delivered?: Array<{ id: string; text?: string; statement?: string }>; message?: unknown } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        return JSON.stringify({ changes: [] });
    }
    const message = typeof parsed.message === "string" ? parsed.message : JSON.stringify(parsed.message ?? "");
    const changes: Record<string, unknown>[] = [];
    for (const quote of sentences(message)) {
        if (!FACT.test(quote) || quote.includes("?")) continue;
        const target = (parsed.delivered ?? []).find((d) => {
            const t = String(d.text ?? d.statement ?? JSON.stringify(d));
            return FACT.test(t) && topicOf(t) === topicOf(quote) && branchOf(t) !== branchOf(quote);
        });
        if (target) changes.push({ quote, changes: target.id, how: "replaces", speaker: "user", sure: true });
    }
    return JSON.stringify({ changes });
}

// The summary of a fold, after the repository's own scripted summary (packages/e2e-tests/src/bedrock-peer/answers.ts),
// with each group's text cut to 160 characters so that a fold makes the request shorter.
function shortSummary(prompt: string): string {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    const lines: Array<[number, number, string]> = [];
    const raw: string[] = [];
    if (open >= 0 && close >= 0)
        for (const line of prompt.slice(open + "<new_messages>".length, close).split("\n")) {
            const last = lines.at(-1);
            const m = /^\[(\d+)(?:-(\d+))?\] [^:]*: (.*)$/.exec(line);
            raw.push(line);
            if (m && (last === undefined || Number(m[1]) === last[1] + 1)) lines.push([Number(m[1]), m[2] === undefined ? Number(m[1]) : Number(m[2]), (m[3] as string).replace(/\u00ab[^\u00bb]*\u00bb/g, "")]);
            else if (last && line.trim().length > 0 && last[2].length < 400) last[2] += ` ${line.trim()}`;
        }
    if (lines.length === 0) return "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>";
    const esc = (s: string): string => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    let segments = "";
    const kept = [...new Set([...raw.join("\n").matchAll(/[A-Za-z][^.\n\\"«»]*\b(?:pilot ledger|TIDEMARK|QUAYMARK)\b[^.\n\\"«»]*\./g)].map((x) => x[0].trim()))].slice(0, 6);
    for (let at = 0; at < lines.length; at += 5) {
        const group = lines.slice(at, at + 5);
        const start = (group[0] as [number, number, string])[0];
        const end = (group.at(-1) as [number, number, string])[1];
        const text = existsSync(join(DIR, "plainsummary")) ? (existsSync(join(DIR, "constraintsummary")) && group.some(([, , x]) => x.includes("quillcheck")) ? "Constraint (linter-before-commit): Always run the linter named quillcheck before a commit.\nThe user asked about several modules and the agent described each." : "The user asked about several modules and the agent described each.") : esc(group.map(([, , x]) => x.slice(0, 60)).join("; ").slice(0, 160));
        segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>SUMMARY-H317 ${text}${at === 0 && kept.length > 0 ? " Facts kept: " + esc(kept.join(" ")) : ""}</p1><p2>SUMMARY-H317 ${text.slice(0, 80)}</p2><p3>messages ${start} to ${end}</p3><p4 /></history_segment>`;
    }
    const next = (lines.at(-1) as [number, number, string])[1] + 1;
    return `<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${next}</unprocessed_from></meta></output>`;
}

function classifyAnswer(prompt: string): string {
    const ids = [...prompt.matchAll(/<memory id="([^"]*)"/g)].map((m) => m[1] as string);
    return `<classify>${ids.map((id) => `<memory id="${id}" importance="60" scope="project" shareable="false"/>`).join("")}</classify>`;
}

type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown };

function decide(body: Body): { caller: string; reply: Reply } {
    const system = textOf(body.system as Block[] | undefined);
    const messages = body.messages ?? [];
    const last = messages.at(-1);
    const lastUserMessage = [...messages].reverse().find((m) => m.role === "user");
    const lastUser = textOf(lastUserMessage?.content);
    const all = messages.map((m) => textOf(m.content)).join("\n");
    const tools = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "");
    if (system.includes("You are a title generator")) return { caller: "title", reply: { kind: "text", text: "Deploy branch" } };
    if (system.includes("Extract durable project memory") && lastUser.includes('"existing_memories"'))
        return { caller: "memory_capture", reply: { kind: "text", text: captureAnswer(lastUser) } };
    if (system.includes("beside statements the project already keeps from that user"))
        return { caller: "statement_change", reply: { kind: "text", text: changeAnswer(lastUser) } };
    if (system.includes("You read one message that a user sent to a coding agent"))
        return { caller: "statement_reading", reply: { kind: "text", text: JSON.stringify({ statements: [] }) } };
    if (system.includes("You are a memory classifier") && lastUser.includes("<pool>"))
        return { caller: "memory_classifier", reply: { kind: "text", text: classifyAnswer(all) } };
    if (system.includes("You are ContextResearcher")) return { caller: "context_researcher", reply: { kind: "text", text: "No further context." } };
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: existsSync(join(DIR, "badsummary")) ? "I am sorry, I cannot summarize this." : shortSummary(all) } };
    // The conversation: a tool's answer is read out; a question is searched once; a statement is acknowledged.
    const results = (last?.content ?? []).filter((b) => b.toolResult);
    if (last?.role === "user" && results.length > 0) {
        const said = results.map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n");
        return { caller: "conversation", reply: { kind: "text", text: existsSync(join(DIR, "quietresults")) ? "Done." : `TOOL SAID: ${said.slice(0, 6000)}` } };
    }
    const typed = lastUser.trim();
    // The person tells the scripted agent which tool to call: a line "CALL <tool> <json>"; "FILL <n>" asks for n KB of prose.
    const call = typed.split("\n").map((l) => /^CALL (\w+) (\{.*\})\s*$/.exec(l.replace(/§\d+§/g, "").trim())).filter(Boolean).at(-1);
    if (call) {
        let input: unknown = {};
        try {
            input = JSON.parse((call[2] as string).replace(/@(\w+)@/g, (_m: string, w: string) => [...w].reverse().join("")));
        } catch {
            input = {};
        }
        if (tools.includes(call[1] as string)) return { caller: "conversation", reply: { kind: "tool", name: call[1] as string, input } };
        return { caller: "conversation", reply: { kind: "text", text: `NO SUCH TOOL ${call[1]}; tools: ${tools.join(", ")}` } };
    }
    const fill = typed.split("\n").map((l) => /^FILL (\d+) (\w+)\s*$/.exec(l.replace(/§\d+§/g, "").trim())).filter(Boolean).at(-1);
    if (fill) {
        const word = fill[2] as string;
        const line = `The ${word} module keeps its ledger of ordinary work in plain rows and each row is read again by the next step of the same ${word} pass. `;
        return { caller: "conversation", reply: { kind: "text", text: line.repeat(Math.ceil((Number(fill[1]) * 1024) / line.length)) } };
    }
    const question = typed.split("\n").filter((l) => l.includes("?")).at(-1);
    if (question && tools.includes("eidnara_search"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_search", input: { query: question.replace(/<[^>]*>/g, "").replace(/§\d+§/g, "").trim().slice(0, 200) } } };
    return { caller: "conversation", reply: { kind: "text", text: "Noted." } };
}

// Of a long request: each message's role, its size and the first 200 characters of its text, and the system text's head.
function digest(body: Body): unknown {
    return {
        system: textOf(body.system as Block[] | undefined).slice(0, 3000),
        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),
        lastUser: textOf([...(body.messages ?? [])].reverse().find((m) => m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string"))?.content).slice(0, 4000),
        lastToolResult: ((body.messages ?? []).at(-1)?.content ?? []).filter((b) => b.toolResult).map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n").slice(0, 4000),
        messages: (body.messages ?? []).map((m) => {
            const text = textOf(m.content);
            const kinds = (m.content ?? []).map((b) => (b.toolUse ? "toolUse" : b.toolResult ? "toolResult" : "text")).join(",");
            return { role: m.role, kinds, chars: text.length, head: text.slice(0, 200), marks: [...text.matchAll(/<\/?(project-memory|session-history|project-docs|history_segment|compacted-history|summary)[^>]*>/g)].map((x) => x[0]).slice(0, 12), hasSummary: text.includes("SUMMARY-H317"), memory: /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0]?.slice(0, 3000) };
        }),
    };
}

// Where the marker words of the granted records stand in a request: in the system text, and in each message by role
// and kind, with the place (the memory block, a summary, a tool's result, the assistant's text, the user's text).
const MARK = /tidemark-(?:osprey|heron|plover)/g;
function marks(body: Body): unknown {
    const count = (t: string): number => [...t.matchAll(MARK)].length;
    const where = (t: string): Record<string, number> => {
        const out: Record<string, number> = {};
        const block = [...t.matchAll(/<project-memory>[\s\S]*?<\/project-memory>/g)].map((x) => x[0]).join("\n");
        const summaries = [...t.matchAll(/SUMMARY-H317[^<]*/g)].map((x) => x[0]).join("\n");
        if (count(block)) out.memory_block = count(block);
        if (count(summaries)) out.summary = count(summaries);
        const rest = count(t) - count(block) - count(summaries);
        if (rest) out.other = rest;
        return out;
    };
    const system = textOf(body.system as Block[] | undefined);
    const rows: unknown[] = [];
    let total = count(system);
    (body.messages ?? []).forEach((m, i) => {
        const text = textOf(m.content);
        const results = (m.content ?? []).filter((b) => b.toolResult).map((b) => JSON.stringify(b.toolResult)).join("\n");
        const uses = (m.content ?? []).filter((b) => b.toolUse).map((b) => JSON.stringify(b.toolUse)).join("\n");
        const n = count(text) + count(results) + count(uses);
        total += n;
        if (n > 0) rows.push({ i, role: m.role, text: where(text), toolResult: count(results) || undefined, toolUse: count(uses) || undefined, at: (text + results).slice(Math.max(0, (text + results).search(MARK) - 120), (text + results).search(MARK) + 140) });
    });
    return { total, system: where(system), messages: rows };
}

let calls = 0;
function stream(reply: Reply, inputTokens = 10): Buffer {
    const outputTokens = reply.kind === "text" ? Math.max(1, Math.ceil(reply.text.length / 4)) : 20;
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
    if (reply.kind === "text")
        return Buffer.concat([
            encodeEvent("messageStart", { role: "assistant" }),
            encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: reply.text } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
            encodeEvent("messageStop", { stopReason: "end_turn" }),
            encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
        ]);
    calls += 1;
    return Buffer.concat([
        encodeEvent("messageStart", { role: "assistant" }),
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h317_${calls}`, name: reply.name } } }),
        encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(reply.input) } } }),
        encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
        encodeEvent("messageStop", { stopReason: "tool_use" }),
        encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }),
    ]);
}

const tls = createHttpsServer({ key: readFileSync(keyFile), cert: readFileSync(certFile) }, (req, res) => {
    const chunks: Buffer[] = [];
    req.on("data", (c: Buffer) => chunks.push(c));
    req.on("end", () => {
        const raw = Buffer.concat(chunks).toString("utf8");
        const route = /^\/model\/([^/]+)\/converse-stream/.exec(req.url ?? "");
        let body: Body = {};
        try {
            body = JSON.parse(raw) as Body;
        } catch {
            /* logged below as it came */
        }
        if (!route || req.method !== "POST") {
            log({ caller: "unknown", method: req.method, url: req.url, raw: raw.slice(0, 2000) });
            res.writeHead(404, { "content-type": "application/json", "x-amzn-errortype": "UnknownOperationException" });
            res.end(JSON.stringify({ message: "unknown operation" }));
            return;
        }
        // A model of 200,000 tokens, counted at four bytes a token over the whole request: a longer one is refused as Bedrock refuses it.
        if (raw.length > 800_000) {
            log({ caller: "refused-too-long", model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], bytes: raw.length, messages: (body.messages ?? []).length });
            res.writeHead(400, { "content-type": "application/json", "x-amzn-errortype": "ValidationException:http://internal.amazon.com/coral/com.amazon.bedrock/" });
            res.end(JSON.stringify({ message: "Input is too long for requested model." }));
            return;
        }
        const { caller, reply } = decide(body);
        const replyLogged = reply.kind === "text" && reply.text.length > 2000 ? { kind: "text", text: `${reply.text.slice(0, 300)} [cut of ${reply.text.length}]` } : reply;
        log({ caller, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], key: /Credential=([^/]+)/.exec(String(req.headers.authorization ?? ""))?.[1], reply: replyLogged, marks: marks(body), fills: [...new Set([...raw.matchAll(/FILL 80 topic\d+([a-z])/g)].map((x) => x[1]))].join(""), bytes: raw.length, messages: (body.messages ?? []).length, body: raw.length <= 65536 ? body : undefined, cut: raw.length > 65536 ? digest(body) : undefined });
        let wait = 0;
        {
            try {
                wait = Number(readFileSync(join(DIR, caller === "memory_capture" ? "delay" : `delay-${caller}`), "utf8").trim()) || 0;
            } catch {
                wait = 0;
            }
        }
        const label = cell();
        setTimeout(() => {
            if (wait > 0) appendFileSync(join(DIR, "logs", `${label}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), caller: "late-answer", waitedMs: wait, readerGone: res.destroyed || req.destroyed })}\n`);
            if (res.destroyed) return;
            res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
            res.end(stream(reply, Math.ceil(raw.length / 4)));
        }, wait);
    });
});
await new Promise<void>((r) => tls.listen(0, "127.0.0.1", () => r()));
const tlsPort = (tls.address() as AddressInfo).port;

const sockets = new Set<Socket>();
const proxy = createServer((client) => {
    sockets.add(client);
    client.on("close", () => sockets.delete(client));
    client.on("error", () => client.destroy());
    let head = Buffer.alloc(0);
    const read = (chunk: Buffer): void => {
        head = Buffer.concat([head, chunk]);
        const end = head.indexOf("\r\n\r\n");
        if (end < 0) return;
        client.off("data", read);
        client.pause();
        const [, host = "", port = ""] = /^CONNECT ([^\s:]+):(\d+) /.exec(head.toString("latin1")) ?? [];
        const isPeer = host === HOST && port === "443";
        if (!isPeer && !PASS.includes(host)) {
            log({ caller: "refused-host", host: host || head.toString("latin1").split("\r\n", 1)[0] });
            client.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n");
            return;
        }
        const target = isPeer ? connect(tlsPort, "127.0.0.1") : connect(Number(port), host);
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
await new Promise<void>((r) => proxy.listen(PROXY_PORT, "127.0.0.1", () => r()));
writeFileSync(join(DIR, "ready"), `proxy http://127.0.0.1:${PROXY_PORT} tls ${tlsPort} pid ${process.pid}\n`);
console.log(`peer ready: proxy ${PROXY_PORT}, tls ${tlsPort}`);
