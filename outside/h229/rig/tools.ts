// The tool-only harness of seat h229's walk: `eidnara-host gateway --tools` under a plain client of the Model Context
// Protocol on standard input and output (this file is the client; no model stands behind it), and the seeding mode.
// bun tools.ts <root name of a cell whose daemon runs> | bun tools.ts --alone
import { type ChildProcess, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { eidnara, HOST_BIN, type Lane, now, personEnv, run, S, sleep, waitFor } from "./lib";

const lane: Lane = { name: "a", port: 18229 };
const arg = process.argv[2] as string;
const alone = arg === "--alone";
const rootName = alone ? "tool-alone" : arg;
const dataRoot = `${S}/d/${rootName}`;
const configHome = `${S}/c/${rootName}`;
const repo = `${S}/w/${rootName}/repo`;
const env = personEnv(lane, dataRoot, `${S}/h`, configHome);
const out: Record<string, unknown> = { cell: `tools-${rootName}`, client: "a plain MCP client on standard input and output (bun, this file); protocol revision 2025-11-25", dataRoot, configHome, repo, steps: [] as unknown[] };
const steps = out.steps as Array<Record<string, unknown>>;
const save = (): void => writeFileSync(`${S}/out/tools-${rootName}.json`, JSON.stringify(out, null, 1));
const short = (text: string, n = 3000): string => (text.length > n ? `${text.slice(0, n)} [cut at ${n} of ${text.length}]` : text);

class Server {
    out = "";
    log = "";
    status: number | null = null;
    exited = false;
    private id = 1;
    constructor(readonly child: ChildProcess) {
        child.stdout?.on("data", (c: Buffer) => {
            this.out += c.toString();
        });
        child.stderr?.on("data", (c: Buffer) => {
            this.log += c.toString();
        });
        child.once("exit", (code) => {
            this.status = code;
            this.exited = true;
        });
    }
    static async launch(bind: Record<string, unknown>, extra: string[] = []): Promise<{ server: Server; hello: unknown }> {
        const server = new Server(spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind), ...extra], { env, stdio: ["pipe", "pipe", "pipe"] }));
        const hello = await server.ask("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h229-tools-only", version: "0" } });
        if (!server.exited) server.child.stdin?.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
        return { server, hello };
    }
    async ask(method: string, params: unknown): Promise<unknown> {
        const id = this.id++;
        const lines = (): Array<{ id?: number; result?: unknown; error?: unknown }> => this.out.split("\n").filter(Boolean).map((l) => JSON.parse(l));
        this.child.stdin?.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
        await waitFor(() => this.exited || lines().some((l) => l.id === id), 15_000, 50);
        const got = lines().find((l) => l.id === id);
        return got?.result ?? (got?.error ? { protocolError: got.error } : this.exited ? `the server ended with status ${this.status}` : "no answer in 15 s");
    }
    call(name: string, args: Record<string, unknown>): Promise<unknown> {
        return this.ask("tools/call", { name, arguments: args });
    }
    async end(): Promise<void> {
        this.child.stdin?.end();
        await waitFor(() => this.exited, 5_000, 50);
        if (!this.exited) this.child.kill("SIGKILL");
    }
}
/** Of a tool's result: the contract's answer (structuredContent) and the text blocks behind the first. */
function answerOf(result: unknown): Record<string, unknown> {
    const r = result as { structuredContent?: unknown; content?: Array<{ type?: string; text?: string }>; isError?: boolean; protocolError?: unknown };
    if (typeof result === "string" || r?.protocolError) return { raw: result };
    return { isError: r.isError ?? false, answer: r.structuredContent, furtherTextBlocks: (r.content ?? []).slice(1).map((c) => c.text) };
}
const seed = (statement: Record<string, unknown>): string => {
    const done = run(HOST_BIN, ["gateway", "--seed", JSON.stringify(statement)], env, repo, 30_000);
    return `exit ${done.status}: ${done.out.trim()}`;
};
const BIND = { request_id: "launch", versions: [1], workspace: "ws-1", principal: "me", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"] };
const mapped = { ...BIND, directory: repo, existing_project: true };
const find = (query: string): Record<string, unknown> => ({ query, sources: ["memory"], limit: 8 });
type Found = { answer?: { results?: Array<{ source: string; key: string; revision: number; label?: string }> } };

/** One launch: the listing, a Find for each query, and a Read of every result. */
async function session(what: string, bind: Record<string, unknown>, queries: string[]): Promise<void> {
    const { server, hello } = await Server.launch(bind);
    const step: Record<string, unknown> = { step: what, at: now(), launch: `eidnara-host gateway --tools '${JSON.stringify(bind)}'`, hello: short(JSON.stringify(hello), 400) };
    if (!server.exited && typeof hello !== "string") {
        const listing = (await server.ask("tools/list", {})) as { tools?: Array<{ name: string }> };
        step.toolsListed = (listing.tools ?? []).map((t) => t.name);
        const calls: unknown[] = [];
        for (const query of queries) {
            const found = answerOf(await server.call("memory_find", find(query)));
            const reads: unknown[] = [];
            for (const r of (found as Found).answer?.results ?? []) reads.push({ read: { source: r.source, key: r.key, revision: r.revision }, got: answerOf(await server.call("memory_read", { source: r.source, key: r.key, revision: r.revision })) });
            calls.push({ memory_find: find(query), got: found, reads });
        }
        step.calls = calls;
    }
    await server.end();
    step.serverLog = short(server.log, 1200);
    step.serverExit = server.status;
    steps.push(step);
    save();
}

mkdirSync(dataRoot, { recursive: true, mode: 0o700 });
const userFile = `${configHome}/eidnara/eidnara.jsonc`;
if (alone) {
    // A person with no Pi and no OpenCode: the documents' road is a daemon started by hand.
    mkdirSync(`${configHome}/eidnara`, { recursive: true });
    if (!existsSync(userFile)) writeFileSync(userFile, "{}\n");
    mkdirSync(repo, { recursive: true });
    run("bash", ["-c", "git init -q -b main . && echo '# shop' > README.md && git add -A && git -c user.name=h229 -c user.email=h229@example.invalid commit -qm first"], env, repo);
    await session("ALONE 0: a launch before any daemon runs", mapped, ["deploy branch"]);
    steps.push({ step: "ALONE 1: eidnara daemon start, by hand", at: now(), said: short(eidnara(["daemon", "start"], env, repo).out.trim(), 1500) });
    save();
    await sleep(1500);
}
const userBefore = readFileSync(userFile, "utf8");

// 1. Tool access, mapped to the project as the README's second launch has it.
await session("T1 tool access, mapped launch (the README's second launch)", mapped, ["deploy branch", "staging port", "release", "4343"]);
// 2. The first launch: the workspace alone.
await session("T2 tool access, the README's first launch (workspace alone, no directory)", BIND, ["deploy branch", "staging port"]);

// 3. Memory writes: what the server offers, and a call of a tool it does not list.
{
    const { server } = await Server.launch(mapped);
    const listing = (await server.ask("tools/list", {})) as { tools?: Array<{ name: string; annotations?: unknown }> };
    const tries: unknown[] = [];
    for (const name of ["memory_write", "memory_put", "eidnara_memory", "memory_correct"]) tries.push({ call: name, got: await server.call(name, { content: "The staging port is 4444.", category: "CONFIG_VALUES" }) });
    tries.push({ call: "memory_find with a member the tool does not define (write)", got: answerOf(await server.call("memory_find", { ...find("staging port"), write: { put: { name: "x" } } })) });
    await server.end();
    steps.push({ step: "T3 memory writes through the tool server", at: now(), toolsListed: (listing.tools ?? []).map((t) => `${t.name} ${JSON.stringify(t.annotations ?? {})}`), tries, serverExit: server.status });
    save();
}

// 4. Memory writes by the one road the tool-mode section names: the seeding mode (test support), behind its marker.
{
    const marker = `${dataRoot}/eidnara/portable-seeding.marker`;
    const before = seed({ workspace: "ws-1", directory: repo, existing_project: true, write: { put: { name: "h229-first", memory: { category: "CONFIG_VALUES", summary: "The tool-only harness stores that the review port is 5151.", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
    writeFileSync(marker, "");
    const put = seed({ workspace: "ws-1", directory: repo, existing_project: true, write: { put: { name: "h229-first", memory: { category: "CONFIG_VALUES", summary: "The tool-only harness stores that the review port is 5151.", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
    steps.push({ step: "T4 seeding mode: a put without the marker file, then with it", at: now(), withoutMarker: before, withMarker: put });
    save();
    await session("T4a after the put: Find and Read", mapped, ["review port"]);
    const ids = /"?object_id"?[=: ]+"?(mem_[0-9a-f]{32})"?[\s\S]*?"?revision"?[=: ]+(\d+)/.exec(put);
    let correct = "no object_id read from the put's line";
    if (ids) correct = seed({ workspace: "ws-1", directory: repo, existing_project: true, write: { correct: { predecessor: { object_id: ids[1], revision: Number(ids[2]) }, memory: { category: "CONFIG_VALUES", summary: "The tool-only harness stores that the review port is 5252.", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
    steps.push({ step: "T4b seeding mode: a correct of that memory", at: now(), said: correct });
    save();
    await session("T4c after the correct: Find and Read", mapped, ["review port"]);
}

// 5. Automatic capture and history: a launch whose calls carry a rule in their text; then whether anything was kept.
await session("T5 a rule typed into a tool call's query: is it captured", mapped, ["we always squash commits before merging zorblat"]);
steps.push({ step: "T5a eidnara daemon status behind it (the capture queue)", at: now(), said: short(eidnara(["daemon", "status"], env, repo).out.split("\n").filter((l) => /Daemon status|Capture/.test(l)).join("\n"), 900) });
await session("T5b a later launch: Find for the rule's words", mapped, ["zorblat", "squash commits"]);

// 6. The setting the documents name for the tool mode: the memory switch, read when the binding is made.
{
    const { server: early } = await Server.launch(mapped);
    const earlyBefore = answerOf(await early.call("memory_find", find("deploy branch")));
    const parsed = JSON.parse(userBefore.trim() || "{}") as Record<string, Record<string, unknown>>;
    writeFileSync(userFile, `${JSON.stringify({ ...parsed, memory: { ...(parsed.memory ?? {}), enabled: false } }, null, 2)}\n`);
    await sleep(1500);
    steps.push({ step: "T6 memory.enabled set to false in the user file of the daemon's environment", at: now(), userFile: readFileSync(userFile, "utf8") });
    const earlyAfter = answerOf(await early.call("memory_find", find("deploy branch")));
    steps.push({ step: "T6a a server bound before the switch: its Find before and after", at: now(), before: earlyBefore, after: earlyAfter });
    save();
    await session("T6b a new launch while memory is off", mapped, ["deploy branch", "staging port"]);
    const late = await Server.launch(mapped);
    const key = ((earlyBefore as Found).answer?.results ?? [])[0];
    if (key) steps.push({ step: "T6c a Read of a known key by a server bound while memory is off", at: now(), got: answerOf(await late.server.call("memory_read", { source: key.source, key: key.key, revision: key.revision })) });
    writeFileSync(userFile, userBefore);
    await sleep(1500);
    steps.push({ step: "T6d the user file put back (memory on again)", at: now(), userFile: readFileSync(userFile, "utf8") });
    steps.push({ step: "T6e the server bound while memory was off, asked again", at: now(), got: answerOf(await late.server.call("memory_find", find("deploy branch"))) });
    await late.server.end();
    await early.end();
    save();
    await session("T6f a new launch with memory on again", mapped, ["deploy branch", "staging port"]);
}
steps.push({ step: "end: eidnara daemon status", at: now(), said: short(eidnara(["daemon", "status"], env, repo).out.split("\n").filter((l) => /Daemon status|Capture/.test(l)).join("\n"), 900) });
if (alone) steps.push({ step: "ALONE end: eidnara daemon stop", at: now(), said: short(eidnara(["daemon", "stop"], env, repo).out.trim(), 400) });
save();
console.log(`TOOLS-DONE ${rootName} ${now()}`);
process.exit(0);
