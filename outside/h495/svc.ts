// Seat h495's service for the example `live_question`: a host's own system that holds a corpus's records for one
// person, in the example's form (one request a connection, a JSON line of `ask`, `person` and `key`; one JSON line back).
// Run: bun svc.ts <port> <count of records to hold> [<log file>] [<corpus directory>]
// It answers `access` with she-may-read, `records` with every record it holds and `all: true`, and `record` with the
// record of that key as it stands. For the prototype's example it also answers `best`, a request that carries `terms`
// and `most`: the records that hold a term, those that hold the most distinct terms first (in the lowered text,
// inside a longer word too), then the lower key in byte order, at most `most`, with `all: true`, since it ranked every
// record it holds. It writes one line a request to its log: the ask, the count and the bytes given.
import { appendFileSync, readFileSync } from "node:fs";
import { createServer } from "node:net";
import { count } from "./terms";

const [port, most, log, corpus = "corpus"] = process.argv.slice(2);
if (!port || !most) throw new Error("usage: bun svc.ts <port> <count of records to hold> [<log file>] [<corpus directory>]");
const home = "/home/tsw/research/outside";
const all: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/${corpus}/records.json`, "utf8"));
const held = all.slice(0, Number(most)).map((record) => ({ key: record.key, revision: 1, text: record.text }));
const lowered = held.map((record) => record.text.toLowerCase());
const byKey = new Map(held.map((record) => [record.key, record]));
const note = (line: string) => (log ? appendFileSync(log, `${line}\n`) : console.log(line));

function best(terms: string[], atMost: number) {
    const counted: [number, number][] = [];
    for (let at = 0; at < held.length; at++) {
        const holds = count(lowered[at], terms);
        if (holds > 0) counted.push([holds, at]);
    }
    counted.sort((a, b) => b[0] - a[0] || (held[a[1]].key < held[b[1]].key ? -1 : 1));
    return counted.slice(0, atMost).map(([, at]) => held[at]);
}

createServer((socket) => {
    let pending = "";
    socket.on("data", (part) => {
        pending += part.toString("utf8");
        const end = pending.indexOf("\n");
        if (end < 0) return;
        const request = JSON.parse(pending.slice(0, end));
        let given: unknown = null;
        let gave = "";
        if (request.ask === "records") {
            given = { records: held, all: true };
            gave = String(held.length);
        }
        if (request.ask === "record") {
            given = byKey.get(request.key) ?? null;
            gave = request.key;
        }
        if (request.ask === "best") {
            const records = best(request.terms, request.most);
            given = { records, all: true };
            gave = `${records.length} for ${JSON.stringify(request.terms)} at most ${request.most}`;
        }
        const line = `${JSON.stringify({ given })}\n`;
        note(`${request.ask} ${gave} ${line.length}`);
        socket.end(line);
    });
    socket.on("error", () => {});
}).listen(Number(port), "127.0.0.1", () => note(`listening ${port} with ${held.length} records`));
