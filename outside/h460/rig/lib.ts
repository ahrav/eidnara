// The walk's tools of seat h460, after seat h245's `lib.ts` (which is after h229's): a Pi session over its RPC mode.
// The model is real here: Amazon Bedrock through the worker's profile, named by the person's environment.
import { type ChildProcess, spawn } from "node:child_process";
import { appendFileSync } from "node:fs";

export const S = "/data/tsw/tmp/h460.7n0T02";
export const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
export const now = (): string => new Date().toISOString().slice(11, 19);

export async function waitFor(what: () => boolean, timeoutMs: number, stepMs = 250): Promise<boolean> {
    for (const end = Date.now() + timeoutMs; Date.now() < end; await sleep(stepMs)) if (what()) return true;
    return what();
}

/** Starts a program as a shell does behind `cd <place>`: the working directory by the name that was typed. */
function inPlace(place: string, command: string, env: Record<string, string | undefined>): ChildProcess {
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

    static async open(place: string, model: string, record: string, extra = ""): Promise<PiSession> {
        const child = inPlace(place, `pi --mode rpc --model amazon-bedrock/${model} ${extra}`, process.env);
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

    private send(type: string, params: Record<string, unknown>, timeoutMs: number): Promise<Record<string, unknown>> {
        const id = `h460-${++this.next}`;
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
    async prompt(text: string, timeoutMs = 240_000): Promise<string> {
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
            .map((e) => JSON.stringify((e as { message?: unknown }).message).slice(0, 6000));
        return [...this.told.slice(from), ...custom];
    }

    async quit(timeoutMs = 30_000): Promise<void> {
        if (this.child.exitCode !== null || this.child.signalCode !== null) return;
        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));
        this.child.kill("SIGTERM");
        await Promise.race([gone, sleep(timeoutMs)]);
        if (this.child.exitCode === null && this.child.signalCode === null) this.child.kill("SIGKILL");
    }
}
