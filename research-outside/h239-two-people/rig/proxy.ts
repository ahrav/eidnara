// Seat h239's proxy and scripted model, one process a person: seat h208's file (origin/eid-outside/eid-1/outside-h208-ergonomics) with one line added (inputTokens). Run with Bun 1.3.14. h208's head follows.
// Seat h208's own proxy and scripted model, one process a person. Run with Bun 1.3.14. Adapted from seat h206's rig
// (origin/eid-outside/eid-1/outside-h206-usability, research-outside/h206-other-branch/rig/proxy.ts), which follows h198's and h185's.
//
// It stands between every process of the seat's product runs and the network:
//   - a CONNECT proxy on 127.0.0.1:$H208_PROXY_PORT (HTTPS_PROXY / HTTP_PROXY / ALL_PROXY of the harness);
//   - Bedrock's public host is answered locally, over TLS with a certificate made here (NODE_EXTRA_CA_CERTS),
//     by a scripted model (the repository's own BedrockPeer, with the seat's script);
//   - every other host is refused with 403 and written down.
// Every CONNECT and every model request is appended to a JSONL log.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { connect, createServer, type Socket } from "node:net";
import { join } from "node:path";

const SRC = process.env.H208_SRC ?? "/data/tsw/tmp/h208.Ni8ZSD/repo";
const DIR = process.env.H208_PROXY_DIR ?? "/home/tsw/research/outside/proxy";
const PORT = Number(process.env.H208_PROXY_PORT ?? "18206");
const CTL = process.env.H208_CTL ?? "/home/tsw/research/outside/rig/script.json";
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

interface Rule {
    quote: string;
    category?: string;
    lifetime?: string;
    replacesKey?: string;
}
interface Review {
    /** Words of the stored statement the scripted reviewer reads as changed. */
    statement: string;
    effect: "replaced" | "narrowed" | "moot" | "ended";
    /** Words of a later message of the user, copied exactly, that the scripted reviewer cites. */
    sentence: string;
    speaker?: "user" | "other";
    confidence?: "high" | "low";
}
interface Script {
    rules: Rule[];
    reviews: Review[];
}
const script = (): Script => {
    try {
        const parsed = JSON.parse(readFileSync(CTL, "utf8")) as Partial<Script>;
        return { ...parsed, rules: parsed.rules ?? [], reviews: parsed.reviews ?? [] } as Script;
    } catch {
        return { rules: [], reviews: [] };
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
interface Asked {
    system: string;
    messages: string;
    lastUser: string;
}
const SESSION_REVIEW = "You check whether the stored statements of a coding project still hold";
const STAGE_ONE = "You screen one stored memory of a coding project";
/** What kind of call a request is, by its fixed instructions. */
const kindOf = (caller: string, request: Asked): string => {
    if (request.system.includes("You are a title generator")) return "title";
    if (request.system.includes(SESSION_REVIEW)) return "review_session";
    if (request.system.includes(STAGE_ONE)) return "review_stage1";
    if (`${request.system}\n${request.messages}`.includes('{"v":1,"step":'))
        return "review_stage2";
    return caller;
};
const jsonOf = (text: string): Record<string, unknown> => {
    try {
        return JSON.parse(text.slice(text.indexOf("{"))) as Record<string, unknown>;
    } catch {
        return {};
    }
};
const textOf = (value: unknown): string => (typeof value === "string" ? value : JSON.stringify(value ?? ""));

let answers = 0;
peer.says = (caller: string, request: Asked) => {
    const s = script();
    const kind = kindOf(caller, request);
    if (kind === "title") return "Harbour notes";
    if (kind === "review_session") {
        // Added 15:16 UTC for one check: a provider that answers a session review outside the closed form.
        if ((s as unknown as { failSessionReview?: boolean }).failSessionReview) return "I am sorry, I cannot help with that.";
        const state = jsonOf(request.lastUser);
        const statements = (state.statements ?? []) as { id: string; text?: string }[];
        const messages = (state.messages ?? []) as { id: string; text?: string }[];
        const changes: Record<string, string>[] = [];
        for (const review of s.reviews) {
            const statement = statements.find((x) => textOf(x.text).includes(review.statement));
            const message = [...messages].reverse().find((x) => textOf(x.text).includes(review.sentence));
            if (!statement || !message) continue;
            changes.push({
                statement: statement.id,
                effect: review.effect,
                message: message.id,
                sentence: review.sentence,
                speaker: review.speaker ?? "user",
                confidence: review.confidence ?? "high",
            });
        }
        return JSON.stringify({ changes });
    }
    if (kind === "review_stage1") {
        const state = jsonOf(request.lastUser);
        const memory = textOf((state.memory as { text?: unknown } | undefined)?.text ?? state.memory);
        const later = (state.later ?? []) as { id: string; text?: string }[];
        for (const review of s.reviews) {
            if (!memory.includes(review.statement)) continue;
            const hit = later.find((x) => textOf(x.text).includes(review.sentence));
            if (!hit) continue;
            return JSON.stringify({
                strongest: hit.id,
                relation: review.effect === "narrowed" ? "adds" : "replaces",
                changes: "yes",
                work_ended: review.effect === "ended" ? "yes" : "no",
            });
        }
        return JSON.stringify({ strongest: "none", relation: "unrelated", changes: "no", work_ended: "no" });
    }
    if (kind === "review_stage2") {
        // The memory template: retire on the first alias whose quoted text holds a scripted sentence.
        const all = `${request.system}\n${request.messages}`;
        for (const review of s.reviews) {
            const at = all.indexOf(review.sentence);
            if (at < 0 || !all.includes(review.statement)) continue;
            // Each reference's bytes sit between the host lines [ref-N TOKEN] and [/ref-N TOKEN]; ref-1 is the memory.
            const blocks = [...all.matchAll(/\[(ref-\d+) ([^\]\n]+)\]([\s\S]*?)\[\/\1 \2\]/g)];
            const memory = blocks.find((b) => b[1] === "ref-1");
            if (memory && !(memory[3] as string).includes(review.statement)) continue;
            const hit = blocks.find((b) => b[1] !== "ref-1" && (b[3] as string).includes(review.sentence));
            const name = hit ? (hit[1] as string) : undefined;
            if (!name) continue;
            return JSON.stringify({
                v: 1,
                step: {
                    kind: "propose",
                    action: "retire",
                    contradictions: [{ alias: name }],
                    limitations: [],
                    uncertainty: "low",
                },
            });
        }
        return JSON.stringify({ v: 1, step: { kind: "propose", action: "no_change", limitations: [], uncertainty: "low" } });
    }
    // Added by seat h239 for the fold check: a summary of every five presented lines, each line cut at 70 bytes.
    if (caller === "history_summarizer") {
        const open = request.messages.indexOf("<new_messages>");
        const close = request.messages.indexOf("</new_messages>", open);
        const lines: [number, number, string][] = [];
        if (open >= 0 && close >= 0) {
            for (const line of request.messages.slice(open + "<new_messages>".length, close).split("\n")) {
                const m = /^\[(\d+)(?:-(\d+))?\] [^:]*: (.*)$/.exec(line);
                const last = lines.at(-1);
                if (m && (last === undefined || Number(m[1]) === last[1] + 1)) {
                    const cut = (m[3] as string).replace(/\u00ab[^\u00bb]*\u00bb/g, "").replace(/[<>&]/g, " ").slice(0, 70);
                    lines.push([Number(m[1]), m[2] === undefined ? Number(m[1]) : Number(m[2]), cut]);
                }
            }
        }
        if (lines.length > 0) {
            let segments = "";
            for (let i = 0; i < lines.length; i += 5) {
                const group = lines.slice(i, i + 5);
                const start = (group[0] as [number, number, string])[0];
                const end = (group.at(-1) as [number, number, string])[1];
                const said = group.map((g) => g[2]).join("; ");
                segments += `<history_segment start="${start}" end="${end}" title="messages ${start} to ${end}" episode_type="feature" importance="50"><p1>${said}</p1><p2>${said}</p2><p3>messages ${start} to ${end}</p3><p4 /></history_segment>`;
            }
            const next = (lines.at(-1) as [number, number, string])[1] + 1;
            return `<output><history_segments>${segments}</history_segments><meta><unprocessed_from>${next}</unprocessed_from></meta></output>`;
        }
    }
    if (caller === "conversation") {
        // Added by seat h239 for one check: the script can raise the input tokens a conversation answer reports (a fold).
        peer.conversationInputTokens = Number((s as unknown as { inputTokens?: number }).inputTokens ?? 3000);
        answers += 1;
        // Added by seat h239 for the fold check: "FILL <kilobytes> <word>" is answered with that much prose.
        const fill = /FILL (\d+) (\w+)/.exec(request.lastUser);
        if (fill) {
            const sentence = `The ${fill[2]} ledger lists the berth, the tide and the pilot for each ship that came in. `;
            return sentence.repeat(Math.ceil((Number(fill[1]) * 1024) / sentence.length));
        }
        return `Understood. (scripted answer ${answers})`;
    }
    if (caller === "memory_capture") {
        // Added by seat h206 for one check: a provider whose capture answer is no JSON, so that the message waits.
        if ((s as unknown as { captureFails?: boolean }).captureFails) return "I am sorry, I cannot help with that.";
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
                    .map(({ quote, category, lifetime, replacesKey }) => {
                        const target =
                            replacesKey === undefined
                                ? undefined
                                : existing.find(
                                      (e) => e.can_replace && !used.has(e.id) && e.content.includes(replacesKey),
                                  );
                        if (target) used.add(target.id);
                        return {
                            category: category ?? "PROJECT_RULES",
                            content: quote,
                            quote,
                            speaker: "user",
                            ...(lifetime ? { lifetime } : {}),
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
const scripted = peer.says as (caller: string, request: Asked) => string | undefined;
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
        transport: captured.transport,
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
console.log(`h208 proxy on http://127.0.0.1:${PORT}; certificate ${certFile}; logs in ${DIR}`);

// Added 14:10 UTC (after seat h185's rig): where a typed message asks in these words, the scripted model calls the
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
        const sys = ((body.system ?? []) as { text?: string }[]).map((b) => b.text ?? "").join("\n");
        const plain = !sys.includes(SESSION_REVIEW) && !sys.includes(STAGE_ONE) && !sys.includes("Extract durable project memory");
        const typedText = blocks.map((b) => b.text ?? "").join("\n");
        const asked = plain ? /^(?:§\d+§ )?Search your memory for: ([^\n.]+)/.exec(typedText) : null;
        // Added by seat h206: "Open the file <path> ..." has the scripted model call the harness's own `read` tool.
        const opened = plain && !asked ? /(?:^|\n)(?:§\d+§ )?Open the file ([A-Za-z0-9._\/+@-]+) /.exec(typedText) : null;
        const isOpenCode = String(out.capture.userAgent ?? "").toLowerCase().includes("opencode");
        // Added by seat h208: the script's `tools` rows. Where a typed message holds the row's `when` words, the
        // scripted model calls the named tool of the product with the row's input (as an agent asked to record a
        // rejected approach calls `eidnara_memory`).
        const rows = ((script() as unknown as { tools?: { when: string; name: string; input: unknown }[] }).tools ?? []);
        const scriptedTool = plain && !asked && !opened ? rows.find((row) => typedText.includes(row.when)) : undefined;
        const call = scriptedTool
            ? { name: scriptedTool.name, input: scriptedTool.input as Record<string, unknown> }
            : asked
            ? { name: "eidnara_search", input: { query: (asked[1] as string).trim() } }
            : opened
              ? { name: "read", input: isOpenCode ? { filePath: opened[1] as string } : { path: opened[1] as string } }
              : null;
        if (call && results.length === 0 && last.role === "user" && out.capture.caller === "conversation" && out.reply.status === 200) {
            toolCalls += 1;
            out.reply = {
                status: 200,
                headers: { "content-type": "application/vnd.amazon.eventstream" },
                body: Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: `tooluse_h208_${toolCalls}`, name: call.name } } }),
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
