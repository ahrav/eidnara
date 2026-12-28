// A refusing forward proxy of seat h182: logs every request line it is given and answers 403.
// It forwards nothing and opens no outbound socket. Run: bun refuse-proxy.ts <port> <logfile>
import { appendFileSync } from "node:fs";
import { createServer } from "node:net";

const port = Number(process.argv[2]);
const logFile = process.argv[3];
const log = (line: string) => appendFileSync(logFile, `${new Date().toISOString()} ${line}\n`);

const server = createServer((socket) => {
    let head = "";
    socket.on("data", (chunk) => {
        if (head.includes("\r\n")) return;
        head += chunk.toString("latin1");
        const end = head.indexOf("\r\n");
        if (end < 0 && head.length < 8192) return;
        const requestLine = head.slice(0, end < 0 ? 200 : end);
        const host = /\r\nHost: ([^\r\n]+)/i.exec(head)?.[1] ?? "";
        log(`REFUSED peer=${socket.remoteAddress}:${socket.remotePort} line=${JSON.stringify(requestLine)} host=${JSON.stringify(host)}`);
        socket.end("HTTP/1.1 403 Forbidden\r\nContent-Length: 27\r\nConnection: close\r\n\r\nrefused by seat h182 proxy\n");
    });
    socket.on("error", () => undefined);
});
server.listen(port, "127.0.0.1", () => log(`LISTENING 127.0.0.1:${port} pid=${process.pid}`));
