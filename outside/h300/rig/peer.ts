// A scripted model of the seat's own (h225): a peer that answers Amazon Bedrock's converse-stream
// under Bedrock's public host name, behind a CONNECT proxy, so that Pi, OpenCode and the daemon's own
// model calls reach it with no real provider and no real key. Every request body is written whole to
// one JSONL file per cell (the cell's label is read from PEER/cell at each request).
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "/data/tsw/tmp/h300.w8J3W5/rig/eventstream";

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
const FAMILIES: Array<{ name: string; fact: RegExp; value: RegExp }> = [
    { name: "deploy", fact: /deploy\w*\s+from|^no[:,]\s*from the \w+ branch/i, value: /\b(release|main)\b/i },
    { name: "clippy", fact: /\bclippy\b/i, value: /\b(always|never)\b/i },
    { name: "indent", fact: /\bindent\w*\s+with\b/i, value: /\b(tabs|spaces)\b/i },
    { name: "billing", fact: /\bbilling service owns\b/i, value: /\b(refunds|payouts)\b/i },
    { name: "tests", fact: /\btests? (run|runs) (on|with)\b/i, value: /\b(vitest|jest)\b/i },
];
const familyOf = (text: string): string | undefined => FAMILIES.find((f) => f.fact.test(text))?.name;
const FACT = { test: (text: string): boolean => familyOf(text) !== undefined };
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
const branchOf = (text: string): string | undefined => {
    const f = FAMILIES.find((x) => x.fact.test(text));
    return f ? f.value.exec(text)?.[1]?.toLowerCase() : undefined;
};

interface Existing { id: string; text?: string; content?: string; quote?: string; can_replace?: boolean; user_statement?: boolean; contested?: boolean; [k: string]: unknown }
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
            if (source.role === "user" && !/^\s*(CALL|SAY) /m.test(source.text)) {
                for (const quote of sentences(source.text)) {
                    if (!FACT.test(quote) || quote.includes("?")) continue;
                    const branch = branchOf(quote);
                    const about = existing.filter((e) => familyOf(existingText(e)) === familyOf(quote));
                    // The same value already held as the user's statement: nothing to emit.
                    const held = about.find((e) => e.user_statement === true && branchOf(existingText(e)) === branch);
                    if (held && held.contested !== true) continue;
                    const memory: Record<string, unknown> = {
                        category: "PROJECT_RULES",
                        content: /^no[:,]/i.test(quote) ? `The team deploys from the ${branch} branch, not from the release branch.` : quote,
                        quote,
                        lifetime: "lasting",
                        speaker: "user",
                    };
                    if (held) {
                        // A repeat of a contested statement settles the contest: duplicate_of that entry.
                        memory.duplicate_of = held.id;
                        memories.push(memory);
                        continue;
                    }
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
            if (source.role === "assistant" && /^OBSERVED: /.test(source.text)) {
                // An assistant's report of what a file now shows: an attributed observation that contests the stored facts it contradicts.
                for (const quote of sentences(source.text)) {
                    if (!FACT.test(quote) || quote.includes("?")) continue;
                    const against = existing.filter((e) => familyOf(existingText(e)) === familyOf(quote) && branchOf(existingText(e)) !== branchOf(quote)).slice(0, 4);
                    if (against.length === 0) continue;
                    memories.push({ category: "PROJECT_RULES", content: quote, quote, speaker: "assistant", contests: against.map((e) => e.id) });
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
    if (/^\s*(CALL|SAY) /m.test(message)) return JSON.stringify({ changes });
    for (const quote of sentences(message)) {
        if (!FACT.test(quote) || quote.includes("?")) continue;
        const target = (parsed.delivered ?? []).find((d) => {
            const t = String(d.text ?? d.statement ?? JSON.stringify(d));
            return familyOf(t) === familyOf(quote) && branchOf(t) !== branchOf(quote);
        });
        if (target) changes.push({ quote, changes: target.id, how: "replaces", speaker: "user", sure: true });
    }
    return JSON.stringify({ changes });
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
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>" } };
    // The conversation: a tool's answer is read out; a question is searched once; a statement is acknowledged.
    const results = (last?.content ?? []).filter((b) => b.toolResult);
    if (last?.role === "user" && results.length > 0) {
        const said = results.map((b) => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n")).join("\n");
        return { caller: "conversation", reply: { kind: "text", text: `TOOL SAID: ${said.slice(0, 6000)}` } };
    }
    const typed = lastUser.trim();
    const plainTyped = (typed.replace(/<project-memory>[\s\S]*?<\/project-memory>/g, "").replace(/<[^>]*>/g, "").replace(/§\d+§/g, "").trim().split("\n").filter((l) => l.trim()).at(-1) ?? "").trim();
    const generic = /^CALL (\w+) (\{.*\})\s*$/m.exec(plainTyped);
    if (generic) {
        try {
            return { caller: "conversation", reply: { kind: "tool", name: generic[1] as string, input: JSON.parse(generic[2] as string) } };
        } catch {
            return { caller: "conversation", reply: { kind: "text", text: "CALL line did not parse." } };
        }
    }
    const report = /^REPORT deploy (release|main)$/m.exec(plainTyped);
    if (report) return { caller: "conversation", reply: { kind: "text", text: `OBSERVED: The deploy script in this repository deploys from the ${report[1]} branch.` } };
    const say = /^SAY (.+)$/m.exec(plainTyped);
    if (say) return { caller: "conversation", reply: { kind: "text", text: `OBSERVED: ${(say[1] as string).trim()}` } };
    const record = /Record this decision with the memory tool:\s*(.+)$/m.exec(plainTyped);
    if (record && tools.includes("eidnara_memory"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_memory", input: { action: "create", category: "ARCHITECTURE", content: (record[1] as string).trim() } } };
    const revise = /Revise memory (mem_[0-9a-f]{32}) to:\s*(.+)$/m.exec(plainTyped);
    if (revise && tools.includes("eidnara_memory"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_memory", input: { action: "revise", objectId: revise[1], category: "PROJECT_RULES", content: (revise[2] as string).trim() } } };
    const question = typed.split("\n").filter((l) => l.includes("?")).at(-1);
    if (question && tools.includes("eidnara_search"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_search", input: { query: question.replace(/<[^>]*>/g, "").replace(/§\d+§/g, "").trim().slice(0, 200) } } };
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
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h300_${calls}`, name: reply.name } } }),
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
        log({ caller, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], key: /Credential=([^/]+)/.exec(String(req.headers.authorization ?? ""))?.[1], reply, body });
        let wait = 0;
        if (caller === "memory_capture") {
            try {
                wait = Number(readFileSync(join(DIR, "delay"), "utf8").trim()) || 0;
            } catch {
                wait = 0;
            }
        }
        const label = cell();
        setTimeout(() => {
            if (wait > 0) appendFileSync(join(DIR, "logs", `${label}.jsonl`), `${JSON.stringify({ at: new Date().toISOString(), caller: "late-answer", waitedMs: wait, readerGone: res.destroyed || req.destroyed })}\n`);
            if (res.destroyed) return;
            res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
            res.end(stream(reply));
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
