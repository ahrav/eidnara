// Seat h255: one session of one harness kept open for H255_TURNS typed turns, with Eidnara or without, measured each
// H255_EVERY turns. Bun 1.3.14; run by run.sh with the environment of env.sh. Real Pi (RPC mode) or real `opencode
// serve` with the installed plugins, the daemon that the harness starts from the installed payload, a scripted model.
import { spawnSync } from "node:child_process";
import { appendFileSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type MainRow, startModel } from "./model.ts";
import { daemonPids, filesOf, processOf, quantiles, tablesOf, treePids } from "./probe.ts";
import { makeProject, type Turn, turnOf } from "./turns.ts";

const SRC = process.env.H255_SRC ?? "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { MODEL, MODEL_REF, CREDENTIALS } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { ensurePiInstall, piClosureEntrypoint } = await import(`${E2E}/bedrock-peer/harness-runtime.ts`);
const { spawnOpencode } = await import(`${E2E}/opencode-runner/spawn.ts`);
const { PiRpcClient } = await import(`${E2E}/pi-runner/rpc-client.ts`);
const { dialDaemon } = await import(`${E2E}/rust-runner/dial.ts`);
const { connectionFilePath } = await import(`${SRC}/packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`);
const { createOpencodeClient } = await import(`${SRC}/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js`);

const env = (name: string, fallback?: string): string => {
    const value = process.env[name] ?? fallback;
    if (value === undefined) throw new Error(`${name} is not set`);
    return value;
};
const list = (name: string): number[] => env(name, "").split(",").filter(Boolean).map(Number);
const W = env("H255_ROOT");
const INST = env("H255_INST", "/data/tsw/tmp/h255.7hgr0P/inst");
const HARNESS = env("H255_HARNESS") as "pi" | "oc";
const ON = env("H255_ARM") === "on";
const TURNS = Number(env("H255_TURNS", "2000"));
const EVERY = Number(env("H255_EVERY", "100"));
const WINDOW = Number(env("H255_WINDOW", "200000"));
const THINK = Number(env("H255_THINK_MS", "0"));
const HARNESS_RESTARTS = new Set(list("H255_HARNESS_RESTARTS"));
const DAEMON_RESTARTS = new Set(list("H255_DAEMON_RESTARTS"));
const TURN_MS = 600_000;
const OUT = join(W, "out");
const DATA = join(W, "d");
const PROJECT = join(W, "p");
const LOGS = join(W, "logs");
const pkg = (name: string): string => join(INST, "node_modules/@eidnara", name);
for (const dir of [OUT, DATA, LOGS, PROJECT, join(W, "oc/config"), join(W, "oc/cache")]) mkdirSync(dir, { recursive: true });
const note = (text: string): void => {
    const line = `${new Date().toISOString()} ${text}`;
    console.log(line);
    appendFileSync(join(OUT, "driver.log"), `${line}\n`);
};
const record = (file: string, row: unknown): void => appendFileSync(join(OUT, file), `${JSON.stringify(row)}\n`);
const sizeOf = (path: string): number => (existsSync(path) ? statSync(path).size : 0);

/** What a fresh installation has: the summarizer's model named, and every other key at the schema's default. */
const EIDNARA_CONFIG = {
    protected_tags: 20,
    execute_threshold_percentage: 65,
    history_budget_percentage: 0.15,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { disable: false },
    memory: {
        enabled: true,
        auto_promote: true,
        auto_capture: true,
        auto_search: { enabled: true, score_threshold: 0.6, min_prompt_chars: 20 },
        git_commit_indexing: { enabled: false },
    },
    ...JSON.parse(env("H255_CONFIG_EXTRA", "{}")),
};
const model = await startModel();
model.workdir = PROJECT;
model.summaryMs = Number(env("H255_SUMMARY_MS", "1500"));
model.captureMs = Number(env("H255_CAPTURE_MS", "500"));
const mainRows: MainRow[] = [];
model.onMain = (row) => {
    mainRows.push(row);
    record("requests.jsonl", row);
};
const callSums: Record<string, { calls: number; tokens: number; out: number }> = {};
model.onCall = (row) => {
    const sum = (callSums[String(row.caller)] ??= { calls: 0, tokens: 0, out: 0 });
    sum.calls += 1;
    sum.tokens += Number(row.tokens ?? 0);
    sum.out += Number(row.out_tokens ?? 0);
    record("calls.jsonl", row);
};

// ---- the harness ----------------------------------------------------------------------------------------------------
interface Session {
    id: string;
    file?: string;
    pid: number;
    opened_ms: number;
    prompt(text: string): Promise<{ error?: string; ended?: number }>;
    quit(): Promise<void>;
    tail(): string;
}
if (!existsSync(join(PROJECT, ".git"))) {
    makeProject(PROJECT);
    for (const args of [["init", "-q"], ["add", "-A"], ["-c", "user.name=h255", "-c", "user.email=h255@example.invalid", "commit", "-q", "-m", "The made-up ledger"]])
        spawnSync("git", args, { cwd: PROJECT });
}
const piEnv = {
    baseDir: join(W, "pi"),
    configDir: join(W, "pi/config"),
    dataDir: DATA,
    cacheDir: join(W, "pi/cache"),
    workdir: PROJECT,
    agentDir: join(W, "pi/.pi/agent"),
    pluginDir: pkg("pi"),
};
for (const dir of [piEnv.configDir, piEnv.cacheDir, piEnv.agentDir]) mkdirSync(dir, { recursive: true });
const PLUGIN_LOG = join(LOGS, `plugin-${HARNESS}.log`);
const DAEMON_LOG = join(DATA, ".eidnara-coordination/eidnara.log");
const CONNECTION = connectionFilePath(DATA);
/** Notices that the harness shows a person, by their first words. */
const notices: { turn: number; at: string; text: string }[] = [];
let running = 0;
const noticed = (text: string): void => {
    const row = { turn: running, at: new Date().toISOString(), text: text.slice(0, 700) };
    notices.push(row);
    record("notices.jsonl", row);
};
const piCommand: string = piClosureEntrypoint(ensurePiInstall());
async function openPi(file?: string): Promise<Session> {
    const t0 = performance.now();
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: piEnv,
        command: piCommand,
        modelContextLimit: WINDOW,
        bedrock: { model: MODEL, env: model.env },
        eidnaraConfig: EIDNARA_CONFIG,
        piSettingsExtra: { packages: ON ? [pkg("pi")] : [], compaction: { enabled: true }, retry: { enabled: true } },
        extraEnv: { EIDNARA_LOG_PATH: PLUGIN_LOG },
        ...(file ? { sessionFile: file } : {}),
    });
    await rpc.start();
    rpc.onEvent((event: Record<string, unknown>) => {
        if (event.type === "extension_ui_request" && event.method === "notify") noticed(`pi notify: ${String(event.message)}`);
        if (event.type === "compaction_start" || event.type === "compaction_end" || event.type === "auto_retry_start")
            record("pi-events.jsonl", { turn: running, at: Date.now(), type: event.type, reason: event.reason, aborted: event.aborted, error: event.errorMessage });
    });
    const { data } = await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
    const state = data as { sessionId?: string; sessionFile?: string };
    const opened_ms = Math.round(performance.now() - t0);
    if (!state?.sessionId) throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-2000)}`);
    return {
        id: state.sessionId,
        file: state.sessionFile,
        pid: (rpc as unknown as { process: { child: { pid: number } } }).process.child.pid,
        opened_ms,
        async prompt(text) {
            const end = rpc.waitForEvent(({ type }: { type?: string }) => type === "agent_end", { timeoutMs: TURN_MS, label: "agent_end" });
            const [response, finished] = await Promise.all([rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }), end]);
            if (!response.success) return { error: `Pi took no prompt: ${response.error}` };
            const messages = (finished.messages as { role: string; stopReason?: string; errorMessage?: string }[] | undefined) ?? [];
            const last = messages.filter(({ role }) => role === "assistant").at(-1);
            const ended = performance.now();
            for (;;) {
                const { data: now } = await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
                const { isStreaming, isCompacting } = now as { isStreaming?: boolean; isCompacting?: boolean };
                if (!isStreaming && !isCompacting) break;
                await Bun.sleep(20);
            }
            return last?.stopReason === "error" ? { ended, error: String(last.errorMessage).slice(0, 500) } : { ended };
        },
        quit: () => rpc.shutdown(30_000),
        tail: () => rpc.getStderr().slice(-1500),
    };
}
let ocConfigsWritten = false;
async function openOc(id?: string): Promise<Session> {
    const t0 = performance.now();
    const ocEnv = { configDir: join(W, "oc/config"), dataDir: DATA, cacheDir: join(W, "oc/cache"), workdir: PROJECT };
    const keepsConfigs = ocConfigsWritten;
    ocConfigsWritten = true;
    const opencode = await spawnOpencode({
        mockProviderURL: "",
        existingEnv: ocEnv,
        keepsConfigs,
        provisionHost: false,
        pluginEntry: pkg("opencode"),
        modelContextLimit: WINDOW,
        bedrock: { region: CREDENTIALS.region, model: MODEL },
        eidnaraConfig: EIDNARA_CONFIG,
        openCodeConfigExtra: ON ? {} : { plugin: [], compaction: { auto: true, prune: true } },
        extraEnv: { ...model.env, EIDNARA_LOG_PATH: PLUGIN_LOG, HOME: join(W, "oc"), XDG_STATE_HOME: join(W, "oc/state") },
    });
    const client = createOpencodeClient({ baseUrl: opencode.url });
    const query = { directory: PROJECT };
    const session = id ?? (await client.session.create({ query })).data?.id;
    if (!session) throw new Error(`OpenCode began no session\n${opencode.stderr().slice(-2000)}`);
    // What a screen asks for as it opens a session: the session and its newest hundred messages.
    if (id) {
        await client.session.get({ path: { id }, query });
        await client.session.messages({ path: { id }, query: { ...query, limit: 100 } });
    }
    const opened_ms = Math.round(performance.now() - t0);
    // Notices reach a person as toasts, which the server publishes on its event stream.
    const events = new AbortController();
    void (async () => {
        try {
            const answer = await fetch(`${opencode.url}/event?directory=${encodeURIComponent(PROJECT)}`, { signal: events.signal });
            const reader = (answer.body as ReadableStream<Uint8Array>).getReader();
            const decoder = new TextDecoder();
            let held = "";
            for (;;) {
                const { done, value } = await reader.read();
                if (done) return;
                held += decoder.decode(value, { stream: true });
                const lines = held.split("\n");
                held = lines.pop() ?? "";
                for (const line of lines) {
                    if (line.includes('"tui.toast.show"')) noticed(`oc toast: ${line.slice(5)}`);
                    else if (line.includes('"session.compacted"') || line.includes('"session.error"')) record("oc-events.jsonl", { turn: running, at: Date.now(), line: line.slice(5, 600) });
                }
            }
        } catch {
            // the server ended
        }
    })();
    const tree = treePids(opencode.pid as number);
    return {
        id: session,
        pid: tree[0] as number,
        opened_ms,
        async prompt(text) {
            const { data, error } = await client.session.prompt({
                path: { id: session },
                query,
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) return { error: JSON.stringify(error).slice(0, 500) };
            const failed = (data as { info?: { error?: unknown } } | undefined)?.info?.error;
            return failed ? { error: JSON.stringify(failed).slice(0, 500) } : {};
        },
        async quit() {
            events.abort();
            const end = Date.now() + 5_000;
            const before = sizeOf(PLUGIN_LOG);
            void client.instance.dispose({ query }).catch(() => undefined);
            const disposed = (): boolean => !ON || (existsSync(PLUGIN_LOG) && readFileSync(PLUGIN_LOG).subarray(before).includes("last instance disposed"));
            while (Date.now() < end && !disposed()) await Bun.sleep(50);
            await opencode.kill();
        },
        tail: () => opencode.stderr().slice(-1500),
    };
}
const open = (session?: Session): Promise<Session> => (HARNESS === "pi" ? openPi(session?.file) : openOc(session?.id));

// ---- what is measured -------------------------------------------------------------------------------------------------
/** The rules by number: the mark that holds now, those it replaced, and the turn that stated it. */
const rules = new Map<number, { mark: string; old: string[]; turn: number }>();
function rulesIn(text: string): Record<string, unknown> {
    const cut = (open: RegExp, close: string): string => {
        const at = open.exec(text);
        if (!at) return "";
        const end = text.indexOf(close, at.index);
        return end < 0 ? "" : text.slice(at.index, end);
    };
    const memory = cut(/<project-memory[ >]/, "</project-memory>");
    const history = cut(/<session-history[ >]/, "</session-history>");
    let inMemory = 0;
    let inHistory = 0;
    let anywhere = 0;
    let stale = 0;
    const gone: number[] = [];
    for (const [id, rule] of rules) {
        if (memory.includes(rule.mark)) inMemory += 1;
        if (history.includes(rule.mark)) inHistory += 1;
        if (text.includes(rule.mark)) anywhere += 1;
        else gone.push(id);
        if (!text.includes(rule.mark) && rule.old.some((mark) => text.includes(mark))) stale += 1;
    }
    return { stated: rules.size, in_memory: inMemory, in_history: inHistory, anywhere, stale_alone: stale, gone: gone.length, gone_ids: gone.slice(0, 200) };
}
let logAt = 0;
/** The daemon's own lines since the last look: its passes by stage, and every other line by its first words. */
function daemonLines(): { passes: Record<string, unknown>; said: Record<string, number>; bytes: number } {
    const passes: Record<string, number[]> = {};
    const said: Record<string, number> = {};
    if (!existsSync(DAEMON_LOG)) return { passes: {}, said, bytes: 0 };
    const all = readFileSync(DAEMON_LOG);
    if (all.length < logAt) logAt = 0;
    const text = all.subarray(logAt).toString("utf8");
    logAt = all.length;
    for (const line of text.split("\n")) {
        if (line.includes("eidnara-pass-timing ")) {
            for (const match of line.matchAll(/ ([a-z_0-9]+)=([0-9.]+)/g)) (passes[match[1] as string] ??= []).push(Number(match[2]));
        } else if (line.length > 0) {
            const words = line.replace(/^\S*\d{4}-\d\d-\d\dT\S+\s*/, "").replace(/[0-9a-f]{8,}|\d+/g, "#").slice(0, 90);
            said[words] = (said[words] ?? 0) + 1;
        }
    }
    const kept: Record<string, unknown> = {};
    for (const [stage, values] of Object.entries(passes)) {
        const q = quantiles(values);
        if (q.max > 0) kept[stage] = q;
    }
    return { passes: kept, said, bytes: all.length };
}
const query1 = <T>(path: string, sql: string): T[] => {
    const ran = spawnSync("sqlite3", ["-readonly", "-json", "-cmd", ".timeout 5000", path, sql], { encoding: "utf8", maxBuffer: 1 << 28 });
    if (ran.status !== 0) return [];
    try {
        return ran.stdout.trim() ? (JSON.parse(ran.stdout) as T[]) : [];
    } catch {
        return [];
    }
};
const STORE = join(DATA, "eidnara/context/store.db");
const waiting = (): number =>
    query1<{ n: number }>(STORE, "SELECT count(*) AS n FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL")[0]?.n ?? -1;
let since = { row: 0, turn: 0 };
const turnRows: { turn: number; kind: string; ms: number; settle: number; requests: number; error?: string }[] = [];
let session: Session | undefined;
function snapshot(turn: number, label: string): void {
    const t0 = performance.now();
    const rows = mainRows.slice(since.row);
    const turns = turnRows.slice(since.turn);
    since = { row: mainRows.length, turn: turnRows.length };
    const tree = session ? treePids(session.pid) : [];
    const read = (pid: number): Record<string, unknown> => {
        try {
            return processOf(pid);
        } catch (error) {
            return { pid, error: String(error).slice(0, 100) };
        }
    };
    const daemon = daemonPids(DATA).map(read);
    const harness = tree.map(read);
    const files = filesOf(DATA);
    const text = model.lastText();
    const steps = rows.filter(({ step }) => step > 0).map(({ gap }) => gap);
    const firsts = rows.filter(({ step }) => step === 0).map(({ gap }) => gap);
    const ok = rows.filter(({ status }) => status === 200);
    const row = {
        turn,
        label,
        at: new Date().toISOString(),
        turn_ms: quantiles(turns.map(({ ms }) => ms)),
        settle_ms: quantiles(turns.map(({ settle }) => settle)),
        first_gap_ms: quantiles(firsts),
        step_gap_ms: quantiles(steps),
        requests: rows.length,
        request_bytes: quantiles(rows.map(({ bytes }) => bytes)),
        last: rows.at(-1),
        tokens: ok.reduce((sum, { tokens }) => sum + tokens, 0),
        new_bytes: ok.reduce((sum, { bytes, same }) => sum + bytes - same, 0),
        memory_bytes: quantiles(rows.map(({ memory }) => memory)),
        history_bytes: quantiles(rows.map(({ history }) => history)),
        refused: model.refused,
        errors: turns.filter(({ error }) => error).length,
        calls: structuredClone(callSums),
        rules: rulesIn(text),
        daemon,
        harness,
        files,
        pi_files: HARNESS === "pi" ? filesOf(join(W, "pi/.pi/agent/sessions")) : [],
        plugin_log: sizeOf(PLUGIN_LOG),
        waiting: ON ? waiting() : 0,
        tables: tablesOf(DATA, files, note),
        pages: Object.fromEntries(
            files
                .filter(({ path }) => path.endsWith("store.db") || path.endsWith("kernel.sqlite"))
                .map(({ path }) => [path, Object.fromEntries(query1<{ name: string; bytes: number }>(join(DATA, path), "SELECT name, sum(pgsize) AS bytes FROM dbstat GROUP BY name ORDER BY 2 DESC LIMIT 40").map(({ name, bytes }) => [name, bytes]))]),
        ),
        log: daemonLines(),
        notices: notices.length,
        measure_ms: 0,
    };
    row.measure_ms = Math.round(performance.now() - t0);
    record("snaps.jsonl", row);
    writeFileSync(join(OUT, `last-request-${turn}.json`), JSON.stringify(model.lastBody() ?? {}));
    const rss = (list_: Record<string, unknown>[]): number => Math.round(list_.reduce((sum, p) => sum + Number(p.rss_kb ?? 0), 0) / 1024);
    note(
        `turn ${turn} (${label}): turn ${row.turn_ms.median}/${row.turn_ms.max} ms, first gap ${row.first_gap_ms.median}, step gap ${row.step_gap_ms.median}, request ${rows.at(-1)?.bytes} B, block ${rows.at(-1)?.memory} B, history ${rows.at(-1)?.history} B, daemon ${rss(daemon)} MB, harness ${rss(harness)} MB, waiting ${row.waiting}, refused ${row.refused}, errors ${row.errors}, rules ${JSON.stringify({ ...row.rules, gone_ids: undefined })}, measured in ${row.measure_ms} ms`,
    );
}

// ---- the session ------------------------------------------------------------------------------------------------------
const cli = (...args: string[]): { status: number | null; said: string; ms: number } => {
    const t = performance.now();
    const ran = spawnSync("node", [join(pkg("cli"), "dist/index.js"), ...args], {
        encoding: "utf8",
        timeout: 300_000,
        env: {
            PATH: process.env.PATH ?? "",
            HOME: HARNESS === "pi" ? piEnv.baseDir : join(W, "oc"),
            TMPDIR: process.env.TMPDIR ?? "/tmp",
            XDG_DATA_HOME: DATA,
            XDG_CONFIG_HOME: HARNESS === "pi" ? piEnv.configDir : join(W, "oc/config"),
            ...model.env,
        },
    });
    return { status: ran.status, said: `${ran.stdout}${ran.stderr}`.trim().slice(0, 1500), ms: Math.round(performance.now() - t) };
};
async function serving(limitMs: number): Promise<number> {
    const t = performance.now();
    const identity = { project_root: PROJECT, harness: HARNESS === "pi" ? "pi" : "opencode", session: "h255-probe" };
    while (performance.now() - t < limitMs) {
        try {
            const client = await dialDaemon({ connectionFile: CONNECTION, identity, targetKind: "tool_provider" });
            try {
                const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
                await client.request(route, { method: "session.status", session_id: identity.session });
                await client.closeRoute(route).catch(() => undefined);
                return Math.round(performance.now() - t);
            } finally {
                await client.closeAsync().catch(() => undefined);
            }
        } catch {
            await Bun.sleep(100);
        }
    }
    return -1;
}
async function statusOf(id: string): Promise<unknown> {
    const identity = { project_root: PROJECT, harness: HARNESS === "pi" ? "pi" : "opencode", session: id };
    const client = await dialDaemon({ connectionFile: CONNECTION, identity, targetKind: "tool_provider" });
    try {
        const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
        const answer = await client.request(route, { method: "session.status", session_id: id });
        await client.closeRoute(route).catch(() => undefined);
        return answer;
    } finally {
        await client.closeAsync().catch(() => undefined);
    }
}
async function take(current: Session, turn: Turn): Promise<void> {
    running = turn.n;
    model.begin(turn.n, turn.steps, WINDOW);
    const before = mainRows.length;
    const at = Date.now();
    const t = performance.now();
    const { error, ended = performance.now() } = await current.prompt(turn.typed);
    const ms = Math.round((ended - t) * 10) / 10;
    const settle = Math.round((performance.now() - ended) * 10) / 10;
    if (turn.rule) {
        const { id, mark, corrects } = turn.rule;
        const known = rules.get(id);
        rules.set(id, { mark, old: [...(known?.old ?? []), ...(corrects ? [corrects] : [])], turn: turn.n });
    }
    const row = { turn: turn.n, kind: turn.kind, at, ms, settle, requests: mainRows.length - before, answered: model.answered(), steps: turn.steps.length, ...(error ? { error } : {}) };
    turnRows.push(row);
    record("turns.jsonl", row);
    if (error) note(`turn ${turn.n} (${turn.kind}) ended in an error behind ${model.answered()} of ${turn.steps.length} steps: ${error.slice(0, 300)}`);
    if (THINK > 0) await Bun.sleep(THINK);
}
const plain = (n: number, text: string): Turn => ({ n, kind: "probe", typed: text, steps: [{ text: "Good." }] });
async function reopen(turn: number, label: string): Promise<void> {
    const t0 = performance.now();
    await session?.quit();
    const quit = Math.round(performance.now() - t0);
    const old = session;
    session = await open(old);
    const same = session.id === old?.id;
    const t1 = performance.now();
    await take(session, plain(turn, `[T${turn}] The session was opened again. Go on.`));
    record("opens.jsonl", { turn, label, quit_ms: quit, opened_ms: session.opened_ms, first_turn_ms: Math.round(performance.now() - t1), same, session_bytes: HARNESS === "pi" ? sizeOf(session.file ?? "") : sizeOf(join(DATA, "opencode/opencode.db")) });
    note(`the harness was closed (${quit} ms) and opened again at turn ${turn} (${label}): ${session.opened_ms} ms, its first turn ${Math.round(performance.now() - t1)} ms, the same session: ${same}`);
}
try {
    note(`root ${W}; ${HARNESS} ${ON ? "with" : "without"} Eidnara; ${TURNS} turns, measured each ${EVERY}; window ${WINDOW}; summary ${model.summaryMs} ms, capture ${model.captureMs} ms; install ${INST}`);
    session = await open();
    note(`session ${session.id} opened in ${session.opened_ms} ms ${session.file ?? ""}`);
    await take(session, plain(0, "[T00000] Good morning. We keep the harbour ledger today."));
    if (ON) {
        const up = await serving(300_000);
        note(`the daemon serves ${up} ms behind the first turn`);
        if (up < 0) throw new Error("no daemon serves");
        logAt = sizeOf(DAEMON_LOG);
    }
    snapshot(0, "behind the first turn");
    for (let n = 1; n <= TURNS; n += 1) {
        await take(session, turnOf(n));
        if (n % EVERY === 0) snapshot(n, "");
        if (HARNESS_RESTARTS.has(n)) await reopen(n, "harness");
        if (ON && DAEMON_RESTARTS.has(n)) {
            const said = cli("daemon", "restart");
            note(`daemon restart at turn ${n}: exit ${said.status} in ${said.ms} ms: ${said.said.slice(0, 400)}`);
            record("opens.jsonl", { turn: n, label: "daemon restart", ...said, serving_ms: await serving(120_000) });
            // The daemon takes a lost summary run up again a minute behind its loss: a person's pause covers that minute.
            await Bun.sleep(Number(env("H255_PAUSE_MS", "65000")));
        }
    }
    // What waits for capture is read by an open session: a short wait lets the last submits land.
    for (let i = 0; ON && i < 60 && waiting() > 0; i += 1) await Bun.sleep(500);
    if (ON) writeFileSync(join(OUT, "status.json"), JSON.stringify(await statusOf(session.id).catch((error) => ({ error: String(error) })), null, 1));
    await reopen(TURNS, "at the end");
    snapshot(TURNS + 1, "behind the last opening");
    await session.quit();
    session = await open();
    await take(session, plain(TURNS + 1, `[T${TURNS + 1}] Good morning. What are the rules for the sheets?`));
    snapshot(TURNS + 2, "a new session of the project");
    await session.quit();
    session = undefined;
    record("done.jsonl", { at: new Date().toISOString(), rules: [...rules.entries()], unknown: model.unknown.slice(0, 20), missing: turnRows.filter(({ error }) => error).length });
} catch (error) {
    note(`the run ended early: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    if (session) note(session.tail());
    process.exitCode = 1;
} finally {
    await session?.quit().catch(() => undefined);
    if (ON) {
        for (const name of ["eidnara.log", "eidnara.log.1"]) {
            const from = join(DATA, ".eidnara-coordination", name);
            if (existsSync(from)) copyFileSync(from, join(OUT, name));
        }
        if (process.env.H255_KEEP_DAEMON !== "1") {
            const stopped = cli("daemon", "stop");
            note(`daemon stop: exit ${stopped.status} in ${stopped.ms} ms: ${stopped.said.slice(0, 200)}`);
        }
    }
    await model.stop();
    note("driver done");
}
process.exit(process.exitCode ?? 0);
