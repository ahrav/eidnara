// Seat h182: two people on one project and one data root, driven through the repository's own end-to-end stack.
// Run inside packages/e2e-tests of a worktree:  H182_BUILD=pb H182_HARNESS=pi H182_OUT=<dir> bun test tests/h182-two-people.test.ts
// It collects raw texts of every surface; h182-table.ts counts them.
import { afterAll, describe, it } from "bun:test";
import { spawn } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { BindIdentity } from "@eidnara/opencode/shared/host-client";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { BedrockPeer, CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { waitFor } from "../src/harness-primitives";
import { createIsolatedEnv, type IsolatedEnv, type SpawnedOpencode, spawnOpencode } from "../src/opencode-runner/spawn";
import { PiRpcClient, type PiRpcEvent } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock } from "../src/standing-rules";
import { type ExtractorCall, extract, RULES, rule, rulesOf } from "./h182-rules";

const BUILD = process.env.H182_BUILD as "tip" | "pb";
const HARNESS = process.env.H182_HARNESS as "pi" | "opencode";
const OUT = process.env.H182_OUT as string;
const ONLY = (process.env.H182_ONLY ?? "").split(",").filter(Boolean);
const NAMED = BUILD === "pb";
const skip = (phase: string): boolean => ONLY.length > 0 && !ONLY.includes(phase);

mkdirSync(OUT, { recursive: true });
const RECORDS = join(OUT, "records.jsonl");
const record = (entry: Record<string, unknown>): void => {
    appendFileSync(RECORDS, `${JSON.stringify({ at: new Date().toISOString(), ...entry })}\n`);
};
const note = (text: string): void => {
    appendFileSync(join(OUT, "progress.log"), `${new Date().toISOString()} ${text}\n`);
};

interface Person {
    key: string;
    harness: "pi" | "opencode";
    principal: string | undefined;
    piEnv: PiIsolatedEnv;
    ocEnv: IsolatedEnv;
    oc?: SpawnedOpencode;
    client?: OpencodeClient;
    rpc?: PiRpcClient;
    session?: string;
    events: PiRpcEvent[];
}

interface OpencodeClient {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown; response?: Response; data?: unknown }>;
    };
}

let product: BedrockProduct;
let host: HermeticHostStack;
let live: BedrockPeer & { h182?: (capture: CapturedBedrockRequest, raw: unknown) => unknown };
let workdir: string;
const people = new Map<string, Person>();
const extractorCalls: ExtractorCall[] = [];
const toolResults: { tag: string; text: string }[] = [];
let holdCaptures = false;

function person(key: string, principal: string | undefined, harness: "pi" | "opencode" = HARNESS): Person {
    const piEnv = createPiIsolatedEnv();
    const ocEnv = createIsolatedEnv();
    piEnv.workdir = workdir;
    ocEnv.workdir = workdir;
    const made: Person = { key, harness, principal: NAMED ? principal : undefined, piEnv, ocEnv, events: [] };
    people.set(key, made);
    record({ kind: "person", key, principal: made.principal ?? null, piBase: piEnv.baseDir, ocConfig: ocEnv.configDir });
    return made;
}

const identity = (p: Person, session = p.session as string): BindIdentity =>
    ({
        project_root: workdir,
        harness: p.harness,
        session,
        ...(p.principal === undefined ? {} : { principal: p.principal }),
    }) as BindIdentity;

const eidnaraConfig = (p: Person): Record<string, unknown> => ({
    history_summarizer: { model: MODEL_REF },
    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    ...(p.principal === undefined ? {} : { principal: p.principal }),
});

async function closeSession(p: Person): Promise<void> {
    await p.rpc?.shutdown().catch(() => undefined);
    p.rpc = undefined;
}

async function stopPerson(p: Person): Promise<void> {
    await closeSession(p);
    await p.oc?.kill().catch(() => undefined);
    p.oc = undefined;
    p.client = undefined;
}

/** Begins a new session of the person in the run's harness and returns its id. */
async function open(p: Person): Promise<string> {
    if (p.harness === "pi") {
        await closeSession(p);
        const rpc = new PiRpcClient({
            mockProviderURL: product.peers.sentinel.http1Url,
            env: p.piEnv,
            bedrock: { baseUrl: live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: product.peers.sentinel.http1Url },
            eidnaraConfig: { host: { connection_file: host.connectionFile }, ...eidnaraConfig(p) },
        });
        rpc.onEvent((event) => {
            p.events.push(event);
            if (event.type !== "extension_ui_request" || !["confirm", "select", "input", "editor"].includes(String(event.method))) return;
            // A dialog of Pi: its words are kept, and it is declined, so nothing is written behind it.
            record({ kind: "dialog", person: p.key, method: event.method, title: event.title ?? null, message: event.message ?? null });
            const child = (rpc as unknown as { process?: { child?: { stdin?: { write(line: string): void } } } }).process?.child;
            child?.stdin?.write(`${JSON.stringify(event.method === "confirm" ? { type: "extension_ui_response", id: event.id, confirmed: false } : { type: "extension_ui_response", id: event.id, cancelled: true })}\n`);
        });
        await rpc.start();
        p.rpc = rpc;
        const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
        if (typeof data?.sessionId !== "string") throw new Error(`Pi began no session\n${rpc.getStderr().slice(-2000)}`);
        p.session = data.sessionId;
    } else {
        if (!p.oc) {
            p.oc = await spawnOpencode({
                mockProviderURL: product.peers.sentinel.http1Url,
                existingEnv: p.ocEnv,
                userHostConnectionFile: host.connectionFile,
                bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: product.peers.sentinel.http1Url },
                eidnaraConfig: { protected_tags: 1, ...eidnaraConfig(p) },
                extraEnv: AWS_ENV,
            });
            const { createOpencodeClient } = await import("@opencode-ai/sdk");
            p.client = createOpencodeClient({ baseUrl: p.oc.url }) as unknown as OpencodeClient;
        }
        const { data } = await (p.client as OpencodeClient).session.create({ query: { directory: workdir } });
        if (!data) throw new Error(`OpenCode began no session\n${p.oc.stderr().slice(-2000)}`);
        p.session = data.id;
    }
    record({ kind: "session", person: p.key, session: p.session });
    return p.session as string;
}

async function say(p: Person, text: string): Promise<void> {
    if (p.harness === "pi") {
        const rpc = p.rpc as PiRpcClient;
        const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
        const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000 });
        if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
        await end;
    } else {
        const { error } = await (p.client as OpencodeClient).session.prompt({
            path: { id: p.session },
            body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
        });
        if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${p.oc?.stderr().slice(-2000)}`);
    }
}

const strings = (value: unknown, out: string[] = []): string[] => {
    if (typeof value === "string") {
        if (value.length > 12) out.push(value);
    } else if (Array.isArray(value)) {
        for (const item of value) strings(item, out);
    } else if (value && typeof value === "object") {
        for (const item of Object.values(value)) strings(item, out);
    }
    return out;
};

const piLog = (p: Person): string => {
    const path = join(p.piEnv.baseDir, "eidnara.log");
    return existsSync(path) ? readFileSync(path, "utf8") : "";
};

/** Runs one of Eidnara's commands as the person types it and returns what the harness showed for it. */
async function command(p: Person, name: string, args: string): Promise<string> {
    let shown: string;
    if (p.harness === "pi") {
        const rpc = p.rpc as PiRpcClient;
        const mark = p.events.length;
        await rpc.sendCommand("prompt", { message: `/${name} ${args}`.trim() }, { timeoutMs: 120_000 });
        let seen = -1;
        for (let wait = 0; wait < (name === "eidnara-status" ? 16 : 40) && (p.events.length === mark || p.events.length !== seen); wait += 1) {
            seen = p.events.length;
            await Bun.sleep(500);
        }
        shown = [...new Set(strings(p.events.slice(mark)))].join("\n---\n");
    } else {
        const { error, response } = await (p.client as OpencodeClient).session.command({
            path: { id: p.session },
            body: { command: name, arguments: args, model: MODEL_REF },
        });
        shown = typeof error === "string" ? error : JSON.stringify({ status: response?.status, error });
    }
    record({ kind: "command", person: p.key, name, args, shown });
    return shown;
}

async function captureStatus(p: Person, label: string): Promise<Record<string, unknown>> {
    const status = await host.contextRequest(identity(p), { method: "memory.capture.status", session_id: p.session });
    record({ kind: "capture_status", person: p.key, label, status });
    return status;
}

/** The person types each rule as a message of its own; then every source of their queue is read. */
async function state(p: Person, ids: readonly string[], label: string): Promise<void> {
    await open(p);
    const done = (status: Record<string, unknown>): number => Number(status.completed ?? 0) + Number(status.failed ?? 0);
    const before = done(await host.contextRequest(identity(p), { method: "memory.capture.status", session_id: p.session }));
    for (const id of ids) await say(p, rule(id).text);
    try {
        await waitFor(
            `capture of ${label}`,
            async () => {
                const status = await host.contextRequest(identity(p), { method: "memory.capture.status", session_id: p.session });
                return Number(status.pending) === 0 && done(status) - before >= ids.length ? status : undefined;
            },
            150_000,
            () => `${host.hostLog().slice(-3000)}`,
        );
    } catch (error) {
        record({ kind: "capture_wait_failed", person: p.key, label, error: String(error).slice(0, 4000) });
    }
    await captureStatus(p, label);
    note(`stated ${label}: ${ids.join(",")}`);
}

interface KernelRow {
    id: string;
    summary: string;
    visibility: unknown;
    domain: unknown;
    scope: unknown;
}

/** What the store serves the person's route on the ungated search surface, by object id. */
async function kernelRows(p: Person, label: string): Promise<KernelRow[]> {
    const read = await host.contextRequest(identity(p), {
        method: "kernel.read",
        session_id: p.session,
        project_root: workdir,
        surface: "explicit_search",
        gated: false,
    });
    const rows = ((read.rows ?? []) as Record<string, unknown>[]).map((row) => {
        const object = (row.object ?? {}) as Record<string, unknown>;
        const token = (row.token ?? {}) as Record<string, unknown>;
        const decision = (row.decision ?? {}) as { payload?: { summary?: unknown } };
        return {
            id: String(token.object_id ?? ""),
            summary: typeof decision.payload?.summary === "string" ? decision.payload.summary : "",
            visibility: row.visibility,
            domain: object.domain_id,
            scope: object.scope ?? row.scope ?? null,
        };
    });
    record({ kind: "kernel_rows", person: p.key, label, rows, raw_first: (read.rows as unknown[] | undefined)?.[0] ?? null });
    return rows;
}

const idOf = (rows: readonly KernelRow[], ruleId: string): string | undefined =>
    rows.find((row) => row.domain === "memory" && row.summary.includes(rule(ruleId).token) && row.id.startsWith("mem_"))?.id;

/** The block of a new session of the person: the last `<project-memory>` of the request that carries the probe. */
async function block(p: Person, label: string): Promise<string> {
    await open(p);
    const probe = `What is left to do here? (probe ${p.key} ${label})`;
    await say(p, probe);
    const request = live.requests.filter(({ caller, request, system }) => caller === "conversation" && request !== undefined && !system.includes("You are a title generator") && request.lastUser.includes(probe)).at(-1);
    const text = request ? memoryBlock(request) : "";
    record({ kind: "block", person: p.key, label, found: request !== undefined, text, system_bytes: request?.system.length ?? 0 });
    return text;
}

/** Has the session's model call a tool once, and returns what the harness sent back as its result. */
async function tool(p: Person, label: string, name: string, input: unknown): Promise<string> {
    const tag = `${p.key}-${label}-${toolResults.length}`;
    await say(p, `H182TOOL ${tag} ${name} ${JSON.stringify(input)}`);
    const text = toolResults.filter((result) => result.tag === tag).map((result) => result.text).join("\n");
    record({ kind: "tool", person: p.key, label, name, input, text });
    return text;
}

function hook(capture: CapturedBedrockRequest, raw: unknown): string | { name: string; input: unknown } | undefined {
    const request = capture.request;
    if (!request) return undefined;
    if (capture.caller === "memory_capture") {
        if (holdCaptures) return "h182 holds this batch";
        return extract(request.lastUser, extractorCalls);
    }
    if (capture.caller !== "conversation" || capture.system.includes("You are a title generator")) return undefined;
    const sub = /H182SUB (\S+)/.exec(request.lastUser);
    if (sub && !request.lastUser.includes("H182TOOL")) {
        record({ kind: "block", person: sub[1], label: "subagent", found: true, text: memoryBlock(capture), system_bytes: capture.system.length });
        return "subagent answer";
    }
    const messages = ((raw as { messages?: unknown }).messages ?? []) as { role?: string; content?: Record<string, unknown>[] }[];
    const asked = messages
        .flatMap((message) => (message.role === "user" ? (message.content ?? []) : []))
        .flatMap((part) => (typeof part.text === "string" ? [part.text] : []))
        .map((text) => /H182TOOL (\S+) (\S+) (\{.*\})/s.exec(text))
        .filter((match) => match !== null)
        .at(-1);
    if (!asked) return undefined;
    const last = messages.at(-1);
    const results = (last?.role === "user" ? (last.content ?? []) : []).filter((part) => part.toolResult !== undefined);
    if (results.length > 0) {
        toolResults.push({ tag: asked[1] as string, text: strings(results).join("\n") });
        return "tool result received";
    }
    if (!request.lastUser.includes(`H182TOOL ${asked[1]} `)) return undefined;
    const tools = ((raw as { toolConfig?: { tools?: { toolSpec?: { name?: string } }[] } }).toolConfig?.tools ?? []).map((entry) => entry.toolSpec?.name);
    record({ kind: "tools_offered", tag: asked[1], tools });
    return { name: asked[2] as string, input: JSON.parse(asked[3] as string) };
}

const HOST_BIN = join(import.meta.dir, "../../../target/release/eidnara-host");

/** Binds the release build's gateway on the run's data root under `name`, asks five Finds and reads every result. */
async function gateway(name: string, versions: number[], dataDir: string): Promise<void> {
    const child = spawn(HOST_BIN, ["gateway"], { env: { ...process.env, XDG_DATA_HOME: dataDir, HOME: join(dataDir, "..") }, stdio: ["pipe", "pipe", "pipe"] });
    let out = "";
    let err = "";
    child.stdout.on("data", (chunk: Buffer) => {
        out += chunk.toString();
    });
    child.stderr.on("data", (chunk: Buffer) => {
        err += chunk.toString();
    });
    child.stdin.on("error", () => undefined);
    const lines = (): string[] => out.split("\n").filter(Boolean);
    const ask = async (line: unknown): Promise<Record<string, unknown> | undefined> => {
        const before = lines().length;
        child.stdin.write(`${JSON.stringify(line)}\n`);
        for (let i = 0; i < 100 && lines().length === before; i += 1) await Bun.sleep(100);
        const answer = lines()[before];
        return answer === undefined ? undefined : (JSON.parse(answer) as Record<string, unknown>);
    };
    const exchanges: unknown[] = [];
    const bind = await ask({ bind: { request_id: "b-1", versions, workspace: "ws-h182", principal: name, host_session: `gw-${name}`, sources: ["memory"], operations: ["find", "read"], directory: workdir, existing_project: true } });
    exchanges.push({ bind });
    const handle = bind?.handle;
    if (typeof handle === "string") {
        let n = 0;
        for (const query of ["Zorblat", "Dravik timeout", "Quuxfold suite", "Ostrel toolchain", "token"]) {
            n += 1;
            const found = await ask({ find: { request_id: `f-${n}`, handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 } });
            exchanges.push({ query, found });
            for (const result of ((found?.results ?? []) as { key: string; revision: number }[]).slice(0, 32)) {
                n += 1;
                const read = await ask({ read: { request_id: `r-${n}`, handle, source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 } });
                exchanges.push({ read });
            }
        }
    }
    child.stdin.end();
    await Bun.sleep(500);
    child.kill();
    record({ kind: "gateway", name, versions, exchanges, stderr: err.slice(-2000) });
    note(`gateway ${name} ${versions.join(",")}`);
}

/** Every surface of one person at one state. */
async function surfaces(p: Person, label: string, others: readonly KernelRow[]): Promise<void> {
    await block(p, label);
    await captureStatus(p, label);
    await kernelRows(p, label);
    for (const query of ["Zorblat", "Dravik timeout", "Quuxfold suite", "Plimth snapshots bucket", "Ostrel toolchain"])
        await tool(p, `${label}-search`, "eidnara_search", { query });
    const otherIds = others.filter((row) => row.domain === "memory" && row.id.startsWith("mem_")).map((row) => row.id).slice(0, 20);
    if (otherIds.length > 0) {
        await tool(p, `${label}-search-ids`, "eidnara_search", { query: otherIds.slice(0, 8).join(" ") });
        await tool(p, `${label}-get`, "eidnara_memory", { action: "get", objectIds: otherIds });
    }
    await command(p, "eidnara-memory-mark", "list");
    await command(p, "eidnara-memory-mark", "list 2");
    await command(p, "eidnara-memory-mark", "list Zorblat");
    await command(p, "eidnara-status", "");
    if (BUILD === "tip") await command(p, "eidnara-memory-mark", "drop-waiting");
    note(`surfaces ${p.key} ${label}`);
}

function dump(): void {
    for (const [name, peer] of Object.entries(product.peers)) {
        writeFileSync(
            join(OUT, `peer-${name}.json`),
            JSON.stringify(peer.requests.map(({ caller, status, transport, userAgent, modelId, request }) => ({ caller, status, transport, userAgent, modelId, request }))),
        );
    }
    writeFileSync(join(OUT, "extractor-calls.json"), JSON.stringify(extractorCalls));
    writeFileSync(join(OUT, "tool-results.json"), JSON.stringify(toolResults));
    writeFileSync(join(OUT, "host.log"), host.logFile());
    for (const p of people.values()) {
        writeFileSync(join(OUT, `events-${p.key}.json`), JSON.stringify(p.events));
        writeFileSync(join(OUT, `pi-log-${p.key}.txt`), piLog(p));
        if (p.oc) writeFileSync(join(OUT, `opencode-stderr-${p.key}.txt`), `${p.oc.stdout()}\n${p.oc.stderr()}`);
    }
}

describe("h182: two people on one project and one data root", () => {
    afterAll(async () => {
        try {
            dump();
        } catch (error) {
            note(`dump failed: ${String(error)}`);
        }
        for (const p of people.values()) await stopPerson(p);
        await host?.stop().catch(() => undefined);
        await product?.stop();
    });

    it("runs the two people through their sessions and reads every surface", async () => {
        product = await startBedrockProduct();
        live = product.peers.live as typeof live;
        live.h182 = hook as typeof live.h182;
        const root = process.env.H182_ROOT as string;
        workdir = join(root, "work");
        const dataDir = join(root, "data");
        mkdirSync(workdir, { recursive: true });
        mkdirSync(dataDir, { recursive: true });
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        record({ kind: "start", build: BUILD, harness: HARNESS, named: NAMED, workdir, dataDir, connectionFile: host.connectionFile });
        const N = person("N", undefined);
        const A = person("A", "alice");
        const B = person("B", "bob");

        if (ONLY.includes("count")) {
            // What the store's commit number tells an idle person of another's statements.
            await state(N, ["N1"], "N.s0");
            await open(B);
            const target = idOf(await kernelRows(B, "count"), "N1");
            const settle = async (): Promise<void> => {
                for (const p of [A, B]) {
                    if (p.session === undefined) continue;
                    await waitFor(`the queue of ${p.key} to drain`, async () => {
                        const status = await host.contextRequest(identity(p), { method: "memory.capture.status", session_id: p.session });
                        return Number(status.pending) === 0 ? status : undefined;
                    }, 200_000, () => "").catch(() => undefined);
                }
            };
            const read = async (label: string): Promise<void> => {
                await settle();
                await tool(B, label, "eidnara_memory", { action: "get", objectIds: [target] });
            };
            await read("count-1");
            await read("count-2-nothing-between");
            await read("count-3-nothing-between");
            await state(A, ["A1", "A2", "A3"], "A.three-rules");
            await read("count-4-behind-three-rules-of-A");
            await state(A, ["A4"], "A.one-rule");
            await read("count-5-behind-one-rule-of-A");
            const own = idOf(await kernelRows(A, "count-own"), "A4");
            await command(A, "eidnara-memory-mark", `mark_stale ${own} --yes`);
            await read("count-6-behind-one-mark-of-A");
            dump();
            note("done count");
            return;
        }
        if (ONLY.includes("mixed")) {
            // One name in two harnesses on one data root, and a second person in one of them.
            const AP = person("A-pi", "alice", "pi");
            const AO = person("A-oc", "alice", "opencode");
            const BO = person("B-oc", "bob", "opencode");
            await state(AP, ["A1", "A2"], "A-pi.s1");
            await block(AO, "after-pi-stated");
            await captureStatus(AO, "after-pi-stated");
            await state(AO, ["A3", "A4"], "A-oc.s1");
            await block(AP, "after-oc-stated");
            await captureStatus(AP, "after-oc-stated");
            await state(BO, ["B1"], "B-oc.s1");
            await block(AP, "after-b-stated");
            const rows = await kernelRows(AO, "mixed");
            await command(AO, "eidnara-memory-mark", `mark_stale ${idOf(rows, "A1")} --yes`);
            await block(AP, "after-oc-marked-pi-rule-stale");
            await command(AP, "eidnara-memory-mark", "list");
            await command(AO, "eidnara-memory-mark", "list");
            for (const p of [AP, AO, BO]) {
                await waitFor(`the queue of ${p.key} to drain`, async () => {
                    const status = await host.contextRequest(identity(p), { method: "memory.capture.status", session_id: p.session });
                    return Number(status.pending) === 0 ? status : undefined;
                }, 200_000, () => "").catch(() => undefined);
                await captureStatus(p, "before-hold");
            }
            holdCaptures = true;
            await open(AP);
            await say(AP, "Hold the Wexley deploy until Thursday, token zqa13.");
            await Bun.sleep(8_000);
            await captureStatus(AP, "own-text-held");
            await captureStatus(AO, "same-name-other-harness-held");
            await captureStatus(BO, "other-text-held");
            if (BUILD === "tip") await command(AO, "eidnara-memory-mark", "drop-waiting");
            holdCaptures = false;
            dump();
            note("done mixed");
            return;
        }
        if (ONLY.includes("marks")) {
            // Which writes of a named session change a row of the project: two marks and two acts of the agent's tool.
            await state(N, ["N1", "N2", "N3", "N4", "N5"], "N.s0");
            await state(A, ["A1"], "A.s1");
            await state(B, ["B1"], "B.s1");
            const rows = await kernelRows(A, "marks-before");
            for (const p of [A, B, N]) await block(p, "marks-before");
            await open(A);
            await command(A, "eidnara-memory-mark", `mark_stale ${idOf(rows, "N1")} --yes`);
            await command(A, "eidnara-memory-mark", `quarantine ${idOf(rows, "N2")} --yes`);
            await command(A, "eidnara-memory-mark", `explicit_reject ${idOf(rows, "N5")}`);
            await tool(A, "agent-archive-project", "eidnara_memory", { action: "archive", objectId: idOf(rows, "N3"), reason: "h182 probe" });
            await tool(A, "agent-revise-project", "eidnara_memory", { action: "revise", objectId: idOf(rows, "N4"), category: "PROJECT_RULES", content: "Build Ostrel images on the runner named crane, token zqn04x." });
            for (const p of [A, B, N]) {
                await block(p, "marks-after");
                await kernelRows(p, "marks-after");
                await command(p, "eidnara-memory-mark", "list Ostrel");
            }
            if (HARNESS === "opencode" && NAMED) {
                // The name is taken out of the file while OpenCode's server runs on.
                const file = join(A.ocEnv.configDir, "eidnara", "eidnara.jsonc");
                const config = JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
                delete config.principal;
                writeFileSync(file, JSON.stringify(config, null, 2));
                await Bun.sleep(3_000);
                await block(A, "name-out-server-running");
                await command(A, "eidnara-memory-mark", "list");
                await command(A, "eidnara-status", "");
                await state(A, ["A2"], "A.name-out-server-running");
                await kernelRows(A, "name-out-server-running");
                await block(N, "name-out-server-running");
            }
            dump();
            note("done marks");
            return;
        }
        await state(N, ["N1"], "N.s0");
        await state(A, rulesOf("A", 1).map((r) => r.id), "A.s1");
        if (!ONLY.includes("smoke")) {
            await state(B, rulesOf("B", 1).map((r) => r.id), "B.s1");
            await block(A, "after-s1");
            await block(B, "after-s1");
            await kernelRows(A, "after-s1");
            await kernelRows(B, "after-s1");
            await state(A, rulesOf("A", 2).map((r) => r.id), "A.s2");
            await state(B, rulesOf("B", 2).map((r) => r.id), "B.s2");
            for (const p of [A, B]) {
                const rows = await kernelRows(p, "before-marks");
                const stale = idOf(rows, `${p.key}6`);
                const erased = idOf(rows, `${p.key}7`);
                await command(p, "eidnara-memory-mark", "list");
                if (stale) await command(p, "eidnara-memory-mark", `mark_stale ${stale} --yes`);
                if (erased) await command(p, "eidnara-memory-mark", `explicit_reject ${erased} --yes`);
                record({ kind: "marks", person: p.key, stale: stale ?? null, erased: erased ?? null });
            }
            await state(A, rulesOf("A", 3).map((r) => r.id), "A.s3");
            await state(B, rulesOf("B", 3).map((r) => r.id), "B.s3");
        }
        const rowsA = await kernelRows(A, "final-own");
        const rowsB = ONLY.includes("smoke") ? [] : await kernelRows(B, "final-own");
        await surfaces(A, "final", rowsB);
        if (ONLY.includes("smoke")) return;
        await surfaces(B, "final", rowsA);
        await open(N);
        await surfaces(N, "final", [...rowsA, ...rowsB]);
        dump();

        // The gateway of the portable contract on the same data root, bound for each name under versions 1 and 2.
        for (const name of ["alice", "bob", "nobody"]) for (const versions of [[1], [2]]) await gateway(name, versions, dataDir);

        // A joint: a subagent's session (OpenCode's task tool), and what it is given.
        if (HARNESS === "opencode") {
            for (const p of [A, B]) {
                await open(p);
                await tool(p, "subagent", "task", { description: "probe", prompt: `H182SUB ${p.key} What is left to do here?`, subagent_type: "general" });
            }
        }

        // A joint: the agent of one person writes a memory with its tool, and the other's session looks for it.
        await open(A);
        await tool(A, "agent-write", "eidnara_memory", { action: "create", category: "PROJECT_RULES", content: "Deploy the Wexley service on Fridays only, token zqa12." });
        for (const p of [B, N]) {
            await block(p, "after-agent-write");
            await tool(p, "after-agent-write-search", "eidnara_search", { query: "Wexley service" });
            await command(p, "eidnara-memory-mark", "list Wexley");
        }
        const theirs = idOf(rowsB, "B9");
        if (theirs) {
            await open(A);
            await tool(A, "agent-archive-other", "eidnara_memory", { action: "archive", objectId: theirs, reason: "h182 probe" });
        }

        // A joint: a named person corrects the rule that was stated before anybody had a name.
        await state(A, ["A11"], "A.s4");
        for (const p of [A, B, N]) {
            await block(p, "after-correction-of-nameless");
            await kernelRows(p, "after-correction-of-nameless");
        }
        dump();

        // A joint: one person erases a rule of the other by its id, then the rule that both stated, then the nameless one.
        if (theirs) {
            await command(A, "eidnara-memory-mark", `explicit_reject ${theirs} --yes`);
            await block(B, "after-cross-erase");
            await kernelRows(B, "after-cross-erase");
        }
        const shared = idOf(rowsA, "A5") ?? idOf(rowsA, "B5");
        if (shared) {
            await command(A, "eidnara-memory-mark", `explicit_reject ${shared} --yes`);
            await block(A, "after-shared-erase");
            await block(B, "after-shared-erase");
            await kernelRows(B, "after-shared-erase");
        }
        const nameless = idOf(rowsA, "N1");
        if (nameless) {
            await command(A, "eidnara-memory-mark", `explicit_reject ${nameless}`);
            await command(A, "eidnara-memory-mark", `explicit_reject ${nameless} --yes`);
            for (const p of [A, B, N]) await block(p, "after-nameless-erase");
            await kernelRows(N, "after-nameless-erase");
        }
        record({ kind: "erase_targets", theirs: theirs ?? null, shared: shared ?? null, nameless: nameless ?? null });

        // A joint: text of one person waits in the capture queue, and the other asks what waits.
        for (const p of [A, B, N]) {
            await waitFor(`the queue of ${p.key} to drain`, async () => {
                const status = await host.contextRequest(identity(p), { method: "memory.capture.status", session_id: p.session });
                return Number(status.pending) === 0 ? status : undefined;
            }, 120_000, () => "").catch(() => undefined);
            await captureStatus(p, "before-hold");
        }
        holdCaptures = true;
        await open(A);
        await say(A, "Hold the Wexley deploy until Thursday, token zqa13.");
        await Bun.sleep(8_000);
        await captureStatus(A, "own-text-held");
        await open(B);
        await captureStatus(B, "other-text-held");
        await captureStatus(N, "other-text-held");
        if (HARNESS === "opencode") {
            await command(B, "eidnara-status", "");
            if (BUILD === "tip") await command(B, "eidnara-memory-mark", "drop-waiting");
        }
        await captureStatus(A, "own-text-held-after-other-asked");
        holdCaptures = false;
        dump();

        // A joint: the person takes the name out of the file, then changes it, then puts it back.
        if (NAMED) {
            const name = A.principal;
            for (const [label, next] of [["name-removed", undefined], ["name-changed", "alicia"], ["name-restored", name]] as const) {
                await stopPerson(A);
                A.principal = next;
                await block(A, label);
                await command(A, "eidnara-memory-mark", "list");
                if (HARNESS === "opencode") await command(A, "eidnara-status", "");
                await kernelRows(A, label);
                await captureStatus(A, label);
            }
        }

        // A joint: the daemon is restarted in between.
        await host.restartHost();
        await waitFor("the daemon to answer again", async () => host.contextRequest(identity(B), { method: "memory.capture.status", session_id: B.session }).catch(() => undefined), 120_000, () => "").catch(() => undefined);
        await block(B, "after-restart");
        await block(A, "after-restart");
        await block(N, "after-restart");
        await block(A, "after-restart-second-session");
        note("done");
    }, 3_000_000);
});
