// A forward proxy of seat h156: every call that leaves this host is refused and logged.
// Loopback targets are tunnelled; every other host gets 403 and one log line.
// Usage: node refuse-proxy.mjs <port> <logfile>
import http from "node:http";
import net from "node:net";
import { appendFileSync } from "node:fs";

const port = Number(process.argv[2]);
const logFile = process.argv[3];
const LOOPBACK = new Set(["127.0.0.1", "localhost", "::1", "[::1]"]);
const log = (line) => appendFileSync(logFile, `${new Date().toISOString()} ${line}\n`);

const server = http.createServer((req, res) => {
    let host = "";
    try {
        host = new URL(req.url).hostname;
    } catch {
        host = (req.headers.host ?? "").split(":")[0];
    }
    if (!LOOPBACK.has(host)) {
        log(`REFUSED ${req.method} ${host} ${req.url.slice(0, 200)}`);
        res.writeHead(403, { "content-type": "text/plain" });
        res.end("refused by the seat's proxy: no call leaves this host\n");
        return;
    }
    log(`LOOPBACK ${req.method} ${req.url.slice(0, 200)}`);
    const target = new URL(req.url);
    const upstream = http.request(
        {
            host: target.hostname,
            port: target.port || 80,
            path: target.pathname + target.search,
            method: req.method,
            headers: req.headers,
        },
        (up) => {
            res.writeHead(up.statusCode ?? 502, up.headers);
            up.pipe(res);
        },
    );
    upstream.on("error", () => {
        res.writeHead(502);
        res.end();
    });
    req.pipe(upstream);
});

server.on("connect", (req, socket) => {
    const [host, portText] = req.url.split(":");
    if (!LOOPBACK.has(host)) {
        log(`REFUSED CONNECT ${req.url}`);
        socket.end("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\nconnection: close\r\n\r\n");
        return;
    }
    log(`LOOPBACK CONNECT ${req.url}`);
    const upstream = net.connect(Number(portText), host, () => {
        socket.write("HTTP/1.1 200 Connection Established\r\n\r\n");
        upstream.pipe(socket);
        socket.pipe(upstream);
    });
    upstream.on("error", () => socket.destroy());
    socket.on("error", () => upstream.destroy());
});

server.listen(port, "127.0.0.1", () => log(`LISTEN 127.0.0.1:${port}`));
