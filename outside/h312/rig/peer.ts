// A scripted model of seat h312, after seat h303.s peer: a peer that answers Amazon Bedrock's converse-stream
// under Bedrock's public host name, behind a CONNECT proxy, so that Pi, OpenCode and the daemon's own
// model calls reach it with no real provider and no real key. Every request body is written whole to
// one JSONL file per cell (the cell's label is read from PEER/cell at each request).
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/eventstream";
import { captureAnswer, changeAnswer, MARKER } from "./extract";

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

// The summary of a fold, after the repository's own scripted summary (packages/e2e-tests/src/bedrock-peer/answers.ts),
// with each group's text cut to 160 characters so that a fold makes the request shorter.
function shortSummary(prompt: string): string {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    const lines: Array<[number, number, string]> = [];
    if (open >= 0 && close >= 0)
        for (const line of prompt.slice(open + "<new_messages>".length, close).split("\n")) {
            const last = lines.at(-1);
            const m = /^\[(\d+)(?:-(\d+))?\] [^:]*: (.*)$/.exec(line);
            if (m && (last === undefined || Number(m[1]) === last[1] + 1)) lines.push([Number(m[1]), m[2] === undefined ? Number(m[1]) : Number(m[2]), (m[3] as string).replace(/\u00ab[^\u00bb]*\u00bb/g, "")]);
            else if (last && line.trim().length > 0 && last[2].length < 400) last[2] += ` ${line.trim()}`;
        }
    if (lines.length === 0) return "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>";
    const esc = (s: string): string => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    let segments = "";
    for (let at = 0; at < lines.length; at += 5) {
        const group = lines.slice(at, at + 5);
        const start = (group[0] as [number, number, string])[0];
        const end = (group.at(-1) as [number, number, string])[1];
        const text = esc(group.map(([, , x]) => (MARKER.test(x) ? x.slice(0, 200) : x.slice(0, 40))).join("; ").slice(0, 900));
        segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>SUMMARY-H312 ${text}</p1><p2>SUMMARY-H312 ${text.slice(0, 400)}</p2><p3>messages ${start} to ${end}</p3><p4 /></history_segment>`;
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
    if (system.includes("You sort statements that a user made to a coding agent"))
        return { caller: "block_order", reply: { kind: "text", text: [...lastUser.matchAll(/^(\d+)\. /gm)].map((m) => `${m[1]} standing`).join("\n") } };
    if (system.includes("You are ContextResearcher")) return { caller: "context_researcher", reply: { kind: "text", text: "No further context." } };
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: existsSync(join(DIR, "badsummary")) ? "I am sorry, I cannot summarize this." : shortSummary(all) } };
    // The harness's own compaction, once the product is out: Pi's summarization assistant, OpenCode's compaction agent.
    if (/context summarization assistant|summarizing conversations|tasked with summarizing/i.test(system) || /The messages above are a conversation to summarize|Provide a detailed (prompt|summary)|continuing our conversation above/i.test(lastUser))
        return { caller: "harness_compaction", reply: { kind: "text", text: "NATIVE-SUMMARY-H312 The session went over several topic modules and one ledger word." } };
    // The conversation: a tool's answer is read out; a question is searched once; a statement is acknowledged.
    const results = (last?.content ?? []).filter((b) => b.toolResult);
    if (last?.role === "user" && results.length > 0) {
        const said = results.map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n");
        return { caller: "conversation", reply: { kind: "text", text: `The tool answered ${said.length} characters.` } };
    }
    const typed = lastUser.trim();
    // The person tells the scripted agent which tool to call: a line "CALL <tool> <json>"; "FILL <n>" asks for n KB of prose.
    const call = typed.split("\n").map((l) => /^CALL (\w+) (\{.*\})\s*$/.exec(l.replace(/§\d+§/g, "").trim())).filter(Boolean).at(-1);
    if (call) {
        let input: unknown = {};
        try {
            input = JSON.parse(call[2] as string);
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
        systemQz: [...new Set(textOf(body.system as Block[] | undefined).match(/qz[a-z][po]\d\dx/g) ?? [])],
        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),
        lastUser: textOf([...(body.messages ?? [])].reverse().find((m) => m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string"))?.content).slice(0, 4000),
        lastToolResult: ((body.messages ?? []).at(-1)?.content ?? []).filter((b) => b.toolResult).map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n").slice(0, 4000),
        messages: (body.messages ?? []).map((m) => {
            const text = textOf(m.content);
            const kinds = (m.content ?? []).map((b) => (b.toolUse ? "toolUse" : b.toolResult ? "toolResult" : "text")).join(",");
            const whole = JSON.stringify(m.content ?? []);
            const snips = [...whole.matchAll(/qz[a-z][po]\d\dx/g)].slice(0, 12).map((x) => whole.slice(Math.max(0, (x.index ?? 0) - 90), (x.index ?? 0) + 20));
            return { role: m.role, kinds, chars: text.length, qz: [...new Set(whole.match(/qz[a-z][po]\d\dx/g) ?? [])], snips, head: text.slice(0, 200), marks: [...text.matchAll(/<\/?(project-memory|session-history|project-docs|history_segment|compacted-history|summary)[^>]*>/g)].map((x) => x[0]).slice(0, 12), hasSummary: text.includes("SUMMARY-H312"), memory: /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0]?.slice(0, 3000) };
        }),
    };
}

// Where each marked word of the walk stands in a request: in the project-memory block, in the folded history, or in a message.
function placesOf(body: Body): Record<string, string[]> {
    const out: Record<string, string[]> = {};
    const scan = (whole: string, where: string): void => {
        for (const x of whole.matchAll(/qz[a-z][po]\d\dx/g)) {
            const before = whole.slice(0, x.index);
            const inside = (open: string, close: string): boolean => before.lastIndexOf(open) > before.lastIndexOf(close);
            const summary = before.lastIndexOf("SUMMARY-H312");
            const place = inside("<project-memory>", "</project-memory>") ? "block" : inside("<session-history>", "</session-history>") || (summary >= 0 && before.length - summary < 1500) ? "history" : where;
            const list = (out[x[0]] ??= []);
            if (!list.includes(place)) list.push(place);
        }
    };
    scan(textOf(body.system as Block[] | undefined), "system");
    for (const m of body.messages ?? []) scan(JSON.stringify(m.content ?? []), `${m.role}-message`);
    return out;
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
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h312_${calls}`, name: reply.name } } }),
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
        const count = (needle: string): number => raw.split(needle).length - 1;
        const marks = { qz: (raw.match(/qz[a-z][po]\d\dx/g) ?? []).length, summary: count("SUMMARY-H312"), native: count("NATIVE-SUMMARY-H312"), block: count("<project-memory>"), note: count("quibblenote"), wait: count("waitword"), eidnara: raw.toLowerCase().split("eidnara").length - 1, toolUse: count('"toolUse"'), toolResult: count('"toolResult"') };
        const toolNames = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "");
        log({ caller, marks, places: placesOf(body), toolNames, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], key: /Credential=([^/]+)/.exec(String(req.headers.authorization ?? ""))?.[1], reply: replyLogged, bytes: raw.length, messages: (body.messages ?? []).length, body: raw.length <= 65536 ? body : undefined, cut: raw.length > 65536 ? digest(body) : undefined });
        let wait = 0;
        if (caller === "memory_capture") {
            try {
                wait = Number(readFileSync(join(DIR, "delay"), "utf8").trim()) || 0;
            } catch {
                wait = 0;
            }
        }
        if (caller === "memory_capture" && existsSync(join(DIR, "failcapture"))) {
            log({ caller: "memory_capture-refused", bytes: raw.length });
            res.writeHead(403, { "content-type": "application/json", "x-amzn-errortype": "AccessDeniedException" });
            res.end(JSON.stringify({ message: "You are not authorized to perform this action." }));
            return;
        }
        const label = cell();
        // A reading for memory that is held: while PEER/hold stands, the model has the request and has not answered.
        const held = caller === "memory_capture" && existsSync(join(DIR, "hold"));
        const began = Date.now();
        const send = (): void => {
            if (held || wait > 0) appendFileSync(join(DIR, "logs", `${label}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), caller: "late-answer", held, waitedMs: Date.now() - began, readerGone: res.destroyed || req.destroyed })}\n`);
            if (res.destroyed) return;
            res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
            res.end(stream(reply, Math.ceil(raw.length / 4)));
        };
        if (!held) setTimeout(send, wait);
        else {
            const timer = setInterval(() => {
                if (existsSync(join(DIR, "hold")) && Date.now() - began < 240_000) return;
                clearInterval(timer);
                send();
            }, 150);
        }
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
