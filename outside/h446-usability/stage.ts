// Seat h446's stage: seat h403's stage unchanged but for its names. Seat h403's is seat h280's stage (outside-h280/stage.ts on eid-outside/eid-1/outside-h280-ergonomics,
// itself after outside-h244/day.ts) with two changes: the import paths, for this directory's depth, and OpenCode's
// launcher, which hands every argument to `opencode` so that one environment serves `opencode serve`, `opencode
// stats`, `opencode session list`, `opencode export` and `opencode run`. It starts a release `direct_host_fixture`
// daemon with the pinned harness closures and an isolated home for the harness, writes `launch.sh`, and serves a
// local control door for the daemon's own readings. No session is driven from here.
//   bun outside/h446-usability/stage.ts --harness pi|opencode --out <dir> --meter-port <base> --control <file> --fixture <bin>
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { modelUsageLines } from "../../packages/opencode-plugin/src/shared/model-usage";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import {
    createIsolatedEnv,
    openCodeChildEnv,
    writeConfigs as writeOpenCodeConfigs,
} from "../../packages/e2e-tests/src/opencode-runner/spawn";
import {
    PI_CLI,
    childEnv as piChildEnv,
    createPiIsolatedEnv,
    writeConfigs as writePiConfigs,
} from "../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const out = arg("out");
const base = Number(arg("meter-port"));
const controlFile = arg("control");
const fixtureBin = arg("fixture");
const contextLimit = Number(arg("context-limit", "30000"));
mkdirSync(out, { recursive: true });

const DOOR = {
    mainH1: `http://127.0.0.1:${base + 1}`,
    mainH2: `http://127.0.0.1:${base + 2}`,
    closureH1: `http://127.0.0.1:${base + 3}`,
    closureH2: `http://127.0.0.1:${base + 4}`,
    sentinel: `http://127.0.0.1:${base + 5}`,
};
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
// Seat h446: a second model that both pinned harnesses list (OpenCode 1.19.6 does not list Sonnet 4.5 of Bedrock).
const MODEL2 = process.env.H446_MODEL2 ?? "us.anthropic.claude-sonnet-4-6";
const MODEL_REF = `amazon-bedrock/${MODEL}`;
// Made-up values in the shapes the scaffolding wants; no account stands behind them.
const CREDENTIALS = {
    accessKeyId: "AKIDSEATH446FIXTURE0",
    secretAccessKey: "seat-h446/fixture+secret/not-real",
    sessionToken: "seat-h446-fixture-session-token",
    region: "us-east-1",
};
const AWS_ENV: Record<string, string> = {
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
};
const runName = out.split("/").filter(Boolean).at(-1) ?? "run";
writeFileSync(controlFile, JSON.stringify({ run: runName, harnessTurnInputTokens: 3000, ...JSON.parse(arg("control-extra", "{}")) }));

const sources = detectHarnessRuntimeSources();
if (!sources.ok) throw new Error(sources.reason);
const runtimeDir = mkdtempSync(join(tmpdir(), "h446-rt-"));
const harnessRuntime = writeHarnessRuntime({
    dir: runtimeDir,
    sources: sources.sources,
    piInstall: ensurePiInstall(),
    opencodeBaseUrl: DOOR.closureH1,
    piBaseUrl: DOOR.closureH2,
    anthropicSentinelUrl: DOOR.sentinel,
    credentials: CREDENTIALS,
});
const configExtra = JSON.parse(arg("config-extra", "{}")) as Record<string, Record<string, unknown>>;
const memory = {
    enabled: true,
    auto_capture: true,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
    injection_budget_tokens: 500,
    ...(configExtra.memory ?? {}),
};
const { memory: _memoryExtra, ...otherExtra } = configExtra;
const eidnaraConfig = {
    execute_threshold_percentage: 25,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { disable: false, model: MODEL_REF },
    memory,
    ...otherExtra,
};
const startHost = (dataDir: string) =>
    HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 300_000,
        harnessRuntime,
        credentialSource: AWS_ENV,
        daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory, ...otherExtra },
    });
const shellQuote = (value: string) => `'${value.replaceAll("'", "'\\''")}'`;
const exportsOf = (env: Record<string, string>) =>
    Object.entries(env)
        .filter(([key]) => /^[A-Za-z_][A-Za-z0-9_]*$/.test(key) && !key.startsWith("TMUX"))
        .map(([key, value]) => `export ${key}=${shellQuote(value)}`)
        .join("\n");

let host: HermeticHostStack;
let dataRoot = "";
let workdir = "";
let sessionsDir = "";
let launch = "";
const ocPort = base + 8;
if (harness === "pi") {
    const env = createPiIsolatedEnv();
    dataRoot = mkdtempSync(join(tmpdir(), "h446-d-"));
    host = await startHost(dataRoot);
    const opts = {
        mockProviderURL: DOOR.sentinel,
        env,
        modelContextLimit: contextLimit,
        piSettingsExtra: { enabledModels: [`amazon-bedrock/${MODEL}`, `amazon-bedrock/${MODEL2}`] },
        bedrock: { baseUrl: DOOR.mainH2, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: DOOR.sentinel },
        eidnaraConfig: { host: { connection_file: host.connectionFile }, ...eidnaraConfig },
    };
    writePiConfigs(env, opts);
    // A second model with the same window, so that a person can switch.
    const modelsFile = join(env.agentDir, "models.json");
    const models = JSON.parse(readFileSync(modelsFile, "utf8"));
    const overrides = models.providers["amazon-bedrock"].modelOverrides;
    overrides[MODEL2] = { ...overrides[MODEL] };
    writeFileSync(modelsFile, JSON.stringify(models, null, 2));
    workdir = env.workdir;
    sessionsDir = join(env.agentDir, "sessions");
    const cmd = ["node", PI_CLI as string, "--no-extensions", "--extension", env.pluginDir, "--no-skills", "--no-prompt-templates", "--no-themes", "--model", `amazon-bedrock/${MODEL}`];
    launch = `#!/bin/sh\n${exportsOf(piChildEnv(env, opts))}\ncd ${shellQuote(workdir)}\nexec ${cmd.map(shellQuote).join(" ")} "$@"\n`;
} else {
    const env = createIsolatedEnv();
    dataRoot = env.dataDir;
    host = await startHost(env.dataDir);
    writeOpenCodeConfigs(env, DOOR.sentinel, {
        mockProviderURL: DOOR.sentinel,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: contextLimit,
        bedrock: { baseURL: DOOR.mainH1, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: DOOR.sentinel },
        eidnaraConfig: { ...eidnaraConfig, protected_tags: 1 },
        openCodeConfigExtra: { model: MODEL_REF },
        extraEnv: AWS_ENV,
    });
    const configFile = join(env.configDir, "opencode.json");
    const config = JSON.parse(readFileSync(configFile, "utf8"));
    const bedrockModels = config.provider["amazon-bedrock"].models;
    bedrockModels[MODEL2] = { ...bedrockModels[MODEL] };
    // As `eidnara setup` registers it: the package directory serves the server plugin and the terminal plugin.
    if (process.argv.includes("--with-tui")) {
        const pluginDir = `file://${join(import.meta.dir, "../../packages/opencode-plugin")}`;
        config.plugin = [pluginDir];
        writeFileSync(join(env.configDir, "tui.json"), JSON.stringify({ $schema: "https://opencode.ai/tui.json", plugin: [pluginDir] }, null, 2), { mode: 0o600 });
    }
    writeFileSync(configFile, JSON.stringify(config, null, 2), { mode: 0o600 });
    workdir = env.workdir;
    const childEnv = openCodeChildEnv(env, { fixtureKey: false, extraEnv: AWS_ENV });
    launch = `#!/bin/sh\n${exportsOf(childEnv)}\ncd ${shellQuote(workdir)}\nexec opencode "$@"\n`;
}
writeFileSync(join(out, "launch.sh"), launch, { mode: 0o700 });
const where = { harness, dataRoot, workdir, sessionsDir, connectionFile: host.connectionFile, ocPort, controlPort: base + 9, stagePid: process.pid };
writeFileSync(join(out, "where.json"), JSON.stringify(where, null, 2));

const ask = (sid: string, method: string, extra: Record<string, unknown> = {}) =>
    host
        .contextRequest({ project_root: workdir, harness, session: sid } as never, { method, session_id: sid, ...extra })
        .catch((error) => ({ h446_error: String(error) }) as Record<string, unknown>);
const piSessionIds = (): string[] => {
    const ids: string[] = [];
    const walk = (dir: string) => {
        if (!existsSync(dir)) return;
        for (const entry of readdirSync(dir, { withFileTypes: true })) {
            if (entry.isDirectory()) walk(join(dir, entry.name));
            else if (entry.name.endsWith(".jsonl")) {
                try {
                    const first = JSON.parse(readFileSync(join(dir, entry.name), "utf8").split("\n", 1)[0] ?? "{}");
                    if (typeof first.id === "string") ids.push(first.id);
                } catch {}
            }
        }
    };
    walk(sessionsDir);
    return ids;
};
const ocSessionIds = async (): Promise<string[]> => {
    try {
        const answer = await fetch(`http://127.0.0.1:${ocPort}/session?directory=${encodeURIComponent(workdir)}`);
        return ((await answer.json()) as Array<{ id: string }>).map((s) => s.id);
    } catch {
        return [];
    }
};
async function read(label: string, given: string[]): Promise<Record<string, unknown>> {
    const ids = given.length > 0 ? given : harness === "pi" ? piSessionIds() : await ocSessionIds();
    const ledger: Record<string, unknown> = { label, at: new Date().toISOString(), harness, sessions: {} };
    for (const sid of ids) {
        const sessionStatus = await ask(sid, "session.status");
        (ledger.sessions as Record<string, unknown>)[sid] = {
            model_usage: sessionStatus.model_usage ?? null,
            statusLines: modelUsageLines(sessionStatus as never, true),
            history_segment_count: sessionStatus.history_segment_count ?? null,
            sessionStatus,
            status: await ask(sid, "status"),
            captureStatus: await ask(sid, "memory.capture.status"),
            diagnostics: await ask(sid, "diagnostics"),
        };
    }
    ledger.backendCounters = await host.backendCounters().catch((error) => ({ h446_error: String(error) }));
    ledger.summarizerLive = await host.historySummarizerLive().catch((error) => String(error));
    writeFileSync(join(out, `ledger-${label}.json`), JSON.stringify(ledger, null, 2));
    writeFileSync(join(out, `host-${label}.log`), host.hostLog());
    return ledger;
}
const server = Bun.serve({
    port: base + 9,
    hostname: "127.0.0.1",
    idleTimeout: 240,
    async fetch(request) {
        const url = new URL(request.url);
        const sids = url.searchParams.getAll("sid");
        try {
            switch (url.pathname) {
                case "/read":
                    return Response.json(await read(url.searchParams.get("label") ?? "read", sids));
                case "/sessions":
                    return Response.json(harness === "pi" ? piSessionIds() : await ocSessionIds());
                case "/pause":
                    await host.pauseHost();
                    return new Response("paused\n");
                case "/resume":
                    await host.resumeHost();
                    return new Response("resumed\n");
                case "/terminate":
                    await host.terminateHost();
                    return new Response("terminated\n");
                case "/restart":
                    await host.restartHost();
                    return new Response("restarted\n");
                case "/review":
                    return new Response(`${String(await host.reviewDrain(Number(url.searchParams.get("ms") ?? "120000")).catch((e) => `failed: ${String(e).slice(0, 300)}`))}\n`);
                case "/hostlog":
                    return new Response(host.hostLog());
                case "/stop":
                    setTimeout(async () => {
                        writeFileSync(join(out, "host-last.log"), host.hostLog());
                        writeFileSync(join(out, "host-file.log"), host.logFile());
                        await host.stop().catch(() => undefined);
                        process.exit(0);
                    }, 50);
                    return new Response("stopping\n");
                default:
                    return new Response("unknown\n", { status: 404 });
            }
        } catch (error) {
            return new Response(`error: ${String(error).slice(0, 600)}\n`, { status: 500 });
        }
    },
});
console.log(`STAGE READY ${JSON.stringify(where)}`);
void server;
