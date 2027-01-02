// Seat h621 (outside, explore, fields): a driver for `eidnara-host gateway` processes under data roots of its own.
// It starts no model: the "model" of a leased work is the function `extraction` below, which quotes what it is told to.
import { spawn, spawnSync, type ChildProcessWithoutNullStreams } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

export const HOST = process.env.H621_HOST ?? new URL("../../target/debug/eidnara-host", import.meta.url).pathname;
export const SCRATCH = process.env.H621_SCRATCH ?? "";
if (!SCRATCH) throw new Error("set H621_SCRATCH to a directory made with mktemp -d");

/** The environment of every process of a scene: nothing but the data root, the configuration home and the test switches
 * by which the repository's own tests start a debug build as its own payload (crates/daemon/tests/support/held_calls.rs). */
export function envOf(root: string): Record<string, string> {
    return {
        XDG_DATA_HOME: join(root, "data"),
        XDG_CONFIG_HOME: join(root, "config"),
        EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
        EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
    };
}

export interface Scene {
    root: string;
    log: string;
}

/** A data root with a running daemon of its own. `name` is short: the root's path stays under 84 bytes. */
export function scene(name: string): Scene {
    const root = join(SCRATCH, name);
    if (existsSync(root)) throw new Error(`${root} exists`);
    mkdirSync(join(root, "data"), { recursive: true, mode: 0o700 });
    mkdirSync(join(root, "config"), { recursive: true, mode: 0o700 });
    mkdirSync(join(root, "payload", "bin"), { recursive: true });
    writeFileSync(join(root, "payload", "bin", "tool"), "#dev-binary-bytes", { mode: 0o700 });
    writeFileSync(join(root, "payload", "notices.txt"), "dev notices");
    const started = spawnSync(HOST, ["start", "--payload-dir", join(root, "payload")], {
        env: envOf(root),
        stdio: ["ignore", "pipe", "pipe"],
    });
    const said = started.stdout.toString();
    if (started.status !== 0 || !said.includes('"state":"running"'))
        throw new Error(`no daemon under ${root}: ${said} ${started.stderr.toString()}`);
    return { root, log: join(root, "transcript.jsonl") };
}

export function stop(scene: Scene): string {
    const stopped = spawnSync(HOST, ["stop"], { env: envOf(scene.root), stdio: ["ignore", "pipe", "pipe"] });
    return stopped.stdout.toString().trim();
}

/** Runs `eidnara-host <args>` under the scene to its end. */
export function host(scene: Scene, args: string[]): { status: number | null; out: string; err: string } {
    const ran = spawnSync(HOST, args, { env: envOf(scene.root), stdio: ["ignore", "pipe", "pipe"] });
    const record = { who: "operator", args, status: ran.status, out: ran.stdout.toString(), err: ran.stderr.toString() };
    appendFileSync(scene.log, `${JSON.stringify(record)}\n`);
    return record;
}

/** One `eidnara-host gateway` process: a request line in, an answer line out, in order. */
export class Gateway {
    private child: ChildProcessWithoutNullStreams;
    private lines: string[] = [];
    private waiters: ((line: string) => void)[] = [];
    private rest = "";
    public stderr = "";
    public handle = "";
    private n = 0;
    constructor(
        private scene: Scene,
        public who: string,
        args: string[] = [],
        /** The program of this gateway, where it is another build than the scene's daemon. */
        program: string = HOST,
    ) {
        this.child = spawn(program, ["gateway", ...args], { env: envOf(scene.root), stdio: ["pipe", "pipe", "pipe"] });
        this.child.stdout.on("data", (chunk: Buffer) => {
            this.rest += chunk.toString();
            let at = this.rest.indexOf("\n");
            while (at >= 0) {
                const line = this.rest.slice(0, at);
                this.rest = this.rest.slice(at + 1);
                const waiter = this.waiters.shift();
                if (waiter) waiter(line);
                else this.lines.push(line);
                at = this.rest.indexOf("\n");
            }
        });
        this.child.stderr.on("data", (chunk: Buffer) => {
            this.stderr += chunk.toString();
        });
    }
    private next(): Promise<string> {
        const line = this.lines.shift();
        if (line !== undefined) return Promise.resolve(line);
        return new Promise((resolve, reject) => {
            const timer = setTimeout(() => reject(new Error(`${this.who}: no answer in 60 s; stderr: ${this.stderr.slice(-2000)}`)), 60_000);
            this.waiters.push((got) => {
                clearTimeout(timer);
                resolve(got);
            });
        });
    }
    /** Sends `{[operation]: body}` with a request id of this gateway's own count and returns the answer as JSON. */
    async ask(operation: string, body: Record<string, unknown>): Promise<any> {
        this.n += 1;
        const request = { [operation]: { request_id: `${this.who}-${this.n}`, ...body } };
        const line = JSON.stringify(request);
        this.child.stdin.write(`${line}\n`);
        const raw = await this.next();
        appendFileSync(this.scene.log, `${JSON.stringify({ who: this.who, request, answer: raw })}\n`);
        return JSON.parse(raw);
    }
    async bind(workspace: string, principal: string, session: string, more: Record<string, unknown> = {}): Promise<any> {
        const answer = await this.ask("bind", {
            versions: [1, 2],
            workspace,
            principal,
            host_session: session,
            sources: ["memory"],
            operations: ["find", "read", "write", "capture", "infer"],
            ...more,
        });
        this.handle = answer.handle ?? "";
        return answer;
    }
    private on(body: Record<string, unknown>) {
        return { handle: this.handle, deadline_ms: 5000, ...body };
    }
    offer(parts: { id: string; by: string; text: string }[]) {
        return this.ask("capture", this.on({ offer: { parts } }));
    }
    work() {
        return this.ask("capture", this.on({ work: {} }));
    }
    result(work_id: string, output: string) {
        return this.ask("capture", this.on({ result: { work_id, output } }));
    }
    outcome(work_id: string, outcome: string) {
        return this.ask("capture", this.on({ result: { work_id, outcome } }));
    }
    find(query: string, limit = 32) {
        return this.ask("find", this.on({ query, sources: ["memory"], limit }));
    }
    read(key: string, revision: number) {
        return this.ask("read", this.on({ source: "memory", key, revision }));
    }
    write(write_id: string, form: Record<string, unknown>) {
        return this.ask("write", this.on({ source: "memory", write_id, ...form }));
    }
    /** Closes the input and waits for the exit; returns the exit code and standard error whole. */
    async end(): Promise<{ code: number | null; stderr: string }> {
        this.child.stdin.end();
        const code: number | null = await new Promise((resolve) => this.child.on("exit", (c) => resolve(c)));
        appendFileSync(this.scene.log, `${JSON.stringify({ who: this.who, ended: code, stderr: this.stderr })}\n`);
        return { code, stderr: this.stderr };
    }
}

/** What a model answers to a leased extraction that quotes, as the user's words, every source of the piece whose text
 * holds one of `words` (the whole text of the source), in the form that crates/portable-conformance's `extraction` writes. */
export function extraction(work: { prompt: string }, words: string[]): string {
    const prompt = JSON.parse(work.prompt) as { messages: { id: string; role: string; text: string }[] };
    const decisions = prompt.messages.map((source) => ({
        message_id: source.id,
        memories: words.some((word) => source.text.includes(word))
            ? [{ category: "CONFIG_VALUES", content: source.text, quote: source.text, speaker: "user" }]
            : [],
    }));
    return JSON.stringify({ version: 1, decisions });
}

/** How often `word` stands in `text`. */
export function count(text: string, word: string): number {
    return text.split(word).length - 1;
}

/** Every file under `dir`, with how often each of `words` stands in its bytes (as UTF-8 text). */
export function scan(dir: string, words: string[]): Record<string, Record<string, number>> {
    const found: Record<string, Record<string, number>> = {};
    const walked = spawnSync("find", [dir, "-type", "f"], { stdio: ["ignore", "pipe", "pipe"] });
    for (const file of walked.stdout.toString().split("\n").filter(Boolean)) {
        let bytes: Buffer;
        try {
            bytes = readFileSync(file);
        } catch {
            continue;
        }
        const text = bytes.toString("latin1");
        for (const word of words) {
            const n = count(text, word);
            if (n > 0) {
                found[file.slice(dir.length + 1)] ??= {};
                found[file.slice(dir.length + 1)][word] = n;
            }
        }
    }
    return found;
}
