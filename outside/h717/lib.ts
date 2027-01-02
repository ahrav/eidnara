// h717 (outside seat, explore/fields): helpers for the round-trip runs. Bun 1.3.14; no model is called anywhere.
// Every process gets a clean environment with a data root and a configuration directory of the seat's own.
import { appendFileSync, mkdirSync, readFileSync, existsSync, writeFileSync } from "node:fs";

export const S = process.env.H717_SCRATCH ?? "";
if (S === "") throw new Error("set H717_SCRATCH to a scratch directory of your own");
export const P = process.env.H717_PAYLOAD ?? "packages/host-linux-x64-gnu";
export const H = `${P}/payload/bin/eidnara-host`;
export const CMD = process.env.H717_CMD ?? H;
export const OUT = `${S}/out`;
mkdirSync(OUT, { recursive: true });
for (const dir of ["home", "cfg", "tmp", "files"]) mkdirSync(`${S}/${dir}`, { recursive: true });

export const envOf = (root: string) => ({
    PATH: "/usr/bin:/bin",
    HOME: `${S}/home`,
    XDG_CONFIG_HOME: `${S}/cfg`,
    XDG_DATA_HOME: `${S}/${root}`,
    TMPDIR: `${S}/tmp`,
});

let transcript = `${OUT}/transcript.log`;
export function transcriptTo(name: string) {
    transcript = `${OUT}/${name}`;
}
export function log(text: string) {
    appendFileSync(transcript, text + "\n");
}
export function say(text: string) {
    console.log(text);
    log(text);
}

export interface Ran {
    status: number;
    out: string;
    err: string;
    ms: number;
}
/** Runs `eidnara-host <args>` under the data root `root` and writes the command and both streams into the transcript. */
export function op(root: string, args: string[], quiet = false): Ran {
    const began = performance.now();
    const ran = Bun.spawnSync([args[0] === "workspace" ? CMD : H, ...args], { env: envOf(root), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const ms = Math.round(performance.now() - began);
    const out = ran.stdout.toString();
    const err = ran.stderr.toString();
    if (!quiet) {
        const shown = args.map((arg) => (arg.length > 300 ? `${arg.slice(0, 300)}...(${arg.length} bytes)` : arg));
        log(`$ XDG_DATA_HOME=$S/${root} eidnara-host ${shown.join(" ")}\n[status ${ran.exitCode}, ${ms} ms]\n${out}${err}`);
    }
    return { status: ran.exitCode ?? -1, out, err, ms };
}
export const ws = (root: string, act: string, id: string, more: string[] = []) =>
    op(root, ["workspace", act, "--workspace", id, ...(act === "show" ? [] : ["--operator", "op-h717"]), ...more]);

export function startRoot(root: string) {
    mkdirSync(`${S}/${root}`, { recursive: true, mode: 0o700 });
    const digest = new Bun.CryptoHasher("sha256").update(readFileSync(`${P}/payload-manifest.json`).subarray(0, -1)).digest("hex");
    const status = op(root, ["status"], true);
    if (!status.out.includes('"state":"running"')) {
        const ran = op(root, ["start", "--payload-dir", P, "--payload-manifest-digest", digest]);
        if (ran.status !== 0) throw new Error(`start of ${root} failed: ${ran.out}${ran.err}`);
    }
    const marker = `${S}/${root}/eidnara/portable-seeding.marker`;
    if (!existsSync(marker)) writeFileSync(marker, "");
}
export function stopRoot(root: string) {
    return op(root, ["stop"]);
}

export interface Pair {
    object_id: string;
    revision: number;
}
/** One seeding statement; the store can answer `store_starting` right behind a start, and the statement is then sent again. */
export function seed(root: string, statement: object, quiet = true): Pair {
    for (let tries = 0; tries < 60; tries++) {
        const ran = op(root, ["gateway", "--seed", JSON.stringify(statement)], quiet);
        if (ran.status === 0) return JSON.parse(ran.out.trim());
        if (!`${ran.out}${ran.err}`.includes("store_starting")) {
            throw new Error(`seed refused: ${ran.out}${ran.err} for ${JSON.stringify(statement).slice(0, 400)}`);
        }
        Bun.sleepSync(500);
    }
    throw new Error("store never ready");
}
export function sha256(bytes: string | Uint8Array): string {
    return new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
}
export function linesOf(path: string): string[] {
    return readFileSync(path, "utf8").split("\n").filter((line) => line.length > 0);
}

/** As `op`, without holding the program: a probe can ask a session while the command runs. */
export async function opAsync(root: string, args: string[]): Promise<Ran> {
    const began = performance.now();
    const proc = Bun.spawn([args[0] === "workspace" ? CMD : H, ...args], { env: envOf(root), stdin: "ignore", stdout: "pipe", stderr: "pipe" });
    const [out, err, status] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
    const ms = Math.round(performance.now() - began);
    const shown = args.map((arg) => (arg.length > 300 ? `${arg.slice(0, 300)}...(${arg.length} bytes)` : arg));
    log(`$ XDG_DATA_HOME=$S/${root} eidnara-host ${shown.join(" ")}\n[status ${status}, ${ms} ms]\n${out}${err}`);
    return { status, out, err, ms };
}
export const wsAsync = (root: string, act: string, id: string, more: string[] = []) =>
    opAsync(root, ["workspace", act, "--workspace", id, ...(act === "show" ? [] : ["--operator", "op-h717"]), ...more]);

/** Asks `ask` again and again, `gap` ms apart, and keeps how long each answer took. */
export class Probe {
    private running = false;
    private done: Promise<void> = Promise.resolve();
    samples: number[] = [];
    words: Record<string, number> = {};
    constructor(
        private ask: (n: number) => Promise<{ ms: number; val: any }>,
        private gap = 5,
    ) {}
    start() {
        this.running = true;
        this.samples = [];
        this.words = {};
        this.done = (async () => {
            for (let n = 0; this.running; n++) {
                const answer = await this.ask(n);
                this.samples.push(answer.ms);
                const word = answer.val.outcome ?? answer.val.refusal ?? answer.val.sources?.[0]?.outcome ?? "?";
                this.words[word] = (this.words[word] ?? 0) + 1;
                await Bun.sleep(this.gap);
            }
        })();
    }
    async stop(): Promise<string> {
        this.running = false;
        await this.done;
        return stats(this.samples) + ` words ${JSON.stringify(this.words)}`;
    }
}
export function stats(samples: number[]): string {
    if (samples.length === 0) return "n 0";
    const sorted = [...samples].sort((a, b) => a - b);
    const at = (q: number) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))].toFixed(1);
    return `n ${sorted.length}, median ${at(0.5)} ms, p90 ${at(0.9)} ms, p99 ${at(0.99)} ms, max ${sorted[sorted.length - 1].toFixed(1)} ms`;
}
