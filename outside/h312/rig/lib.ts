// The walk's tools of seat h303: one person's shell, a Pi session over its RPC mode, an OpenCode session over its own
// server, the product's commands, the tool mode's client, and the reading of what the scripted model was sent.
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";

export const S = "/data/tsw/tmp/h312.uuFAAx";
export const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
export const HOST_BIN = (person: string): string => `${S}/${person}/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
export const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
export const now = (): string => new Date().toISOString().slice(11, 19);

const PORTS: Record<string, number> = { p1: 18931, p2: 18932, p3: 18933, o1: 18941, o2: 18942, o3: 18943 };
export const peerDir = (person: string): string => `${S}/peer-${person}`;
export const homeOf = (person: string): string => `${S}/${person}`;

/** The person's environment, written out whole, as rig/env.sh gives it to a shell: nothing of the seat's own session reaches a harness. */
export function personEnv(person: string, withInstall = true): Record<string, string> {
    const home = homeOf(person);
    mkdirSync(`${S}/t/${person}`, { recursive: true });
    return {
        HOME: home,
        PATH: `/opt/node/line-24/bin:${withInstall ? `${home}/eidnara-install/node_modules/.bin:` : ""}${S}/g/bin:/usr/local/bin:/usr/bin:/bin`,
        TERM: "xterm-256color",
        LANG: "C.UTF-8",
        TMPDIR: `${S}/t/${person}`,
        AWS_ACCESS_KEY_ID: "AKIDH312SCRIPTEDONLY",
        AWS_SECRET_ACCESS_KEY: "h312/scripted+only/secret",
        AWS_REGION: "us-east-1",
        HTTPS_PROXY: `http://127.0.0.1:${PORTS[person]}`,
        NODE_EXTRA_CA_CERTS: `${S}/peer-${person}/cert.pem`,
    };
}

export function setCell(person: string, label: string): void {
    writeFileSync(`${peerDir(person)}/cell`, label);
}

export interface PeerRecord {
    at: string;
    caller: string;
    model?: string;
    agent?: string;
    reply?: { kind: string; text?: string; name?: string; input?: unknown };
    body?: { system?: Array<{ text?: string }>; messages?: Array<{ role: string; content?: Array<Record<string, unknown>> }>; toolConfig?: unknown };
    host?: string;
    bytes?: number;
    messages?: number;
    marks?: Record<string, number>;
    toolNames?: string[];
    cut?: { system?: string; tools?: string[]; lastUser?: string; messages?: Array<{ role: string; kinds: string; chars: number; head: string; marks: string[]; hasSummary: boolean; memory?: string }> };
}
export function peerRecords(person: string, label: string): PeerRecord[] {
    const file = `${peerDir(person)}/logs/${label}.jsonl`;
    if (!existsSync(file)) return [];
    return readFileSync(file, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((l) => JSON.parse(l) as PeerRecord);
}

export async function waitFor(what: () => boolean, timeoutMs: number, stepMs = 250): Promise<boolean> {
    for (const end = Date.now() + timeoutMs; Date.now() < end; await sleep(stepMs)) if (what()) return true;
    return what();
}

export function run(command: string, args: string[], env: Record<string, string>, cwd: string, timeoutMs = 120_000): { status: number | null; out: string } {
    const done = spawnSync(command, args, { env, cwd, encoding: "utf8", timeout: timeoutMs });
    return { status: done.status, out: `${done.stdout ?? ""}${done.stderr ?? ""}`.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "") };
}
export const eidnara = (args: string[], env: Record<string, string>, cwd: string) => run("eidnara", args, env, cwd);

/** Starts a program as a shell does behind `cd <place>`: the working directory by the name that was typed. */
function inPlace(place: string, command: string, env: Record<string, string>): ChildProcess {
    return spawn("bash", ["-c", `cd "$1" && exec ${command}`, "bash", place], { env: { ...env, PWD: place }, stdio: ["pipe", "pipe", "pipe"] });
}

export class PiSession {
    readonly events: Array<Record<string, unknown>> = [];
    /** What Pi told the person unasked or as a command's answer: notices, status lines, dialogs. */
    readonly told: string[] = [];
    stderr = "";
    private buffer = "";
    private next = 0;
    private readonly waiting = new Map<string, (r: Record<string, unknown>) => void>();
    private constructor(readonly child: ChildProcess, private readonly record: string) {}

    static async open(place: string, env: Record<string, string>, record: string, extra = ""): Promise<PiSession> {
        const child = inPlace(place, `pi --mode rpc --model amazon-bedrock/${MODEL} ${extra}`, env);
        const session = new PiSession(child, record);
        child.stderr?.on("data", (c: Buffer) => {
            session.stderr += c.toString();
        });
        child.stdout?.on("data", (c: Buffer) => {
            session.buffer += c.toString();
            for (let at = session.buffer.indexOf("\n"); at >= 0; at = session.buffer.indexOf("\n")) {
                const line = session.buffer.slice(0, at);
                session.buffer = session.buffer.slice(at + 1);
                session.take(line);
            }
        });
        const state = await session.send("get_state", {}, 120_000);
        appendFileSync(record, `${JSON.stringify({ at: now(), opened: place, state })}\n`);
        return session;
    }

    private take(line: string): void {
        let event: Record<string, unknown>;
        try {
            event = JSON.parse(line) as Record<string, unknown>;
        } catch {
            return;
        }
        if (event.type !== "message_update") appendFileSync(this.record, `${JSON.stringify({ at: now(), event })}\n`);
        if (event.type === "response" && typeof event.id === "string" && this.waiting.has(event.id)) {
            this.waiting.get(event.id)?.(event);
            this.waiting.delete(event.id);
            return;
        }
        this.events.push(event);
        if (event.type === "extension_ui_request") {
            const method = String(event.method);
            const text = [event.title, event.message, event.text, event.statusText, Array.isArray(event.widgetLines) ? (event.widgetLines as string[]).join(" | ") : undefined]
                .filter((v) => typeof v === "string" && v.length > 0)
                .join(" :: ");
            if (text) this.told.push(`[${method}] ${text}`);
            // A dialog of the product's is answered as a person who agrees would: confirm with yes.
            if (method === "confirm") this.child.stdin?.write(`${JSON.stringify({ type: "extension_ui_response", id: event.id, confirmed: true })}\n`);
            else if (method === "select" || method === "input" || method === "editor") this.child.stdin?.write(`${JSON.stringify({ type: "extension_ui_response", id: event.id, cancelled: true })}\n`);
        }
    }

    /** One RPC command of Pi's own, as a client sends it. */
    rpc(type: string, params: Record<string, unknown> = {}, timeoutMs = 120_000): Promise<Record<string, unknown>> {
        return this.send(type, params, timeoutMs);
    }

    private send(type: string, params: Record<string, unknown>, timeoutMs: number): Promise<Record<string, unknown>> {
        const id = `h312-${++this.next}`;
        return new Promise((resolve, reject) => {
            const timer = setTimeout(() => reject(new Error(`Pi gave no answer to ${type} in ${timeoutMs} ms\n${this.stderr.slice(-2000)}`)), timeoutMs);
            this.waiting.set(id, (r) => {
                clearTimeout(timer);
                resolve(r);
            });
            this.child.stdin?.write(`${JSON.stringify({ ...params, id, type })}\n`);
        });
    }

    /** One typed message and the agent's whole turn; answers with the assistant's last text. */
    async prompt(text: string, timeoutMs = 180_000): Promise<string> {
        const from = this.events.length;
        await this.send("prompt", { message: text }, timeoutMs);
        const ended = await waitFor(() => this.events.slice(from).some((e) => e.type === "agent_end"), timeoutMs, 100);
        if (!ended) throw new Error(`Pi's turn did not end in ${timeoutMs} ms\n${this.stderr.slice(-2000)}`);
        const end = this.events.slice(from).find((e) => e.type === "agent_end") as { messages?: Array<{ role?: string; content?: Array<{ type?: string; text?: string }> }> };
        const last = [...(end.messages ?? [])].reverse().find((m) => m.role === "assistant");
        return (last?.content ?? []).filter((c) => c.type === "text").map((c) => c.text ?? "").join("");
    }

    /** A command of the product's, typed as a message; answers with what Pi told behind it. */
    async command(text: string, quietMs = 4_000): Promise<string[]> {
        const from = this.told.length;
        const fromEvents = this.events.length;
        await this.send("prompt", { message: text }, 60_000);
        await sleep(quietMs);
        const custom = this.events
            .slice(fromEvents)
            .filter((e) => e.type === "message_end" || e.type === "message_start")
            .map((e) => JSON.stringify((e as { message?: unknown }).message).slice(0, 4000));
        return [...this.told.slice(from), ...custom];
    }

    /** Pi's own `fork` from a user message of the active branch whose text holds `needle`: the process goes on in the new session file. */
    async forkAt(needle: string): Promise<Record<string, unknown>> {
        const listed = (await this.send("get_fork_messages", {}, 60_000)) as { data?: { messages?: Array<{ entryId: string; text: string }> } };
        const hit = (listed.data?.messages ?? []).find((m) => m.text.includes(needle));
        if (!hit) throw new Error(`no user message of the branch holds ${needle}`);
        return this.send("fork", { entryId: hit.entryId }, 60_000);
    }

    async state(): Promise<{ sessionFile?: string; sessionId?: string }> {
        return ((await this.send("get_state", {}, 60_000)) as { data?: { sessionFile?: string; sessionId?: string } }).data ?? {};
    }

    async quit(timeoutMs = 30_000): Promise<void> {
        if (this.child.exitCode !== null || this.child.signalCode !== null) return;
        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));
        this.child.kill("SIGTERM");
        await Promise.race([gone, sleep(timeoutMs)]);
        if (this.child.exitCode === null && this.child.signalCode === null) this.child.kill("SIGKILL");
    }
    kill(): void {
        this.child.kill("SIGKILL");
    }
}

export class OcSession {
    readonly told: string[] = [];
    stderr = "";
    id = "";
    private constructor(readonly child: ChildProcess, readonly url: string, private readonly record: string) {}

    static async open(place: string, env: Record<string, string>, record: string, session?: string): Promise<OcSession> {
        const child = inPlace(place, "opencode serve --port 0 --hostname 127.0.0.1", env);
        let out = "";
        let err = "";
        child.stdout?.on("data", (c: Buffer) => {
            out += c.toString();
        });
        child.stderr?.on("data", (c: Buffer) => {
            err += c.toString();
        });
        const up = await waitFor(() => /listening on (http:\/\/[\d.]+:\d+)/.test(out + err), 120_000, 100);
        if (!up) {
            child.kill("SIGKILL");
            throw new Error(`OpenCode's server did not come up\n${(out + err).slice(-3000)}`);
        }
        const url = (/listening on (http:\/\/[\d.]+:\d+)/.exec(out + err) as RegExpExecArray)[1] as string;
        const oc = new OcSession(child, url, record);
        child.stderr?.on("data", (c: Buffer) => {
            oc.stderr += c.toString();
        });
        void oc.listen();
        if (session) oc.id = session;
        else {
            const made = (await (await fetch(`${url}/session`, { method: "POST", headers: { "content-type": "application/json" }, body: "{}" })).json()) as { id?: string; directory?: string };
            oc.id = made.id ?? "";
            appendFileSync(record, `${JSON.stringify({ at: now(), opened: place, session: made })}\n`);
        }
        if (!oc.id) throw new Error("OpenCode began no session");
        return oc;
    }

    private async listen(): Promise<void> {
        try {
            const response = await fetch(`${this.url}/event`);
            const reader = response.body?.getReader();
            if (!reader) return;
            const decoder = new TextDecoder();
            let buffer = "";
            for (;;) {
                const { value, done } = await reader.read();
                if (done) return;
                buffer += decoder.decode(value, { stream: true });
                for (let at = buffer.indexOf("\n\n"); at >= 0; at = buffer.indexOf("\n\n")) {
                    const chunk = buffer.slice(0, at);
                    buffer = buffer.slice(at + 2);
                    const data = chunk.split("\n").filter((l) => l.startsWith("data:")).map((l) => l.slice(5)).join("");
                    if (!data) continue;
                    try {
                        const event = JSON.parse(data) as { type?: string; properties?: { title?: string; message?: string; variant?: string } };
                        if (event.type === "tui.toast.show") {
                            this.told.push(`[toast ${event.properties?.variant ?? ""}] ${event.properties?.title ?? ""}: ${event.properties?.message ?? ""}`);
                            appendFileSync(this.record, `${JSON.stringify({ at: now(), event })}\n`);
                        }
                    } catch {
                        /* a line that is no event */
                    }
                }
            }
        } catch {
            /* the server ended */
        }
    }

    async prompt(text: string, timeoutMs = 180_000): Promise<string> {
        const response = await fetch(`${this.url}/session/${this.id}/message`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] }),
            signal: AbortSignal.timeout(timeoutMs),
        });
        const raw = await response.text();
        appendFileSync(this.record, `${JSON.stringify({ at: now(), typed: text, status: response.status, answer: raw.slice(0, 6000) })}\n`);
        try {
            const parsed = JSON.parse(raw) as { parts?: Array<{ type?: string; text?: string }> };
            return (parsed.parts ?? []).filter((p) => p.type === "text").map((p) => p.text ?? "").join("");
        } catch {
            return raw.slice(0, 500);
        }
    }

    /** OpenCode's own compaction of this session, as `/compact` asks it. */
    async compact(timeoutMs = 180_000): Promise<string> {
        let raw: string;
        let status = 0;
        try {
            const response = await fetch(`${this.url}/session/${this.id}/summarize`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ providerID: "amazon-bedrock", modelID: MODEL }), signal: AbortSignal.timeout(timeoutMs) });
            status = response.status;
            raw = await response.text();
        } catch (error) {
            raw = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        appendFileSync(this.record, `${JSON.stringify({ at: now(), compact: true, status, answer: raw.slice(0, 4000) })}\n`);
        return `${status} ${raw.slice(0, 1500)}`;
    }

    /** The session's messages as OpenCode's server lists them. */
    async messages(): Promise<Array<{ info?: Record<string, unknown>; parts?: Array<Record<string, unknown>> }>> {
        const response = await fetch(`${this.url}/session/${this.id}/message`, { signal: AbortSignal.timeout(60_000) });
        return (await response.json()) as Array<{ info?: Record<string, unknown>; parts?: Array<Record<string, unknown>> }>;
    }

    /** One of the product's commands; its answer comes as the text of a failed request to every client but the terminal. */
    async command(name: string, args: string): Promise<string> {
        const response = await fetch(`${this.url}/session/${this.id}/command`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ command: name, arguments: args, model: `amazon-bedrock/${MODEL}` }),
            signal: AbortSignal.timeout(120_000),
        });
        const raw = await response.text();
        appendFileSync(this.record, `${JSON.stringify({ at: now(), command: `/${name} ${args}`, status: response.status, answer: raw.slice(0, 8000) })}\n`);
        return raw;
    }

    private async call(method: string, path: string, body?: unknown): Promise<string> {
        let raw: string;
        let status = 0;
        try {
            const response = await fetch(`${this.url}${path}`, { method, headers: { "content-type": "application/json" }, body: body === undefined ? undefined : JSON.stringify(body), signal: AbortSignal.timeout(120_000) });
            status = response.status;
            raw = await response.text();
        } catch (error) {
            raw = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        appendFileSync(this.record, `${JSON.stringify({ at: now(), call: `${method} ${path}`, body, status, answer: raw.slice(0, 1500) })}\n`);
        return `${status} ${raw}`;
    }
    /** The id of the user's message whose text holds `needle`, as the server lists the session now. */
    async userMessage(needle: string): Promise<string | undefined> {
        for (const m of await this.messages()) {
            if (m.info?.role !== "user") continue;
            if ((m.parts ?? []).some((p) => p.type === "text" && String(p.text ?? "").includes(needle))) return String(m.info?.id);
        }
        return undefined;
    }
    /** What `/undo` asks of the server: the session reverted to before this message. */
    revert(messageID: string): Promise<string> {
        return this.call("POST", `/session/${this.id}/revert`, { messageID });
    }
    /** What the last `/redo` asks of the server: every reverted message back. */
    unrevert(): Promise<string> {
        return this.call("POST", `/session/${this.id}/unrevert`);
    }
    /** A fork with what stood ahead of this message; this object goes on in the fork. */
    async fork(messageID: string): Promise<string> {
        const said = await this.call("POST", `/session/${this.id}/fork`, { messageID });
        const made = /"id":"(ses_[A-Za-z0-9]+)"/.exec(said)?.[1];
        if (!made) throw new Error(`OpenCode made no fork: ${said.slice(0, 300)}`);
        this.id = made;
        return made;
    }
    /** The session deleted as OpenCode's list deletes it. */
    remove(id = this.id): Promise<string> {
        return this.call("DELETE", `/session/${id}`);
    }
    info(): Promise<string> {
        return this.call("GET", `/session/${this.id}`);
    }

    /** The steps of a terminal that quits: each plugin's dispose, then the end of the process. */
    async quit(waitMs = 5_000): Promise<void> {
        await Promise.race([fetch(`${this.url}/instance/dispose`, { method: "POST" }).catch(() => undefined), sleep(waitMs)]);
        await sleep(500);
        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));
        this.child.kill("SIGTERM");
        await Promise.race([gone, sleep(5_000)]);
        if (this.child.exitCode === null && this.child.signalCode === null) this.child.kill("SIGKILL");
    }
    kill(): void {
        this.child.kill("SIGKILL");
    }
}

