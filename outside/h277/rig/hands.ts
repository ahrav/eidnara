// Seat h277: two hands on one memory. The hands, the readers and the shared helpers of the race cells.
// A hand is a window a person has: Pi (RPC mode), OpenCode (its own server), the operator's shell, a host of the
// contract (the seeding mode writes, the tool mode reads). Every answer is kept word for word.
import { type ChildProcess, spawn } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { HOST_BIN, type Lane, OcSession, personEnv, PiSession, S, setCell, sleep, waitFor } from "./lib";

const B = process.env.H277_LANE === "b";
export const lane: Lane = B ? { name: "b", port: 18279 } : { name: "a", port: 18277 };
export const dataRoot = B ? `${S}/d/two` : `${S}/d/base`;
export const env = personEnv(lane, dataRoot);
export const repo = B ? `${S}/w/repo2` : `${S}/w/repo`;
export const OUT = B ? `${S}/out/probes` : `${S}/out/cells`;
mkdirSync(OUT, { recursive: true });
export const ms = (): number => Date.now();
export const iso = (t = Date.now()): string => new Date(t).toISOString().slice(11, 23);
export const idsIn = (text: string): string[] => [...new Set([...text.matchAll(/mem_[0-9a-f]{32}/g)].map((m) => m[0]))];

/** Every value that a text gives for a topic, in the three sentence forms of this walk. */
export function valuesOf(text: string, topic: string): string[] {
    const found = new Set<string>();
    for (const re of [new RegExp(`for ${topic} we use (\\w+)`, "gi"), new RegExp(`move ${topic} to (\\w+)`, "gi"), new RegExp(`${topic} uses (\\w+)`, "gi")])
        for (const m of text.matchAll(re)) found.add((m[1] as string).toLowerCase());
    return [...found];
}

export interface Done { hand: string; act: string; start: string; end: string; startMs: number; endMs: number; answer: string }
export type Act = { hand: string; act: string; run: () => Promise<string> };
export async function timed(act: Act, delayMs: number): Promise<Done> {
    if (delayMs > 0) await sleep(delayMs);
    const startMs = ms();
    let answer: string;
    try {
        answer = await act.run();
    } catch (error) {
        answer = `NO ANSWER: ${String(error).slice(0, 600)}`;
    }
    const endMs = ms();
    return { hand: act.hand, act: act.act, start: iso(startMs), end: iso(endMs), startMs, endMs, answer };
}

/** The operator's shell and the host's seeding statement: one run of eidnara-host, without blocking the other hand. */
export function hostRun(args: string[], timeoutMs = 60_000): Promise<string> {
    return new Promise((resolve) => {
        const child = spawn(HOST_BIN, args, { env, cwd: repo, stdio: ["ignore", "pipe", "pipe"] });
        let out = "";
        let err = "";
        child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
        child.stderr.on("data", (c: Buffer) => { err += c.toString(); });
        const timer = setTimeout(() => child.kill("SIGKILL"), timeoutMs);
        child.once("exit", (code) => {
            clearTimeout(timer);
            resolve(`exit ${code} | stdout: ${out.trim()} | stderr: ${err.trim()}`);
        });
    });
}
export const PRINCIPAL = process.env.H277_PRINCIPAL;
export const erase = (key: string): Promise<string> => hostRun(["workspace", "erase-record", "--workspace", "any", "--directory", repo, "--key", key, "--operator", "op-h277", ...(PRINCIPAL ? ["--principal", PRINCIPAL] : [])]);
export const seed = (write: Record<string, unknown>): Promise<string> => hostRun(["gateway", "--seed", JSON.stringify({ workspace: "ws-1", directory: repo, existing_project: true, write })]);
export function eidnaraCli(args: string[], timeoutMs = 120_000): Promise<string> {
    return new Promise((resolve) => {
        const child = spawn("eidnara", args, { env, cwd: repo, stdio: ["ignore", "pipe", "pipe"] });
        let out = "";
        child.stdout.on("data", (c: Buffer) => { out += c.toString(); });
        child.stderr.on("data", (c: Buffer) => { out += c.toString(); });
        const timer = setTimeout(() => child.kill("SIGKILL"), timeoutMs);
        child.once("exit", (code) => {
            clearTimeout(timer);
            resolve(`exit ${code} | ${out.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, "").replace(/\s+/g, " ").trim()}`);
        });
    });
}

/** The tool mode as a host with tools alone holds it: one launch that stays, launched again when it has ended. */
export class ToolHost {
    private child?: ChildProcess;
    private out = "";
    log = "";
    relaunches: string[] = [];
    private next = 10;
    private exited = true;
    private async up(): Promise<void> {
        if (this.child && !this.exited) return;
        const bind = { request_id: "launch", versions: [1, 2], workspace: "ws-1", principal: PRINCIPAL ?? "me", host_session: "tools-h277", sources: ["memory"], operations: ["find", "read"], directory: repo, existing_project: true };
        const child = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], { env, stdio: ["pipe", "pipe", "pipe"] });
        this.child = child;
        this.out = "";
        this.exited = false;
        child.stdout?.on("data", (c: Buffer) => { this.out += c.toString(); });
        child.stderr?.on("data", (c: Buffer) => { this.log += c.toString(); });
        child.once("exit", () => { this.exited = true; });
        await this.ask("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h277-tools-only", version: "0" } });
        child.stdin?.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
    }
    private async ask(method: string, params: unknown): Promise<unknown> {
        const id = this.next++;
        this.child?.stdin?.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        const lines = (): Array<{ id?: number; result?: unknown; error?: unknown }> => this.out.split("\n").filter(Boolean).map((l) => { try { return JSON.parse(l); } catch { return {}; } });
        await waitFor(() => this.exited || lines().some((l) => l.id === id), 15_000, 20);
        const got = lines().find((l) => l.id === id);
        return got?.result ?? got?.error ?? (this.exited ? "the server ended" : "no answer in 15 s");
    }
    /** One tool call; answers with the contract's answer (structuredContent) and the texts behind it. */
    async call(name: string, args: Record<string, unknown>): Promise<{ answer: unknown; texts: string[] }> {
        await this.up();
        let result = (await this.ask("tools/call", { name, arguments: args })) as { structuredContent?: unknown; content?: Array<{ text?: string }> } | string;
        const lost = (r: unknown): boolean => typeof r === "string" || (r as { structuredContent?: { refusal?: { kind?: string } } })?.structuredContent?.refusal?.kind === "unavailable";
        await new Promise((r) => setTimeout(r, 40));
        if (lost(result) || this.exited) {
            // The server's daemon went: a host launches it again, as the README says a harness may.
            this.relaunches.push(`${new Date().toISOString().slice(11, 23)} ${typeof result === "string" ? result : JSON.stringify(result.structuredContent)}`);
            await new Promise((r) => setTimeout(r, 300));
            this.child?.kill("SIGKILL");
            this.exited = true;
            await this.up();
            result = (await this.ask("tools/call", { name, arguments: args })) as { structuredContent?: unknown; content?: Array<{ text?: string }> } | string;
        }
        if (typeof result === "string") return { answer: result, texts: [] };
        return { answer: result.structuredContent ?? result, texts: (result.content ?? []).slice(1).map((c) => c.text ?? "") };
    }
    /** A Read by a key, followed through `changed` as the tool's text asks, at most three times. */
    async readKey(key: string, revision = 0): Promise<{ steps: unknown[]; content?: { summary?: string }; outcome?: string }> {
        const steps: unknown[] = [];
        let rev = revision;
        let k = key;
        for (let n = 0; n < 4; n++) {
            const { answer } = await this.call("memory_read", { source: "memory", key: k, revision: rev });
            steps.push(answer);
            const a = answer as { outcome?: string; key?: string; revision?: number; content?: { summary?: string } };
            if (a?.outcome === "changed" && typeof a.revision === "number") { rev = a.revision; k = a.key ?? k; continue; }
            return { steps, content: a?.content, outcome: a?.outcome ?? (typeof answer === "string" ? answer : JSON.stringify(answer).slice(0, 200)) };
        }
        return { steps, outcome: "changed more than three times" };
    }
    end(): void {
        this.child?.stdin?.end();
    }
}
export { appendFileSync, existsSync, OcSession, PiSession, readFileSync, S, setCell, sleep, waitFor, writeFileSync };
