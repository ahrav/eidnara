// Seat h255: bun reopen.ts ROOT: opens the long Pi session of a finished root once more, twice, and says where the first
// turn behind the second opening spends its time (a CPU profile of the Pi process, by function).
import { spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { startModel } from "./model.ts";

const SRC = process.env.H255_SRC ?? "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { MODEL, MODEL_REF } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { ensurePiInstall, piClosureEntrypoint } = await import(`${E2E}/bedrock-peer/harness-runtime.ts`);
const { PiRpcClient } = await import(`${E2E}/pi-runner/rpc-client.ts`);
const { dialDaemon } = await import(`${E2E}/rust-runner/dial.ts`);
const { connectionFilePath } = await import(`${SRC}/packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`);

const W = process.argv[2] as string;
const INST = process.env.H255_INST ?? "/data/tsw/tmp/h255.7hgr0P/inst";
const ON = process.env.H255_ARM !== "off";
const pkg = (name: string): string => join(INST, "node_modules/@eidnara", name);
const DATA = join(W, "d");
const PROJECT = join(W, "p");
const PROF = join(W, "prof");
mkdirSync(PROF, { recursive: true });
const sessions = join(W, "pi/.pi/agent/sessions");
const files = readdirSync(sessions).flatMap((dir) => readdirSync(join(sessions, dir)).map((name) => join(sessions, dir, name)));
const file = files.sort((a, b) => statSync(b).size - statSync(a).size)[0] as string;
const model = await startModel();
model.workdir = PROJECT;
let answered = 0;
model.onMain = () => {
    answered = Date.now();
};
const piEnv = { baseDir: join(W, "pi"), configDir: join(W, "pi/config"), dataDir: DATA, cacheDir: join(W, "pi/cache"), workdir: PROJECT, agentDir: join(W, "pi/.pi/agent"), pluginDir: pkg("pi") };
const config = {
    protected_tags: 20,
    execute_threshold_percentage: 65,
    history_budget_percentage: 0.15,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { disable: false },
    memory: { enabled: true, auto_promote: true, auto_capture: true, auto_search: { enabled: true, score_threshold: 0.6, min_prompt_chars: 20 }, git_commit_indexing: { enabled: false } },
};
async function once(label: string, profile: boolean): Promise<{ spawned: number; row: Record<string, unknown> }> {
    const spawned = Date.now();
    const t0 = performance.now();
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: piEnv,
        command: piClosureEntrypoint(ensurePiInstall()),
        modelContextLimit: 200_000,
        bedrock: { model: MODEL, env: model.env },
        eidnaraConfig: config,
        piSettingsExtra: { packages: ON ? [pkg("pi")] : [], compaction: { enabled: true }, retry: { enabled: true } },
        extraEnv: { EIDNARA_LOG_PATH: join(W, "logs/plugin-reopen.log"), ...(process.env.H255_COUNT ? { H255_COUNT: process.env.H255_COUNT } : {}), ...(profile ? { NODE_OPTIONS: `--cpu-prof --cpu-prof-dir=${PROF} --cpu-prof-interval=200` } : {}) },
        sessionFile: file,
    });
    await rpc.start();
    await rpc.sendCommand("get_state", {}, { timeoutMs: 120_000 });
    const opened = performance.now() - t0;
    model.begin(9000, [{ text: "Good." }], 200_000);
    const end = rpc.waitForEvent(({ type }: { type?: string }) => type === "agent_end", { timeoutMs: 300_000, label: "agent_end" });
    const typed = Date.now();
    await Promise.all([rpc.sendCommand("prompt", { message: `[${label}] The session was opened again. Go on.` }, { timeoutMs: 300_000 }), end]);
    const ended = Date.now();
    const child = (rpc as unknown as { process: { child: import("node:child_process").ChildProcess } }).process.child;
    child.stdin?.end();
    await new Promise<void>((resolve) => {
        const timer = setTimeout(resolve, 8_000);
        child.once("exit", () => {
            clearTimeout(timer);
            resolve();
        });
    });
    await rpc.shutdown(5_000).catch(() => undefined);
    return { spawned, row: { label, opened_ms: Math.round(opened), to_request_ms: answered - typed, behind_answer_ms: ended - answered, window: [answered - spawned, ended - spawned] } };
}
const first = await once("first", false);
console.log(JSON.stringify(first.row));
if (ON) {
    const identity = { project_root: PROJECT, harness: "pi", session: "h255-probe" };
    for (let i = 0; i < 300; i += 1) {
        try {
            const client = await dialDaemon({ connectionFile: connectionFilePath(DATA), identity, targetKind: "tool_provider" });
            await client.closeAsync().catch(() => undefined);
            break;
        } catch {
            await Bun.sleep(100);
        }
    }
}
const plain = await once("second", false);
console.log(JSON.stringify(plain.row));
const profiled = await once("profiled", true);
console.log(JSON.stringify(profiled.row));
const profiles = readdirSync(PROF).filter((name) => name.endsWith(".cpuprofile")).map((name) => join(PROF, name)).sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs);
if (profiles[0]) {
    const profile = JSON.parse(readFileSync(profiles[0], "utf8")) as { nodes: { id: number; callFrame: { functionName: string; url: string; lineNumber: number } }[]; samples: number[]; timeDeltas: number[]; startTime: number };
    const [from, to] = (profiled.row.window as [number, number]).map((ms) => ms * 1000) as [number, number];
    const byId = new Map(profile.nodes.map((node) => [node.id, node.callFrame]));
    const self = new Map<string, number>();
    const byFile = new Map<string, number>();
    let at = 0;
    let inside = 0;
    profile.samples.forEach((id, i) => {
        at += profile.timeDeltas[i] ?? 0;
        if (at < from - 100_000 || at > to + 100_000) return;
        const frame = byId.get(id);
        if (!frame) return;
        const delta = profile.timeDeltas[i] ?? 0;
        inside += delta;
        const where = frame.url.replace(/^.*node_modules\//, "").replace(/^file:\/\//, "");
        const key = `${frame.functionName || "(anonymous)"} ${where}:${frame.lineNumber}`;
        self.set(key, (self.get(key) ?? 0) + delta);
        byFile.set(where || "(native)", (byFile.get(where || "(native)") ?? 0) + delta);
    });
    const top = (map: Map<string, number>, n: number): string[] => [...map.entries()].sort((a, b) => b[1] - a[1]).slice(0, n).map(([key, us]) => `${(us / 1000).toFixed(0)} ms  ${key.slice(0, 150)}`);
    console.log(`profile ${profiles[0]}: ${(inside / 1000).toFixed(0)} ms sampled between the answer and the turn's end`);
    console.log("by file:\n" + top(byFile, 8).join("\n"));
    console.log("by function:\n" + top(self, 22).join("\n"));
}
if (ON) {
    const ran = spawnSync("node", [join(pkg("cli"), "dist/index.js"), "daemon", "stop"], { encoding: "utf8", timeout: 120_000, env: { PATH: process.env.PATH ?? "", HOME: piEnv.baseDir, TMPDIR: process.env.TMPDIR ?? "/tmp", XDG_DATA_HOME: DATA, XDG_CONFIG_HOME: piEnv.configDir, ...model.env } });
    console.log(`daemon stop: ${ran.status} ${String(ran.stdout).slice(0, 60)}`);
}
await model.stop();
process.exit(0);
