// The service of an outside seat (h459), written from the head comment of
// `crates/portable-conformance/examples/live_question.rs` alone: one request a connection, a JSON line of `ask`,
// `person` and `key`; one JSON line back. A state file says what it holds and what befalls it.
//
// usage: bun svc.ts <port> <state.json> <log file>
//
// state.json:
//   records: [{key, revision, text}]            what the service holds
//   readers: {"<person>": null | ["<key>",...]}  null reads every record; a person with no entry is denied
//   all:     boolean                              the word `all` of the answer to `records`
//   rules:   [{ask, nth?, do, raw?, ms?}]        what befalls the request of that name (the nth of its kind, from 1;
//                                                 no nth is every one): do = close | hold | raw | delay | denied
//   after:   [{ask, nth?, first?, set?, delete?, deny?, run?}]  a change made once, behind the answer to that request
//                                                 (with first: true, ahead of the answer and of its making):
//                                                 set a record, delete a key, end a person's access, run a command
import { appendFileSync, readFileSync } from "node:fs";
import { createServer } from "node:net";
import { spawnSync } from "node:child_process";

type Rec = { key: string; revision: number | string; text: string };
type Rule = { ask: string; nth?: number; do: string; raw?: string; ms?: number };
type After = { ask: string; nth?: number; first?: boolean; set?: Rec; delete?: string; deny?: string; run?: string[]; done?: boolean };
type State = { records: Rec[]; readers: Record<string, string[] | null>; all: boolean; rules?: Rule[]; after?: After[] };

const [port, statePath, logPath] = process.argv.slice(2);
if (!port || !statePath || !logPath) {
    console.error("usage: bun svc.ts <port> <state.json> <log file>");
    process.exit(2);
}
const state = JSON.parse(readFileSync(statePath, "utf8")) as State;
const seen: Record<string, number> = {};
const log = (entry: object) => appendFileSync(logPath, `${JSON.stringify({ t_ms: Date.now(), ...entry })}\n`);

function answer(ask: string, person: string, key: string | null): unknown {
    if (!(person in state.readers)) return "denied";
    const keys = state.readers[person];
    const may = (record: Rec) => keys === null || keys.includes(record.key);
    if (ask === "access") return { given: null };
    if (ask === "records") return { given: { records: state.records.filter(may), all: state.all } };
    if (ask === "record") return { given: state.records.find((record) => record.key === key && may(record)) ?? null };
    return "denied";
}

function change(ask: string, nth: number, first = false): void {
    for (const after of state.after ?? []) {
        if (after.done || after.ask !== ask || (after.nth !== undefined && after.nth !== nth) || (after.first ?? false) !== first) continue;
        after.done = true;
        if (after.set) {
            const at = state.records.findIndex((record) => record.key === after.set?.key);
            if (at < 0) state.records.push(after.set);
            else state.records[at] = after.set;
        }
        if (after.delete) state.records = state.records.filter((record) => record.key !== after.delete);
        if (after.deny) delete state.readers[after.deny];
        if (after.run) {
            const [program, ...args] = after.run;
            const ran = spawnSync(program ?? "true", args, { encoding: "utf8" });
            log({ ran: after.run[0], status: ran.status, stdout: ran.stdout.slice(0, 400), stderr: ran.stderr.slice(0, 400) });
        }
    }
}

const server = createServer((socket) => {
    let line = "";
    let taken = false;
    socket.on("error", () => {});
    socket.on("data", (part) => {
        if (taken) return;
        line += part.toString("utf8");
        const end = line.indexOf("\n");
        if (end < 0) return;
        taken = true;
        let asked: { ask?: string; person?: string; key?: string | null };
        try {
            asked = JSON.parse(line.slice(0, end));
        } catch {
            log({ bad_line: line.slice(0, 200) });
            socket.destroy();
            return;
        }
        const ask = asked.ask ?? "";
        const nth = (seen[ask] = (seen[ask] ?? 0) + 1);
        const rule = (state.rules ?? []).find((rule) => rule.ask === ask && (rule.nth === undefined || rule.nth === nth));
        change(ask, nth, true);
        const said = JSON.stringify(answer(ask, asked.person ?? "", asked.key ?? null));
        const send = (text: string, what: string) => {
            log({ ask, nth, person: asked.person, key: asked.key ?? null, did: what, bytes: Buffer.byteLength(text) });
            socket.end(text, () => change(ask, nth));
        };
        if (!rule) return send(`${said}\n`, "answered");
        if (rule.do === "close") {
            log({ ask, nth, person: asked.person, key: asked.key ?? null, did: "closed with no line" });
            socket.destroy();
            change(ask, nth);
        } else if (rule.do === "hold") {
            log({ ask, nth, person: asked.person, key: asked.key ?? null, did: "held with no answer" });
        } else if (rule.do === "raw") {
            send(rule.raw ?? "", "raw");
        } else if (rule.do === "delay") {
            setTimeout(() => send(`${said}\n`, `answered behind ${rule.ms} ms`), rule.ms ?? 0);
        } else if (rule.do === "denied") {
            send('"denied"\n', "denied by rule");
        } else {
            send(`${said}\n`, "answered");
        }
    });
});
server.listen(Number(port), "127.0.0.1", () => log({ listening: Number(port) }));
