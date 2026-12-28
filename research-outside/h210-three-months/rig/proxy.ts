// Seat h210's own proxy and scripted model. Run with Bun 1.3.14 on the real clock. After seat h206's rig
// (origin/eid-outside/eid-1/outside-h206-usability, research-outside/h206-other-branch/rig/proxy.ts).
//   - a CONNECT proxy on 127.0.0.1:18210 (HTTPS_PROXY / HTTP_PROXY / ALL_PROXY of every process of the product);
//   - Bedrock's public host is answered locally over TLS (a certificate of the seat's own) by the repository's
//     BedrockPeer with the seat's script; every other host is refused with 403 and written down.
import { appendFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { connect, createServer, type Socket } from "node:net";
import { join } from "node:path";

const S = "/data/tsw/tmp/h210.VqGLvf";
const SRC = `${S}/src`;
const DIR = `${S}/proxy`;
const PORT = 18210;
const CTL = `${S}/rig/script.json`;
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
const TOOL_LOG = join(DIR, "tool-results.jsonl");
const log = (file: string, row: Record<string, unknown>): void =>
    appendFileSync(file, `${JSON.stringify({ at: new Date().toISOString(), ...row })}\n`);

interface Rule {
    quote: string;
    replacesKey?: string;
}
interface Script {
    rules: Rule[];
    captureFails?: boolean;
}
const script = (): Script => {
    try {
        const parsed = JSON.parse(readFileSync(CTL, "utf8")) as Partial<Script>;
        return { ...parsed, rules: parsed.rules ?? [] } as Script;
    } catch {
        return { rules: [] };
    }
};

const { BedrockPeer } = await import(join(SRC, "packages/e2e-tests/src/bedrock-peer/server.ts"));
const { encodeEvent } = await import(join(SRC, "packages/e2e-tests/src/bedrock-peer/eventstream.ts"));
const peer = new BedrockPeer(CREDENTIALS);
await peer.start();
const tlsPort: number = await peer.startTls({
    key: readFileSync(join(DIR, "key.pem"), "utf8"),
    cert: readFileSync(join(DIR, "cert.pem"), "utf8"),
});

interface Existing {
    id: string;
    content: string;
    can_replace: boolean;
    user_statement?: boolean;
}
interface Asked {
    system: string;
    messages: string;
    lastUser: string;
}
const kindOf = (caller: string, request: Asked): string =>
    request.system.includes("You are a title generator") ? "title" : caller;

let answers = 0;
const scripted = (caller: string, request: Asked): string | undefined => {
    const s = script();
    const kind = kindOf(caller, request);
    if (kind === "title") return "Saltmarsh notes";
    if (caller === "conversation") {
        peer.conversationInputTokens = 3000;
        answers += 1;
        return `Understood. (scripted answer ${answers})`;
    }
    if (caller === "memory_capture") {
        // A provider whose capture answer is no JSON: the message waits.
        if (s.captureFails) return "I am sorry, I cannot help with that.";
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
                    .filter(({ quote }) => !existing.some((e) => e.user_statement && e.content.includes(quote)))
                    .map(({ quote, replacesKey }) => {
                        const target =
                            replacesKey === undefined
                                ? undefined
                                : existing.find((e) => e.can_replace && !used.has(e.id) && e.content.includes(replacesKey));
                        if (target) used.add(target.id);
                        return {
                            category: "PROJECT_RULES",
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

// Each request whole, with what the script answered, in the order the peer served them.
let said: { kind: string; answer: string | undefined } = { kind: "", answer: undefined };
peer.says = (caller: string, request: Asked) => {
    const answer = scripted(caller, request);
    said = { kind: kindOf(caller, request), answer };
    return answer;
};
let seq = existsSync(MODEL_LOG) ? readFileSync(MODEL_LOG, "utf8").split("\n").filter(Boolean).length : 0;
peer.holds = (captured: Record<string, unknown>) => {
    seq += 1;
    const request = captured.request as Asked | undefined;
    log(MODEL_LOG, {
        seq,
        caller: captured.caller,
        kind: request ? said.kind : "refused",
        status: captured.status,
        modelId: captured.modelId,
        userAgent: captured.userAgent,
        signatureValid: captured.signatureValid,
        system: request?.system ?? "",
        messages: request?.messages ?? "",
        lastUser: request?.lastUser ?? "",
        answer: request ? (said.answer ?? "(the peer's own script)") : "",
    });
    said = { kind: "", answer: undefined };
    return undefined;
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
console.log(`h210 proxy on http://127.0.0.1:${PORT}; logs in ${DIR}`);

// Where a typed message asks in these words, the scripted model calls a tool of the harness or of the product,
// and the tool's result, which the harness sends back, is written to tool-results.jsonl.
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
        const sys = ((body.system ?? []) as { text?: string }[]).map((b) => b.text ?? "").join("\n");
        const plain = !sys.includes("Extract durable project memory") && !sys.includes("You are a title generator");
        const typed = blocks.map((b) => b.text ?? "").join("\n");
        const isOpenCode = String(out.capture.userAgent ?? "").toLowerCase().includes("opencode");
        const m = (re: RegExp): RegExpExecArray | null => (plain ? re.exec(typed) : null);
        const P = "(?:^|\\n)(?:§\\d+§ )?";
        let call: { name: string; input: Record<string, unknown> } | null = null;
        let hit: RegExpExecArray | null;
        if ((hit = m(new RegExp(`${P}Search your memory for: ([^\\n.]+)`)))) {
            call = { name: "eidnara_search", input: { query: (hit[1] as string).trim() } };
        } else if ((hit = m(new RegExp(`${P}Open the file ([A-Za-z0-9._/+@-]+) `)))) {
            call = { name: "read", input: isOpenCode ? { filePath: hit[1] } : { path: hit[1] } };
        } else if ((hit = m(new RegExp(`${P}Write the note: ([^\\n]+)`)))) {
            call = { name: "eidnara_note", input: { action: "write", content: (hit[1] as string).trim() } };
        } else if (m(new RegExp(`${P}Show your notes\\.`))) {
            call = { name: "eidnara_note", input: { action: "read" } };
        } else if ((hit = m(new RegExp(`${P}Keep this to-do list: ([^\\n]+)`)))) {
            const items = (hit[1] as string).split(";").map((x) => x.trim()).filter(Boolean);
            call = {
                name: "todowrite",
                input: {
                    todos: items.map((content, i) => ({
                        content,
                        status: i === 0 ? "in_progress" : "pending",
                        priority: "medium",
                        id: `t${i + 1}`,
                    })),
                },
            };
        } else if ((hit = m(new RegExp(`${P}Record the rejected approach: ([^|\\n]+)\\|([^|\\n]+)\\|([^\\n]+)`)))) {
            call = {
                name: "eidnara_memory",
                input: {
                    action: "create",
                    category: "REJECTED_APPROACH",
                    antiMemory: {
                        trigger: (hit[1] as string).trim(),
                        rejectedStrategy: (hit[2] as string).trim(),
                        rejectionReason: (hit[3] as string).trim(),
                    },
                },
            };
        } else if ((hit = m(new RegExp(`${P}Archive the memory: (mem_[0-9a-f]+)`)))) {
            call = { name: "eidnara_memory", input: { action: "archive", objectId: hit[1], reason: "the repository no longer holds what it names" } };
        } else if ((hit = m(new RegExp(`${P}Get the memory: (mem_[0-9a-f]+)`)))) {
            call = { name: "eidnara_memory", input: { action: "get", objectIds: [hit[1]] } };
        } else if (m(new RegExp(`${P}Run the project check as my rules say\\.`))) {
            // The scripted agent does what the request's own text tells it: the first rule of the request that
            // gives the check's command decides the command.
            const all = `${sys}\n${JSON.stringify(body.messages ?? [])}`;
            const rule = /Run (\S+(?: [a-z-]+)?) before every commit/.exec(all);
            if (rule) {
                const command = rule[1] as string;
                call = { name: "bash", input: isOpenCode ? { command, description: "the project check" } : { command } };
            }
        }
        if (call && results.length === 0 && last.role === "user" && out.capture.caller === "conversation" && out.reply.status === 200) {
            toolCalls += 1;
            log(TOOL_LOG, { userAgent: out.capture.userAgent, scriptedCall: call });
            out.reply = {
                status: 200,
                headers: { "content-type": "application/vnd.amazon.eventstream" },
                body: Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h210_${toolCalls}`, name: call.name } } }),
                    encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: JSON.stringify(call.input) } } }),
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
