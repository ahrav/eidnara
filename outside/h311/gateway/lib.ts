// Run: export PATH=/opt/node/line-24/bin:$PATH; bun walk.ts "$(mktemp -d "$TMPDIR/h311gw.XXXXXX")"
import { type ChildProcess, spawn } from "node:child_process";
import { appendFileSync, closeSync, existsSync, mkdirSync, openSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export const HOST = "/data/tsw/checkout/target/release/eidnara-host";
export const FIXTURE = "/data/tsw/checkout/target/release/examples/direct_host_fixture";
export const OUT = "/home/tsw/research/outside/h311/gateway";
export const SCRATCH = process.argv[2] ?? "";
if (!SCRATCH.includes("/h311gw.") || !existsSync(SCRATCH)) {
    console.error('usage: bun walk.ts <a directory made by mktemp -d "$TMPDIR/h311gw.XXXXXX">');
    process.exit(2);
}
export const ROOT = join(SCRATCH, "d");
export const HOME = join(SCRATCH, "home");
export const CFG = join(SCRATCH, "cfg");
export const TMP = join(SCRATCH, "t");
export const LOGS = join(SCRATCH, "logs");
export const MARKER = "zq311alpha";
export const USERPART = "zq311userpart";
export const CONTROL = "qc311control";

export const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

const MD = join(OUT, "transcript.md");
const JSONL = join(OUT, "transcript.jsonl");

export interface Entry {
    act: string;
    version: string;
    gateway: string;
    what: string;
    sent: string | null;
    answers: string[];
    stderr: string[];
    blocks?: string[];
    note?: string;
}

export function startTranscript(head: string): void {
    writeFileSync(JSONL, "");
    writeFileSync(MD, `# h311 gateway walk: transcript\n\n${head}\n`);
}

export function record(entry: Entry): void {
    appendFileSync(JSONL, `${JSON.stringify(entry)}\n`);
    let md = `\n### act ${entry.act} [${entry.version}] ${entry.gateway}: ${entry.what}\n\n~~~text\n`;
    if (entry.sent !== null) md += `SENT:   ${entry.sent}\n`;
    for (const answer of entry.answers) md += `ANSWER: ${answer}\n`;
    (entry.blocks ?? []).forEach((block, index) => {
        md += `TEXT BLOCK ${index + 1}: ${block}\n`;
    });
    for (const line of entry.stderr) md += `STDERR: ${line}\n`;
    if (entry.note) md += `NOTE:   ${entry.note}\n`;
    md += "~~~\n";
    appendFileSync(MD, md);
    console.log(`act ${entry.act} [${entry.version}] ${entry.what} -> ${(entry.answers[0] ?? "").slice(0, 160)}`);
}

export class Fixture {
    private child: ChildProcess | null = null;
    private starts = 0;

    async start(): Promise<string> {
        this.starts += 1;
        for (const dir of [ROOT, HOME, CFG, TMP, LOGS]) mkdirSync(dir, { recursive: true, mode: 0o700 });
        const outLog = join(LOGS, `fixture-${this.starts}.stdout`);
        const err = openSync(join(LOGS, `fixture-${this.starts}.stderr`), "a");
        const env = { PATH: "/usr/bin:/bin", HOME, XDG_CONFIG_HOME: CFG, XDG_DATA_HOME: ROOT, TMPDIR: TMP, NO_COLOR: "1" };
        const child = spawn(FIXTURE, ["--state-root", ROOT], { cwd: SCRATCH, env, stdio: ["ignore", "pipe", err] });
        closeSync(err);
        writeFileSync(join(SCRATCH, "fixture.pid"), `${child.pid}\n`);
        this.child = child;
        return await new Promise<string>((resolve, reject) => {
            let text = "";
            let done = false;
            const timer = setTimeout(() => reject(new Error("the fixture's readiness timed out")), 60_000);
            child.stdout?.on("data", (chunk: Buffer) => {
                appendFileSync(outLog, chunk);
                if (done) return;
                text += chunk.toString("utf8");
                const end = text.indexOf("\n");
                if (end < 0) return;
                done = true;
                clearTimeout(timer);
                resolve(text.slice(0, end));
            });
            child.once("exit", (code, signal) => {
                clearTimeout(timer);
                if (!done) reject(new Error(`the fixture exited before readiness: code=${code} signal=${signal}`));
            });
        });
    }

    async stop(): Promise<string> {
        const child = this.child;
        this.child = null;
        if (!child) return "no fixture runs";
        if (child.exitCode !== null || child.signalCode !== null) {
            return `the fixture had ended: code=${child.exitCode} signal=${child.signalCode}`;
        }
        const exited = new Promise<string>((resolve) => {
            child.once("exit", (code, signal) => resolve(`the fixture ended: code=${code} signal=${signal}`));
        });
        child.kill("SIGTERM");
        const ended = await Promise.race([exited, sleep(15_000).then(() => null)]);
        if (ended !== null) return ended;
        child.kill("SIGKILL");
        return `${await exited} (behind SIGKILL)`;
    }
}
