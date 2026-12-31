// Seat h450: a client of the Agent Client Protocol as an editor speaks it to `opencode acp`: one process on standard
// input and output, newline-delimited JSON-RPC 2.0. Every line in both directions is kept in the record file.
import { type ChildProcess, spawn } from "node:child_process";
import { appendFileSync } from "node:fs";
import { MODEL, now, sleep, waitFor } from "./lib";

export type Block = Record<string, unknown>;
export interface Turn {
    /** The agent's text as the client was handed it in `agent_message_chunk` updates. */
    text: string;
    /** The answer to `session/prompt`: its result or its error, as it came. */
    result?: Record<string, unknown>;
    error?: { code?: number; message?: string; data?: unknown };
    /** Every update of this turn but the text chunks, by kind. */
    kinds: Record<string, number>;
    updates: Array<Record<string, unknown>>;
    ms: number;
}

export class AcpSession {
    /** What the client was handed that is no agent text of a turn: errors, command lists, any other notification. */
    readonly told: string[] = [];
    readonly updates: Array<Record<string, unknown>> = [];
    readonly requestsFromAgent: Array<Record<string, unknown>> = [];
    stderr = "";
    id = "";
    hello: Record<string, unknown> = {};
    opened: Record<string, unknown> = {};
    commands: Array<{ name: string; description: string }> = [];
    private buffer = "";
    private next = 0;
    private readonly waiting = new Map<number, (r: Record<string, unknown>) => void>();
    private constructor(readonly child: ChildProcess, private readonly record: string, readonly cwd: string) {}

    /** Starts `opencode acp` as an editor does, in the project's root, and opens a new session or loads an earlier one. */
    static async open(place: string, env: Record<string, string>, record: string, load?: string, setModel = true, startIn = place, extra = ""): Promise<AcpSession> {
        const child = spawn("bash", ["-c", 'cd "$1" && exec opencode acp $2', "bash", startIn, extra], { env: { ...env, PWD: startIn }, stdio: ["pipe", "pipe", "pipe"] });
        const acp = new AcpSession(child, record, place);
        child.stderr?.on("data", (c: Buffer) => {
            acp.stderr += c.toString();
        });
        child.stdout?.on("data", (c: Buffer) => {
            acp.buffer += c.toString();
            for (let at = acp.buffer.indexOf("\n"); at >= 0; at = acp.buffer.indexOf("\n")) {
                const line = acp.buffer.slice(0, at);
                acp.buffer = acp.buffer.slice(at + 1);
                if (line.trim()) acp.take(line);
            }
        });
        acp.hello = await acp.ask("initialize", { protocolVersion: 1, clientCapabilities: { fs: { readTextFile: false, writeTextFile: false }, terminal: false }, clientInfo: { name: "h450-editor", title: "h450 editor", version: "0" } }, 120_000);
        if (load) {
            acp.id = load;
            acp.opened = await acp.ask("session/load", { sessionId: load, cwd: place, mcpServers: [] }, 120_000);
        } else {
            acp.opened = await acp.ask("session/new", { cwd: place, mcpServers: [] }, 120_000);
            acp.id = String((acp.opened.result as { sessionId?: string } | undefined)?.sessionId ?? "");
        }
        appendFileSync(record, `${JSON.stringify({ at: now(), opened: place, session: acp.id, hello: acp.hello, answer: acp.opened })}\n`);
        if (!acp.id) throw new Error(`opencode acp began no session: ${JSON.stringify(acp.opened).slice(0, 1500)}\n${acp.stderr.slice(-1500)}`);
        // The person picks the model in the editor's own picker, once a session.
        if (setModel) {
            const set = await acp.ask("session/set_model", { sessionId: acp.id, modelId: `amazon-bedrock/${MODEL}` }, 60_000);
            appendFileSync(record, `${JSON.stringify({ at: now(), setModel: set })}\n`);
        }
        return acp;
    }

    private take(line: string): void {
        let message: Record<string, unknown>;
        try {
            message = JSON.parse(line) as Record<string, unknown>;
        } catch {
            appendFileSync(this.record, `${JSON.stringify({ at: now(), notJson: line.slice(0, 2000) })}\n`);
            this.told.push(`[a line that is no JSON] ${line.slice(0, 500)}`);
            return;
        }
        const update = (message.params as { update?: Record<string, unknown> } | undefined)?.update;
        const kind = String(update?.sessionUpdate ?? "");
        if (kind !== "agent_message_chunk" && kind !== "agent_thought_chunk") appendFileSync(this.record, `${JSON.stringify({ at: now(), from: "agent", message: JSON.stringify(message).length > 6000 ? `${JSON.stringify(message).slice(0, 6000)} [cut]` : message })}\n`);
        if (typeof message.id === "number" && message.method === undefined && this.waiting.has(message.id)) {
            this.waiting.get(message.id)?.(message);
            this.waiting.delete(message.id);
            return;
        }
        if (message.method === "session/update" && update) {
            this.updates.push(update);
            if (kind === "available_commands_update") this.commands = (update.availableCommands as Array<{ name: string; description: string }>) ?? [];
            else if (!["agent_message_chunk", "agent_thought_chunk", "tool_call", "tool_call_update", "user_message_chunk", "usage_update", "config_option_update", "current_mode_update", "session_info_update", "plan"].includes(kind)) this.told.push(`[${kind}] ${JSON.stringify(update).slice(0, 800)}`);
            return;
        }
        if (message.method !== undefined && message.id !== undefined) {
            // A request of the agent's to the editor: a permission is given once, as a person who agrees would; all else is refused as an editor without that part.
            this.requestsFromAgent.push(message);
            if (message.method === "session/request_permission") {
                const options = ((message.params as { options?: Array<{ optionId: string; kind: string }> }).options ?? []);
                const allow = options.find((o) => o.kind === "allow_once") ?? options.find((o) => o.kind.startsWith("allow")) ?? options[0];
                this.write({ jsonrpc: "2.0", id: message.id, result: { outcome: allow ? { outcome: "selected", optionId: allow.optionId } : { outcome: "cancelled" } } });
            } else this.write({ jsonrpc: "2.0", id: message.id, error: { code: -32601, message: "Method not found" } });
            return;
        }
        if (message.method !== undefined) this.told.push(`[${String(message.method)}] ${JSON.stringify(message.params).slice(0, 800)}`);
    }

    private write(message: Record<string, unknown>): void {
        const text = JSON.stringify(message);
        appendFileSync(this.record, `${JSON.stringify({ at: now(), from: "editor", message: text.length > 6000 ? `${text.slice(0, 6000)} [cut]` : message })}\n`);
        this.child.stdin?.write(`${text}\n`);
    }

    ask(method: string, params: Record<string, unknown>, timeoutMs: number): Promise<Record<string, unknown>> {
        const id = ++this.next;
        return new Promise((resolve) => {
            const timer = setTimeout(() => {
                this.waiting.delete(id);
                resolve({ noAnswer: `no answer to ${method} in ${timeoutMs} ms`, stderrTail: this.stderr.slice(-1200) });
            }, timeoutMs);
            this.waiting.set(id, (r) => {
                clearTimeout(timer);
                resolve(r);
            });
            this.write({ jsonrpc: "2.0", id, method, params });
        });
    }

    /** One message of the person's, as content blocks or as typed text alone, and the agent's whole turn. */
    async turn(prompt: string | Block[], timeoutMs = 180_000): Promise<Turn> {
        const blocks = typeof prompt === "string" ? [{ type: "text", text: prompt }] : prompt;
        const from = this.updates.length;
        const began = Date.now();
        const answer = await this.ask("session/prompt", { sessionId: this.id, prompt: blocks }, timeoutMs);
        await sleep(300);
        const updates = this.updates.slice(from);
        const kinds: Record<string, number> = {};
        for (const u of updates) kinds[String(u.sessionUpdate)] = (kinds[String(u.sessionUpdate)] ?? 0) + 1;
        const text = updates
            .filter((u) => u.sessionUpdate === "agent_message_chunk")
            .map((u) => String((u.content as { text?: string } | undefined)?.text ?? ""))
            .join("");
        const turn: Turn = { text, kinds, updates: updates.filter((u) => u.sessionUpdate !== "agent_message_chunk" && u.sessionUpdate !== "agent_thought_chunk"), ms: Date.now() - began };
        if (answer.error) turn.error = answer.error as Turn["error"];
        else if (answer.result) turn.result = answer.result as Record<string, unknown>;
        else turn.error = { message: String(answer.noAnswer ?? "no result and no error") };
        appendFileSync(this.record, `${JSON.stringify({ at: now(), turn: { typed: JSON.stringify(blocks).slice(0, 1500), text: text.slice(0, 6000), result: turn.result, error: turn.error, kinds, ms: turn.ms } })}\n`);
        return turn;
    }

    /** The text of a turn as the hour's other doors give it: the agent's words, or the error's words where there are none. */
    async prompt(text: string | Block[], timeoutMs = 180_000): Promise<string> {
        const turn = await this.turn(text, timeoutMs);
        if (turn.error) return `${turn.text}${turn.text ? "\n" : ""}ERROR ${turn.error.code ?? ""}: ${turn.error.message ?? ""}${turn.error.data === undefined ? "" : ` data=${JSON.stringify(turn.error.data).slice(0, 6000)}`}`;
        return turn.text;
    }

    /** A command of the product's as an editor sends it: a typed line that opens with a slash. All that the client was handed for it. */
    async command(line: string, timeoutMs = 120_000): Promise<string> {
        const turn = await this.turn(line, timeoutMs);
        return JSON.stringify({ agentText: turn.text, result: turn.result, error: turn.error, updateKinds: turn.kinds, otherUpdates: turn.updates.filter((u) => !["usage_update", "available_commands_update"].includes(String(u.sessionUpdate))).slice(0, 6) });
    }

    async quit(waitMs = 8_000): Promise<void> {
        if (this.child.exitCode !== null || this.child.signalCode !== null) return;
        const gone = new Promise<void>((r) => this.child.once("exit", () => r()));
        // An editor that closes ends the agent's input.
        this.child.stdin?.end();
        await Promise.race([gone, sleep(waitMs)]);
        if (this.child.exitCode === null && this.child.signalCode === null) {
            this.child.kill("SIGTERM");
            await Promise.race([gone, sleep(5_000)]);
        }
        if (this.child.exitCode === null && this.child.signalCode === null) this.child.kill("SIGKILL");
        appendFileSync(this.record, `${JSON.stringify({ at: now(), quit: { exitCode: this.child.exitCode, signal: this.child.signalCode }, stderrTail: this.stderr.slice(-1500) })}\n`);
    }
    kill(): void {
        this.child.kill("SIGKILL");
    }
}
export { waitFor };

/** A second session of the same editor process, in another directory: what an editor with two projects open asks for. */
export async function anotherSession(acp: AcpSession, cwd: string): Promise<string> {
    const made = await acp.ask("session/new", { cwd, mcpServers: [] }, 120_000);
    const id = String((made.result as { sessionId?: string } | undefined)?.sessionId ?? "");
    if (!id) throw new Error(`no second session: ${JSON.stringify(made).slice(0, 800)}`);
    await acp.ask("session/set_model", { sessionId: id, modelId: `amazon-bedrock/${MODEL}` }, 60_000);
    return id;
}
