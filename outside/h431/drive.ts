// Seat h431's driver: sends request lines to one `eidnara-host gateway` and records what it says, word for word.
// usage: bun drive.ts <case name> <case file.json>
// case file: {"args":[...gateway arguments], "env":{...}, "lines":[request objects; "$H" stands for the bound handle],
//             "data": "<data root>", "answer_wait_ms": 8000}
import { readFileSync, writeFileSync } from "node:fs";

const [name, file] = process.argv.slice(2);
const spec = JSON.parse(readFileSync(file, "utf8"));
const scratch = readFileSync("/home/tsw/research/outside/scratch-path", "utf8").trim();
const data = spec.data ?? `${scratch}/d1`;
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: data, ...(spec.env ?? {}) };
const program = spec.program ?? "/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host";
const child = Bun.spawn([program, ...(spec.args ?? ["gateway"])], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });

const out: string[] = [];
const cut = (text: string) => (text.length > 700 ? `${text.slice(0, 500)} …[${text.length} bytes in all]… ${text.slice(-120)}` : text);
const decoder = new TextDecoder();
let pending = "";
const reader = child.stdout.getReader();
async function answer(waitMs: number): Promise<string | null> {
    const end = Date.now() + waitMs;
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const line = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return line;
        }
        const left = end - Date.now();
        if (left <= 0) return null;
        const got = await Promise.race([reader.read(), new Promise<null>((r) => setTimeout(() => r(null), left))]);
        if (got === null) return null;
        if (got.done) return pending.length > 0 ? ((pending = ""), "(output ended inside a line)") : "(output ended)";
        pending += decoder.decode(got.value, { stream: true });
    }
}

let handle = "";
const answers: unknown[] = [];
for (const request of spec.lines ?? []) {
    if (request && typeof request === "object" && typeof request.$run === "string") {
        // A step of the case that is no line of the gateway: a command of the seat's own, such as the daemon's stop.
        const ran = Bun.spawnSync(["/bin/sh", "-c", request.$run], { env });
        out.push(`$ ${request.$run}`);
        for (const l of `${ran.stdout}${ran.stderr}`.split("\n").filter((l) => l.length > 0)) out.push(`  ${cut(l)}`);
        out.push(`  (exit ${ran.exitCode})`);
        continue;
    }
    if (request && typeof request === "object" && request.$tell !== undefined) {
        // A line that expects no answer, as a notification of the tool mode's protocol is.
        const told = JSON.stringify(request.$tell);
        out.push(`> ${cut(told)}   (no answer is due)`);
        child.stdin.write(`${told}\n`);
        await child.stdin.flush();
        continue;
    }
    const raw = typeof request === "string" ? request : JSON.stringify(request);
    const line = raw.replaceAll("$H", handle);
    out.push(`> ${cut(line)}`);
    const sent = Date.now();
    try {
        child.stdin.write(`${line}\n`);
        await child.stdin.flush();
    } catch (error) {
        out.push(`  (the write failed: ${error})`);
    }
    const got = await answer(spec.answer_wait_ms ?? 8000);
    out.push(`< ${got === null ? "(no answer line within the wait)" : cut(got)}   [${Date.now() - sent} ms]`);
    try {
        const parsed = got === null ? null : JSON.parse(got);
        answers.push(parsed);
        if (parsed && typeof parsed.handle === "string" && handle === "") handle = parsed.handle;
    } catch {
        answers.push(null);
    }
}
try {
    child.stdin.end();
} catch {}
const status = await Promise.race([child.exited, new Promise<string>((r) => setTimeout(() => r("still running after 6 s"), 6000))]);
if (typeof status === "string") child.kill();
const log = (await new Response(child.stderr).text()).split("\n").filter((l) => l.length > 0);
for (const l of log) out.push(`! ${cut(l)}`);
out.push(`= exit status ${status}`);
const text = `# case ${name}: eidnara-host ${(spec.args ?? ["gateway"]).join(" ")}${spec.env ? `  env ${JSON.stringify(spec.env)}` : ""}\n${out.join("\n")}\n`;
writeFileSync(`/home/tsw/research/outside/cases/${name}.txt`, text);
writeFileSync(`/home/tsw/research/outside/cases/${name}.answers.json`, `${JSON.stringify(answers)}\n`);
process.stdout.write(text);
