// h276 rig: drives the real Pi in RPC mode through a list of steps, as one person at one terminal.
// usage: bun pi-drive.ts STEPS.json OUT-PREFIX
// steps: {say}, {cmd} (a slash command), {sh} (a shell line run in the person's environment), {wait},
//        {restart} (close Pi, open it again on the same session), {newsession} (close Pi, open a new session)
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";

const S = "/data/tsw/tmp/h464.uaNOgB";
const MODEL = "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0";
const [stepsFile, outPrefix] = process.argv.slice(2) as [string, string];
const steps = JSON.parse(readFileSync(stepsFile, "utf8")) as Array<Record<string, unknown>>;
const eventsFile = `${outPrefix}.events.jsonl`;
writeFileSync(eventsFile, "");
const t0 = Date.now();
const say = (line: string): void => console.log(`[${((Date.now() - t0) / 1000).toFixed(1)}s] ${line}`);

let child: ChildProcess | undefined;
let buffer = "";
let seq = 0;
let sessionFile: string | undefined;
const answers: string[] = [];
function answerDialog(e: Record<string, unknown>): void {
    const a = answers.shift();
    let reply: Record<string, unknown> = { cancelled: true };
    if (a !== undefined) {
        if (e.method === "confirm") reply = { confirmed: a === "yes" };
        else if (e.method === "select") {
            const options = (e.options ?? []) as string[];
            const pick = a === "*first" ? options[0] : options.find((o) => o.includes(a));
            reply = pick === undefined ? { cancelled: true } : { value: pick };
        } else reply = { value: a };
    }
    say(`YOU-ANSWER ${JSON.stringify(reply).slice(0, 300)}`);
    child?.stdin?.write(`${JSON.stringify({ type: "extension_ui_response", id: e.id, ...reply })}\n`);
}
const waiters: Array<{ test: (e: Record<string, unknown>) => boolean; done: (e: Record<string, unknown>) => void }> = [];

function onRecord(e: Record<string, unknown>): void {
    appendFileSync(eventsFile, `${JSON.stringify(e)}\n`);
    const type = String(e.type);
    if (type === "extension_ui_request") {
        say(`PI-UI ${e.method}${e.notifyType ? `(${e.notifyType})` : ""}: ${JSON.stringify(e.message ?? e.title ?? e.text ?? "").slice(0, 1500)}`);
        say(`PI-UI-DETAIL ${JSON.stringify({ options: e.options, placeholder: e.placeholder, title: e.title }).slice(0, 1200)}`);
        if (["confirm", "select", "input", "editor"].includes(String(e.method))) {
            answerDialog(e);
        }
    } else if (type === "tool_execution_end") {
        say(`PI-TOOL ${e.toolName} isError=${e.isError} result=${JSON.stringify(e.result ?? "").slice(0, 300)}`);
    } else if (type === "message_end") {
        const m = e.message as { role?: string; content?: unknown; customType?: string } | undefined;
        if (m && m.role !== "user" && m.role !== "toolResult") {
            const text = Array.isArray(m.content)
                ? m.content.map((c: { type?: string; text?: string; name?: string }) => c.text ?? (c.type === "toolCall" ? `<toolCall ${c.name}>` : "")).join(" ")
                : String(m.content ?? "");
            say(`PI-MSG ${m.role}${m.customType ? `/${m.customType}` : ""}: ${text.slice(0, 1500)}`);
        }
    } else if (type === "response" && e.success === false) {
        say(`PI-RESPONSE-ERROR ${e.command}: ${e.error}`);
    }
    for (let i = waiters.length - 1; i >= 0; i--) {
        const w = waiters[i]!;
        if (w.test(e)) {
            waiters.splice(i, 1);
            w.done(e);
        }
    }
}

function waitFor(test: (e: Record<string, unknown>) => boolean, ms: number, label: string): Promise<Record<string, unknown> | undefined> {
    return new Promise((resolve) => {
        const timer = setTimeout(() => {
            say(`TIMEOUT waiting for ${label}`);
            resolve(undefined);
        }, ms);
        waiters.push({ test, done: (e) => { clearTimeout(timer); resolve(e); } });
    });
}

function send(command: Record<string, unknown>): Promise<Record<string, unknown> | undefined> {
    const id = `c${++seq}`;
    const answered = waitFor((e) => e.type === "response" && e.id === id, 120_000, `response ${command.type}`);
    child?.stdin?.write(`${JSON.stringify({ id, ...command })}\n`);
    return answered;
}

async function open(resume: boolean): Promise<void> {
    const args = ["pi", "--mode", "rpc", "--model", MODEL, "--no-skills", "--no-themes", "--no-prompt-templates"];
    if (resume && sessionFile) args.push("--session", sessionFile);
    child = spawn(`${S}/penv.sh`, [...(process.env.H348_EXTRA ?? "").split(" ").filter(Boolean), ...args], { cwd: `${S}/p/w`, stdio: ["pipe", "pipe", "pipe"] });
    buffer = "";
    child.stdout?.on("data", (chunk: Buffer) => {
        buffer += chunk.toString("utf8");
        for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
            const line = buffer.slice(0, at).replace(/\r$/, "");
            buffer = buffer.slice(at + 1);
            if (line.trim().length === 0) continue;
            try {
                onRecord(JSON.parse(line) as Record<string, unknown>);
            } catch {
                say(`PI-STDOUT ${line.slice(0, 300)}`);
            }
        }
    });
    child.stderr?.on("data", (chunk: Buffer) => {
        for (const line of chunk.toString("utf8").split("\n")) if (line.trim()) say(`PI-STDERR ${line.slice(0, 600)}`);
    });
    child.on("exit", (code, signal) => say(`PI-EXIT code=${code} signal=${signal}`));
    const state = await send({ type: "get_state" });
    const data = (state?.data ?? {}) as { sessionId?: string; sessionFile?: string };
    sessionFile = data.sessionFile;
    say(`PI-OPEN session=${data.sessionId} file=${data.sessionFile}`);
}

async function close(): Promise<void> {
    if (!child) return;
    const gone = new Promise<void>((resolve) => child?.once("exit", () => resolve()));
    child.stdin?.end();
    const timer = setTimeout(() => child?.kill("SIGTERM"), 20_000);
    await gone;
    clearTimeout(timer);
    child = undefined;
}

if (process.env.H348_SESSION) sessionFile = process.env.H348_SESSION;
await open(Boolean(process.env.H348_SESSION));
for (const step of steps) {
    if (typeof step.say === "string") {
        say(`YOU: ${step.say.slice(0, 300)}`);
        const ended = waitFor((e) => e.type === "agent_end", 180_000, "agent_end");
        const response = await send({ type: "prompt", message: step.say });
        if (response?.success === false) continue;
        await ended;
        await Bun.sleep(1500);
    } else if (typeof step.cmd === "string") {
        say(`YOU: ${step.cmd}`);
        const response = await send({ type: "prompt", message: step.cmd });
        say(`PI-CMD disposition=${JSON.stringify((response?.data as { disposition?: string } | undefined)?.disposition)}`);
        await Bun.sleep(Number(step.settle ?? 4000));
    } else if (step.printfile) {
        // h464: `pi -p @FILE MESSAGE` at the person's shell, on the same session; Pi in RPC mode is closed meanwhile.
        const r = step.printfile as { file: string; msg: string };
        await close();
        const argv = ["pi", "-p", "--model", MODEL, "--no-skills", "--no-themes", "--no-prompt-templates", "--session", String(sessionFile), `@${r.file}`, r.msg];
        say(`SHELL: ${argv.join(" ").slice(0, 300)}`);
        const ran = spawnSync(`${S}/penv.sh`, argv, { encoding: "utf8", cwd: `${S}/p/w`, timeout: 180_000 });
        for (const line of `${ran.stdout}${ran.stderr}`.split("\n")) if (line.trim()) say(`  | ${line.slice(0, 600)}`);
        say(`PI-PRINT status=${ran.status}`);
        await open(true);
    } else if (typeof step.sh === "string") {
        say(`SHELL: ${step.sh.slice(0, 300)}`);
        const ran = spawnSync(`${S}/penv.sh`, ["bash", "-c", step.sh], { encoding: "utf8", cwd: `${S}/p/w` });
        for (const line of `${ran.stdout}${ran.stderr}`.split("\n")) if (line.trim()) say(`  | ${line.slice(0, 1200)}`);
    } else if (typeof step.bang === "string") {
        say(`YOU: !${step.bang}`);
        const response = await send({ type: "bash", command: step.bang, ...(step.exclude ? { excludeFromContext: true } : {}) });
        say(`PI-BANG ${JSON.stringify(response?.data ?? response?.error ?? "").slice(0, 400)}`);
    } else if (step.newinproc) {
        const response = await send({ type: "new_session" });
        say(`PI-NEW-IN-PROCESS ${JSON.stringify(response?.data ?? response?.error ?? "").slice(0, 300)}`);
    } else if (Array.isArray(step.answers)) {
        answers.push(...(step.answers as string[]));
    } else if (typeof step.wait === "number") {
        await Bun.sleep(step.wait);
    } else if (step.restart) {
        await close();
        await open(true);
    } else if (step.newsession) {
        await close();
        sessionFile = undefined;
        await open(false);
    }
}
await Bun.sleep(2000);
await close();
say("DONE");
process.exit(0);
