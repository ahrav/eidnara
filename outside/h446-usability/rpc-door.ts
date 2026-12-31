// Seat h446's copy of seat h403's door to one harness process that a program drives by lines: Pi in `--mode rpc`.
// It starts `sh <launch.sh> <args...>` with pipes, writes every record of the child's stdout, every line of its
// stderr, every command it is asked to send and the child's end to `<out>/<name>.jsonl` with the time, and serves a
// small local HTTP door so that a shell script can send a command, wait for a record and close the input.
//   bun outside/h446-usability/rpc-door.ts --launch <launch.sh> --out <dir> --port <p> [--name rpc] -- <args for the harness>
// Door: POST /send (body: one JSON command), GET /wait?type=<t>[&command=<c>][&method=<m>][&after=<n>][&ms=<ms>],
// GET /n (records so far), POST /eof (close the child's stdin), POST /signal?sig=TERM, GET /alive, POST /quit.
import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

const argv = process.argv.slice(2);
const split = argv.indexOf("--");
const own = split < 0 ? argv : argv.slice(0, split);
const childArgs = split < 0 ? [] : argv.slice(split + 1);
const arg = (name: string, fallback?: string): string => {
    const at = own.indexOf(`--${name}`);
    const value = at < 0 ? fallback : own[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const out = arg("out");
const name = arg("name", "rpc");
mkdirSync(out, { recursive: true });
const file = join(out, `${name}.jsonl`);
type Rec = { n: number; at: string; dir: string; rec?: unknown; text?: string };
const records: Rec[] = [];
const waiters: Array<() => void> = [];
const put = (dir: string, body: { rec?: unknown; text?: string }) => {
    const rec: Rec = { n: records.length, at: new Date().toISOString(), dir, ...body };
    records.push(rec);
    appendFileSync(file, `${JSON.stringify(rec)}\n`);
    for (const wake of waiters.splice(0)) wake();
};

const child = Bun.spawn(["sh", arg("launch"), ...childArgs], { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
put("start", { rec: { pid: child.pid, args: childArgs } });
let exited: number | null = null;
// Records are split on LF alone, as Pi's RPC document asks.
async function pump(stream: ReadableStream<Uint8Array>, dir: string) {
    let held = Buffer.alloc(0);
    for await (const chunk of stream) {
        held = Buffer.concat([held, chunk]);
        for (let at = held.indexOf(10); at >= 0; at = held.indexOf(10)) {
            const line = held.subarray(0, at).toString("utf8").replace(/\r$/, "");
            held = held.subarray(at + 1);
            if (line.length === 0) continue;
            if (dir === "out") {
                try {
                    put("out", { rec: JSON.parse(line) });
                } catch {
                    put("out-not-json", { text: line.slice(0, 4000) });
                }
            } else put(dir, { text: line.slice(0, 4000) });
        }
    }
    if (held.length > 0) put(dir === "out" ? "out-not-json" : dir, { text: held.toString("utf8").slice(0, 4000) });
    put(`${dir}-closed`, {});
}
void pump(child.stdout, "out");
void pump(child.stderr, "err");
void child.exited.then((code) => {
    exited = code;
    put("exit", { rec: { code, signal: child.signalCode } });
});

const matches = (r: Rec, q: URLSearchParams): boolean => {
    const dir = q.get("dir") ?? "out";
    if (r.dir !== dir) return false;
    const rec = (r.rec ?? {}) as Record<string, unknown>;
    for (const key of ["type", "command", "method", "id"]) {
        const want = q.get(key);
        if (want !== null && rec[key] !== want) return false;
    }
    const has = q.get("has");
    return has === null || JSON.stringify(r.rec ?? r.text ?? "").includes(has);
};
const server = Bun.serve({
    port: Number(arg("port")),
    hostname: "127.0.0.1",
    idleTimeout: 255,
    async fetch(request) {
        const url = new URL(request.url);
        const q = url.searchParams;
        switch (url.pathname) {
            case "/send": {
                const line = (await request.text()).trim();
                put("in", { rec: JSON.parse(line) });
                child.stdin.write(`${line}\n`);
                child.stdin.flush();
                return new Response(`${records.length - 1}\n`);
            }
            case "/n":
                return new Response(`${records.length}\n`);
            case "/alive":
                return Response.json({ alive: exited === null, code: exited, pid: child.pid });
            case "/eof":
                put("in-eof", {});
                child.stdin.end();
                return new Response("eof\n");
            case "/signal": {
                const sig = q.get("sig") ?? "TERM";
                put("signal", { rec: { sig } });
                process.kill(child.pid, `SIG${sig}` as NodeJS.Signals);
                return new Response(`${sig}\n`);
            }
            case "/wait": {
                const after = Number(q.get("after") ?? "-1");
                const until = Date.now() + Number(q.get("ms") ?? "60000");
                for (;;) {
                    const hit = records.find((r) => r.n > after && matches(r, q));
                    if (hit) return Response.json(hit);
                    const left = until - Date.now();
                    if (left <= 0) return new Response("NOT REACHED\n", { status: 408 });
                    await new Promise<void>((wake) => {
                        const timer = setTimeout(wake, Math.min(left, 1000));
                        waiters.push(() => {
                            clearTimeout(timer);
                            wake();
                        });
                    });
                }
            }
            case "/quit":
                setTimeout(() => process.exit(0), 50);
                return new Response("quit\n");
            default:
                return new Response("unknown\n", { status: 404 });
        }
    },
});
console.log(`DOOR READY ${server.port} child ${child.pid}`);
