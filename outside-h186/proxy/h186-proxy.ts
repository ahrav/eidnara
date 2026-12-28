// h186-proxy.ts: the forward proxy of outside seat h186. Nothing leaves this host through it.
// A CONNECT to a loopback address is tunnelled to that address. A CONNECT to any other host is answered by a TLS
// server of this program (a certificate of the seat's own authority) that answers every request with 403. A plain
// proxied request to another host is answered with 403. Every call is logged, one JSON line each.
import { appendFileSync } from "node:fs";
import { connect, createServer, type Socket } from "node:net";

const LOG = process.env.H186_PROXY_LOG ?? "proxy.log";
const PORT = Number(process.env.H186_PROXY_PORT ?? 18186);
const TLS_PORT = PORT + 1;
const CERT = process.env.H186_PROXY_CERT ?? "leaf.pem";
const KEY = process.env.H186_PROXY_KEY ?? "leaf.key";

function log(entry: Record<string, unknown>): void {
    appendFileSync(LOG, `${JSON.stringify({ t: new Date().toISOString(), ...entry })}\n`);
}

const REFUSAL = JSON.stringify({
    type: "error",
    error: { type: "h186_proxy_refused", message: "refused locally by the proxy of seat h186" },
});

Bun.serve({
    hostname: "127.0.0.1",
    port: TLS_PORT,
    tls: { cert: Bun.file(CERT), key: Bun.file(KEY) },
    async fetch(request) {
        const body = await request.arrayBuffer();
        log({
            kind: "answered-locally",
            method: request.method,
            url: request.url,
            host: request.headers.get("host"),
            bytes: body.byteLength,
            status: 403,
        });
        return new Response(REFUSAL, { status: 403, headers: { "content-type": "application/json" } });
    },
});

const LOOPBACK = new Set(["127.0.0.1", "localhost", "::1", "[::1]"]);

const server = createServer((client: Socket) => {
    let head = Buffer.alloc(0);
    const onData = (chunk: Buffer): void => {
        head = Buffer.concat([head, chunk]);
        const end = head.indexOf("\r\n\r\n");
        if (end < 0 && head.length < 65536) return;
        client.off("data", onData);
        const line = head.subarray(0, Math.max(0, head.indexOf("\r\n"))).toString("latin1");
        const [method, target] = line.split(" ");
        if (method !== "CONNECT" || !target) {
            log({ kind: "plain-request-refused", line: line.slice(0, 300), status: 403 });
            client.end(
                `HTTP/1.1 403 Forbidden\r\ncontent-type: application/json\r\ncontent-length: ${REFUSAL.length}\r\nconnection: close\r\n\r\n${REFUSAL}`,
            );
            return;
        }
        const at = target.lastIndexOf(":");
        const host = target.slice(0, at);
        const port = Number(target.slice(at + 1));
        const local = LOOPBACK.has(host);
        log({ kind: "connect", target, to: local ? "loopback-tunnel" : "local-tls-refuser" });
        const upstream = connect(local ? { host: "127.0.0.1", port } : { host: "127.0.0.1", port: TLS_PORT });
        upstream.on("connect", () => {
            client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
            const rest = head.subarray(end + 4);
            if (rest.length > 0) upstream.write(rest);
            client.pipe(upstream);
            upstream.pipe(client);
        });
        const close = (): void => {
            client.destroy();
            upstream.destroy();
        };
        upstream.on("error", close);
        client.on("error", close);
        upstream.on("close", close);
        client.on("close", close);
    };
    client.on("data", onData);
    client.on("error", () => client.destroy());
});
server.listen(PORT, "127.0.0.1", () => log({ kind: "listening", port: PORT, tls_port: TLS_PORT, pid: process.pid }));
