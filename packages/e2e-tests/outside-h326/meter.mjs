// A meter that neither the product nor the comparison's driver writes (seat h326, explore, fields).
//
// Main thread: a recording reverse proxy in front of each model port of an arm (HTTP/1.1 and cleartext HTTP/2).
// It logs every request with its bytes, the usage that the answer itself carried, its start and end on this
// process's clock, and the connection it came on.
// Worker thread: the kernel's accounting. It samples /proc/<pid>/stat and /proc/<pid>/io of the whole process tree
// under --root, and names the process that holds the client end of each connection the proxy accepted, through
// /proc/net/tcp (the socket's inode) and /proc/<pid>/fd.
//
// Run: node meter.mjs --root <pid> --out <dir> [--tick <ms>] [--adopt-exe <path>] [--adopt-dir <path>]
// It prints "READY <control port>" once it listens. Control: GET /open?label=..&h1=<port>&h2=<port>, GET /stop.
import { createHash } from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import http2 from "node:http2";
import path from "node:path";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";

const now = () => performance.timeOrigin + performance.now();
const line = (fd, value) => fs.writeSync(fd, `${JSON.stringify(value)}\n`);

function flags(argv) {
    const out = {};
    for (let i = 0; i < argv.length; i += 2) out[argv[i].replace(/^--/, "")] = argv[i + 1];
    return out;
}

// ---------------------------------------------------------------------------------------------------------------
// Worker: the process tree by the kernel's accounting, and the owner of a connection's client end.
// ---------------------------------------------------------------------------------------------------------------

function readStat(pid) {
    let text;
    try {
        text = fs.readFileSync(`/proc/${pid}/stat`, "latin1");
    } catch {
        return null;
    }
    const close = text.lastIndexOf(")");
    const f = text.slice(close + 2).split(" ");
    return {
        comm: text.slice(text.indexOf("(") + 1, close),
        state: f[0],
        ppid: Number(f[1]),
        utime: Number(f[11]),
        stime: Number(f[12]),
        cutime: Number(f[13]),
        cstime: Number(f[14]),
        threads: Number(f[17]),
        start: f[19],
        rss: Number(f[21]),
    };
}

function readIo(pid) {
    try {
        const out = {};
        for (const row of fs.readFileSync(`/proc/${pid}/io`, "latin1").split("\n")) {
            const [name, value] = row.split(": ");
            if (value !== undefined) out[name] = Number(value);
        }
        return out;
    } catch {
        return null;
    }
}

const link = (file) => {
    try {
        return fs.readlinkSync(file);
    } catch {
        return null;
    }
};

/** The inode of the client's end of a connection to the proxy, from the kernel's table of TCP sockets. */
function socketInode(clientPort, proxyPort) {
    const hex = (port) => port.toString(16).toUpperCase().padStart(4, "0");
    const [local, remote] = [`:${hex(clientPort)}`, `:${hex(proxyPort)}`];
    for (const file of ["/proc/net/tcp", "/proc/net/tcp6"]) {
        let text;
        try {
            text = fs.readFileSync(file, "latin1");
        } catch {
            continue;
        }
        for (const row of text.split("\n")) {
            const f = row.trim().split(/\s+/);
            if (f.length > 9 && f[1].endsWith(local) && f[2].endsWith(remote)) return f[9];
        }
    }
    return null;
}

/** Those of `pids` that hold a descriptor of the socket `inode`. */
function holders(inode, pids) {
    const want = `socket:[${inode}]`;
    const found = [];
    for (const pid of pids) {
        let fds;
        try {
            fds = fs.readdirSync(`/proc/${pid}/fd`);
        } catch {
            continue;
        }
        if (fds.some((fd) => link(`/proc/${pid}/fd/${fd}`) === want)) found.push(pid);
    }
    return found;
}

function sampler({ root, out, tick, adoptExe, adoptDir, self }) {
    const procs = fs.openSync(path.join(out, "procs.jsonl"), "a");
    const samples = fs.openSync(path.join(out, "samples.jsonl"), "a");
    const conns = fs.openSync(path.join(out, "conns.jsonl"), "a");
    /** key (pid:starttime) -> the last sample written, with the comm it was named under. */
    const tracked = new Map();
    /** pid -> key of a tracked process that the last tick saw. */
    let alive = new Map();

    const describe = (pid, key, stat, why, t) => {
        let cmdline = "";
        try {
            cmdline = fs.readFileSync(`/proc/${pid}/cmdline`, "latin1").replaceAll("\0", " ");
        } catch {}
        line(procs, {
            t,
            key,
            pid,
            ppid: stat.ppid,
            comm: stat.comm,
            why,
            exe: link(`/proc/${pid}/exe`),
            cwd: link(`/proc/${pid}/cwd`),
            cmdline: cmdline.slice(0, 600),
        });
    };

    const pass = () => {
        const t = now();
        const stats = new Map();
        for (const name of fs.readdirSync("/proc")) {
            const code = name.charCodeAt(0);
            if (code < 48 || code > 57) continue;
            const pid = Number(name);
            if (pid === self) continue;
            const stat = readStat(pid);
            if (stat) stats.set(pid, stat);
        }
        const keyOf = (pid) => `${pid}:${stats.get(pid)?.start}`;
        const seen = new Map();
        for (let again = true, round = 0; again && round < 6; round++) {
            again = false;
            for (const [pid, stat] of stats) {
                if (seen.has(pid)) continue;
                const key = keyOf(pid);
                let why = tracked.has(key) ? "known" : null;
                if (!why && pid === root) why = "root";
                if (!why && seen.has(stat.ppid)) why = "child";
                if (!why && round === 0 && (adoptExe || adoptDir)) {
                    const exe = link(`/proc/${pid}/exe`);
                    if (exe !== null) {
                        const cwd = link(`/proc/${pid}/cwd`) ?? "";
                        if (adoptExe && exe.replace(/ \(deleted\)$/, "") === adoptExe) why = "exe";
                        else if (adoptDir && cwd.startsWith(adoptDir)) why = "cwd";
                    }
                }
                if (!why) continue;
                seen.set(pid, key);
                again = true;
                const before = tracked.get(key);
                if (!before || before.comm !== stat.comm) describe(pid, key, stat, why, t);
                const io = readIo(pid) ?? {};
                const sample = {
                    u: stat.utime,
                    s: stat.stime,
                    cu: stat.cutime,
                    cs: stat.cstime,
                    th: stat.threads,
                    rss: stat.rss,
                    rc: io.rchar,
                    wc: io.wchar,
                    sr: io.syscr,
                    sw: io.syscw,
                    rb: io.read_bytes,
                    wb: io.write_bytes,
                    cwb: io.cancelled_write_bytes,
                    st: stat.state,
                };
                const text = JSON.stringify(sample);
                if (!before || before.text !== text) line(samples, { t, k: key, ...sample });
                tracked.set(key, { text, comm: stat.comm });
            }
        }
        for (const [pid, key] of alive) {
            if (seen.get(pid) !== key) line(samples, { t, k: key, gone: true });
        }
        alive = seen;
        parentPort.postMessage({ type: "alive", pids: [...seen.keys()] });
    };

    const identify = ({ conn, label, clientPort, proxyPort, t, quick }) => {
        // The proxy looked at once, among the processes of the tree; a client whose connection lives a few
        // milliseconds is gone before this thread's turn comes.
        const inode = quick?.inode ?? socketInode(clientPort, proxyPort);
        let how = "at accept";
        let pids = quick?.pids ?? [];
        if (inode !== null && pids.length === 0) {
            how = "tracked";
            pids = holders(inode, [...alive.keys()]);
        }
        if (inode !== null && pids.length === 0) {
            how = "all";
            const all = fs.readdirSync("/proc").filter((name) => /^\d+$/.test(name));
            pids = holders(inode, all.map(Number));
        }
        const named = pids.map((pid) => {
            const stat = readStat(pid);
            // A process that has ended since is named by what the sampler last saw of it.
            const key = stat ? `${pid}:${stat.start}` : (alive.get(pid) ?? `${pid}:?`);
            return { pid, key, comm: stat?.comm, ppid: stat?.ppid };
        });
        line(conns, { t, at: now(), conn, label, clientPort, proxyPort, inode, how, holders: named });
    };

    parentPort.on("message", (message) => {
        if (message.type === "conn") identify(message);
        if (message.type === "stop") {
            pass();
            parentPort.postMessage({ type: "stopped" });
        }
    });
    pass();
    setInterval(pass, tick);
    parentPort.postMessage({ type: "ready" });
}

// ---------------------------------------------------------------------------------------------------------------
// Main thread: the recording proxy and its control port.
// ---------------------------------------------------------------------------------------------------------------

/** What a request shows of itself, for a reader who sorts the calls by hand: no whole body is kept. */
function excerpt(body) {
    const out = { sha256: createHash("sha256").update(body).digest("hex") };
    try {
        const parsed = JSON.parse(body.toString("utf8"));
        const texts = (blocks) =>
            (blocks ?? []).map((block) => (typeof block.text === "string" ? block.text : "")).join("\n");
        const messages = parsed.messages ?? [];
        const users = messages.filter((message) => message.role === "user");
        out.system = texts(parsed.system).slice(0, 240);
        out.systemBytes = Buffer.byteLength(texts(parsed.system));
        out.messages = messages.length;
        out.tools = (parsed.toolConfig?.tools ?? []).map((tool) => tool.toolSpec?.name);
        out.firstUser = texts(users[0]?.content).slice(0, 200);
        out.lastUser = texts(users.at(-1)?.content).slice(0, 200);
        out.maxTokens = parsed.inferenceConfig?.maxTokens;
    } catch {
        out.unparsed = true;
    }
    return out;
}

/** The usage that an answer carries, in a Converse event stream or in a Converse JSON answer. */
function usageOf(answer) {
    const found = /"usage":(\{[^{}]*\})/.exec(answer.toString("latin1"));
    if (!found) return null;
    try {
        return JSON.parse(found[1]);
    } catch {
        return null;
    }
}

function main() {
    const {
        root,
        out,
        tick = "100",
        "adopt-exe": adoptExe,
        "adopt-dir": adoptDir,
        identify = "later",
    } = flags(process.argv.slice(2));
    fs.mkdirSync(out, { recursive: true });
    const requests = fs.openSync(path.join(out, "requests.jsonl"), "a");
    const worker = new Worker(new URL(import.meta.url), {
        workerData: { root: Number(root), out, tick: Number(tick), adoptExe, adoptDir, self: process.pid },
    });
    let conns = 0;
    let calls = 0;
    /** The tree's processes as the worker last saw them, and the process that last sent to each port. */
    let tree = [];
    const lastSender = new Map();
    const waiting = { ready: () => undefined, stopped: () => undefined };
    worker.on("message", (message) => {
        if (message.type === "alive") tree = message.pids;
        else waiting[message.type]?.();
    });
    const accepted = (label, socket) => {
        const conn = ++conns;
        const { remotePort: clientPort, localPort: proxyPort } = socket;
        const t = now();
        // `--identify later` (the default) leaves the look to the worker, which costs the call nothing and finds a
        // client that still holds its connection some 10 ms later. `--identify accept` looks here, ahead of the first
        // byte: it also finds a client whose connection lives a few milliseconds (Pi opens one for each request),
        // and it holds the call for the read of `/proc/net/tcp`, about 8 ms on a host with a large socket table. A run
        // made that way is good for senders, counts and tokens, and not for latency.
        if (identify !== "accept") {
            worker.postMessage({ type: "conn", conn, label, clientPort, proxyPort, t });
            return conn;
        }
        const inode = socketInode(clientPort, proxyPort);
        const known = lastSender.get(label);
        let pids = inode !== null && known !== undefined ? holders(inode, [known]) : [];
        if (inode !== null && pids.length === 0) pids = holders(inode, tree);
        if (pids.length > 0) lastSender.set(label, pids[0]);
        worker.postMessage({ type: "conn", conn, label, clientPort, proxyPort, t, quick: { inode, pids } });
        return conn;
    };

    /** One call's record: `end` writes it once, at the moment the answer's last byte was handed to the client's socket. */
    const record = (label, protocol, conn, method, url) => {
        const call = { id: ++calls, label, protocol, conn, method, url, t0: now() };
        const asked = [];
        const answered = [];
        let done = false;
        return {
            asked: (chunk) => asked.push(chunk),
            sent: () => {
                call.tAsked = now();
            },
            status: (status) => {
                call.status = status;
                call.tHead = now();
            },
            answered: (chunk) => {
                call.tFirst ??= now();
                answered.push(chunk);
            },
            end: (how) => {
                if (done) return;
                done = true;
                const [body, answer] = [Buffer.concat(asked), Buffer.concat(answered)];
                line(requests, {
                    ...call,
                    t1: now(),
                    how,
                    requestBytes: body.length,
                    answerBytes: answer.length,
                    usage: usageOf(answer),
                    ...excerpt(body),
                });
            },
        };
    };

    const openHttp1 = (label, target) => {
        const agent = new http.Agent({ keepAlive: true });
        const server = http.createServer((req, res) => {
            const call = record(label, "http/1.1", req.socket.meterConn, req.method, req.url);
            const up = http.request({
                host: "127.0.0.1",
                port: target,
                method: req.method,
                path: req.url,
                headers: req.headers,
                agent,
            });
            req.on("data", call.asked);
            req.on("end", call.sent);
            req.pipe(up);
            up.on("response", (answer) => {
                call.status(answer.statusCode);
                res.writeHead(answer.statusCode, answer.headers);
                answer.on("data", call.answered);
                answer.pipe(res);
            });
            up.on("error", (error) => {
                res.destroy();
                call.end(`upstream: ${error.message}`);
            });
            res.on("finish", () => call.end("finished"));
            res.on("close", () => {
                if (!res.writableFinished) up.destroy();
                call.end("client closed");
            });
        });
        server.keepAliveTimeout = 120_000;
        server.on("connection", (socket) => {
            socket.meterConn = accepted(label, socket);
        });
        return new Promise((done) => server.listen(0, "127.0.0.1", () => done(server.address().port)));
    };

    const openHttp2 = (label, target) => {
        const server = http2.createServer();
        server.on("session", (session) => {
            session.meterConn = accepted(label, session.socket);
            session.on("close", () => session.meterUp?.close());
            session.on("error", () => undefined);
        });
        server.on("stream", (stream, headers) => {
            const session = stream.session;
            const call = record(label, "h2", session.meterConn, headers[":method"], headers[":path"]);
            if (!session.meterUp || session.meterUp.closed || session.meterUp.destroyed) {
                session.meterUp = http2.connect(`http://127.0.0.1:${target}`);
                session.meterUp.on("error", () => undefined);
            }
            const up = session.meterUp.request(headers, { endStream: false });
            stream.on("data", call.asked);
            stream.on("end", call.sent);
            stream.pipe(up);
            up.on("response", (answer) => {
                call.status(answer[":status"]);
                if (!stream.destroyed && !stream.headersSent) stream.respond(answer);
            });
            up.on("data", call.answered);
            up.pipe(stream);
            up.on("error", (error) => {
                stream.destroy();
                call.end(`upstream: ${error.message}`);
            });
            stream.on("error", () => undefined);
            stream.on("finish", () => call.end("finished"));
            stream.on("close", () => {
                if (!up.closed) up.close(http2.constants.NGHTTP2_CANCEL);
                call.end("client closed");
            });
        });
        return new Promise((done) => server.listen(0, "127.0.0.1", () => done(server.address().port)));
    };

    const control = http.createServer(async (req, res) => {
        const url = new URL(req.url, "http://127.0.0.1");
        const answer = (value) => {
            res.writeHead(200, { "content-type": "application/json" });
            res.end(JSON.stringify(value));
        };
        if (url.pathname === "/open") {
            const label = url.searchParams.get("label");
            const h1 = await openHttp1(label, Number(url.searchParams.get("h1")));
            const h2 = await openHttp2(label, Number(url.searchParams.get("h2")));
            answer({ h1, h2 });
        } else if (url.pathname === "/stop") {
            waiting.stopped = () => {
                answer({ stopped: true, calls, conns });
                setTimeout(() => process.exit(0), 50);
            };
            worker.postMessage({ type: "stop" });
        } else {
            res.writeHead(404);
            res.end();
        }
    });
    waiting.ready = () => {
        control.listen(0, "127.0.0.1", () => console.log(`READY ${control.address().port}`));
    };
}

if (isMainThread) main();
else sampler(workerData);
