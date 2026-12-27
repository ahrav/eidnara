/**
 * One cell of the seat h167's table: a harness (Pi or OpenCode) on an install of the built packages, whose daemon
 * the plugin starts itself and which this script holds back by stopping and continuing the processes that the
 * start made. Three rules are typed in a first session, which is closed; a second and a third session of the
 * same project follow. The cell prints one JSON object: the rows the rules made in the capture queue, what the
 * later sessions' requests held of them, what each surface said, and the close's seconds.
 *
 * Run from `packages/e2e-tests`: bun scripts/late-daemon.ts --harness pi --install DIR --up 30 --out FILE
 * A measurement of the seat; it belongs to no gate.
 */
import { Database } from "bun:sqlite";
import { spawn, spawnSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    rmSync,
    statSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { ensurePiInstall, piClosureEntrypoint } from "../src/bedrock-peer/harness-runtime";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    userEidnaraConfigPath,
} from "../src/opencode-runner/spawn";
import { PiRpcProcess } from "../src/pi-runner/rpc-client";
import {
    childEnv,
    createPiIsolatedEnv,
    type PiIsolatedEnv,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { PayloadHost } from "../src/rust-runner/payload-host";
import { git } from "../src/source-corpus/materialize";

const args = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2)
    args.set((process.argv[i] as string).replace(/^--/, ""), process.argv[i + 1] as string);
const need = (name: string): string => {
    const value = args.get(name);
    if (value === undefined) throw new Error(`--${name} is missing`);
    return value;
};
const HARNESS = need("harness") as "pi" | "opencode";
const INSTALL = need("install");
/** Seconds behind the first rule from which the daemon may run, or `never` for the whole first session. */
const UP = need("up");
const OUT = need("out");
const PAYLOAD = need("payload");
/** The log of the cell's own proxy, which answers the provider's address: one JSON line a request. */
const PROXY_LOG = need("proxy-log");
/** Seconds behind the first rule at which the first session is closed. */
const CLOSE_AT = Number(args.get("close-at") ?? "95");
/** Seconds behind the first rule at which the second session opens. */
const SECOND_AT = Number(args.get("second-at") ?? "330");
/**
 * What the cell varies beside the table. `capture-off`: the first session runs with `memory.auto_capture` false.
 * `other-project`: the second session is one of another project. `deleted`: the first session is deleted ahead of
 * the second. `many`: the first session types `--count` messages, the three rules first. `erase`: the memory of
 * the first rule is erased with `eidnara-host workspace erase-record` in the second session, behind its first request.
 * `clone` (Pi): the first session is cloned behind its third rule, so that two session files hold the rules.
 * `other-key` (Pi): a session of another project starts the daemon under the fixture key, nothing is held back, and
 * the first session then runs under another key, so that the daemon keeps none of its messages.
 */
const VARIANT = args.get("variant") ?? "plain";
const COUNT = Number(args.get("count") ?? "3");
/** The key that the first session runs under (Pi); the later sessions run under the fixture key. */
const FIRST_KEY = args.get("first-key");
/**
 * The signal that ends a harness at a close. `dispose` (OpenCode) first retires the instance as a quit of OpenCode's
 * terminal does, through the server's own `/instance/dispose`, for five seconds at most, and then sends SIGTERM.
 */
const CLOSE_SIGNAL = args.get("close-signal") ?? "SIGTERM";

const RULES = [
    "Rule h167 one: name every scratch file with the prefix qx41.",
    "Rule h167 two: run the linter named vz88 before each commit.",
    "Rule h167 three: keep the changelog in the file kd27.md.",
];
const NEUTRAL = "What is next on the list?";
const MODEL = "anthropic/claude-haiku-4-5";

const t0 = { at: 0 };
const since = (): number => Math.round((Date.now() - t0.at) / 100) / 10;
const notes: string[] = [];
const note = (text: string): void => {
    notes.push(`${t0.at ? since() : "-"}s ${text}`);
    console.error(`[cell ${HARNESS} up=${UP} ${VARIANT}] ${t0.at ? since() : "-"}s ${text}`);
};

interface ProxyLine {
    kind: string;
    capture?: boolean;
    title?: boolean;
    capture_rules?: number[];
    rules_in_block?: number;
    /** How often each rule stands in the block: 1 where memory holds it once. */
    rule_lines?: number[];
    has_block?: boolean;
    last_user?: string;
}

/** The lines that the cell's proxy wrote behind byte `from` of its log. */
function proxyLines(from: number): ProxyLine[] {
    if (!existsSync(PROXY_LOG)) return [];
    return readFileSync(PROXY_LOG)
        .subarray(from)
        .toString("utf8")
        .split("\n")
        .flatMap((line) => {
            try {
                return [JSON.parse(line) as ProxyLine];
            } catch {
                // An empty line, or one that the proxy is still writing.
                return [];
            }
        });
}

/**
 * The processes of the host that belong to this cell: each runs a file under `dataDir`, a start's launcher its
 * copy under `host-bootstrap` and the daemon the payload's copy of its generation.
 */
function hostProcesses(dataDir: string): Array<{ pid: number; command: string }> {
    const found: Array<{ pid: number; command: string }> = [];
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            const exe = readlinkSync(`/proc/${name}/exe`);
            if (!exe.startsWith(`${dataDir}/`)) continue;
            const command = readFileSync(`/proc/${name}/cmdline`, "utf8")
                .split("\0")
                .join(" ")
                .trim();
            found.push({ pid: Number(name), command: command.split(" ").slice(0, 2).join(" ") });
        } catch {
            // The process ended between the listing and the read, or is another user's.
        }
    }
    return found;
}

/**
 * Holds the daemon back: until `release` is called, each process of `eidnara-host` on `dataDir` is stopped as
 * it shows, the launcher of a start and the daemon alike, so that neither runs nor times the other out.
 */
function holdBack(dataDir: string): { release(kill: boolean): void; seen(): string[] } {
    const stopped = new Map<number, string>();
    let held = true;
    const timer = setInterval(() => {
        if (!held) return;
        for (const { pid, command } of hostProcesses(dataDir)) {
            if (stopped.has(pid)) continue;
            try {
                process.kill(pid, "SIGSTOP");
                stopped.set(pid, command);
                note(`stopped ${pid}: ${command.slice(0, 160)}`);
            } catch {
                // Gone already.
            }
        }
    }, 20);
    return {
        release(kill: boolean) {
            held = false;
            clearInterval(timer);
            for (const pid of stopped.keys()) {
                try {
                    process.kill(pid, kill ? "SIGKILL" : "SIGCONT");
                } catch {
                    // Gone already.
                }
            }
            note(`${kill ? "killed" : "continued"} ${stopped.size} held process(es)`);
        },
        seen: () => [...stopped.values()],
    };
}

interface QueueRow {
    project: string;
    session_id: string;
    message_id: string;
    /** The rule whose text the row still holds, 0 for none: a row that was read keeps no text. */
    rule: number;
    open: number;
    committed: number;
    abandoned: number;
}

/** The rows of the user's messages in the daemon's capture queue, in the queue's order. */
function queueRows(dataDir: string): QueueRow[] | string {
    const found = spawnSync("find", [dataDir, "-name", "store.db", "-path", "*context*"], {
        encoding: "utf8",
    }).stdout.trim();
    const file = found.split("\n")[0];
    if (!file) return "no store.db under the data root";
    try {
        const db = new Database(file, { readonly: true });
        try {
            return db
                .query<
                    {
                        text: string | null;
                        project: string;
                        session_id: string;
                        message_id: string;
                        commit_seq: number | null;
                        abandoned_at_ms: number | null;
                    },
                    []
                >(
                    "SELECT text, project, session_id, message_id, commit_seq, abandoned_at_ms FROM memory_capture_jobs WHERE role = 'user' ORDER BY rowid",
                )
                .all()
                .map((row) => ({
                    project: row.project,
                    session_id: row.session_id,
                    message_id: row.message_id,
                    rule: RULES.findIndex((text) => (row.text ?? "").includes(text)) + 1,
                    open: row.commit_seq === null && row.abandoned_at_ms === null ? 1 : 0,
                    committed: row.commit_seq === null ? 0 : 1,
                    abandoned: row.abandoned_at_ms === null ? 0 : 1,
                }));
        } finally {
            db.close();
        }
    } catch (error) {
        return `store.db not read: ${error}`;
    }
}

interface Session {
    say(text: string): Promise<void>;
    /** Closes the session as its harness is ended (SIGTERM), and returns the seconds until its process was gone. */
    close(): Promise<number>;
    /** What the provider got from this session, by the proxy's log. */
    lines(): ProxyLine[];
    /** What the surface showed or logged of capture and of the daemon. */
    said(): string[];
    id(): Promise<string>;
    /** Deletes the session `id` as the person does in this harness, where a running harness is needed for it. */
    remove?(id: string): Promise<void>;
    /** Makes a copy of the session under a new id, as Pi's clone does, and goes on in the copy. */
    clone?(): Promise<void>;
}

const config = (extra: Record<string, unknown> = {}): Record<string, unknown> => ({
    history_summarizer: { model: MODEL },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
        ...extra,
    },
});

const SAID = /capture|memory|daemon|start|eidnara/i;
const logLines = (file: string, from: number): string[] =>
    existsSync(file)
        ? readFileSync(file, "utf8")
              .slice(from)
              .split("\n")
              .filter((line) => SAID.test(line))
              .map((line) => line.slice(0, 300))
        : [];
const sizeOf = (file: string): number => (existsSync(file) ? statSync(file).size : 0);

/**
 * The harness writes the user's file anew at each start. A person's file stands as it was, so where the start wrote
 * what stood there before, the file gets its earlier time back.
 */
function standingFile(env: { configDir: string }): () => void {
    const file = userEidnaraConfigPath(env as IsolatedEnv);
    if (!existsSync(file)) return () => undefined;
    const before = readFileSync(file, "utf8");
    const { atime, mtime } = statSync(file);
    return () => {
        if (existsSync(file) && readFileSync(file, "utf8") === before)
            utimesSync(file, atime, mtime);
    };
}

async function gone(pid: number, withinMs: number): Promise<boolean> {
    const until = Date.now() + withinMs;
    for (;;) {
        try {
            process.kill(pid, 0);
        } catch {
            return true;
        }
        if (Date.now() >= until) return false;
        await Bun.sleep(20);
    }
}

async function openPi(
    own: PiIsolatedEnv,
    root: IsolatedEnv,
    command: string,
    memory: Record<string, unknown>,
    key: string,
): Promise<Session> {
    const logFile = join(own.baseDir, "eidnara.log");
    const from = sizeOf(logFile);
    const proxyFrom = sizeOf(PROXY_LOG);
    const env = {
        ...own,
        dataDir: root.dataDir,
        workdir: root.workdir,
        pluginDir: join(INSTALL, "@eidnara/pi"),
    };
    const stands = standingFile(env);
    writeConfigs(env, {
        mockProviderURL: "http://127.0.0.1:9",
        eidnaraConfig: config(memory),
        command,
    });
    stands();
    // The provider is called at its own address, where the cell's proxy answers; the key comes by the command line.
    writeFileSync(join(env.agentDir, "models.json"), JSON.stringify({ providers: {} }, null, 2));
    const child = spawn(
        "node",
        [
            command,
            "--mode",
            "rpc",
            "--no-skills",
            "--no-prompt-templates",
            "--no-themes",
            "--model",
            MODEL,
            "--api-key",
            key,
        ],
        {
            cwd: env.workdir,
            env: childEnv(env, { command, anthropicKey: key }),
            stdio: ["pipe", "pipe", "pipe"],
        },
    );
    const rpc = new PiRpcProcess(child);
    const shown: string[] = [];
    rpc.onEvent((event) => {
        if (event.type !== "extension_ui_request") return;
        const line = JSON.stringify(event);
        if (SAID.test(line)) shown.push(`ui ${since()}s ${line.slice(0, 300)}`);
    });
    const state = async (): Promise<{ sessionId?: unknown }> => {
        const response = await rpc.sendCommand<{ sessionId?: unknown }>("get_state");
        if (!response.success) throw new Error(response.error ?? "get_state failed");
        return response.data as { sessionId?: unknown };
    };
    await state();
    return {
        say: async (text) => {
            const ended = rpc.waitForEvent((event) => event.type === "agent_end", {
                timeoutMs: 280_000,
                label: "agent_end",
            });
            ended.catch(() => undefined);
            const response = await rpc.sendCommand(
                "prompt",
                { message: text },
                { timeoutMs: 280_000 },
            );
            if (!response.success) throw new Error(response.error ?? "prompt refused");
            await ended;
        },
        close: async () => {
            const began = Date.now();
            child.kill("SIGTERM");
            const ended = await gone(child.pid as number, 120_000);
            const seconds = (Date.now() - began) / 1000;
            if (!ended) {
                note("Pi was not gone 120 s behind SIGTERM");
                child.kill("SIGKILL");
            }
            return seconds;
        },
        lines: () => proxyLines(proxyFrom),
        said: () => [...shown, ...logLines(logFile, from)],
        id: async () => String((await state()).sessionId),
        clone: async () => {
            const response = await rpc.sendCommand("clone");
            note(`clone: ${JSON.stringify(response).slice(0, 160)}`);
        },
    };
}

async function openOpenCode(
    root: IsolatedEnv,
    host: PayloadHost,
    memory: Record<string, unknown>,
): Promise<Session> {
    const proxyFrom = sizeOf(PROXY_LOG);
    const stands = standingFile(root);
    const h = await RustTestHarness.createWithHost(
        {
            env: root,
            installedPluginEntry: join(INSTALL, "@eidnara/opencode"),
            eidnaraConfig: config(memory),
        },
        async () => ({
            connectionFile: host.connectionFile,
            hostLog: () => host.hostLog(),
            stop: async () => undefined,
        }),
    );
    // SAFETY: the harness keeps its server, its client and its log's path private; the cell ends the server itself to time
    // the close, and prompts the built-in provider, which is called at its own address, where the cell's proxy answers.
    const inner = h as unknown as {
        opencodeInstance: { port: number; url: string };
        logPath: string;
        clientInstance: {
            session: {
                prompt(options: unknown): Promise<{ error?: unknown } | null>;
                delete(options: unknown): Promise<{ error?: unknown } | null>;
            };
        };
    };
    stands();
    const from = sizeOf(inner.logPath);
    const session = await h.createSession();
    const port = inner.opencodeInstance.port;
    const serve = (): number | undefined => {
        for (const name of readdirSync("/proc")) {
            if (!/^\d+$/.test(name)) continue;
            try {
                const command = readFileSync(`/proc/${name}/cmdline`, "utf8").split("\0").join(" ");
                if (command.includes(`serve --port ${port} `)) return Number(name);
            } catch {
                // Ended meanwhile.
            }
        }
        return undefined;
    };
    const [providerID, modelID] = MODEL.split("/") as [string, string];
    return {
        say: async (text) => {
            const result = await Promise.race([
                inner.clientInstance.session.prompt({
                    path: { id: session },
                    body: { model: { providerID, modelID }, parts: [{ type: "text", text }] },
                }),
                Bun.sleep(280_000).then(() => null),
            ]);
            if (result === null) throw new Error("the prompt did not complete within 280 s");
            if (result.error)
                throw new Error(`session.prompt: ${JSON.stringify(result.error).slice(0, 300)}`);
        },
        close: async () => {
            const pid = serve();
            const began = Date.now();
            if (pid === undefined) note("no opencode serve process found");
            else {
                if (CLOSE_SIGNAL === "dispose") {
                    const logged = sizeOf(inner.logPath);
                    const disposed = await Promise.race([
                        fetch(
                            `${inner.opencodeInstance.url}/instance/dispose?directory=${encodeURIComponent(root.workdir)}`,
                            { method: "POST" },
                        ).then(
                            (response) => `${response.status}`,
                            (error) => `failed: ${String(error).slice(0, 80)}`,
                        ),
                        Bun.sleep(5_000).then(() => "no answer in 5 s"),
                    ]);
                    note(
                        `instance dispose: ${disposed} (${((Date.now() - began) / 1000).toFixed(2)} s)`,
                    );
                    // OpenCode's terminal gives a quit five seconds. The plugin writes this line behind its capture's close.
                    const disposedAt = Date.now();
                    while (
                        Date.now() - disposedAt < 5_000 &&
                        !readFileSync(inner.logPath)
                            .subarray(logged)
                            .toString("utf8")
                            .includes("last instance disposed")
                    )
                        await Bun.sleep(20);
                    note(
                        `the plugin's close: ${((Date.now() - began) / 1000).toFixed(2)} s behind the quit`,
                    );
                }
                process.kill(
                    pid,
                    CLOSE_SIGNAL === "dispose" ? "SIGTERM" : (CLOSE_SIGNAL as NodeJS.Signals),
                );
                if (!(await gone(pid, 120_000)))
                    note(`OpenCode was not gone 120 s behind ${CLOSE_SIGNAL}`);
            }
            const seconds = (Date.now() - began) / 1000;
            await h.dispose().catch((error) => note(`dispose: ${error}`));
            return seconds;
        },
        lines: () => proxyLines(proxyFrom),
        said: () => logLines(inner.logPath, from),
        id: async () => session,
        remove: async (id) => {
            const result = await inner.clientInstance.session.delete({ path: { id } });
            note(
                `session.delete of ${id}: ${JSON.stringify(result?.error ?? "done").slice(0, 120)}`,
            );
        },
    };
}

const until = async (seconds: number): Promise<void> => {
    const wait = t0.at + seconds * 1000 - Date.now();
    if (wait > 0) await Bun.sleep(wait);
};

/** What the requests of a session for an answer to the user held: no capture prompt and no title. */
function blocks(session: Session): {
    requests: number;
    first: number;
    last: number;
    most: number;
    lines_last: number[];
    captures: number[][];
} {
    const lines = session.lines().filter(({ kind }) => kind === "answered-locally");
    // The plugin's own calls for a memory's wording carry no block; a request of the session leads with what was typed.
    const typed = /^(§\d+§ )?(Rule h167|What is next)/;
    const main = lines.filter(
        (line) => !line.capture && !line.title && typed.test(line.last_user ?? ""),
    );
    const held = main.map((line) => line.rules_in_block ?? 0);
    return {
        requests: held.length,
        first: held[0] ?? 0,
        last: held.at(-1) ?? 0,
        lines_last: main.at(-1)?.rule_lines ?? [],
        most: Math.max(0, ...held),
        captures: lines.filter((line) => line.capture).map((line) => line.capture_rules ?? []),
    };
}

/** Erases the memory that holds the first rule, as the README's section "Erasing one memory" says, while the daemon runs. */
function eraseFirstRule(root: IsolatedEnv, home: string | undefined): void {
    const store = join(root.dataDir, "eidnara", "context", "kernel", "kernel.sqlite");
    const sql =
        "select d.object_id from decisions d join object_registry o on o.object_id = d.object_id where o.domain_id = 'memory' and o.object_id like 'mem_%' and cast(d.decision_payload as text) like '%Rule h167 one:%' limit 1";
    const key = spawnSync("sqlite3", [`file:${store}?mode=ro`, sql], {
        encoding: "utf8",
    }).stdout.trim();
    if (!key) {
        note("erase: no memory of the first rule found");
        return;
    }
    for (let run = 1; run <= 6; run += 1) {
        const erased = spawnSync(
            join(PAYLOAD, "payload", "bin", "eidnara-host"),
            [
                "workspace",
                "erase-record",
                "--workspace",
                "h167",
                "--directory",
                root.workdir,
                "--key",
                key,
                "--operator",
                "h167-seat",
            ],
            {
                encoding: "utf8",
                timeout: 60_000,
                env: {
                    ...process.env,
                    HOME: home ?? process.env.HOME ?? "",
                    XDG_DATA_HOME: root.dataDir,
                } as Record<string, string>,
            },
        );
        note(
            `erase-record ${key} (run ${run}): exit ${erased.status} ${erased.stdout.trim().slice(0, 200)} | ${erased.stderr.trim().slice(0, 200)}`,
        );
        if (erased.status === 0) break;
    }
}

async function main(): Promise<void> {
    const root = createIsolatedEnv();
    git(root.workdir, ["init", "-q"]);
    const other = join(root.workdir, "..", "other-project");
    mkdirSync(other, { recursive: true });
    git(other, ["init", "-q"]);
    const host = PayloadHost.startedByHarness(root.dataDir, PAYLOAD);
    const own = HARNESS === "pi" ? createPiIsolatedEnv() : undefined;
    const command = HARNESS === "pi" ? piClosureEntrypoint(ensurePiInstall()) : "";
    const open = (
        memory: Record<string, unknown> = {},
        workdir = root.workdir,
        key = "test-key-not-real",
    ): Promise<Session> =>
        own
            ? openPi(own, { ...root, workdir }, command, memory, key)
            : openOpenCode({ ...root, workdir }, host, memory);

    let servedAt: number | undefined;
    const serving = setInterval(() => {
        if (servedAt === undefined && t0.at && existsSync(host.connectionFile)) {
            servedAt = since();
            note("the daemon's connection file stands");
        }
    }, 100);

    if (VARIANT === "other-key") {
        const starter = await open({}, other);
        await starter
            .say(NEUTRAL)
            .catch((error) => note(`starter say failed: ${String(error).slice(0, 200)}`));
        for (let waited = 0; waited < 90 && !existsSync(host.connectionFile); waited += 1)
            await Bun.sleep(1_000);
        await starter.close();
        note(`the daemon runs under the fixture key: ${existsSync(host.connectionFile)}`);
    }
    const hold =
        VARIANT === "other-key"
            ? { release: () => undefined, seen: () => [] as string[] }
            : holdBack(root.dataDir);
    const first = await open(
        VARIANT === "capture-off" ? { auto_capture: false } : {},
        root.workdir,
        VARIANT === "other-key" ? "test-key-not-real-b" : FIRST_KEY,
    );
    t0.at = Date.now();
    const answered: Array<number | string> = [];
    const typing = (async () => {
        const fillers = Array.from(
            { length: Math.max(0, COUNT - RULES.length) },
            (_, index) =>
                `Note h167 filler ${index + 1}: the build of this afternoon has nothing to keep.`,
        );
        for (const [index, rule] of [...RULES, ...fillers].entries()) {
            if (index >= RULES.length) {
                await first
                    .say(rule)
                    .catch((error) => note(`filler not answered: ${String(error).slice(0, 120)}`));
                continue;
            }
            await until(index * 10);
            note(`rule ${index + 1} typed`);
            try {
                await first.say(rule);
                answered.push(since());
                note(`rule ${index + 1} answered`);
            } catch (error) {
                answered.push(`failed: ${String(error).slice(0, 200)}`);
                note(`rule ${index + 1} not answered: ${String(error).slice(0, 200)}`);
            }
        }
    })();
    const up = UP === "never" ? Number.POSITIVE_INFINITY : Number(UP);
    /** Lets the held processes run. A start held past its own bound of 60 s gives up, so a session of another
     * project of the same person starts the daemon then, as a second terminal would, and is closed once it serves. */
    const release = async (): Promise<void> => {
        hold.release(false);
        if (up < 60) return;
        const helper = await open({}, other);
        await helper
            .say(NEUTRAL)
            .catch((error) => note(`helper say failed: ${String(error).slice(0, 200)}`));
        for (let waited = 0; waited < 90 && !existsSync(host.connectionFile); waited += 1)
            await Bun.sleep(1_000);
        note(
            `the helper session of another project closes (${(await helper.close()).toFixed(1)} s)`,
        );
    };
    const released = up < CLOSE_AT ? until(up).then(release) : undefined;
    await Promise.race([typing, until(CLOSE_AT)]);
    const parentId = await first.id().catch(() => "unknown");
    if (VARIANT === "clone") await first.clone?.();
    await until(CLOSE_AT);
    const firstId = await first.id().catch(() => "unknown");
    note("closing the first session");
    const closeSeconds = await first.close();
    note(`the first session is closed (${closeSeconds.toFixed(1)} s)`);
    const firstSaid = first.said();
    await released;
    if (UP === "never") hold.release(true);
    else if (up >= CLOSE_AT) {
        await until(up);
        await release();
    }
    const afterFirst = queueRows(root.dataDir);

    await until(SECOND_AT);
    const later: Array<Record<string, unknown>> = [];
    if (VARIANT === "deleted" && own) {
        // Pi keeps a session as one file, and deleting the session removes it.
        const found = spawnSync("find", [own.agentDir, "-name", `*${firstId}.jsonl`], {
            encoding: "utf8",
        }).stdout.trim();
        for (const file of found.split("\n").filter(Boolean)) rmSync(file);
        note(`deleted the first session's file: ${found.split("/").at(-1)}`);
    }
    for (const name of ["second", "third"]) {
        note(`opening the ${name} session`);
        const session = await open(
            {},
            VARIANT === "other-project" && name === "second" ? other : root.workdir,
        );
        if (VARIANT === "deleted" && name === "second") await session.remove?.(firstId);
        await Bun.sleep(20_000);
        await session
            .say(NEUTRAL)
            .catch((error) => note(`${name} say failed: ${String(error).slice(0, 200)}`));
        if (VARIANT === "erase" && name === "second") eraseFirstRule(root, own?.baseDir);
        await Bun.sleep(25_000);
        await session
            .say(NEUTRAL)
            .catch((error) => note(`${name} say failed: ${String(error).slice(0, 200)}`));
        await Bun.sleep(5_000);
        const block = blocks(session);
        const rows = queueRows(root.dataDir);
        const seconds = await session.close();
        later.push({
            name,
            block,
            rows_then: Array.isArray(rows) ? rows.length : rows,
            close_seconds: seconds,
            redo: session.said().filter((line) => /redo/.test(line)),
            said: session.said().slice(-40),
        });
        note(
            `the ${name} session: block holds ${block.last} of 3 (most ${block.most}), closed in ${seconds.toFixed(1)} s`,
        );
    }
    clearInterval(serving);
    const rows = queueRows(root.dataDir);
    const ofFirst = Array.isArray(rows) ? rows.filter((row) => row.session_id === firstId) : [];
    const result = {
        harness: HARNESS,
        install: INSTALL,
        up: UP,
        variant: VARIANT,
        close_at: CLOSE_AT,
        daemon_first_served_s: servedAt ?? null,
        held: hold.seen(),
        rules_answered_s: answered,
        first_session: firstId,
        parent_session: parentId,
        first_close_seconds: closeSeconds,
        rows_after_first_close: Array.isArray(afterFirst) ? afterFirst.length : afterFirst,
        /** The messages of the first session that have a row: 3 where each rule reached the queue. */
        rules_in_queue: new Set(ofFirst.map((row) => row.message_id)).size,
        /** Its rows: more than `rules_in_queue` where a message was offered twice and made a second row. */
        rows_of_first_session: ofFirst.length,
        rows_total: Array.isArray(rows) ? rows.length : rows,
        rows,
        later,
        first_said: firstSaid.slice(-60),
        data_root: root.dataDir,
        workdir: root.workdir,
        home: own?.baseDir ?? null,
        notes,
    };
    writeFileSync(OUT, `${JSON.stringify(result, null, 1)}\n`);
    // SAFETY: the host keeps its launcher call private; the cell stops the daemon and keeps the data root to read.
    const stopped = (
        host as unknown as { lifecycle(args: string[]): { status: number | null } }
    ).lifecycle(["stop"]);
    note(`daemon stop: exit ${stopped.status}`);
    for (const { pid } of hostProcesses(root.dataDir)) process.kill(pid, "SIGKILL");
}

await main().catch((error) => {
    writeFileSync(
        OUT,
        `${JSON.stringify({ harness: HARNESS, up: UP, variant: VARIANT, failed: String(error?.stack ?? error), notes }, null, 1)}\n`,
    );
    console.error(error);
    process.exitCode = 1;
});
process.exit();
