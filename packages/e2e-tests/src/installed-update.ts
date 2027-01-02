/**
 * An install directory whose packages are replaced under open harnesses, as a user's update does it, and those
 * harnesses. No fixture stands in for the daemon: a harness starts the one of its own install, by its own environment.
 * What a daemon stored is read from its file, since the daemon of one release need not answer the client of another.
 */

import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { constants, cpSync, existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "./bedrock-peer/scenario";
import type { BedrockPeer } from "./bedrock-peer/server";
import type { TlsFront } from "./bedrock-peer/tls-front";
import { createIsolatedEnv, spawnOpencode, userEidnaraConfigPath } from "./opencode-runner/spawn";
import { PAYLOAD_PACKAGE } from "./payload-package";
import { PiRpcClient } from "./pi-runner/rpc-client";
import { PiScreen } from "./pi-runner/screen";
import {
    childEnv,
    createPiIsolatedEnv,
    type PiRunnerOptions,
    writeConfigs,
} from "./pi-runner/spawn";

const PACKAGES = ["cli", PAYLOAD_PACKAGE, "opencode", "pi", "shm-native"];
const TURN_MS = 300_000;
const COMMAND_MS = 120_000;

/** What `dir` lacks of an install of the five tarballs by npm. */
export function missingPackages(dir: string): string[] {
    return PACKAGES.map((name) => join(dir, "node_modules/@eidnara", name, "package.json")).filter(
        (file) => !existsSync(file),
    );
}

export class Install {
    private readonly dir = mkdtempSync(join(tmpdir(), "eidnara-update-"));

    /** The directory of one package, at the path that a harness's settings name before and behind the update. */
    package(name: string): string {
        return join(this.dir, "node_modules/@eidnara", name);
    }

    /** Takes the packages out and puts those of `release` there, another directory that npm has filled. */
    replaceWith(release: string): void {
        const modules = join(this.dir, "node_modules");
        rmSync(modules, { recursive: true, force: true });
        cpSync(join(release, "node_modules"), modules, {
            recursive: true,
            verbatimSymlinks: true,
            mode: constants.COPYFILE_FICLONE,
        });
    }

    /**
     * `eidnara daemon stop` of the packages that are there now, and what it said. It throws where a daemon may still run,
     * and asks again while a start holds the lock.
     */
    async stopDaemon(dataDir: string): Promise<string> {
        for (const end = Date.now() + COMMAND_MS; ; await Bun.sleep(500)) {
            const { status, said } = this.askToStop(dataDir);
            if (status === 0) return said;
            if (!said.includes("lifecycle_busy") || Date.now() > end)
                throw new Error(`the daemon did not stop: ${said}`);
        }
    }

    private askToStop(dataDir: string): { status: number | null; said: string } {
        const stopped = spawnSync(
            "node",
            [join(this.package("cli"), "dist/index.js"), "daemon", "stop"],
            {
                encoding: "utf8",
                timeout: COMMAND_MS,
                env: {
                    PATH: process.env.PATH ?? "",
                    HOME: process.env.HOME ?? "",
                    XDG_DATA_HOME: dataDir,
                },
            },
        );
        const said = `exit ${stopped.status}: ${stopped.stdout}${stopped.stderr}`.trim();
        return { status: stopped.status, said };
    }

    remove(): void {
        rmSync(this.dir, { recursive: true, force: true });
    }
}

/** One open harness with one session in it. */
export interface Terminal {
    /** What another terminal goes on with this session by. */
    readonly session: string;
    /** The session's id in the store. */
    readonly sessionId: string;
    /** What the user was told since it opened: Pi's notices and OpenCode's toasts, in order. */
    readonly told: string[];
    prompt(text: string): Promise<void>;
    /** The end of what the harness and its plugin logged. */
    log(): string;
    /** Whether the plugin has logged `text` since this user's first session. */
    logged(text: string): boolean;
    close(): Promise<void>;
    /** Ends the harness as its user does, and answers behind its last step. */
    quit(): Promise<void>;
    /** Ends the harness at once, with no step of its own. */
    kill(): void;
}

/** OpenCode with no terminal of Eidnara's plugin beside it. */
export interface OpenCodeTerminal extends Terminal {
    /** The answer of one of Eidnara's commands, which ends the command's request as its error. */
    command(name: string, args: string): Promise<string>;
}

/** The directories of one user of one harness, whose terminals share a store, a project and an install. */
export interface User {
    readonly dataDir: string;
    /** Opens the harness with the packages that the install has now, on a new session or on `session`. */
    open(session?: string): Promise<Terminal>;
    remove(): void;
}

export interface PiUser extends User {
    /** Opens Pi at a terminal of its own, on a new session. */
    atTerminal(): PiScreen;
    /** The folder in which each session is opened. */
    readonly workdir: string;
    /** The user's own `eidnara.jsonc`. Each opening writes it anew, but for one that `keepsConfigs`. */
    readonly settingsFile: string;
    open(
        session?: string,
        how?: Pick<PiRunnerOptions, "isFork" | "keepsConfigs" | "extraEnv">,
    ): Promise<Terminal>;
}

export interface OpenCodeUser extends User {
    open(session?: string): Promise<OpenCodeTerminal>;
}

/** Ends what a walk began, the newest first, and goes on where one of them fails. */
export class Ends {
    private readonly steps: (() => unknown)[] = [];
    add(step: () => unknown): void {
        this.steps.push(step);
    }
    async run(): Promise<void> {
        for (const step of this.steps.splice(0).reverse())
            try {
                await step();
            } catch (error) {
                console.error("[release check] left behind:", error);
            }
    }
}

export const EIDNARA_CONFIG = {
    execute_threshold_percentage: 25,
    protected_tags: 1,
    history_summarizer: { model: MODEL_REF },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
};
const WINDOW = 30_000;

/** How long OpenCode's terminal gives the plugins' `dispose` when its user quits. */
const OPENCODE_QUIT_MS = 5_000;

const textOf = (file: string): string => (existsSync(file) ? readFileSync(file, "utf8") : "");
const tail = (file: string): string => textOf(file).slice(-6_000);

/**
 * Pi's calls and its daemon's go to `peer` by the variable that both take the address from. `command` answers with the
 * file that `pi` runs, at each opening.
 */
export function piUser(install: Install, peer: BedrockPeer, command: () => string): PiUser {
    // The daemon binds a socket under its data directory, so that lies at the shorter path.
    const { dataDir, workdir } = createIsolatedEnv();
    const env = {
        ...createPiIsolatedEnv(),
        dataDir,
        workdir,
        pluginDir: install.package("pi"),
    };
    const options = (): PiRunnerOptions & { command: string } => ({
        mockProviderURL: "",
        env,
        command: command(),
        modelContextLimit: WINDOW,
        bedrock: {
            model: MODEL,
            env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url },
        },
        eidnaraConfig: EIDNARA_CONFIG,
    });
    return {
        dataDir,
        workdir,
        settingsFile: userEidnaraConfigPath(env),
        atTerminal() {
            const opened = options();
            writeConfigs(env, opened);
            return new PiScreen(opened.command, workdir, childEnv(env, opened));
        },
        remove() {
            for (const dir of [env.baseDir, dirname(dataDir)])
                rmSync(dir, { recursive: true, force: true });
        },
        async open(sessionFile, how) {
            const told: string[] = [];
            const rpc = new PiRpcClient({ ...options(), sessionFile, ...how });
            rpc.onEvent((event) => {
                if (event.type === "extension_ui_request" && event.method === "notify")
                    told.push(String(event.message));
            });
            const logFile = join(env.baseDir, "eidnara.log");
            const log = () => `${rpc.getStderr().slice(-3_000)}\n${tail(logFile)}`;
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>(
                "get_state",
                {},
                { timeoutMs: TURN_MS },
            );
            if (!data?.sessionId || !data.sessionFile) {
                await rpc.shutdown();
                throw new Error(`Pi opened no session\n${log()}`);
            }
            return {
                session: data.sessionFile,
                sessionId: data.sessionId,
                told,
                log,
                logged: (text) => textOf(logFile).includes(text),
                close: () => rpc.shutdown(10_000),
                // Pi hands in the last messages in a step that it waits for, by a signal as by a command.
                quit: () => rpc.shutdown(30_000),
                kill: () => rpc.kill(),
                async prompt(text) {
                    const end = rpc.waitForEvent(({ type }) => type === "agent_end", {
                        timeoutMs: TURN_MS,
                        label: "agent_end",
                    });
                    const [response] = await Promise.all([
                        rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }),
                        end,
                    ]);
                    if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
                },
            };
        },
    };
}

interface OpencodeClient {
    instance: { dispose(args: unknown): Promise<unknown> };
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{
                type?: string;
                properties?: { title?: string; message?: string };
            }>;
        }>;
    };
}

/**
 * OpenCode's calls and its daemon's go to Bedrock's own address, which `front` answers. The user's file has what
 * `config` answers at each opening.
 */
export function openCodeUser(
    install: Install,
    front: TlsFront,
    config: () => Record<string, unknown> = () => EIDNARA_CONFIG,
    openCode: Record<string, unknown> = {},
): OpenCodeUser {
    const env = createIsolatedEnv();
    const base = dirname(env.dataDir);
    let opened = 0;
    return {
        dataDir: env.dataDir,
        remove: () => rmSync(base, { recursive: true, force: true }),
        async open(session) {
            opened += 1;
            const logFile = join(base, `eidnara-${opened}.log`);
            const told: string[] = [];
            const opencode = await spawnOpencode({
                mockProviderURL: "",
                existingEnv: env,
                provisionHost: false,
                pluginEntry: install.package("opencode"),
                modelContextLimit: WINDOW,
                bedrock: { region: CREDENTIALS.region, model: MODEL },
                eidnaraConfig: config(),
                openCodeConfigExtra: openCode,
                extraEnv: { ...AWS_ENV, ...front.env, EIDNARA_LOG_PATH: logFile },
            });
            const log = () => `${opencode.stderr().slice(-3_000)}\n${tail(logFile)}`;
            const ended = new AbortController();
            const close = async (): Promise<void> => {
                ended.abort();
                await opencode.kill();
            };
            try {
                const { createOpencodeClient } = await import("@opencode-ai/sdk");
                const client = createOpencodeClient({
                    baseUrl: opencode.url,
                }) as unknown as OpencodeClient;
                const query = { directory: env.workdir };
                const events = await client.event.subscribe({ query, signal: ended.signal });
                void (async () => {
                    for await (const { type, properties } of events.stream)
                        if (type === "tui.toast.show")
                            told.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
                })().catch(() => undefined);
                const id = session ?? (await client.session.create({ query })).data?.id;
                if (!id) throw new Error("OpenCode began no session");
                return {
                    session: id,
                    sessionId: id,
                    told,
                    log,
                    logged: (text) => textOf(logFile).includes(text),
                    close,
                    kill: () => {
                        if (opencode.pid !== undefined) process.kill(opencode.pid, "SIGKILL");
                    },
                    // `opencode serve` has no terminal to quit, so this takes the steps of one: each plugin's
                    // `dispose`, and the end of the process behind it or behind its time.
                    async quit() {
                        const end = Date.now() + OPENCODE_QUIT_MS;
                        void client.instance.dispose({ query }).catch(() => undefined);
                        const isDisposed = () => textOf(logFile).includes("last instance disposed");
                        while (Date.now() < end && !isDisposed()) await Bun.sleep(50);
                        if (opencode.pid !== undefined) process.kill(opencode.pid, "SIGKILL");
                        await close();
                    },
                    async prompt(text) {
                        const { error } = await client.session.prompt({
                            path: { id },
                            query,
                            body: {
                                model: { providerID: "amazon-bedrock", modelID: MODEL },
                                parts: [{ type: "text", text }],
                            },
                        });
                        if (error)
                            throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
                    },
                    async command(name, args) {
                        const { error } = await client.session.command({
                            path: { id },
                            query,
                            body: { command: name, arguments: args, model: MODEL_REF },
                        });
                        if (typeof error !== "string")
                            throw new Error(`/${name} gave no answer: ${JSON.stringify(error)}`);
                        return error;
                    },
                };
            } catch (error) {
                await close().catch(() => undefined);
                throw new Error(`${error}\n${log()}`, { cause: error });
            }
        },
    };
}

/** The daemon's file under `dataDir`, opened to be read alone. It stands from the first session with a daemon on. */
export class Store {
    constructor(private readonly dataDir: string) {}

    private read<Row>(sql: string, ...values: string[]): Row[] {
        const path = join(this.dataDir, "eidnara", "context", "store.db");
        if (!existsSync(path)) return [];
        const db = new Database(path, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            // The daemon creates the file first and lays all of its tables in one transaction behind that.
            if (db.query("SELECT 1 FROM sqlite_master LIMIT 1").get() === null) return [];
            return db.query<Row, string[]>(sql).all(...values);
        } finally {
            db.close();
        }
    }

    /** The text of each summary of a session, oldest first. */
    summaries(sessionId: string): string[] {
        return this.read<{ text: string | null }>(
            "SELECT p1 AS text FROM history_segments WHERE session_id = ? ORDER BY sequence",
            sessionId,
        ).map(({ text }) => text ?? "");
    }

    /** The text of each message of a session that waits to be read for memory, oldest first. */
    waiting(sessionId: string): string[] {
        return this.read<{ text: string }>(
            "SELECT text FROM memory_capture_jobs WHERE session_id = ? AND commit_seq IS NULL AND abandoned_at_ms IS NULL ORDER BY rowid",
            sessionId,
        ).map(({ text }) => text);
    }

    /**
     * How many of a session's messages were queued for memory, and how many of those nobody has read yet. The mark that a
     * delete of the session leaves there has no message id and is none.
     */
    queue(sessionId: string): { queued: number; waiting: number } {
        const [row] = this.read<{ queued: number; waiting: number | null }>(
            "SELECT count(*) AS queued, sum(commit_seq IS NULL AND abandoned_at_ms IS NULL) AS waiting FROM memory_capture_jobs WHERE session_id = ? AND message_id <> ''",
            sessionId,
        );
        return { queued: row?.queued ?? 0, waiting: row?.waiting ?? 0 };
    }

    /**
     * How many marks the deletes of a session left in the queue, by the whole shape of one: the session's id and a time, with no
     * message id, no text, no prepared answer and no commit.
     */
    marks(sessionId: string): number {
        const [row] = this.read<{ marks: number }>(
            "SELECT count(*) AS marks FROM memory_capture_jobs WHERE session_id = ? AND message_id = '' AND text = '' AND prepared_json IS NULL AND commit_seq IS NULL AND typeof(abandoned_at_ms) = 'integer' AND last_error = 'dropped_by_user'",
            sessionId,
        );
        return row?.marks ?? 0;
    }
}
