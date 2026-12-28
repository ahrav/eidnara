// Seat h191's tool-only harness: thirty scripted turns of a harness that has tool access alone, through the
// gateway's tool mode (`eidnara-host gateway --tools`), with the seat's meter as its model. The harness is this
// script: each turn is one model call at the meter's door for a harness's own calls, and on three turns it calls
// `memory_find` and `memory_read` and sends the result back in a second model call.
//   bun outside-h191/tool-mode.ts --memory on|off --out <dir> --host-bin target/debug/eidnara-host
import { spawn, spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const memoryOn = arg("memory") === "on";
const out = arg("out");
const base = Number(arg("meter-port", "18191"));
const hostBin = arg("host-bin", join(import.meta.dir, "../target/debug/eidnara-host"));
const fixtureBin = arg("fixture", join(import.meta.dir, "../target/debug/examples/direct_host_fixture"));
mkdirSync(out, { recursive: true });
const note = (line: string) => console.log(`[tools-${memoryOn ? "on" : "off"}] ${new Date().toISOString()} ${line}`);
const save = (name: string, value: unknown) =>
    writeFileSync(join(out, name), typeof value === "string" ? value : JSON.stringify(value, null, 2));
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const CREDENTIALS = {
    accessKeyId: "AKIDSEATH191FIXTURE0",
    secretAccessKey: "seat-h191/fixture+secret/not-real",
    sessionToken: "seat-h191-fixture-session-token",
    region: "us-east-1",
};
const sources = detectHarnessRuntimeSources();
if (!sources.ok) throw new Error(sources.reason);
const harnessRuntime = writeHarnessRuntime({
    dir: mkdtempSync(join(tmpdir(), "h191-rt-")),
    sources: sources.sources,
    piInstall: ensurePiInstall(),
    opencodeBaseUrl: `http://127.0.0.1:${base + 3}`,
    piBaseUrl: `http://127.0.0.1:${base + 4}`,
    anthropicSentinelUrl: `http://127.0.0.1:${base + 5}`,
    credentials: CREDENTIALS,
});
const dataDir = mkdtempSync(join(tmpdir(), "h191-g-"));
const memory = { enabled: memoryOn, auto_capture: memoryOn, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };
const host = await HermeticHostStack.start({
    dataDir,
    fixtureBin,
    startTimeoutMs: 300_000,
    harnessRuntime,
    credentialSource: {
        AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
        AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
        AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
        AWS_REGION: CREDENTIALS.region,
    },
    daemonConfig: { history_summarizer: { module_model: `amazon-bedrock/${MODEL}` }, memory },
});
note(`daemon up, data root ${dataDir}`);
const gatewayEnv = { ...process.env, XDG_DATA_HOME: dataDir };
const RULES = [
    "Standing rule 1: Name every temporary file with the prefix zq17.",
    "Standing rule 2: Run the linter before every commit.",
    "Standing rule 3: Keep every migration reversible.",
];
// The seeding mode writes only under a data root that holds this marker (README, "The contract release's pinned build").
writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
const seeded: string[] = [];
// One statement, sent again for as long as the store says that it is starting, as the README has it.
for (let attempt = 1; attempt <= 60; attempt += 1) {
    const seed = spawnSync(
        hostBin,
        [
            "gateway",
            "--seed",
            JSON.stringify({
                workspace: "ws-h191",
                existing_project: false,
                write: { put: { name: "rule-1", memory: { category: "FACT", summary: RULES.join(" "), rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
            }),
        ],
        { env: gatewayEnv, encoding: "utf8", timeout: 60_000 },
    );
    seeded.push(`attempt ${attempt} status ${seed.status}: ${(seed.stdout || seed.stderr).trim().slice(0, 300)}`);
    if (!(seed.stdout + seed.stderr).includes("store_starting")) break;
    await Bun.sleep(1_000);
}
save("seed.txt", seeded.join("\n"));
note(`seeded: ${seeded.at(-1)?.slice(0, 200)}`);
const server = spawn(
    hostBin,
    [
        "gateway",
        "--tools",
        JSON.stringify({ request_id: "launch", versions: [1], workspace: "ws-h191", principal: "me", host_session: "tools-h191", sources: ["memory"], operations: ["find", "read"] }),
    ],
    { env: gatewayEnv, stdio: ["pipe", "pipe", "pipe"] },
);
let stderr = "";
server.stderr.on("data", (chunk: Buffer) => {
    stderr += chunk.toString("utf8");
});
let buffered = "";
const waiting = new Map<number, (value: Record<string, unknown>) => void>();
server.stdout.on("data", (chunk: Buffer) => {
    buffered += chunk.toString("utf8");
    for (;;) {
        const end = buffered.indexOf("\n");
        if (end < 0) break;
        const line = buffered.slice(0, end);
        buffered = buffered.slice(end + 1);
        if (line.trim().length === 0) continue;
        const message = JSON.parse(line) as { id?: number };
        if (typeof message.id === "number") waiting.get(message.id)?.(message as Record<string, unknown>);
    }
});
let nextId = 0;
const rpc = (method: string, params: unknown): Promise<Record<string, unknown>> =>
    new Promise((resolve, reject) => {
        const id = ++nextId;
        const timer = setTimeout(() => reject(new Error(`${method} got no answer in 30 s\n${stderr.slice(-800)}`)), 30_000);
        waiting.set(id, (value) => {
            clearTimeout(timer);
            resolve(value);
        });
        server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`);
    });
const calls: unknown[] = [];
const messages: Array<{ role: string; content: unknown[] }> = [];
let toolSpecs: unknown[] = [];
const model = async (): Promise<void> => {
    const response = await fetch(`http://127.0.0.1:${base + 1}/model/${encodeURIComponent(MODEL)}/converse-stream`, {
        method: "POST",
        headers: { "content-type": "application/json", "user-agent": "seat-h191-tool-only-harness" },
        body: JSON.stringify({
            system: [{ text: "You are a coding agent with two tools of a memory server and no other integration." }],
            messages,
            toolConfig: { tools: toolSpecs },
        }),
    });
    await response.arrayBuffer();
    messages.push({ role: "assistant", content: [{ text: "Scripted answer: noted." }] });
};
try {
    const init = await rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "seat-h191", version: "0" } });
    server.stdin.write(`${JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" })}\n`);
    const listed = (await rpc("tools/list", {})) as { result?: { tools?: Array<{ name: string; description: string; inputSchema: unknown }> } };
    toolSpecs = (listed.result?.tools ?? []).map((tool) => ({ toolSpec: { name: tool.name, description: tool.description, inputSchema: { json: tool.inputSchema } } }));
    save("mcp-initialize.json", init);
    note(`tools: ${(listed.result?.tools ?? []).map((tool) => tool.name).join(", ")}`);
    for (let turn = 1; turn <= 30; turn += 1) {
        const asks = turn === 5 || turn === 15 || turn === 25;
        messages.push({ role: "user", content: [{ text: asks ? `turn ${turn}: which rule holds for temporary files? Look it up.` : `turn ${turn}: go on. ${"ballast words ".repeat(100)}` }] });
        await model();
        if (!asks) continue;
        const found = (await rpc("tools/call", { name: "memory_find", arguments: { query: "temporary file prefix", sources: ["memory"], limit: 5 } })) as { result?: { structuredContent?: { results?: Array<{ source: string; key: string; revision: unknown }> } } };
        const first = found.result?.structuredContent?.results?.[0];
        const read = first ? await rpc("tools/call", { name: "memory_read", arguments: { source: first.source, key: first.key, revision: first.revision } }) : null;
        calls.push({ turn, find: found.result?.structuredContent ?? found, read: (read as { result?: { structuredContent?: unknown } } | null)?.result?.structuredContent ?? read });
        messages.push({ role: "user", content: [{ text: `tool results of turn ${turn}: ${JSON.stringify(calls.at(-1)).slice(0, 4000)}` }] });
        await model();
    }
    // The daemon's own work behind the last call, if it starts any, gets the same quiet time as in the other runs.
    await Bun.sleep(20_000);
} finally {
    save("tool-calls.json", calls);
    save("gateway-stderr.txt", stderr);
    save("backend-counters.json", await host.backendCounters().catch((error) => ({ h191_error: String(error) })));
    save("host.log", host.hostLog());
    server.kill();
    try {
        cpSync(dataDir, join(out, "data-root"), { recursive: true, filter: (source) => !source.endsWith(".sock") });
    } catch (error) {
        note(`data root not copied: ${String(error).slice(0, 200)}`);
    }
    await host.stop().catch(() => undefined);
    note("done");
}
process.exit(0);
