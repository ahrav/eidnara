// h292 probe E: the gateway's tool mode (Model Context Protocol, revision 2025-11-25) asked the same ten questions.
// One server holds one binding made at its launch and no tool sends `reach`, so a shelf other than the launch's own
// workspace needs a server of its own.
import { appendFileSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { HOSTBIN, rootEnv, S } from "./gw";
import { PEOPLE, QUESTIONS, STATEMENTS } from "./world";

const ROOT = "B" as const;
const keys: Record<string, { object_id: string }> = JSON.parse(readFileSync(`${S}/keys-${ROOT}.json`, "utf8"));
const idOf = new Map(Object.entries(keys).map(([id, k]) => [k.object_id, id]));
const shelfOf = new Map(STATEMENTS.map((s) => [s.id, s.shelf]));

class ToolServer {
    private proc: ReturnType<typeof Bun.spawn>;
    private reader: ReadableStreamDefaultReader<Uint8Array>;
    private pending = "";
    private decoder = new TextDecoder();
    private n = 0;
    constructor(
        bind: Record<string, unknown>,
        readonly transcript: string,
    ) {
        appendFileSync(transcript, `$ eidnara-host gateway --tools '${JSON.stringify(bind)}'\n`);
        this.proc = Bun.spawn([HOSTBIN, "gateway", "--tools", JSON.stringify(bind)], { env: rootEnv(ROOT), stdin: "pipe", stdout: "pipe", stderr: openSync(`${transcript}.stderr`, "a") });
        this.reader = (this.proc.stdout as ReadableStream<Uint8Array>).getReader();
    }
    private async line(): Promise<string> {
        for (;;) {
            const at = this.pending.indexOf("\n");
            if (at >= 0) {
                const line = this.pending.slice(0, at);
                this.pending = this.pending.slice(at + 1);
                return line;
            }
            const { value, done } = await this.reader.read();
            if (done) throw new Error("the server's output ended");
            this.pending += this.decoder.decode(value, { stream: true });
        }
    }
    private write(message: unknown) {
        const line = JSON.stringify(message);
        appendFileSync(this.transcript, `> ${line}\n`);
        const stdin = this.proc.stdin as import("bun").FileSink;
        stdin.write(`${line}\n`);
        stdin.flush();
    }
    async rpc(method: string, params?: unknown): Promise<any> {
        const id = ++this.n;
        this.write({ jsonrpc: "2.0", id, method, ...(params === undefined ? {} : { params }) });
        const answer = await this.line();
        appendFileSync(this.transcript, `< ${answer}\n`);
        return JSON.parse(answer);
    }
    async start() {
        const init = await this.rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h292-host", version: "0" } });
        this.write({ jsonrpc: "2.0", method: "notifications/initialized" });
        return init;
    }
    find(query: string, sources: string[], limit: number) {
        return this.rpc("tools/call", { name: "memory_find", arguments: { query, sources, limit } });
    }
    async close() {
        await (this.proc.stdin as import("bun").FileSink).end();
        return await this.proc.exited;
    }
}

const mode = process.argv[2];
if (mode === "alias") {
    // E1: a launch that lists the aliases, as a host's Bind for Ada does; no tool can send `reach`.
    const person = PEOPLE.ada;
    const aliases = Object.keys(person.aliases);
    const server = new ToolServer(
        { request_id: "launch", versions: [1, 2], workspace: person.workspace, principal: "ada", host_session: "h292-tools-alias", sources: ["memory", ...aliases], operations: ["find", "read", "reach"] },
        `${S}/runs/tools-alias.transcript`,
    );
    console.log(`initialize: ${JSON.stringify(await server.start()).slice(0, 300)}`);
    const answer = await server.find(QUESTIONS[0].query, ["memory", ...aliases], 10);
    console.log(`structuredContent: ${JSON.stringify(answer.result?.structuredContent)}`);
    for (const block of answer.result?.content ?? []) console.log(`text block: ${String(block.text).slice(0, 700)}`);
    console.log(`exit ${await server.close()}`);
} else {
    // E2: one server a shelf for each person; every question goes to every server of the person.
    const out: any = {};
    for (const who of ["ada", "ben"]) {
        const person = PEOPLE[who];
        const shelves: Record<string, string> = { memory: person.workspace, ...person.aliases };
        const servers: Record<string, ToolServer> = {};
        for (const [name, workspace] of Object.entries(shelves)) {
            servers[name] = new ToolServer(
                { request_id: "launch", versions: [1, 2], workspace, principal: who, host_session: `h292-tools-${who}-${name}`, sources: ["memory"], operations: ["find", "read"] },
                `${S}/runs/tools-${who}-${name}.transcript`,
            );
            await servers[name].start();
        }
        out[who] = { servers: Object.keys(shelves), rows: [] };
        for (const q of QUESTIONS) {
            const per: Record<string, string[]> = {};
            let calls = 0;
            for (const [name, server] of Object.entries(servers)) {
                const answer = await server.find(q.query, ["memory"], 10);
                calls++;
                per[name] = (answer.result?.structuredContent?.results ?? []).map((r: any) => idOf.get(r.key) ?? r.key);
            }
            out[who].rows.push({ question: q.id, calls, per });
            console.log(`${who} ${q.id} ${calls} calls: ${Object.entries(per).map(([n, ids]) => `${n}=[${ids.join(" ")}]`).join(" ")}`);
        }
        for (const server of Object.values(servers)) await server.close();
    }
    writeFileSync(`${S}/runs/tools-shelves.json`, JSON.stringify(out, null, 1));
}
