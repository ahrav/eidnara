// h276 rig: drives the real OpenCode (opencode serve) through a list of steps, as one person.
// usage: bun oc-drive.ts STEPS.json OUT-PREFIX
// steps: {say}, {cmd, args} (one of Eidnara's commands), {sh} (a shell line in the person's environment), {wait},
//        {restart} (end the server, start it again, go on with the same session), {newsession}
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
import { createOpencodeClient } from "@opencode-ai/sdk";

const S = "/data/tsw/tmp/h464.uaNOgB";
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const DIR = `${S}/o/w`;
const [stepsFile, outPrefix] = process.argv.slice(2) as [string, string];
const steps = JSON.parse(readFileSync(stepsFile, "utf8")) as Array<Record<string, unknown>>;
const eventsFile = `${outPrefix}.events.jsonl`;
writeFileSync(eventsFile, "");
const t0 = Date.now();
const say = (line: string): void => console.log(`[${((Date.now() - t0) / 1000).toFixed(1)}s] ${line}`);

let child: ChildProcess | undefined;
// biome-ignore lint/suspicious/noExplicitAny: the SDK's client, used loosely
let client: any;
let ended: AbortController | undefined;
let sessionId: string | undefined = process.env.H348_SESSION;
let port = 0;
const query = { directory: DIR };

async function open(): Promise<void> {
    port = 20000 + Math.floor(Math.random() * 20000);
    child = spawn(`${S}/oenv.sh`, [...(process.env.H348_EXTRA ?? "").split(" ").filter(Boolean), "opencode", "serve", "--port", String(port), "--hostname", "127.0.0.1"], {
        cwd: DIR,
        stdio: ["ignore", "pipe", "pipe"],
    });
    for (const stream of [child.stdout, child.stderr])
        stream?.on("data", (chunk: Buffer) => {
            for (const line of chunk.toString("utf8").split("\n")) if (line.trim()) say(`OC-SERVE ${line.slice(0, 500)}`);
        });
    child.on("exit", (code, signal) => say(`OC-EXIT code=${code} signal=${signal}`));
    const url = `http://127.0.0.1:${port}`;
    for (let i = 0; i < 300; i++) {
        try {
            const r = await fetch(`${url}/config?directory=${encodeURIComponent(DIR)}`, { signal: AbortSignal.timeout(4000) });
            if (r.ok) break;
        } catch {}
        await Bun.sleep(200);
    }
    client = createOpencodeClient({ baseUrl: url });
    ended = new AbortController();
    const events = await client.event.subscribe({ query, signal: ended.signal });
    void (async () => {
        for await (const event of events.stream) {
            appendFileSync(eventsFile, `${JSON.stringify(event)}\n`);
            if (event.type === "tui.toast.show")
                say(`OC-TOAST [${event.properties?.variant ?? ""}] ${event.properties?.title ?? ""}: ${String(event.properties?.message ?? "").slice(0, 1500)}`);
            else if (event.type === "session.error")
                say(`OC-SESSION-ERROR ${JSON.stringify(event.properties).slice(0, 800)}`);
        }
    })().catch(() => undefined);
    if (!sessionId) sessionId = (await client.session.create({ query })).data?.id;
    say(`OC-OPEN session=${sessionId} port=${port}`);
}

async function close(): Promise<void> {
    if (!child) return;
    try {
        await Promise.race([client.instance.dispose({ query }), Bun.sleep(5000)]);
    } catch {}
    await Bun.sleep(1500);
    ended?.abort();
    const gone = new Promise<void>((resolve) => child?.once("exit", () => resolve()));
    child.kill("SIGTERM");
    const timer = setTimeout(() => child?.kill("SIGKILL"), 10_000);
    await gone;
    clearTimeout(timer);
    child = undefined;
}

async function showLast(): Promise<void> {
    const got = await client.session.messages({ path: { id: sessionId }, query });
    const messages = (got.data ?? []) as Array<{ info: { role: string }; parts: Array<Record<string, unknown>> }>;
    const lastUser = messages.map((m) => m.info.role).lastIndexOf("user");
    for (const m of messages.slice(lastUser + 1)) {
        for (const p of m.parts) {
            if (p.type === "text") say(`OC-MSG ${m.info.role}: ${String(p.text).slice(0, 800)}`);
            else if (p.type === "tool") {
                const st = p.state as { status?: string; output?: string; error?: string } | undefined;
                say(`OC-TOOL ${p.tool} status=${st?.status} output=${JSON.stringify(st?.output ?? st?.error ?? "").slice(0, 300)}`);
            }
        }
    }
}

await open();
for (const step of steps) {
    if (typeof step.say === "string") {
        say(`YOU: ${step.say.slice(0, 300)}`);
        const { error } = await client.session.prompt({
            path: { id: sessionId },
            query,
            body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text: step.say }] },
        });
        if (error) say(`OC-PROMPT-ERROR ${JSON.stringify(error).slice(0, 800)}`);
        await showLast();
        await Bun.sleep(1500);
    } else if (typeof step.sayq === "string") {
        // A prompt whose turn asks the person with OpenCode's question tool: the person types `answer` into it.
        say(`YOU: ${step.sayq.slice(0, 300)}`);
        const prompting = client.session.prompt({
            path: { id: sessionId },
            query,
            body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text: step.sayq }] },
        });
        const base = `http://127.0.0.1:${port}`;
        let answered = 0;
        for (let i = 0; i < 150 && answered < Number(step.times ?? 1); i++) {
            await Bun.sleep(400);
            try {
                const listed = (await (await fetch(`${base}/question?directory=${encodeURIComponent(DIR)}`)).json()) as Array<{ id: string; questions?: Array<{ question?: string }> }>;
                for (const request of listed ?? []) {
                    say(`OC-QUESTION ${JSON.stringify(request).slice(0, 600)}`);
                    const answers = (request.questions ?? [{}]).map(() => [String(step.answer)]);
                    const r = await fetch(`${base}/question/${request.id}/reply?directory=${encodeURIComponent(DIR)}`, {
                        method: "POST",
                        headers: { "content-type": "application/json" },
                        body: JSON.stringify({ answers }),
                    });
                    say(`YOU-TYPED-INTO-QUESTION ${String(step.answer).slice(0, 300)} -> ${r.status}`);
                    answered++;
                }
            } catch (error) {
                say(`OC-QUESTION-ERROR ${String(error).slice(0, 200)}`);
            }
        }
        const { error } = await prompting;
        if (error) say(`OC-PROMPT-ERROR ${JSON.stringify(error).slice(0, 800)}`);
        await showLast();
        await Bun.sleep(1500);
    } else if (typeof step.cmd === "string") {
        say(`YOU: /${step.cmd} ${step.args ?? ""}`);
        const { error, data } = await client.session.command({
            path: { id: sessionId },
            query,
            body: { command: step.cmd, arguments: String(step.args ?? ""), model: `amazon-bedrock/${MODEL}` },
        });
        say(`OC-CMD-ANSWER ${typeof error === "string" ? error.slice(0, 3000) : JSON.stringify(error ?? data).slice(0, 3000)}`);
        await Bun.sleep(Number(step.settle ?? 2000));
    } else if (step.mention) {
        // h464: the person's `@file` in the prompt, as the terminal sends it: the typed text and a file part.
        const m = step.mention as { text: string; file: string };
        say(`YOU: ${m.text.slice(0, 300)}  [with @${m.file} as a file part]`);
        const at = m.text.indexOf(`@${m.file}`);
        const { error } = await client.session.prompt({
            path: { id: sessionId },
            query,
            body: {
                model: { providerID: "amazon-bedrock", modelID: MODEL },
                parts: [
                    { type: "text", text: m.text },
                    {
                        type: "file",
                        mime: "text/plain",
                        filename: m.file,
                        url: `file://${DIR}/${m.file}`,
                        source: { type: "file", path: `${DIR}/${m.file}`, text: { start: at, end: at + m.file.length + 1, value: `@${m.file}` } },
                    },
                ],
            },
        });
        if (error) say(`OC-PROMPT-ERROR ${JSON.stringify(error).slice(0, 800)}`);
        await showLast();
        await Bun.sleep(1500);
    } else if (step.runf) {
        // h464: `opencode run -f FILE MESSAGE` at the person's shell, attached to the server that holds the session.
        const r = step.runf as { file: string; msg: string };
        const argv = ["opencode", "run", "--attach", `http://127.0.0.1:${port}`, "-s", String(sessionId), "-m", `amazon-bedrock/${MODEL}`, "-f", r.file, "--", r.msg];
        say(`SHELL: ${argv.join(" ").slice(0, 300)}`);
        const ran = spawnSync(`${S}/oenv.sh`, argv, { encoding: "utf8", cwd: DIR, timeout: 120_000 });
        for (const line of `${ran.stdout}${ran.stderr}`.split("\n")) if (line.trim()) say(`  | ${line.slice(0, 600)}`);
        say(`OC-RUN status=${ran.status}`);
        await showLast();
    } else if (typeof step.sh === "string") {
        say(`SHELL: ${step.sh.slice(0, 300)}`);
        const ran = spawnSync(`${S}/oenv.sh`, ["bash", "-c", step.sh], { encoding: "utf8", cwd: DIR });
        for (const line of `${ran.stdout}${ran.stderr}`.split("\n")) if (line.trim()) say(`  | ${line.slice(0, 1200)}`);
    } else if (typeof step.bang === "string") {
        say(`YOU: !${step.bang}`);
        const { error, data } = await client.session.shell({ path: { id: sessionId }, query, body: { agent: "build", command: step.bang, model: { providerID: "amazon-bedrock", modelID: MODEL } } });
        say(`OC-BANG ${JSON.stringify(error ?? data).slice(0, 500)}`);
    } else if (step.todos) {
        // OpenCode's own to-do list of the session, as its panel shows it.
        const { error, data } = await client.session.todo({ path: { id: sessionId }, query });
        say(`OC-TODOS ${JSON.stringify(error ?? data).slice(0, 900)}`);
    } else if (step.deletesession) {
        const { error, data } = await client.session.delete({ path: { id: String(step.deletesession === true ? sessionId : step.deletesession) }, query });
        say(`OC-DELETE ${JSON.stringify(error ?? data).slice(0, 300)}`);
    } else if (typeof step.wait === "number") {
        await Bun.sleep(step.wait);
    } else if (step.restart) {
        await close();
        await open();
    } else if (step.newsession) {
        sessionId = (await client.session.create({ query })).data?.id;
        say(`OC-NEW session=${sessionId}`);
    }
}
await Bun.sleep(2000);
await close();
say("DONE");
process.exit(0);
