// Seat h255: bun trace.ts ROOT [TURNS]: opens the long Pi session of a finished root once more, types TURNS short turns
// one second apart, and has strace write the daemon's file calls of those turns to ROOT/prof/strace.txt. With H255_NO_STRACE
// nothing is attached, and with H255_NO_INJECT the session is opened with memory.auto_inject.enabled false.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readdirSync, readlinkSync, statSync } from "node:fs";
import { join } from "node:path";
import { startModel } from "./model.ts";

const SRC = process.env.H255_SRC ?? "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { MODEL, MODEL_REF } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { ensurePiInstall, piClosureEntrypoint } = await import(`${E2E}/bedrock-peer/harness-runtime.ts`);
const { PiRpcClient } = await import(`${E2E}/pi-runner/rpc-client.ts`);

const W = process.argv[2] as string;
const TURNS = Number(process.argv[3] ?? "10");
const INST = process.env.H255_INST ?? "/data/tsw/tmp/h255.7hgr0P/inst";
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
const piEnv = { baseDir: join(W, "pi"), configDir: join(W, "pi/config"), dataDir: DATA, cacheDir: join(W, "pi/cache"), workdir: PROJECT, agentDir: join(W, "pi/.pi/agent"), pluginDir: pkg("pi") };
const config = {
    protected_tags: 20,
    execute_threshold_percentage: 65,
    history_budget_percentage: 0.15,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { disable: false },
    memory: { enabled: true, auto_promote: true, auto_capture: true, auto_search: { enabled: true, score_threshold: 0.6, min_prompt_chars: 20 }, git_commit_indexing: { enabled: false }, ...(process.env.H255_NO_INJECT ? { auto_inject: { enabled: false } } : {}) },
};
const rpc = new PiRpcClient({
    mockProviderURL: "",
    env: piEnv,
    command: piClosureEntrypoint(ensurePiInstall()),
    modelContextLimit: 200_000,
    bedrock: { model: MODEL, env: model.env },
    eidnaraConfig: config,
    piSettingsExtra: { packages: [pkg("pi")], compaction: { enabled: true }, retry: { enabled: true } },
    extraEnv: { EIDNARA_LOG_PATH: join(W, "logs/plugin-trace.log") },
    sessionFile: file,
});
await rpc.start();
await rpc.sendCommand("get_state", {}, { timeoutMs: 120_000 });
async function turn(label: string): Promise<void> {
    model.begin(9000, [{ text: "Good." }], 200_000);
    const end = rpc.waitForEvent(({ type }: { type?: string }) => type === "agent_end", { timeoutMs: 300_000, label: "agent_end" });
    await Promise.all([rpc.sendCommand("prompt", { message: `[${label}] Go on with the next small step.` }, { timeoutMs: 300_000 }), end]);
}
await turn("warm 1");
await turn("warm 2");
await Bun.sleep(3_000);
// The daemon of this root: the process whose program is the host's and whose data root is this one.
let daemon = 0;
for (const name of readdirSync("/proc")) {
    if (!/^[0-9]+$/.test(name)) continue;
    try {
        const exe = readlinkSync(`/proc/${name}/exe`);
        if (exe.startsWith(`${DATA}/`) && exe.endsWith("/eidnara-host")) daemon = Number(name);
    } catch {
        // A process that ended, or another login's.
    }
}
if (!daemon) throw new Error("no daemon of this root");
const out = join(PROF, "strace.txt");
const calls = "pread64,pwrite64,preadv,pwritev,read,write,fsync,fdatasync,openat,close,unlink,unlinkat,rename,renameat2,ftruncate,fallocate,newfstatat,statx,getdents64,lseek,fcntl,mmap,munmap,madvise";
// H255_NO_STRACE: the same turns with nothing attached, for the daemon's own timing lines.
const tracer = process.env.H255_NO_STRACE ? spawn("sleep", ["100000"], { stdio: "ignore" }) : spawn("strace", ["-f", "-tt", "-T", "-y", "-s", "60", "-e", `trace=${calls}`, "-p", String(daemon), "-o", out], { stdio: "ignore" });
await Bun.sleep(1_500);
console.log(`daemon ${daemon}, traced into ${out}`);
for (let i = 1; i <= TURNS; i += 1) {
    await turn(`traced ${i}`);
    await Bun.sleep(1_000);
}
await Bun.sleep(2_000);
tracer.kill("SIGINT");
await new Promise<void>((resolve) => tracer.once("exit", () => resolve()));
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
const ran = spawnSync("node", [join(pkg("cli"), "dist/index.js"), "daemon", "stop"], { encoding: "utf8", timeout: 120_000, env: { PATH: process.env.PATH ?? "", HOME: piEnv.baseDir, TMPDIR: process.env.TMPDIR ?? "/tmp", XDG_DATA_HOME: DATA, XDG_CONFIG_HOME: piEnv.configDir, ...model.env } });
console.log(`daemon stop: ${ran.status} ${String(ran.stdout).slice(0, 60)}`);
await model.stop();
process.exit(0);
