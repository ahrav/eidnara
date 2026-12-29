// h268-proxy.ts: the outside seat h268's forward proxy (after seat h232's, without its TLS refuser). Nothing leaves
// this host through it: a CONNECT to a loopback address is tunnelled to that address, every other CONNECT and every
// plain proxied request is answered with 403. Every call is logged.
import { appendFileSync } from "node:fs";
import { connect, createServer, type Socket } from "node:net";

const LOG = process.env.H268_PROXY_LOG ?? "proxy.log";
const PORT = Number(process.env.H268_PROXY_PORT ?? 18268);
const log = (entry: Record<string, unknown>): void => appendFileSync(LOG, `${JSON.stringify({ t: new Date().toISOString(), ...entry })}\n`);
const REFUSAL = JSON.stringify({ type: "error", error: { type: "h268_proxy_refused", message: "refused locally by the proxy of seat h268" } });
const LOOPBACK = new Set(["127.0.0.1", "localhost", "::1", "[::1]"]);
const refuse = (client: Socket): void => {
    client.end(`HTTP/1.1 403 Forbidden\r\ncontent-type: application/json\r\ncontent-length: ${REFUSAL.length}\r\nconnection: close\r\n\r\n${REFUSAL}`);
};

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
            refuse(client);
            return;
        }
        const at = target.lastIndexOf(":");
        const host = target.slice(0, at);
        const port = Number(target.slice(at + 1));
        if (!LOOPBACK.has(host)) {
            log({ kind: "connect-refused", target, status: 403 });
            refuse(client);
            return;
        }
        log({ kind: "connect", target, to: "loopback-tunnel" });
        const upstream = connect({ host: "127.0.0.1", port });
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
server.listen(PORT, "127.0.0.1", () => log({ kind: "listening", port: PORT, pid: process.pid }));
