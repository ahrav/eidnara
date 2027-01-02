/**
 * Seat h586: the tool mode once, as a harness with tool access alone meets it. A scripted client speaks the Model
 * Context Protocol on standard input and output with `eidnara-host gateway --tools`, by the README's second launch
 * (the one that maps the project). No model is asked.
 *
 *   bun toolmode.ts <room> : the room of a cell whose project holds a rule that was typed in Pi or OpenCode
 */
import { spawn, spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const ROOM = process.env.H586_ROOM ?? "";
if (!ROOM.startsWith("/")) throw new Error("H586_ROOM names the room that make-room.sh made, by its whole path");
const INSTALL = join(ROOM, "install");
const HOST = join(INSTALL, "node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host");
const BASE = process.argv[2] ?? "";
if (!BASE.startsWith(`${ROOM}/c-`)) throw new Error("name the room of a cell");
const REC = join(BASE, "rec-toolmode");
mkdirSync(REC, { recursive: true });
const env = {
    PATH: `${INSTALL}/node_modules/.bin:${process.env.PATH ?? ""}`,
    HOME: BASE,
    XDG_CONFIG_HOME: join(BASE, "config"),
    XDG_DATA_HOME: join(BASE, "data"),
    XDG_CACHE_HOME: join(BASE, "cache"),
    TMPDIR: process.env.TMPDIR ?? "/tmp",
};
const log = (line: string): void => {
    console.log(line);
    appendFileSync(join(REC, "walk.log"), `${line}\n`);
};
const eidnara = (args: string[]): string => {
    const ran = spawnSync("eidnara", args, { cwd: join(BASE, "work"), env, encoding: "utf8", timeout: 180_000 });
    return `$ eidnara ${args.join(" ")}\nexit ${ran.status}\n${ran.stdout}${ran.stderr}`;
};

log(eidnara(["daemon", "start"]).slice(0, 600));
log(eidnara(["daemon", "status"]).slice(0, 400));
const bind = {
    request_id: "launch",
    versions: [1, 2],
    workspace: "ws-1",
    principal: "me",
    host_session: "tools-1",
    sources: ["memory"],
    operations: ["find", "read", "write"],
    directory: join(BASE, "work"),
    existing_project: true,
};
const server = spawn(HOST, ["gateway", "--tools", JSON.stringify(bind)], { env, stdio: ["pipe", "pipe", "pipe"] });
let errors = "";
server.stderr.on("data", (chunk: Buffer) => (errors += chunk.toString()));
let buffered = "";
const waiting = new Map<number, (answer: unknown) => void>();
server.stdout.on("data", (chunk: Buffer) => {
    buffered += chunk.toString();
    for (let at = buffered.indexOf("\n"); at >= 0; at = buffered.indexOf("\n")) {
        const line = buffered.slice(0, at);
        buffered = buffered.slice(at + 1);
        if (!line.trim()) continue;
        appendFileSync(join(REC, "wire.jsonl"), `< ${line}\n`);
        const answer = JSON.parse(line) as { id?: number };
        if (typeof answer.id === "number") waiting.get(answer.id)?.(answer);
    }
});
let next = 0;
function ask(method: string, params: unknown): Promise<{ result?: Record<string, unknown>; error?: unknown }> {
    next += 1;
    const id = next;
    const line = JSON.stringify({ jsonrpc: "2.0", id, method, params });
    appendFileSync(join(REC, "wire.jsonl"), `> ${line}\n`);
    server.stdin.write(`${line}\n`);
    return new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error(`no answer to ${method}\n${errors}`)), 30_000);
        waiting.set(id, (answer) => {
            clearTimeout(timer);
            resolve(answer as { result?: Record<string, unknown>; error?: unknown });
        });
    });
}
const call = async (name: string, args: unknown): Promise<Record<string, unknown>> => {
    const { result, error } = await ask("tools/call", { name, arguments: args });
    const content = (result?.structuredContent ?? result ?? error) as Record<string, unknown>;
    log(`${name} ${JSON.stringify(args).slice(0, 200)}\n  -> ${JSON.stringify(content).slice(0, 900)}`);
    const blocks = (result?.content as { text?: string }[] | undefined) ?? [];
    for (const [index, block] of blocks.entries())
        if (index > 0) log(`  text block ${index + 1}: ${String(block.text).slice(0, 400)}`);
    return content;
};

const hello = await ask("initialize", {
    protocolVersion: "2025-11-25",
    capabilities: {},
    clientInfo: { name: "h586-scripted-client", version: "0" },
});
log(`initialize -> ${JSON.stringify(hello.result ?? hello.error).slice(0, 400)}`);
server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
const listing = await ask("tools/list", {});
const tools = ((listing.result?.tools as { name: string }[] | undefined) ?? []).map(({ name }) => name);
log(`tools/list -> ${JSON.stringify(tools)}`);

// Retrieval: the rule that was typed in the harness's first session of this room.
const found = await call("memory_find", { query: "names of branches qz17", sources: ["memory"], limit: 5 });
const first = (found.results as { source: string; key: string; revision: number }[] | undefined)?.[0];
if (first) await call("memory_read", { source: first.source, key: first.key, revision: first.revision });
// An explicit write, found again and read.
const written = await call("memory_write", {
    source: "memory",
    write_id: "h586-0123456789abcdef0123456789abcd",
    put: { content: { category: "DECISION", summary: "The release notes live in docs/notes-zk44.md.", rationale: "" } },
});
const again = await call("memory_find", { query: "release notes zk44", sources: ["memory"], limit: 5 });
const second = (again.results as { source: string; key: string; revision: number }[] | undefined)?.[0];
if (second) await call("memory_read", { source: second.source, key: second.key, revision: second.revision });
// The same write sent again under its id.
await call("memory_write", {
    source: "memory",
    write_id: "h586-0123456789abcdef0123456789abcd",
    put: { content: { category: "DECISION", summary: "The release notes live in docs/notes-zk44.md.", rationale: "" } },
});
log(`written: ${JSON.stringify(written).slice(0, 300)}`);
server.stdin.end();
await Bun.sleep(1_500);
server.kill();
writeFileSync(join(REC, "gateway-stderr.log"), errors);
log(`the gateway's log on standard error:\n${errors.slice(0, 1500)}`);
log(eidnara(["projects", "--json"]).slice(0, 600));
log(eidnara(["daemon", "stop"]).slice(0, 200));
process.exit(0);
