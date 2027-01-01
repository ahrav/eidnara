// One open session of Claude Code across acts of the person's shell: bun cc-open.ts <cell> <dir> <step>...
// A step "SH <command>" runs in the person's shell; "WAIT <ms>" waits; every other step is a typed message, sent on the
// open run's standard input (stream-json) and waited for until its result line. Prints each result's text.
import { spawn, spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";

const S = "/data/tsw/tmp/h509.sBC2w0";
const [cell, dir, ...steps] = process.argv.slice(2) as [string, string, ...string[]];
const shellEnv = (script: string): Record<string, string> => {
    const out = spawnSync("bash", ["-c", `source ${script} && env -0`], { encoding: "utf8", env: { PATH: "/usr/bin:/bin" } }).stdout;
    return Object.fromEntries(out.split("\0").filter(Boolean).map((l) => [l.slice(0, l.indexOf("=")), l.slice(l.indexOf("=") + 1)]));
};
const claudeEnv = shellEnv(`${S}/rig/claude-env.sh`);
const personEnv = shellEnv(`${S}/rig/person-env.sh`);
if (process.env.H509_DATA_ROOT) personEnv.XDG_DATA_HOME = process.env.H509_DATA_ROOT;
if (process.env.H509_CC_CONF) claudeEnv.CLAUDE_CONFIG_DIR = process.env.H509_CC_CONF;
writeFileSync(`${S}/peer-a/cell`, cell);
mkdirSync(`${S}/out/cc`, { recursive: true });
const record = `${S}/out/cc/${cell}.jsonl`;
const now = (): string => new Date().toISOString().slice(11, 19);
const child = spawn("claude", ["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--allowedTools", "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write"], { cwd: dir, env: claudeEnv, stdio: ["pipe", "pipe", "pipe"] });
const events: Array<Record<string, unknown>> = [];
let buffer = "";
let stderr = "";
child.stdout.on("data", (c: Buffer) => {
    buffer += c.toString();
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
        const line = buffer.slice(0, at);
        buffer = buffer.slice(at + 1);
        try {
            const event = JSON.parse(line) as Record<string, unknown>;
            events.push(event);
            appendFileSync(record, `${JSON.stringify({ at: now(), event })}\n`);
        } catch {
            /* a line that is no event */
        }
    }
});
child.stderr.on("data", (c: Buffer) => {
    stderr += c.toString();
});
let exited = false;
child.once("exit", () => {
    exited = true;
});
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
for (const step of steps) {
    const wait = /^WAIT (\d+)$/.exec(step);
    if (wait) {
        await sleep(Number(wait[1]));
    } else if (step.startsWith("SH ")) {
        const done = spawnSync("bash", ["-c", step.slice(3)], { cwd: dir, env: personEnv, encoding: "utf8", timeout: 120_000 });
        const out = `${done.stdout ?? ""}${done.stderr ?? ""}`.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").split("\n").filter((l) => l.trim()).slice(0, 6);
        console.log(JSON.stringify({ at: now(), shell: step.slice(3), status: done.status, out }));
    } else {
        const from = events.length;
        child.stdin.write(`${JSON.stringify({ type: "user", message: { role: "user", content: [{ type: "text", text: step }] } })}\n`);
        for (const end = Date.now() + 90_000; Date.now() < end && !exited; await sleep(100)) if (events.slice(from).some((e) => e.type === "result")) break;
        const result = events.slice(from).find((e) => e.type === "result") as { result?: string; is_error?: boolean } | undefined;
        const system = events.slice(from).filter((e) => e.type === "system").map((e) => JSON.stringify(e).slice(0, 600));
        console.log(JSON.stringify({ at: now(), typed: step, answer: result?.result ?? (exited ? "the run ended" : "no result in 90 s"), isError: result?.is_error, system }));
    }
}
child.stdin.end();
for (const end = Date.now() + 10_000; Date.now() < end && !exited; await sleep(100));
if (!exited) child.kill("SIGKILL");
console.log(JSON.stringify({ at: now(), ended: true, stderr: stderr.slice(-600) }));
process.exit(0);
