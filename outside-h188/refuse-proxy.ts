// Seat h188's refusing forward proxy. It stands in the proxy variables of every process the seat starts.
// It logs the first request line and Host header of each connection, answers 403, forwards nothing and
// opens no outbound socket. Run: bun refuse-proxy.ts <port> <logfile>
import { appendFileSync } from "node:fs";
import { createServer } from "node:net";

const port = Number(process.argv[2]);
const logFile = process.argv[3] as string;
const log = (line: string) => appendFileSync(logFile, `${new Date().toISOString()} ${line}\n`);
const body = "refused by seat h188 proxy\n";

const server = createServer((socket) => {
    let head = "";
    let answered = false;
    socket.on("data", (chunk) => {
        if (answered) return;
        head += chunk.toString("latin1");
        const end = head.indexOf("\r\n");
        if (end < 0 && head.length < 8192) return;
        answered = true;
        const requestLine = head.slice(0, end < 0 ? 200 : end);
        const host = /\r\nHost: ([^\r\n]+)/i.exec(head)?.[1] ?? "";
        log(`REFUSED peer=${socket.remoteAddress}:${socket.remotePort} line=${JSON.stringify(requestLine)} host=${JSON.stringify(host)}`);
        socket.end(`HTTP/1.1 403 Forbidden\r\nContent-Length: ${body.length}\r\nConnection: close\r\n\r\n${body}`);
    });
    socket.on("error", () => undefined);
});
server.listen(port, "127.0.0.1", () => log(`LISTENING 127.0.0.1:${port} pid=${process.pid}`));
