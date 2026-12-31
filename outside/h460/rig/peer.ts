// The scripted extractor of seat h460, cut down from seat h245's `peer.ts` (which is after h229's and h225's).
// It answers Amazon Bedrock's converse-stream under Bedrock's host name behind a CONNECT proxy, with keys of no
// account. It serves one purpose in this seat: the product's own capture, for the one Pi session in which the person
// states the project's rules, because the worker's AWS profile is of a kind the daemon does not take
// (`credential_process`). Every task of the walk runs on a real model and never reaches this peer.
// The extractor returns each typed message that holds a rule's mark as one PROJECT_RULES memory, in the person's words.
// Run: bun peer.ts <dir> <proxyPort>
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer as createHttpsServer } from "node:https";
import { type AddressInfo, connect, createServer, type Socket } from "node:net";
import { join } from "node:path";
import { encodeEvent } from "/data/tsw/tmp/h460.7n0T02/tip/packages/e2e-tests/src/bedrock-peer/eventstream";

const DIR = process.argv[2] as string;
const PROXY_PORT = Number(process.argv[3]);
const HOST = "bedrock-runtime.us-east-1.amazonaws.com";
const PASS = ["registry.npmjs.org"];
mkdirSync(join(DIR, "logs"), { recursive: true });
const keyFile = join(DIR, "key.pem");
const certFile = join(DIR, "cert.pem");
if (!existsSync(certFile)) {
    const made = spawnSync("openssl", ["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "3", "-keyout", keyFile, "-out", certFile, "-subj", `/CN=${HOST}`, "-addext", `subjectAltName=DNS:${HOST}`], { encoding: "utf8" });
    if (made.status !== 0) throw new Error(`openssl: ${made.stderr}`);
}
const log = (record: Record<string, unknown>): void => {
    appendFileSync(join(DIR, "logs", "peer.jsonl"), `${JSON.stringify({ at: new Date().toISOString(), ...record })}\n`);
};
type Block = { text?: string; toolUse?: unknown; toolResult?: unknown };
type Message = { role: string; content?: Block[] };
interface Body { system?: Array<{ text?: string }>; messages?: Message[] }
const textOf = (blocks: Block[] | undefined): string => (blocks ?? []).map((b) => (typeof b.text === "string" ? b.text : "")).filter(Boolean).join("\n");

// A rule of this walk is a typed message that holds one of four marks.
const RULE = /`tide:`|npm test|tidelog:|SHIPPED\.txt|@deprecated/;
function captureAnswer(lastUser: string): string {
    let parsed: { messages?: Array<{ id: string; role: string; text: string }>; existing_memories?: Array<Record<string, unknown>> } = {};
    try {
        parsed = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
    } catch {
        /* an unreadable prompt gets no decisions */
    }
    const held = JSON.stringify(parsed.existing_memories ?? []);
    return JSON.stringify({
        version: 1,
        decisions: (parsed.messages ?? []).map((source) => ({
            message_id: source.id,
            memories:
                source.role === "user" && RULE.test(source.text) && !held.includes(JSON.stringify(source.text).slice(1, 40))
                    ? [{ category: "PROJECT_RULES", content: source.text, quote: source.text, lifetime: "lasting", speaker: "user" }]
                    : [],
        })),
    });
}
function classifyAnswer(prompt: string): string {
    const ids = [...prompt.matchAll(/<memory id="([^"]*)"/g)].map((m) => m[1] as string);
    return `<classify>${ids.map((id) => `<memory id="${id}" importance="60" scope="project" shareable="false"/>`).join("")}</classify>`;
}
function decide(body: Body): { caller: string; text: string } {
    const system = textOf(body.system as Block[] | undefined);
    const messages = body.messages ?? [];
    const lastUser = textOf([...messages].reverse().find((m) => m.role === "user")?.content);
    const all = messages.map((m) => textOf(m.content)).join("\n");
    if (system.includes("Extract durable project memory") && lastUser.includes('"existing_memories"')) return { caller: "memory_capture", text: captureAnswer(lastUser) };
    if (system.includes("beside statements the project already keeps from that user")) return { caller: "statement_change", text: JSON.stringify({ changes: [] }) };
    if (system.includes("You read one message that a user sent to a coding agent")) return { caller: "statement_reading", text: JSON.stringify({ statements: [] }) };
    if (system.includes("You are a memory classifier") && lastUser.includes("<pool>")) return { caller: "memory_classifier", text: classifyAnswer(all) };
    if (all.includes("<new_messages>")) return { caller: "history_summarizer", text: "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>" };
    return { caller: "conversation", text: "Noted." };
}
function stream(text: string, inputTokens: number): Buffer {
    const outputTokens = Math.max(1, Math.ceil(text.length / 4));
    return Buffer.concat([
        encodeEvent("messageStart", { role: "assistant" }),
        encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text } }),
        encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
        encodeEvent("messageStop", { stopReason: "end_turn" }),
        encodeEvent("metadata", { usage: { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens }, metrics: { latencyMs: 1 } }),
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
        const { caller, text } = decide(body);
        log({ caller, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], reply: text.slice(0, 3000), bytes: raw.length, system: textOf(body.system as Block[] | undefined).slice(0, 600), lastUser: textOf([...(body.messages ?? [])].reverse().find((m) => m.role === "user")?.content).slice(0, 6000) });
        res.writeHead(200, { "content-type": "application/vnd.amazon.eventstream" });
        res.end(stream(text, Math.ceil(raw.length / 4)));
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
