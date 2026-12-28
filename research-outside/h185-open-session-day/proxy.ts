// Seat h185's own proxy and scripted model. Run with Bun 1.3.14.
//
// It stands between every process of the seat's product runs and the network:
//   - a CONNECT proxy on 127.0.0.1:$H185_PROXY_PORT (HTTPS_PROXY / HTTP_PROXY / ALL_PROXY of the harness);
//   - Bedrock's public host is answered locally, over TLS with a certificate made here (NODE_EXTRA_CA_CERTS),
//     by a scripted model (the repository's own BedrockPeer, with the seat's script);
//   - every other host is refused with 403 and written down.
// Every CONNECT, every plain proxy request and every model request is appended to a JSONL log.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { connect, createServer, type Socket } from "node:net";
import { join } from "node:path";

const SRC = process.env.H185_SRC ?? "/data/tsw/tmp/h185.lktZ/src";
const DIR = process.env.H185_PROXY_DIR ?? "/data/tsw/tmp/h185.lktZ/proxy";
const PORT = Number(process.env.H185_PROXY_PORT ?? "18185");
const CTL = process.env.H185_CTL ?? join(DIR, "script.json");
const REGION = "us-east-1";
const BEDROCK_HOST = `bedrock-runtime.${REGION}.amazonaws.com`;
// Fixture credentials: the repository's own test values, valid nowhere.
const CREDENTIALS = {
    accessKeyId: "AKIDBEDROCKONLYE2E",
    secretAccessKey: "bedrock/only+e2e/secret",
    sessionToken: "bedrock-only-e2e-session-token",
    region: REGION,
};

mkdirSync(DIR, { recursive: true });
const CONNECT_LOG = join(DIR, "connects.jsonl");
const MODEL_LOG = join(DIR, "model-requests.jsonl");
const now = (): string => new Date().toISOString();
const log = (file: string, row: Record<string, unknown>): void =>
    appendFileSync(file, `${JSON.stringify({ at: now(), ...row })}\n`);

// A key and a certificate of the seat's own for Bedrock's host.
const keyFile = join(DIR, "key.pem");
const certFile = join(DIR, "cert.pem");
if (!existsSync(certFile)) {
    const made = spawnSync(
        "openssl",
        [
            ...["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"],
            ...["-nodes", "-days", "3", "-keyout", keyFile, "-out", certFile],
            ...["-subj", `/CN=${BEDROCK_HOST}`, "-addext", `subjectAltName=DNS:${BEDROCK_HOST}`],
        ],
        { encoding: "utf8" },
    );
    if (made.status !== 0) throw new Error(`openssl made no certificate: ${made.stderr}`);
}

interface Script {
    /** Sentences the scripted extractor quotes from a user's message that holds them. */
    rules: { quote: string; category?: string; replacesKey?: string }[];
    /** Input tokens the scripted model reports for a conversation request whose messages hold the marker. */
    usage: Record<string, number>;
    defaultUsage: number;
}
const script = (): Script => {
    try {
        return JSON.parse(readFileSync(CTL, "utf8")) as Script;
    } catch {
        return { rules: [], usage: {}, defaultUsage: 3000 };
    }
};

const { BedrockPeer } = await import(join(SRC, "packages/e2e-tests/src/bedrock-peer/server.ts"));
const peer = new BedrockPeer(CREDENTIALS);
await peer.start();
const tlsPort: number = await peer.startTls({
    key: readFileSync(keyFile, "utf8"),
    cert: readFileSync(certFile, "utf8"),
});

interface Existing {
    id: string;
    content: string;
    can_replace: boolean;
    user_statement?: boolean;
}
let answers = existsSync(MODEL_LOG) ? 1000 : 0;
peer.says = (caller: string, request: { system: string; messages: string; lastUser: string }) => {
    const s = script();
    if (caller === "conversation") {
        if (request.system.includes("You are a title generator")) return "A long day";
        let tokens = s.defaultUsage;
        for (const [marker, n] of Object.entries(s.usage))
            if (request.messages.includes(marker)) tokens = n;
        peer.conversationInputTokens = tokens;
        answers += 1;
        return `Understood. (scripted answer ${answers})`;
    }
    if (caller === "memory_capture") {
        let messages: { id: string; role: string; text: string }[] = [];
        let existing: Existing[] = [];
        try {
            const parsed = JSON.parse(request.lastUser.slice(request.lastUser.indexOf("{")));
            if (Array.isArray(parsed.messages)) messages = parsed.messages;
            if (Array.isArray(parsed.existing_memories)) existing = parsed.existing_memories;
        } catch {
            messages = [];
        }
        const used = new Set<string>();
        return JSON.stringify({
            version: 1,
            decisions: messages.map((source) => ({
                message_id: source.id,
                memories: s.rules
                    .filter(({ quote }) => source.role === "user" && source.text.includes(quote))
                    // The extractor's prompt: a fact that existing_memories states already is not emitted again.
                    .filter(
                        ({ quote }) =>
                            !existing.some((e) => e.user_statement && e.content.includes(quote)),
                    )
                    .map(({ quote, category, replacesKey }) => {
                        const target =
                            replacesKey === undefined
                                ? undefined
                                : existing.find(
                                      (e) =>
                                          e.can_replace &&
                                          !used.has(e.id) &&
                                          e.content.includes(replacesKey),
                                  );
                        if (target) used.add(target.id);
                        return {
                            category: category ?? "PROJECT_RULES",
                            content: quote,
                            quote,
                            speaker: "user",
                            ...(target ? { replaces: target.id } : {}),
                        };
                    }),
            })),
        });
    }
    return undefined;
};
let seq = existsSync(MODEL_LOG) ? readFileSync(MODEL_LOG, "utf8").split("\n").filter(Boolean).length : 0;
peer.holds = (captured: Record<string, unknown>) => {
    seq += 1;
    const request = captured.request as
        | { system: string; messages: string; lastUser: string }
        | undefined;
    log(MODEL_LOG, {
        seq,
        caller: captured.caller,
        status: captured.status,
        transport: captured.transport,
        modelId: captured.modelId,
        userAgent: captured.userAgent,
        signatureValid: captured.signatureValid,
        system: request?.system ?? "",
        messages: request?.messages ?? "",
        lastUser: request?.lastUser ?? "",
    });
    return undefined;
};


// Added at 09:35 UTC for one check: where a typed message asks for it in these words, the scripted model calls the
// product's own search tool, and the tool's result, which the harness sends back, is written to tool-results.jsonl.
const { encodeEvent } = await import(join(SRC, "packages/e2e-tests/src/bedrock-peer/eventstream.ts"));
const TOOL_LOG = join(DIR, "tool-results.jsonl");
const handle = peer.handle.bind(peer);
let toolCalls = 0;
peer.handle = (transport: string, received: { body: Buffer }) => {
    const out = handle(transport, received);
    try {
        const body = JSON.parse(received.body.toString("utf8"));
        const last = (body.messages ?? []).at(-1) ?? {};
        const blocks: { text?: string; toolResult?: unknown }[] = last.content ?? [];
        const results = blocks.filter((b) => b.toolResult !== undefined);
        if (results.length > 0) log(TOOL_LOG, { userAgent: out.capture.userAgent, results });
        const asked = /Search your memory for: ([^\n.]+)/.exec(blocks.map((b) => b.text ?? "").join("\n"));
        if (asked && results.length === 0 && last.role === "user" && out.capture.caller === "conversation" && out.reply.status === 200) {
            toolCalls += 1;
            out.reply = {
                status: 200,
                headers: { "content-type": "application/vnd.amazon.eventstream" },
                body: Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h185_${toolCalls}`, name: "eidnara_search" } } }),
                    encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify({ query: (asked[1] as string).trim() }) } } }),
                    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                    encodeEvent("messageStop", { stopReason: "tool_use" }),
                    encodeEvent("metadata", { usage: { inputTokens: 3000, outputTokens: 10, totalTokens: 3010 }, metrics: { latencyMs: 1 } }),
                ]),
            };
        }
    } catch {
        // a body that is no JSON was answered by the peer already
    }
    return out;
};

const sockets = new Set<Socket>();
const keep = (socket: Socket): Socket => {
    sockets.add(socket);
    socket.on("close", () => sockets.delete(socket));
    return socket;
};
const server = createServer((client) => {
    keep(client).on("error", () => client.destroy());
    let head = Buffer.alloc(0);
    const read = (chunk: Buffer): void => {
        head = Buffer.concat([head, chunk]);
        const end = head.indexOf("\r\n\r\n");
        if (end < 0) return;
        client.off("data", read);
        client.pause();
        const first = head.toString("latin1").split("\r\n", 1)[0] ?? "?";
        const [, host = "", port = ""] = /^CONNECT ([^\s:]+):(\d+) /.exec(first) ?? [];
        const isPeer = host.toLowerCase() === BEDROCK_HOST && port === "443";
        if (!isPeer) {
            log(CONNECT_LOG, { line: first, verdict: "refused 403" });
            client.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n");
            return;
        }
        log(CONNECT_LOG, { line: first, verdict: "answered locally by the scripted model" });
        const target = keep(connect(tlsPort, "127.0.0.1"));
        target.on("error", () => client.destroy());
        client.on("close", () => target.destroy());
        target.on("close", () => client.destroy());
        target.once("connect", () => {
            client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
            target.write(head.subarray(end + 4));
            client.pipe(target);
            target.pipe(client);
            client.resume();
        });
    };
    client.on("data", read);
});
await new Promise<void>((resolve) => server.listen(PORT, "127.0.0.1", () => resolve()));
log(CONNECT_LOG, { line: `proxy listening on 127.0.0.1:${PORT}`, verdict: "start", tlsPort, pid: process.pid });
console.log(`h185 proxy on http://127.0.0.1:${PORT}; certificate ${certFile}; logs in ${DIR}`);
