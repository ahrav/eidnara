// Seat h495's service for the example `live_question`: a host's own system that holds the corpus's records for one
// person, in the example's form (one request a connection, a JSON line of `ask`, `person` and `key`; one JSON line back).
// Run: bun svc.ts <port> <count of records to hold> [<log file>]
// It answers `access` with she-may-read, `records` with every record it holds and `all: true`, and `record` with the
// record of that key as it stands. It writes one line a request to its log: the ask, the count and the bytes given.
import { appendFileSync, readFileSync } from "node:fs";
import { createServer } from "node:net";

const [port, most, log] = process.argv.slice(2);
if (!port || !most) throw new Error("usage: bun svc.ts <port> <count of records to hold> [<log file>]");
const home = "/home/tsw/research/outside";
const all: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/corpus/records.json`, "utf8"));
const held = all.slice(0, Number(most)).map((record) => ({ key: record.key, revision: 1, text: record.text }));
const byKey = new Map(held.map((record) => [record.key, record]));
const note = (line: string) => (log ? appendFileSync(log, `${line}\n`) : console.log(line));

createServer((socket) => {
    let pending = "";
    socket.on("data", (part) => {
        pending += part.toString("utf8");
        const end = pending.indexOf("\n");
        if (end < 0) return;
        const request = JSON.parse(pending.slice(0, end));
        let given: unknown = null;
        if (request.ask === "records") given = { records: held, all: true };
        if (request.ask === "record") given = byKey.get(request.key) ?? null;
        const line = `${JSON.stringify({ given })}\n`;
        note(`${request.ask} ${request.ask === "records" ? held.length : request.key ?? ""} ${line.length}`);
        socket.end(line);
    });
    socket.on("error", () => {});
}).listen(Number(port), "127.0.0.1", () => note(`listening ${port} with ${held.length} records`));
