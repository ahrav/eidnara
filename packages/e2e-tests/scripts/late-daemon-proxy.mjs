// A local proxy for the seat h167: it stands in the way of every call that leaves this host from a
// cell. CONNECT to an Anthropic host is opened with a certificate of this seat's own and answered
// here (a made-up answer, or a capture extraction for the made-up rules); every other outside host
// is refused with 403. Loopback targets are refused as well: the cells reach them directly
// (NO_PROXY). Each call is one JSON line in the log. A reset tunnel is logged and nothing ends.
//
// Run: node proxy.mjs <port> <log> <ca-dir>
import fs from "node:fs";
import http from "node:http";
import net from "node:net";
import tls from "node:tls";

const [port, logPath, caDir] = process.argv.slice(2);
const log = fs.createWriteStream(logPath, { flags: "a" });
const note = (entry) => log.write(`${JSON.stringify({ at: new Date().toISOString(), ...entry })}\n`);

const ANSWERED = new Set(["api.anthropic.com"]);
const secure = tls.createSecureContext({
    key: fs.readFileSync(`${caDir}/leaf.key`),
    cert: fs.readFileSync(`${caDir}/leaf.pem`),
});

const textOf = (content) =>
    typeof content === "string"
        ? content
        : Array.isArray(content)
          ? content.map((part) => (part?.type === "text" ? (part.text ?? "") : "")).join("")
          : "";

/** The extraction for a capture prompt: each message of the user that begins "Rule h167" is a rule. */
function answerFor(body) {
    const system = JSON.stringify(body.system ?? "");
    const last = textOf((body.messages ?? []).filter((m) => m.role === "user").at(-1)?.content);
    if (system.includes("Extract durable project memory") && last.includes('"existing_memories"')) {
        let sources = [];
        try {
            sources = JSON.parse(last.slice(last.indexOf("{"))).messages ?? [];
        } catch {}
        return JSON.stringify({
            version: 1,
            decisions: sources.map((source) => ({
                message_id: source.id,
                memories:
                    source.role === "user" && /^Rule h167/.test(source.text)
                        ? [{ category: "PROJECT_RULES", content: source.text, quote: source.text, speaker: "user" }]
                        : [],
            })),
        });
    }
    return "Noted by the seat's proxy.";
}

const RULES = ["Rule h167 one:", "Rule h167 two:", "Rule h167 three:"];
/** What a cell counts of a request: whether it is a capture prompt or a title, the rules among a capture prompt's
 * sources, and the rules in the last project-memory block of any other request. */
function seen(body, raw) {
    const system = JSON.stringify(body.system ?? "");
    const last = textOf((body.messages ?? []).filter((m) => m.role === "user").at(-1)?.content);
    const capture = system.includes("Extract durable project memory") && last.includes('"existing_memories"');
    const title = system.includes("title generator");
    let sources = [];
    if (capture) {
        try {
            sources = (JSON.parse(last.slice(last.indexOf("{"))).messages ?? [])
                .filter((source) => source.role === "user")
                .map((source) => RULES.findIndex((rule) => source.text.startsWith(rule)) + 1)
                .filter((rule) => rule > 0);
        } catch {}
    }
    // The block stands in the messages; the guidance in the system prompt names the tag as well.
    const blockOf = (text) => {
        const end = text.lastIndexOf("</project-memory>");
        const start = text.lastIndexOf("<project-memory>", end);
        return end < 0 || start < 0 ? "" : text.slice(start, end);
    };
    const block = blockOf(JSON.stringify(body.messages ?? [])) || blockOf(system);
    return {
        capture,
        title,
        capture_rules: sources,
        has_block: block !== "",
        rules_in_block: capture ? 0 : RULES.filter((rule) => block.includes(rule)).length,
        rule_lines: capture ? [] : RULES.map((rule) => block.split(rule).length - 1),
        last_user: last.slice(0, 60),
    };
}

const inner = http.createServer((req, res) => {
    const chunks = [];
    req.on("data", (chunk) => chunks.push(chunk));
    req.on("error", (error) => note({ kind: "inner-request-error", error: String(error) }));
    req.on("end", () => {
        const raw = Buffer.concat(chunks).toString("utf8");
        let body = {};
        try {
            body = JSON.parse(raw);
        } catch {}
        const host = req.headers.host;
        if (req.method !== "POST" || !req.url.startsWith("/v1/messages")) {
            note({ kind: "answered-404", host, method: req.method, url: req.url, bytes: raw.length });
            res.writeHead(404, { "content-type": "application/json" });
            res.end(JSON.stringify({ type: "error", error: { type: "not_found_error", message: "h167 proxy" } }));
            return;
        }
        const text = answerFor(body);
        note({ kind: "answered-locally", host, url: req.url, model: body.model, stream: body.stream === true, bytes: raw.length, ...seen(body, raw) });
        const usage = { input_tokens: 50, output_tokens: 20 };
        const message = { id: "msg_h167", type: "message", role: "assistant", model: body.model ?? "h167" };
        if (body.stream !== true) {
            res.writeHead(200, { "content-type": "application/json" });
            res.end(JSON.stringify({ ...message, content: [{ type: "text", text }], stop_reason: "end_turn", stop_sequence: null, usage }));
            return;
        }
        res.writeHead(200, { "content-type": "text/event-stream", "cache-control": "no-cache" });
        const send = (event, data) => res.write(`event: ${event}\ndata: ${JSON.stringify({ type: event, ...data })}\n\n`);
        send("message_start", { message: { ...message, content: [], stop_reason: null, stop_sequence: null, usage: { input_tokens: 50, output_tokens: 0 } } });
        send("content_block_start", { index: 0, content_block: { type: "text", text: "" } });
        send("content_block_delta", { index: 0, delta: { type: "text_delta", text } });
        send("content_block_stop", { index: 0 });
        send("message_delta", { delta: { stop_reason: "end_turn", stop_sequence: null }, usage: { output_tokens: 20 } });
        send("message_stop", {});
        res.end();
    });
});
inner.on("clientError", (error, socket) => {
    note({ kind: "inner-client-error", error: String(error) });
    socket.destroy();
});

const isLoopback = (host) => host === "localhost" || host === "::1" || /^127\./.test(host);

const proxy = http.createServer((req, res) => {
    // A plain request through the proxy: no outside host is reached.
    let host = req.headers.host ?? "";
    try {
        host = new URL(req.url).hostname;
    } catch {}
    note({ kind: "refused-plain", host, method: req.method, url: req.url });
    res.writeHead(403, { "content-type": "text/plain" });
    res.end("h167 proxy: refused\n");
});
proxy.on("connect", (req, socket) => {
    const [host, targetPort] = req.url.split(":");
    socket.on("error", (error) => note({ kind: "tunnel-reset", host, error: String(error.code ?? error) }));
    if (!ANSWERED.has(host)) {
        note({ kind: isLoopback(host) ? "refused-loopback" : "refused-connect", host, port: targetPort });
        socket.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        return;
    }
    note({ kind: "connect-opened", host, port: targetPort });
    socket.write("HTTP/1.1 200 Connection Established\r\n\r\n");
    const opened = new tls.TLSSocket(socket, { isServer: true, secureContext: secure, ALPNProtocols: ["http/1.1"] });
    opened.on("error", (error) => note({ kind: "tunnel-reset", host, error: String(error.code ?? error) }));
    inner.emit("connection", opened);
});
proxy.on("clientError", (error, socket) => {
    note({ kind: "client-error", error: String(error.code ?? error) });
    socket.destroy();
});
process.on("uncaughtException", (error) => note({ kind: "uncaught", error: String(error?.stack ?? error) }));
process.on("unhandledRejection", (error) => note({ kind: "unhandled", error: String(error) }));
proxy.listen(Number(port), "127.0.0.1", () => note({ kind: "listening", port: Number(port), pid: process.pid }));
