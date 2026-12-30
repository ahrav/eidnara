// The scripted model of seat h339, after the peer of seats h225 and h288 (eid-outside/eid-1/outside-h288-usability,
// outside/h288/rig/peer.ts): a peer that answers Amazon Bedrock's converse-stream under Bedrock's public host name,
// behind a CONNECT proxy, so that Pi, OpenCode and the daemon's own model calls reach it with no provider and no key.
// Every request body is written whole to one JSONL file per label (the label is read from PEER/cell at each request).
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "./eventstream";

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
// A durable fact of this walk is a sentence of the user's that begins "We always"; each holds one made-up word
// (zq and letters or digits) by which the seat follows the row.
const FACT = /\bwe always\b/i;
const branchOf = (text: string): string | undefined => /deploy from the (\w+) branch/i.exec(text)?.[1]?.toLowerCase();
const markOf = (text: string): string | undefined => /\bzq\d+[a-z]\d+\b/.exec(text)?.[0];
function sentences(text: string): string[] {
    const out: string[] = [];
    for (const line of text.split("\n")) {
        for (const m of line.matchAll(/[^.!?]+[.!?]+|[^.!?]+$/g)) {
            const s = m[0].trim();
            if (s) out.push(s);
        }
    }
    return out;
}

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
    return JSON.stringify({
        version: 1,
        decisions: (parsed.messages ?? []).map((source) => {
            const memories: Record<string, unknown>[] = [];
            if (source.role === "user") {
                for (const quote of sentences(source.text)) {
                    if (!FACT.test(quote) || quote.includes("?")) continue;
                    const mark = markOf(quote);
                    const same = existing.find((e) => mark !== undefined && markOf(existingText(e)) === mark);
                    // The same sentence already held as the user's statement: nothing to emit.
                    if (same && same.user_statement === true) continue;
                    const memory: Record<string, unknown> = { category: "PROJECT_RULES", content: quote, quote, lifetime: "lasting", speaker: "user" };
                    if (same) memory.duplicate_of = same.id;
                    // A rule on where the project deploys from changes the stored rule of another branch, where one may be replaced.
                    const branch = branchOf(quote);
                    const old = branch === undefined ? [] : existing.filter((e) => e.can_replace === true && branchOf(existingText(e)) !== undefined && branchOf(existingText(e)) !== branch);
                    if (old.length > 0) {
                        memory.replaces = (old[0] as Existing).id;
                        if (old.length > 1) memory.also_replaces = old.slice(1).map((e) => e.id);
                    }
                    memories.push(memory);
                }
            }
            return { message_id: source.id, memories };
        }),
    });
}

/** What a model that follows the instructions says of a message beside the statements that were delivered: a rule on the
 * deploy branch replaces a delivered rule of another branch. */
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
        const branch = branchOf(quote);
        if (!FACT.test(quote) || branch === undefined) continue;
        const target = (parsed.delivered ?? []).find((d) => {
            const t = String(d.text ?? d.statement ?? JSON.stringify(d));
            return branchOf(t) !== undefined && branchOf(t) !== branch;
        });
        if (target) changes.push({ quote, changes: target.id, how: "replaces", speaker: "user", sure: true });
    }
    return JSON.stringify({ changes });
}

function classifyAnswer(prompt: string): string {
    const ids = [...prompt.matchAll(/<memory id="([^"]*)"/g)].map((m) => m[1] as string);
    return `<classify>${ids.map((id) => `<memory id="${id}" importance="60" scope="project" shareable="false"/>`).join("")}</classify>`;
}

type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown; id?: string };

function decide(body: Body): { caller: string; reply: Reply } {
    const system = textOf(body.system as Block[] | undefined);
    const messages = body.messages ?? [];
    const last = messages.at(-1);
    const lastUserMessage = [...messages].reverse().find((m) => m.role === "user");
    const lastUser = textOf(lastUserMessage?.content);
    const all = messages.map((m) => textOf(m.content)).join("\n");
    const tools = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "");
    if (system.includes("You are a title generator")) return { caller: "title", reply: { kind: "text", text: "Name walk" } };
    if (system.includes("Extract durable project memory") && lastUser.includes('"existing_memories"'))
        return { caller: "memory_capture", reply: { kind: "text", text: captureAnswer(lastUser) } };
    if (system.includes("beside statements the project already keeps from that user"))
        return { caller: "statement_change", reply: { kind: "text", text: changeAnswer(lastUser) } };
    if (system.includes("You read one message that a user sent to a coding agent"))
        return { caller: "statement_reading", reply: { kind: "text", text: JSON.stringify({ statements: [] }) } };
    if (system.includes("You are a memory classifier") && lastUser.includes("<pool>"))
        return { caller: "memory_classifier", reply: { kind: "text", text: classifyAnswer(all) } };
    if (system.includes("You are ContextResearcher")) return { caller: "context_researcher", reply: { kind: "text", text: "No further context." } };
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>" } };
    // The conversation: a tool's answer is read out; three typed forms call a tool; any other line is acknowledged.
    const results = (last?.content ?? []).filter((b) => b.toolResult);
    if (last?.role === "user" && results.length > 0) {
        const said = results.map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n");
        return { caller: "conversation", reply: { kind: "text", text: `TOOL SAID: ${said.slice(0, 6000)}` } };
    }
    const typed = lastUser.trim();
    const plainTyped = (typed.replace(/<project-memory>[\s\S]*?<\/project-memory>/g, "").replace(/<[^>]*>/g, "").replace(/§\d+§/g, "").trim().split("\n").filter((l) => l.trim()).at(-1) ?? "").trim();
    const generic = /Call the tool (\w+) with(?: id (\S+))?:\s*(\{.*\})\s*$/m.exec(plainTyped);
    if (generic && tools.includes(generic[1] as string)) {
        try {
            return { caller: "conversation", reply: { kind: "tool", name: generic[1] as string, input: JSON.parse(generic[3] as string), id: generic[2] } };
        } catch {
            /* an input that is no JSON is answered as any other line */
        }
    }
    const record = /Record this decision with the memory tool:\s*(.+)$/m.exec(plainTyped);
    if (record && tools.includes("eidnara_memory"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_memory", input: { action: "create", category: "ARCHITECTURE", content: (record[1] as string).trim() } } };
    const note = /Write this with the note tool:\s*(.+)$/m.exec(plainTyped);
    if (note && tools.includes("eidnara_note"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_note", input: { action: "write", content: (note[1] as string).trim() } } };
    const search = /Search memory for:\s*(.+)$/m.exec(plainTyped);
    if (search && tools.includes("eidnara_search"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_search", input: { query: (search[1] as string).trim(), limit: 20, sources: ["memory"] } } };
    return { caller: "conversation", reply: { kind: "text", text: "Noted." } };
}

let calls = 0;
function stream(reply: Reply): Buffer {
    const usage = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };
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
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: reply.id ?? `tooluse_h339_${process.pid}_${calls}`, name: reply.name } } }),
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
        const { caller, reply } = decide(body);
        log({ caller, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], reply, body });
        const answer = (): void => {
            if (res.destroyed) return;
            res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
            res.end(stream(reply));
        };
        const held = caller === "memory_capture" ? join(DIR, "hold-capture") : caller === "conversation" ? join(DIR, "hold-conversation") : "";
        if (held && existsSync(held)) {
            const started = Date.now();
            const tick = setInterval(() => {
                if (existsSync(held) && Date.now() - started < 600_000) return;
                clearInterval(tick);
                answer();
            }, 150);
            return;
        }
        const slowTalk = join(DIR, "slow-conversation");
        if (caller === "memory_capture" && existsSync(join(DIR, "slow-capture"))) setTimeout(answer, Number(readFileSync(join(DIR, "slow-capture"), "utf8").trim()) || 20_000);
        else if (caller === "conversation" && existsSync(slowTalk)) setTimeout(answer, Number(readFileSync(slowTalk, "utf8").trim()) || 20_000);
        else answer();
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
