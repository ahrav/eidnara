// h276 rig: a scripted Bedrock converse-stream peer that can answer with tool calls.
// Built on the repository's own test peer pieces (event encoding, scripted summarizer and capture answers).
// The conversation rule: a last user message with lines "CALL <tool> <json>" is answered with those tool calls;
// a last user message that carries tool results is answered with plain text.
import { appendFileSync, copyFileSync, mkdirSync, readFileSync, existsSync, writeFileSync } from "node:fs";
import { createServer as createHttp1Server, type IncomingMessage, type ServerResponse } from "node:http";
import { createServer as createHttp2Server } from "node:http2";
import { createServer as createHttpsServer } from "node:https";
import type { AddressInfo } from "node:net";
import { answer, callerOf, CAPTURED_FACT } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/answers";
import { encodeEvent } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/eventstream";
import { startTlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";

// h464: the scripted capture model also quotes a sentence of a customer file, where a message of the user holds it.
const H464_CAPTURES = [{ category: "CONFIG_VALUES", quote: CAPTURED_FACT }, ...[31, 32, 33, 34, 35, 36, 37, 38, 39].map((d) => ({ category: "CONFIG_VALUES", quote: `Harbor Supply pays within ${d} days.` }))];
const RIG = "/data/tsw/tmp/h464.uaNOgB/rig";
const LOG = `${RIG}/peer.jsonl`;
let callSeq = 0;

interface Block {
    text?: string;
    toolUse?: unknown;
    toolResult?: unknown;
}
interface Body {
    system?: Array<{ text?: string }>;
    messages?: Array<{ role?: string; content?: Block[] }>;
    toolConfig?: { tools?: Array<{ toolSpec?: { name?: string } }> };
}

const textOf = (blocks: Block[] | undefined): string =>
    (blocks ?? [])
        .map((b) => (typeof b.text === "string" ? b.text : ""))
        .filter((t) => t.length > 0)
        .join("\n");

function inputTokens(): number {
    const f = `${RIG}/tokens`;
    if (!existsSync(f)) return 3000;
    return Number(readFileSync(f, "utf8").trim()) || 3000;
}

function reply(path: string, raw: Buffer): { status: number; headers: Record<string, string>; body: Buffer } {
    let body: Body;
    try {
        body = JSON.parse(raw.toString("utf8")) as Body;
    } catch {
        return { status: 400, headers: { "content-type": "application/json" }, body: Buffer.from("{}") };
    }
    const messages = body.messages ?? [];
    const lastUser = [...messages].reverse().find((m) => m.role === "user");
    const request = {
        system: textOf(body.system),
        messages: messages.map((m) => textOf(m.content)).join("\n"),
        lastUser: textOf(lastUser?.content),
    };
    const caller = callerOf(request);
    const tools = (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? "?");
    const isTitle = request.system.includes("You are a title generator");
    const last = messages.at(-1);
    const hasToolResult = (last?.content ?? []).some((b) => b.toolResult !== undefined);
    // h415: a line "THEN <tool> <json>" in the person's last typed message is the call that the model makes in the step
    // that answers the first tool result of that turn (so the call stands in the answer to that result).
    const typedAt = messages.map((m) => m.role === "user" && textOf(m.content).length > 0).lastIndexOf(true);
    const typed = typedAt >= 0 ? textOf(messages[typedAt]?.content) : "";
    const resultsSince = messages.slice(typedAt + 1).filter((m) => (m.content ?? []).some((b) => b.toolResult !== undefined)).length;
    const events: Buffer[] = [encodeEvent("messageStart", { role: "assistant" })];
    let said = "";
    let stop = "end_turn";
    const calls: Array<{ name: string; input: unknown }> = [];
    if (caller === "conversation" && !isTitle && hasToolResult && resultsSince === 1) {
        for (const line of typed.split("\n")) {
            const m = /^THEN (\S+) (.*)$/.exec(line.trim());
            if (m) {
                try {
                    calls.push({ name: m[1] as string, input: JSON.parse(m[2] as string) });
                } catch {
                    calls.push({ name: m[1] as string, input: {} });
                }
            }
        }
    }
    if (caller === "conversation" && !isTitle && !hasToolResult) {
        for (const line of request.lastUser.split("\n")) {
            const m0 = /^CALLB64 (\S+) (\S+)$/.exec(line.trim());
            const m = m0 ? [m0[0], m0[1], Buffer.from(m0[2] as string, "base64").toString("utf8")] : /^CALL (\S+) (.*)$/.exec(line.trim());
            if (m) {
                try {
                    calls.push({ name: m[1] as string, input: JSON.parse(m[2] as string) });
                } catch {
                    calls.push({ name: m[1] as string, input: {} });
                }
            }
        }
    }
    if (calls.length > 0) {
        stop = "tool_use";
        calls.forEach((call, i) => {
            const id = `tooluse_h348_${++callSeq}`;
            events.push(
                encodeEvent("contentBlockStart", {
                    contentBlockIndex: i,
                    start: { toolUse: { toolUseId: id, name: call.name } },
                }),
                encodeEvent("contentBlockDelta", {
                    contentBlockIndex: i,
                    delta: { toolUse: { input: JSON.stringify(call.input) } },
                }),
                encodeEvent("contentBlockStop", { contentBlockIndex: i }),
            );
        });
        said = `tool calls: ${calls.map((c) => c.name).join(",")}`;
    } else {
        said =
            caller === "conversation"
                ? isTitle
                    ? "walk session"
                    : hasToolResult
                      ? echoOr(request.messages, last?.content)
                      : "Understood."
                : answer(caller, request, H464_CAPTURES);
        events.push(
            encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { text: said } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
        );
    }
    const it = caller === "conversation" && !isTitle ? inputTokens() : 10;
    events.push(
        encodeEvent("messageStop", { stopReason: stop }),
        encodeEvent("metadata", {
            usage: { inputTokens: it, outputTokens: 10, totalTokens: it + 10 },
            metrics: { latencyMs: 1 },
        }),
    );
    appendFileSync(
        LOG,
        `${JSON.stringify({ at: new Date().toISOString(), path, caller, isTitle, tools, said: said.slice(0, 2000), body: raw.toString("utf8") })}\n`,
    );
    return {
        status: 200,
        headers: { "content-type": "application/vnd.amazon.eventstream" },
        body: Buffer.concat(events),
    };
}

const serveHttp1 = (req: IncomingMessage, res: ServerResponse): void => {
    const chunks: Buffer[] = [];
    req.on("data", (c: Buffer) => chunks.push(c));
    req.on("end", () => {
        const r = reply(req.url ?? "", Buffer.concat(chunks));
        res.writeHead(r.status, r.headers);
        res.end(r.body);
    });
};

const http1 = createHttp1Server(serveHttp1);
const h2 = createHttp2Server();
h2.on("stream", (stream, headers) => {
    const chunks: Buffer[] = [];
    stream.on("data", (c: Buffer) => chunks.push(c));
    stream.on("error", () => undefined);
    stream.on("end", () => {
        const r = reply(String(headers[":path"] ?? ""), Buffer.concat(chunks));
        if (stream.destroyed) return;
        stream.respond({ ":status": r.status, ...r.headers });
        stream.end(r.body);
    });
});
await Promise.all(
    [http1, h2].map((s) => new Promise<void>((resolve) => s.listen(0, "127.0.0.1", () => resolve()))),
);
const peerLike = {
    async startTls(identity: { key: string; cert: string }): Promise<number> {
        const server = createHttpsServer(identity, serveHttp1);
        await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
        return (server.address() as AddressInfo).port;
    },
};
const front = await startTlsFront(peerLike as any);
mkdirSync(`${RIG}/tls`, { recursive: true });
copyFileSync(front.env.NODE_EXTRA_CA_CERTS as string, `${RIG}/tls/cert.pem`);
writeFileSync(`${RIG}/peer.h1`, `http://127.0.0.1:${(http1.address() as AddressInfo).port}`);
writeFileSync(`${RIG}/peer.h2`, `http://127.0.0.1:${(h2.address() as AddressInfo).port}`);
writeFileSync(`${RIG}/front.proxy`, front.env.HTTPS_PROXY as string);
writeFileSync(`${RIG}/peer.ready`, String(process.pid));
console.log("peer ready", readFileSync(`${RIG}/peer.h2`, "utf8"), front.env.HTTPS_PROXY);
setInterval(() => {
    if (front.refused.length > 0) writeFileSync(`${RIG}/front.refused`, front.refused.join("\n"));
}, 5000);

// A model that repeats what the tool printed, where the person's words asked for it (ECHO-RESULT).
function echoOr(allText: string, blocks: Block[] | undefined): string {
    if (!allText.includes("ECHO-RESULT")) return "The tool ran. I have noted its result.";
    const texts: string[] = [];
    for (const b of blocks ?? []) {
        const tr = b.toolResult as { content?: Array<{ text?: string; json?: unknown }> } | undefined;
        for (const c of tr?.content ?? []) texts.push(c.text ?? JSON.stringify(c.json ?? ""));
    }
    return `The tool printed this: ${texts.join(" ").slice(0, 400)}`;
}
