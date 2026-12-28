// Seat h191's driver: one fixed script of thirty turns with a fold in it, through a real harness with the product
// in it, every model call of the harness and of the daemon's model children answered by the seat's meter.
// Run from the repository root, with the meter up and the proxy variables set:
//   bun outside-h191/run.ts --harness pi|opencode --memory on|off --out <dir>
// It writes what the product says of the run into <dir>: status, session status, capture status, the fixture's
// backend counters, the harness's own session totals, and the daemon's log.
import { cpSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { createIsolatedEnv, spawnOpencode } from "../packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcClient } from "../packages/e2e-tests/src/pi-runner/rpc-client";
import { createPiIsolatedEnv } from "../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const memoryOn = arg("memory") === "on";
const out = arg("out");
const base = Number(arg("meter-port", "18191"));
const controlFile = arg("control");
const fixtureBin = arg("fixture", join(import.meta.dir, "../target/debug/examples/direct_host_fixture"));
mkdirSync(out, { recursive: true });

const DOOR = {
    mainH1: `http://127.0.0.1:${base + 1}`,
    mainH2: `http://127.0.0.1:${base + 2}`,
    closureH1: `http://127.0.0.1:${base + 3}`,
    closureH2: `http://127.0.0.1:${base + 4}`,
    sentinel: `http://127.0.0.1:${base + 5}`,
};
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const MODEL_REF = `amazon-bedrock/${MODEL}`;
const CREDENTIALS = {
    accessKeyId: "AKIDSEATH191FIXTURE0",
    secretAccessKey: "seat-h191/fixture+secret/not-real",
    sessionToken: "seat-h191-fixture-session-token",
    region: "us-east-1",
};
const AWS_ENV: Record<string, string> = {
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
};
const BALLAST = "ballast words ".repeat(400);
/** Thirty turns: three typed rules, filler, one turn that fills the window, and the turns behind the fold. */
const SCRIPT: Array<{ text: string; stated: number }> = [];
/** `--many-rules`: every turn but the one that fills the window types a rule of its own, so that the lasting
 * statements outgrow a small memory block and the daemon sorts them. */
const manyRules = process.argv.includes("--many-rules");
for (let turn = 1; turn <= 30; turn += 1) {
    const rule = manyRules
        ? turn === 14
            ? undefined
            : `Standing rule ${turn}: Keep module number ${turn} free of global state and name its files with the prefix zq${turn}.`
        :
        turn === 1
            ? "Standing rule 1: Name every temporary file with the prefix zq17."
            : turn === 5
              ? "Standing rule 2: Run the linter before every commit."
              : turn === 20
                ? "Standing rule 3: Keep every migration reversible."
                : undefined;
    if (rule) SCRIPT.push({ text: rule, stated: turn < 14 ? 3_000 : 500 });
    else if (turn < 14) SCRIPT.push({ text: `filler turn ${turn}: ${BALLAST}`, stated: 3_000 });
    else if (turn === 14) SCRIPT.push({ text: `the turn that fills the window: ${BALLAST}`, stated: 27_000 });
    else SCRIPT.push({ text: `behind the fold, turn ${turn}: go on.`, stated: 500 });
}
/** What the scripted model is to do beside its script in this run: a failure, a stall, an answer without usage. */
const controlExtra = { run: out.split("/").at(-1), ...(JSON.parse(arg("control-extra", "{}")) as Record<string, unknown>) };
/** `--stated bytes`: the scripted model states a quarter of the request's bytes for every call, the harness's own included. */
const statedByBytes = arg("stated", "script") === "bytes";
const contextLimit = Number(arg("context-limit", "30000"));
const setControl = (stated: number) =>
    writeFileSync(
        controlFile,
        JSON.stringify(statedByBytes ? controlExtra : { harnessTurnInputTokens: stated, ...controlExtra }),
    );
const note = (line: string) => {
    console.log(`[${harness}-${memoryOn ? "on" : "off"}] ${new Date().toISOString()} ${line}`);
};
const save = (name: string, value: unknown) =>
    writeFileSync(join(out, name), typeof value === "string" ? value : JSON.stringify(value, null, 2));

const sources = detectHarnessRuntimeSources();
if (!sources.ok) throw new Error(sources.reason);
const runtimeDir = mkdtempSync(join(tmpdir(), "h191-rt-"));
const harnessRuntime = writeHarnessRuntime({
    dir: runtimeDir,
    sources: sources.sources,
    piInstall: ensurePiInstall(),
    opencodeBaseUrl: DOOR.closureH1,
    piBaseUrl: DOOR.closureH2,
    anthropicSentinelUrl: DOOR.sentinel,
    credentials: CREDENTIALS,
});
const memory = {
    enabled: memoryOn,
    auto_capture: memoryOn,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
};
/** `--config-extra`: members laid over the daemon's and the plugin's configuration, as a user's file would hold them. */
const configExtra = JSON.parse(arg("config-extra", "{}")) as Record<string, Record<string, unknown>>;
Object.assign(memory, configExtra.memory ?? {});
const { memory: _memoryExtra, ...otherExtra } = configExtra;
const eidnaraConfig = {
    execute_threshold_percentage: 25,
    history_summarizer: { model: MODEL_REF },
    memory,
    ...otherExtra,
};
setControl(3_000);

let sessionId = "";
let workdir = "";
let dataRoot = "";
let reopen: () => Promise<string>;
let prompt: (text: string) => Promise<void>;
let harnessTotals: () => Promise<unknown>;
let close: () => Promise<void>;
let host: HermeticHostStack;
const startHost = (dataDir: string) =>
    HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 300_000,
        harnessRuntime,
        credentialSource: AWS_ENV,
        daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory, ...otherExtra },
    });

if (harness === "pi") {
    const env = createPiIsolatedEnv();
    const dataDir = mkdtempSync(join(tmpdir(), "h191-d-"));
    host = await startHost(dataDir);
    note(`daemon up, data root ${dataDir}`);
    dataRoot = dataDir;
    let rpc: PiRpcClient;
    reopen = async () => {
        await rpc?.shutdown();
        rpc = new PiRpcClient({
            mockProviderURL: DOOR.sentinel,
            env,
            modelContextLimit: contextLimit,
            bedrock: { baseUrl: DOOR.mainH2, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: DOOR.sentinel },
            eidnaraConfig: { host: { connection_file: host.connectionFile }, ...eidnaraConfig },
        });
        await rpc.start();
        const state = await rpc.sendCommand<{ sessionId?: string }>("get_state");
        return String(state.data?.sessionId);
    };
    sessionId = await reopen();
    workdir = env.workdir;
    prompt = async (text) => {
        const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs: 240_000, label: "agent_end" });
        const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 240_000 });
        if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}\n${rpc.getStderr().slice(-2000)}`);
        await end;
    };
    harnessTotals = async () => (await rpc.sendCommand("get_session_stats")).data;
    close = async () => {
        save("harness-stderr.txt", rpc.getStderr());
        await rpc.shutdown();
    };
} else {
    const env = createIsolatedEnv();
    dataRoot = env.dataDir;
    host = await startHost(env.dataDir);
    note(`daemon up, data root ${env.dataDir}`);
    const opencode = await spawnOpencode({
        mockProviderURL: DOOR.sentinel,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: contextLimit,
        bedrock: { baseURL: DOOR.mainH1, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: DOOR.sentinel },
        eidnaraConfig: { ...eidnaraConfig, protected_tags: 1 },
        extraEnv: AWS_ENV,
    });
    const { createOpencodeClient } = await import("../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    // biome-ignore lint/suspicious/noExplicitAny: the SDK's types are not needed for three calls.
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    reopen = async () => String((await client.session.create({ query: { directory: env.workdir } })).data?.id);
    sessionId = await reopen();
    workdir = env.workdir;
    prompt = async (text) => {
        const { error } = await client.session.prompt({
            path: { id: sessionId },
            body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
        });
        if (error) throw new Error(`prompt failed: ${JSON.stringify(error)}\n${opencode.stderr().slice(-2000)}`);
    };
    harnessTotals = async () => {
        const { data } = await client.session.messages({ path: { id: sessionId } });
        // biome-ignore lint/suspicious/noExplicitAny: as above.
        const assistant = (data ?? []).map((m: any) => m.info).filter((info: any) => info?.role === "assistant");
        const sum = (f: (info: any) => number) => assistant.reduce((s: number, info: any) => s + (f(info) || 0), 0);
        return {
            assistantMessages: assistant.length,
            input: sum((i) => i.tokens?.input),
            output: sum((i) => i.tokens?.output),
            reasoning: sum((i) => i.tokens?.reasoning),
            cacheRead: sum((i) => i.tokens?.cache?.read),
            cacheWrite: sum((i) => i.tokens?.cache?.write),
            cost: sum((i) => i.cost),
        };
    };
    close = async () => {
        save("harness-stderr.txt", opencode.stderr());
        await opencode.kill();
    };
}
const identity = { project_root: workdir, harness, session: sessionId } as never;
const ask = (method: string, extra: Record<string, unknown> = {}) =>
    host.contextRequest(identity, { method, session_id: sessionId, ...extra }).catch((error) => ({ h191_error: String(error) }));
const until = async (what: string, probe: () => Promise<boolean>, ms: number): Promise<boolean> => {
    const deadline = Date.now() + ms;
    while (Date.now() < deadline) {
        if (await probe()) return true;
        await Bun.sleep(500);
    }
    note(`NOT REACHED within ${ms} ms: ${what}`);
    return false;
};
note(`session ${sessionId} in ${workdir}`);
const paceMs = Number(arg("pace-ms", "0"));
const turns: Array<{ turn: number; ms: number; stated: number; error?: string }> = [];
try {
    for (const [index, step] of SCRIPT.entries()) {
        setControl(step.stated);
        const started = Date.now();
        let error: string | undefined;
        try {
            await prompt(step.text);
        } catch (caught) {
            error = String(caught).slice(0, 600);
        }
        turns.push({ turn: index + 1, ms: Date.now() - started, stated: step.stated, ...(error ? { error } : {}) });
        note(`turn ${index + 1} ${Date.now() - started} ms${error ? ` ERROR ${error.slice(0, 200)}` : ""}`);
        // `--restart-after-turn N`: the daemon is ended and started again on the same data root behind that turn,
        // as an update or a crash does while a call of its own is in flight.
        if (index + 1 === Number(arg("restart-after-turn", "0"))) {
            const before = Date.now();
            await host.restartHost().catch((error) => note(`restart failed: ${String(error).slice(0, 300)}`));
            note(`daemon restarted in ${Date.now() - before} ms`);
        }
        // A person's turn takes seconds; the pace says how many of them stand between two turns of the script.
        await Bun.sleep(paceMs);
        if (index + 1 === 15)
            await until(
                "a published history segment",
                async () => Number(((await ask("session.status")) as Record<string, unknown>).history_segment_count ?? 0) > 0,
                240_000,
            );
    }
    if (memoryOn)
        await until(
            "the capture queue drained",
            async () => {
                const status = (await ask("memory.capture.status")) as Record<string, unknown>;
                return status.pending === 0 && Number(status.completed ?? 0) > 0;
            },
            240_000,
        );
    // The daemon's background work behind the last turn gets a quiet time before the figures are read.
    await Bun.sleep(Number(arg("quiet-ms", "20000")));
    save("harness-totals.json", await harnessTotals().catch((error) => ({ h191_error: String(error) })));
    save("status.json", await ask("status"));
    save("session-status.json", await ask("session.status"));
    save("capture-status.json", await ask("memory.capture.status"));
    if (process.argv.includes("--second-session")) {
        // A later session of the project that restates nothing: what its first request carries of the first one.
        sessionId = await reopen();
        setControl(500);
        note(`second session ${sessionId}`);
        await prompt("second session, turn 1: what is left to do here?");
        await Bun.sleep(5_000);
        save("harness-totals-second.json", await harnessTotals().catch((error) => ({ h191_error: String(error) })));
    }
} finally {
    save("turns.json", turns);
    save("status-last.json", await ask("status"));
    save("capture-status-last.json", await ask("memory.capture.status"));
    save("backend-counters.json", await host.backendCounters().catch((error) => ({ h191_error: String(error) })));
    save("host.log", host.hostLog());
    save("where.json", { sessionId, workdir, connectionFile: host.connectionFile, logFile: host.logFile() });
    await close().catch(() => undefined);
    // The stores as the run left them, read with sqlite3 afterwards.
    try {
        cpSync(dataRoot, join(out, "data-root"), { recursive: true, filter: (source) => !source.endsWith(".sock") });
    } catch (error) {
        note(`data root not copied: ${String(error).slice(0, 200)}`);
    }
    if (process.argv.includes("--keep-host")) note(`host kept: ${host.connectionFile}`);
    else await host.stop().catch(() => undefined);
    note("done");
}
process.exit(0);
