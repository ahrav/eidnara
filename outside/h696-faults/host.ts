// Seat h696 (outside, attack, faults): a host of its own for version 2's `capture` through `eidnara-host gateway`.
// It starts a daemon under a data root of its own, speaks the contract's JSON lines to a gateway that it starts,
// plays the host's model by a script (no model is asked), and can stop, continue and restart what it started and
// move the system clock that those processes read (see clockshim.c). It touches no process it did not start.
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import * as fs from "node:fs";

export const S = "/data/tsw/tmp/h696.kTlHJC";
const REPO = "/data/tsw/checkout";
const BUILDS = {
    plain: { payload: `${REPO}/packages/host-linux-x64-gnu`, digest: "a90ef865aeddacd28818407f5e8686ef5422cf2582b043d1257473bcfda268a8" },
    shim: { payload: `${S}/pshim`, digest: "c42fad8f85035fd4eb9e4b51f5dfa0e3415c74e8ed776c446844c46d83645929" },
    slow: { payload: `${S}/pslow`, digest: "c8d1e145103faed67e30044f11fa9ae1638e2cd12438c832713d14f653dae301" },
    // the prototype of the branch (memory-store shifts the stamps where the clock was set), linked with clockshim.so
    proto: { payload: `${S}/pproto`, digest: "802cde74159b05fd64abe5641be27d4e4e6d800b164b36a211a4c7dca2170cd3" },
    // the tip's objects linked with faultshim.so: the clock, the slow sync, and a disk whose writes or syncs fail
    fault: { payload: `${S}/pfault`, digest: "bc7699a1f4b582aff9149f25c2dcce92f7e29351cdcaeb540da2a0db3baec51d" },
} as const;
export const sleep = (ms: number) => new Promise<void>((done) => setTimeout(done, ms));

export class Case {
    dir: string;
    lines: string[] = [];
    began = Date.now();
    offset = 0;
    constructor(public name: string, public build: keyof typeof BUILDS = "shim") {
        this.dir = `${S}/c/${name}`;
        fs.rmSync(this.dir, { recursive: true, force: true });
        for (const part of ["", "/d", "/home", "/cfg"]) fs.mkdirSync(this.dir + part, { recursive: true, mode: 0o700 });
        this.setClock(0);
        this.note(`case ${name}; build ${build}; program ${this.bin}; worker clock ${new Date().toISOString()}`);
    }
    get bin() { return `${BUILDS[this.build].payload}/payload/bin/eidnara-host`; }
    get env() {
        return { PATH: "/usr/local/bin:/usr/bin:/bin", HOME: `${this.dir}/home`, XDG_CONFIG_HOME: `${this.dir}/cfg`, XDG_DATA_HOME: `${this.dir}/d` };
    }
    note(text: string) {
        const line = `[+${((Date.now() - this.began) / 1000).toFixed(1).padStart(6)}s] ${text}`;
        console.log(line);
        this.lines.push(line);
    }
    /** Moves the system clock that this case's daemon and gateways read to the worker's clock plus `seconds`. */
    setClock(seconds: number) {
        const file = `${this.dir}/home/h696-clock`;
        const bytes = Buffer.alloc(8);
        bytes.writeBigInt64LE(BigInt(Math.round(seconds * 1e9)));
        const fd = fs.openSync(file, fs.existsSync(file) ? "r+" : "w+");
        fs.writeSync(fd, bytes, 0, 8, 0);
        fs.closeSync(fd);
        if (seconds !== this.offset) this.note(`CLOCK: the system clock of the daemon and the gateways now reads the worker's clock ${seconds >= 0 ? "+" : ""}${seconds} s`);
        this.offset = seconds;
    }
    /** Makes each fsync and fdatasync of this case's daemon wait `seconds` first (build `slow` alone). */
    setDisk(seconds: number) {
        const file = `${this.dir}/home/h696-clock`;
        const bytes = Buffer.alloc(8);
        bytes.writeBigInt64LE(BigInt(Math.round(seconds * 1e9)));
        const fd = fs.openSync(file, "r+");
        fs.writeSync(fd, bytes, 0, 8, 8);
        fs.closeSync(fd);
        this.note(`DISK: each fsync and fdatasync of the daemon now waits ${seconds} s first`);
    }
    /** The failing disk of build `fault`: 0 none; 1 each write to a regular file fails with ENOSPC; 2 with EIO; 3 each sync fails with EIO. */
    setFault(mode: 0 | 1 | 2 | 3 | 4) {
        const file = `${this.dir}/home/h696-clock`;
        const bytes = Buffer.alloc(8);
        bytes.writeBigInt64LE(BigInt(mode));
        const fd = fs.openSync(file, "r+");
        fs.writeSync(fd, bytes, 0, 8, 16);
        fs.closeSync(fd);
        this.note(`DISK: ${["writes and syncs of the daemon succeed again", "each write of the daemon to a regular file now fails with ENOSPC (no space left on device)", "each write of the daemon to a regular file now fails with EIO", "each fsync and fdatasync of the daemon now fails with EIO and syncs nothing", "each read of the daemon from a regular file now fails with EIO"][mode]}`);
    }
    host(args: string[], timeout = 120_000) {
        const ran = spawnSync(this.bin, args, { env: this.env, input: "", encoding: "utf8", timeout });
        return { status: ran.status, out: (ran.stdout ?? "").trim(), err: (ran.stderr ?? "").trim() };
    }
    state(command: string, ran: { status: number | null; out: string; err: string }) {
        let word = ran.out.slice(0, 200);
        try { const answer = JSON.parse(ran.out); word = `state ${answer.state}, reason ${answer.reason}`; } catch {}
        this.note(`host ${command}: exit ${ran.status}; ${word}${ran.err ? `; stderr: ${ran.err.slice(0, 300)}` : ""}`);
    }
    start() {
        const build = BUILDS[this.build];
        this.state("start", this.host(["start", "--payload-dir", build.payload, "--payload-manifest-digest", build.digest]));
    }
    restart() { this.state("restart", this.host(["restart"])); }
    stop() { this.state("stop", this.host(["stop"])); }
    /** The processes whose program file stands under this case's data root: the daemon that `start` staged there. */
    daemonPids(): number[] {
        const found: number[] = [];
        for (const entry of fs.readdirSync("/proc")) {
            if (!/^\d+$/.test(entry)) continue;
            try { if (fs.readlinkSync(`/proc/${entry}/exe`).startsWith(`${this.dir}/d/`)) found.push(Number(entry)); } catch {}
        }
        return found;
    }
    signalDaemon(signal: "SIGSTOP" | "SIGCONT") {
        const pids = this.daemonPids();
        for (const pid of pids) process.kill(pid, signal);
        this.note(`${signal} to the daemon (pid ${pids.join(", ")})`);
    }
    userFile(text: string) {
        fs.mkdirSync(`${this.dir}/cfg/eidnara`, { recursive: true });
        fs.writeFileSync(`${this.dir}/cfg/eidnara/eidnara.jsonc`, text);
        this.note(`user file written: ${text}`);
    }
    sql(query: string): string {
        const ran = spawnSync("sqlite3", ["-readonly", "-cmd", ".timeout 5000", `${this.dir}/d/eidnara/context/store.db`, query], { encoding: "utf8" });
        return ((ran.stdout ?? "") + (ran.stderr ?? "")).trim();
    }
    /** The capture queue's rows as the store holds them, times as seconds from the worker's clock now. */
    queue(label = "queue") {
        const now = Date.now();
        const rows = this.sql(`SELECT message_id, role, length(text), attempts, failures, paused_until_ms, retry_at_ms, ifnull(last_error,''), ifnull(commit_seq,''), ifnull(abandoned_at_ms,''), created_at_ms FROM memory_capture_jobs ORDER BY rowid`);
        const rel = (ms: string) => (ms === "" || ms === "0" ? ms : `${((Number(ms) - now) / 1000).toFixed(0)}s`);
        for (const row of rows.split("\n").filter(Boolean)) {
            const [id, role, length, attempts, failures, paused, retry, error, seq, abandoned, created] = row.split("|");
            this.note(`${label}: part ${id.slice(0, 13)} role=${role} text_bytes=${length} attempts=${attempts} failures=${failures} paused_until=${rel(paused)} retry_at=${rel(retry)} last_error=${error || "-"} commit_seq=${seq || "-"} abandoned_at=${rel(abandoned) || "-"} created_at=${rel(created)} (times relative to the worker's clock)`);
        }
        if (!rows) this.note(`${label}: no row`);
        return rows;
    }
    save() {
        fs.mkdirSync(`${process.env.HOME}/research/outside/cases`, { recursive: true });
        fs.writeFileSync(`${process.env.HOME}/research/outside/cases/${this.name}.log`, this.lines.join("\n") + "\n");
    }
    /** Stops the daemon, keeps the log, and removes the case's data directory. */
    end() {
        for (const pid of this.daemonPids()) { try { process.kill(pid, "SIGCONT"); } catch {} }
        this.stop();
        try {
            const log = fs.readFileSync(`${this.dir}/d/.eidnara-coordination/eidnara.log`, "utf8").split("\n");
            const told = log.filter((line) => /memory-store|clock|expire|dropped|given up|ENOSPC|No space|I\/O|os error|fail_closed|disk|failed|refus/i.test(line));
            for (const line of told.slice(0, 30)) this.note(`daemon log: ${line.slice(0, 400)}`);
            this.note(`daemon log: ${log.length - 1} line(s) in all, ${told.length} of them on the clock or on what was dropped`);
        } catch {}
        this.save();
        fs.rmSync(this.dir, { recursive: true, force: true });
    }
}

/** One `eidnara-host gateway` that this host started, with its lines. */
export class Gateway {
    child: ChildProcess;
    waiting: string[] = [];
    wake: (() => void) | null = null;
    ended = false;
    exit: number | null = null;
    count = 0;
    handle = "";
    constructor(public at: Case, public label: string) {
        this.child = spawn(at.bin, ["gateway"], { env: at.env, stdio: ["pipe", "pipe", "pipe"] });
        let held = "";
        this.child.stdout!.on("data", (chunk: Buffer) => {
            held += chunk.toString("utf8");
            for (let cut = held.indexOf("\n"); cut >= 0; cut = held.indexOf("\n")) {
                this.waiting.push(held.slice(0, cut));
                held = held.slice(cut + 1);
            }
            this.wake?.();
        });
        this.child.stdout!.on("end", () => { this.ended = true; this.wake?.(); });
        let log = "";
        this.child.stderr!.on("data", (chunk: Buffer) => {
            log += chunk.toString("utf8");
            for (let cut = log.indexOf("\n"); cut >= 0; cut = log.indexOf("\n")) {
                const line = log.slice(0, cut);
                log = log.slice(cut + 1);
                if (!line.includes('"event":"answered"')) at.note(`${label} stderr: ${line.slice(0, 400)}`);
            }
        });
        this.child.on("exit", (code, signal) => { this.exit = code; at.note(`${label} ended: status ${code}${signal ? `, signal ${signal}` : ""}`); });
        at.note(`${label} started (pid ${this.child.pid})`);
    }
    id() { return `${this.label}-${++this.count}`; }
    send(request: object) {
        this.child.stdin!.write(JSON.stringify(request) + "\n");
        this.at.note(`${this.label} > ${JSON.stringify(request).slice(0, 700)}`);
    }
    /** The next line of the gateway's output, or `null` where none came in `ms` or the output ended. */
    async line(ms: number): Promise<string | null> {
        const until = Date.now() + ms;
        while (this.waiting.length === 0 && !this.ended && Date.now() < until) {
            await new Promise<void>((done) => {
                const timer = setTimeout(done, Math.max(1, until - Date.now()));
                this.wake = () => { clearTimeout(timer); done(); };
            });
            this.wake = null;
        }
        return this.waiting.shift() ?? null;
    }
    async answer(ms = 9_000): Promise<any | null> {
        const began = Date.now();
        const line = await this.line(ms);
        if (line === null) {
            this.at.note(`${this.label} < (${this.ended ? "the output ended" : `no answer within ${ms} ms`})`);
            return null;
        }
        const answer = JSON.parse(line);
        const shown = { ...answer };
        if (typeof shown.system === "string") shown.system = `<${Buffer.byteLength(shown.system)} bytes>`;
        this.at.note(`${this.label} < ${JSON.stringify(shown).slice(0, 900)}   (${Date.now() - began} ms)`);
        return answer;
    }
    async ask(request: object, ms = 9_000) { this.send(request); return this.answer(ms); }
    signal(signal: "SIGSTOP" | "SIGCONT" | "SIGKILL") {
        this.child.kill(signal);
        this.at.note(`${signal} to ${this.label} (pid ${this.child.pid})`);
    }
    async bind(session: string, workspace = "ws-h696", principal = "ada", operations = ["find", "read", "write", "capture", "infer", "end"]) {
        const answer = await this.ask({ bind: { request_id: this.id(), versions: [2], workspace, principal, host_session: session, sources: ["memory"], operations } });
        this.handle = answer?.handle ?? "";
        return answer;
    }
    capture(form: object, deadline_ms = 5_000, ms = 9_000) {
        return this.ask({ capture: { request_id: this.id(), handle: this.handle, deadline_ms, ...form } }, ms);
    }
    offer(parts: { id: string; by: string; text: string }[]) { return this.capture({ offer: { parts } }); }
    work(ms = 9_000) { return this.capture({ work: {} }, 5_000, ms); }
    result(work_id: string, output: string, ms = 9_000) { return this.capture({ result: { work_id, output } }, 5_000, ms); }
    outcome(work_id: string, outcome: string) { return this.capture({ result: { work_id, outcome } }); }
    find(query: string) {
        return this.ask({ find: { request_id: this.id(), handle: this.handle, query, sources: ["memory"], limit: 32, deadline_ms: 5_000 } });
    }
    read(key: string, revision: number) {
        return this.ask({ read: { request_id: this.id(), handle: this.handle, source: "memory", key, revision, deadline_ms: 5_000 } });
    }
    /** Closes the gateway's input and waits for its end. */
    async close() {
        if (this.exit !== null) return;
        this.child.stdin!.end();
        for (let waited = 0; this.exit === null && waited < 5_000; waited += 50) await sleep(50);
        if (this.exit === null) { this.child.kill("SIGKILL"); await sleep(100); }
    }
}

/** The scripted model: it answers a leased extraction by quoting each message of `user` whole as the user's words. */
export function scripted(work: { prompt: string }): string {
    const prompt = JSON.parse(work.prompt) as { messages: { id: string; role: string; text: string }[] };
    const decisions = prompt.messages.map((message) => ({
        message_id: message.id,
        memories: message.role === "user" ? [{ category: "CONFIG_VALUES", content: message.text, quote: message.text, speaker: "user" }] : [],
    }));
    return JSON.stringify({ version: 1, decisions });
}

/** "The next morning's first message": a new gateway and a new host session of the same workspace and principal
 *  finds `marker` and reads each result. Answers how many records hold it. */
export async function morning(at: Case, marker: string, label = "morning"): Promise<number> {
    const gateway = new Gateway(at, label);
    await gateway.bind(`session-${label}`);
    let held = 0;
    const found = await gateway.find(marker);
    const results = found?.results ?? [];
    for (const result of results) {
        const read = await gateway.read(result.key, result.revision);
        if (JSON.stringify(read ?? {}).includes(marker)) held += 1;
    }
    at.note(`${label.toUpperCase()}: a new session's Find of "${marker}" holds ${results.length} result(s); ${held} record(s) read with the marker`);
    await gateway.close();
    return held;
}

/** A case whose driver ended while its daemon runs on: the same directory and clock file, nothing removed. */
export function attach(name: string, build: "plain" | "shim" | "slow" | "proto"): Case {
    const made = Object.create(Case.prototype) as Case;
    made.name = name;
    made.build = build;
    made.dir = `${S}/c/${name}`;
    made.lines = [];
    made.began = Date.now();
    made.offset = 0;
    made.note(`case ${name} taken up again: its driver was ended by the 3,600 s limit of the seat's own runner, 1.5 minutes short of the hour's end; the daemon ran on untouched; worker clock ${new Date().toISOString()}`);
    return made;
}
