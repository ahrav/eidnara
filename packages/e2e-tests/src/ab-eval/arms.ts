import { spawn } from "node:child_process";
import {
    closeSync,
    constants,
    existsSync,
    lstatSync,
    mkdirSync,
    openSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import {
    connectionFilePath,
    managedSubtreePath,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    piClosureEntrypoint,
    writeHarnessRuntime,
} from "../bedrock-peer/harness-runtime";
import { type SpawnedOpencode, spawnOpencode } from "../opencode-runner/spawn";
import { type PiRpcEvent, PiRpcProcess, PiRpcProtocol } from "../pi-runner/rpc-client";
import {
    HermeticHostStack,
    processStartTimeMs,
    START_TOLERANCE_MS,
} from "../rust-runner/hermetic-host";
import { isSensitiveEnvKey } from "../secret-env-keys";
import {
    DRAIN_MS,
    longestWaitMs,
    StillRunningError,
    settleWithin,
    stopWithin,
    within,
} from "./deadline";
import {
    type ArmTurn,
    BedrockGateway,
    type CallRecord,
    type ReportedUsage,
    type TurnScope,
    type Upstream,
} from "./gateway";
import type { MEANS } from "./harness-file";
import { appendRow, CALLS_FILE, type KeyedRow, readUnlinked, TURNS_FILE } from "./keyed-log";
import { descendants, running, stopOwnedTree } from "./procs";
import { PRICE } from "./results";
import {
    ensureSandboxScript,
    nodeRoot,
    opencodeBinary,
    runsEidnara,
    sandboxKeep,
    sandboxPath,
    shellQuote,
} from "./sandbox";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");
const PI_PLUGIN_ROOT = join(REPO_ROOT, "packages/pi-plugin");

export const MODEL = "global.anthropic.claude-opus-5-6";
export const MODEL_REF = `amazon-bedrock/${MODEL}`;
export const CONTEXT_LIMIT = 200_000;

/** The model of an arm's harness and of the product's own calls. The harness alone is told the limits. */
export interface ArmModel {
    id: string;
    contextTokens: number;
    outputTokens: number;
}

const DEFAULT_MODEL: ArmModel = { id: MODEL, contextTokens: CONTEXT_LIMIT, outputTokens: 8192 };

export { DRAIN_MS };

const DUMMY_AWS = {
    AWS_ACCESS_KEY_ID: "AKIDABEVALPLACEHOLDER",
    AWS_SECRET_ACCESS_KEY: "ab-eval/placeholder+secret",
    AWS_REGION: "us-west-2",
};

export interface ArmSpec {
    name: string;
    /** `command` is a harness that its file alone describes: `CommandArm` runs it, and no arm of the table below does. */
    harness: "pi" | "opencode" | "command";
    /**
     * Beside the harness: nothing, two tools over a plain log of the arm's turns, Eidnara,
     * Eidnara with its memory turned off in the user's file, or Eidnara with one default changed.
     */
    memory: (typeof MEANS)[number];
    stripClosureTemperature: boolean;
}

/**
 * The `on` arms strip a temperature from the daemon's model calls at the closure gateway; `pi-onraw`
 * forwards those calls with the temperature they carry.
 */
const ARM_SPECS: Record<string, Omit<ArmSpec, "name">> = {
    "pi-off": { harness: "pi", memory: "none", stripClosureTemperature: false },
    "pi-on": { harness: "pi", memory: "eidnara", stripClosureTemperature: true },
    "pi-onraw": { harness: "pi", memory: "eidnara", stripClosureTemperature: false },
    "oc-off": { harness: "opencode", memory: "none", stripClosureTemperature: false },
    "oc-on": { harness: "opencode", memory: "eidnara", stripClosureTemperature: true },
    "pi-keyed": { harness: "pi", memory: "keyed", stripClosureTemperature: false },
    "oc-keyed": { harness: "opencode", memory: "keyed", stripClosureTemperature: false },
};

/** The name each harness gives the keyed arm's tool server, and with it the server's tools. */
export const KEYED_SERVER = "keyed";

/** The name under which Pi or OpenCode offers the model a tool of the keyed server. */
export function keyedToolName(harness: ArmSpec["harness"], tool: "lookup" | "search"): string {
    return harness === "pi" ? `mcp__${KEYED_SERVER}__${tool}` : `${KEYED_SERVER}_${tool}`;
}

export const ARM_NAMES = Object.keys(ARM_SPECS);

export function armSpec(name: string): ArmSpec {
    const spec = ARM_NAMES.includes(name) && ARM_SPECS[name];
    if (!spec) {
        throw new Error(`unknown arm ${JSON.stringify(name)}; arms are ${ARM_NAMES.join(", ")}`);
    }
    return { name, ...spec };
}

export interface PromptResult {
    answer: string;
    ms: number;
    error?: string;
    /** The turn was stopped at its timeout. */
    timedOut?: true;
    /** The tools that the harness says it called, from a harness whose output names them. */
    calls?: string[];
    /**
     * How many attempts of the turn the model ended for length, ahead of the one that ended the turn or, in a timeout's
     * row, ahead of the deadline that did.
     */
    cutAttempts?: number;
    /**
     * How many records of a run that is not this prompt's came behind this turn's prompt: an `agent_start`, an
     * `agent_end` or an `agent_settled` ahead of Pi's word that it took the prompt, an `agent_end` or an `agent_settled`
     * behind that word and ahead of the run's own `agent_start`, an `agent_end` while no attempt of the run is active,
     * and an answer to no request that is open, at any time of the turn. None of them is read as this turn's. An answer
     * to an abort of a turn before is not counted: its request stays open for as long as a turn can last.
     */
    lateEvents?: number;
    /** How many times Pi refused the turn's prompt for a compaction, whenever the refusal came. */
    refusedSends?: number;
}

/** A turn that broke off has no answer, whatever text came first, and neither has one that ended blank. */
export function hasAnswer({ answer, error }: Pick<PromptResult, "answer" | "error">): boolean {
    return error === undefined && answer.trim() !== "";
}

export interface ArmContext {
    root: string;
    resultsDir: string;
    workdir: string;
    /** Directory holding the sandbox script; empty when arms run unsandboxed. */
    sandboxDir: string;
    /** `MODEL` by default. */
    model?: ArmModel;
    /** Refuse main-harness requests past the model's window, as a model with that window does. */
    enforceWindow: boolean;
    onCall: (record: CallRecord, usage?: ReportedUsage) => void;
    fixtureBin: string;
    /** A built payload's manifest, where the arm's daemon answers a search by the production route. */
    productionSearchManifest?: string;
    /** The `eidnara-host` whose tool mode an arm with Eidnara's tools alone is given. */
    gatewayBin?: string;
    /** Answers the calls that both gateways forward, in place of the provider. */
    upstream?: Upstream;
}

function eidnaraUserConfig({ connectionFile, modelRef, spec }: Arm): Record<string, unknown> {
    return {
        ...(spec.memory === "eidnara_light" && { prompt_surface: { default: "light" } }),
        enabled: true,
        host: { connection_file: connectionFile },
        execute_threshold_percentage: 65,
        protected_tags: 20,
        history_budget_percentage: 0.15,
        history_summarizer: { model: modelRef },
        context_researcher: { model: modelRef },
        memory: {
            enabled: spec.memory !== "eidnara_off",
            auto_promote: true,
            auto_capture: true,
            auto_search: { enabled: true },
            git_commit_indexing: { enabled: false },
        },
    };
}

/**
 * What the SQLite database at `path` holds: its pages times their size. It is read from the files and through no connection
 * of its own: one writes files beside the database, and the daemon refuses a sealed generation of its index that holds a
 * file more, so its index would stand still from there on. It could also move the moment at which the log is cut short.
 */
function databaseBytes(path: string): number {
    // The log comes first: one that is cut short behind this read has gone into the file by the read of that.
    const log = existsSync(`${path}-wal`) ? readFileSync(`${path}-wal`) : Buffer.alloc(0);
    const file = statSync(path).size;
    const page = log.length > 32 ? log.readUInt32BE(8) : 0;
    // The log is a page behind 24 bytes, again and again. The last page of a transaction says how many the database has
    // then, and the 8 bytes of salt behind that are the log's own, or the page is left from an earlier round.
    let pages = 0;
    for (let at = 32; page > 0 && at + 24 + page <= log.length; at += 24 + page) {
        if (!log.subarray(16, 24).equals(log.subarray(at + 8, at + 16))) break;
        pages = log.readUInt32BE(at + 4) || pages;
    }
    return pages > 0 ? pages * page : file;
}

function treeBytes(dir: string): number {
    if (!existsSync(dir)) return 0;
    let total = 0;
    const walk = (d: string) => {
        for (const entry of readdirSync(d, { withFileTypes: true })) {
            const p = join(d, entry.name);
            if (entry.isDirectory()) walk(p);
            else if (entry.isFile()) {
                try {
                    total += Bun.file(p).size;
                } catch {
                    total += 0;
                }
            }
        }
    };
    walk(dir);
    return total;
}

/** The databases that every daemon has under its stores, each with a write-ahead log and a shared-memory file beside it. */
const STORES = ["store.db", "kernel/kernel.sqlite"];

/** Where the production search route keeps its index: the copy it serves, the seed of that copy, and one in the making. */
const INDEXES = [
    "search-families/*/search",
    "eidnara/lifecycle/generations/*",
    "search-lifecycle/replacement/search",
];

export abstract class Arm {
    readonly main: BedrockGateway;
    readonly closure: BedrockGateway;
    host: HermeticHostStack | null = null;
    hostDataDir: string;
    /** Holds a keyed arm's log and its server's call log. */
    readonly keyedDir: string;
    readonly model: ArmModel;
    readonly modelRef: string;

    constructor(
        readonly spec: ArmSpec,
        readonly ctx: ArmContext,
    ) {
        this.model = ctx.model ?? DEFAULT_MODEL;
        this.modelRef = `amazon-bedrock/${this.model.id}`;
        const common = {
            arm: spec.name,
            workdir: ctx.workdir,
            dumpDir: ctx.resultsDir,
            onCall: ctx.onCall,
            upstream: ctx.upstream,
            outputTokens: this.model.outputTokens,
            ...(ctx.enforceWindow ? { windowTokens: this.model.contextTokens } : {}),
        };
        this.main = new BedrockGateway({ ...common, role: "main", stripTemperature: false });
        this.closure = new BedrockGateway({
            ...common,
            role: "closure",
            stripTemperature: spec.stripClosureTemperature,
        });
        this.hostDataDir = join(ctx.root, "host-data");
        this.keyedDir = join(ctx.root, "keyed");
    }

    async start(): Promise<void> {
        await this.main.start();
        await this.closure.start();
        if (this.spec.memory === "keyed") {
            mkdirSync(this.keyedDir, { mode: 0o700 });
            for (const file of [TURNS_FILE, CALLS_FILE])
                writeFileSync(join(this.keyedDir, file), "");
        }
        if (!runsEidnara(this.spec)) return;
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(`harness runtime sources: ${sources.reason}`);
        const runtimeDir = join(this.ctx.root, "runtime");
        mkdirSync(runtimeDir, { recursive: true, mode: 0o700 });
        mkdirSync(this.hostDataDir, { recursive: true, mode: 0o700 });
        const harnessRuntime = writeHarnessRuntime({
            dir: runtimeDir,
            sources: sources.sources,
            piInstall: ensurePiInstall(),
            opencodeBaseUrl: this.closure.http1Url,
            piBaseUrl: this.closure.h2Url,
            anthropicSentinelUrl: this.closure.http1Url,
            credentials: {
                accessKeyId: DUMMY_AWS.AWS_ACCESS_KEY_ID,
                secretAccessKey: DUMMY_AWS.AWS_SECRET_ACCESS_KEY,
                region: DUMMY_AWS.AWS_REGION,
            },
        });
        this.host = await HermeticHostStack.start({
            dataDir: this.hostDataDir,
            fixtureBin: this.ctx.fixtureBin,
            productionSearchManifest: this.ctx.productionSearchManifest,
            startTimeoutMs: 300_000,
            harnessRuntime,
            credentialSource: DUMMY_AWS,
            daemonConfig: {
                history_summarizer: { module_model: this.modelRef },
                ...(this.spec.memory === "eidnara_off" && { memory: { enabled: false } }),
            },
        });
    }

    /** Starts the keyed server under the Bun that runs this driver, since an arm's PATH holds none. */
    protected keyedCommand(): string[] {
        return [process.execPath, join(import.meta.dir, "keyed-server.ts"), this.keyedDir];
    }

    /** What the scripted agent of a turn of history calls beside its script. An arm whose memory fills by itself calls nothing. */
    writing(_user: string): NonNullable<ArmTurn["own"]> {
        return [];
    }

    /** The names under which the harness shows its model the tools of the server that the arm gives it, where its file names them. */
    serverTools(): string[] {
        return [];
    }

    keyedTools(): string[] {
        const tools = ["lookup", "search"] as const;
        return tools.map((tool) => keyedToolName(this.spec.harness, tool));
    }

    /**
     * Runs `use` on the path of one of a keyed arm's two files, named through a descriptor of the directory
     * itself. The harness can write in its arm's root and the driver runs outside the sandbox, so a symbolic
     * link in the directory's place, or in the file's, ends the arm with the place's name: the driver's write
     * or read would else go where the link says.
     */
    private keyedFile<T>(name: string, use: (path: string) => T): T {
        const dir = openSync(this.keyedDir, constants.O_DIRECTORY | constants.O_NOFOLLOW);
        try {
            return use(`/proc/self/fd/${dir}/${name}`);
        } catch (error) {
            throw new Error(`${join(this.keyedDir, name)}: ${error}`);
        } finally {
            closeSync(dir);
        }
    }

    /**
     * Ends the arm where something else than a file of its own stands at one of `places` below its root, or than a
     * directory on the way there. The driver writes a session's set-up at each by its path, outside the sandbox, and the
     * harness of the session before could write in the root: a link of its making would lead the driver's write to another
     * arm or out of the run, and a pipe would hold it. No process of that session runs here any more.
     */
    protected checkPlaces(places: readonly string[]): void {
        for (const place of places) {
            const names = relative(this.ctx.root, place).split("/");
            if (names[0] === "..") throw new Error(`${place} is outside the arm`);
            for (const n of names.keys()) {
                const [at, isPlace] = [
                    join(this.ctx.root, ...names.slice(0, n + 1)),
                    n === names.length - 1,
                ];
                const found = lstatSync(at, { throwIfNoEntry: false });
                const isOwn = isPlace ? found?.isFile() && found.nlink === 1 : found?.isDirectory();
                if (found && !isOwn)
                    throw new Error(
                        `${at} is a link or no ${isPlace ? "file" : "directory"}, where the driver writes a session's set-up`,
                    );
            }
        }
    }

    /**
     * Appends the turn that `prompt` last ran to the log of a keyed arm; no other arm has one, and a
     * turn whose prompt reached no request was not lived. What the keyed tools returned stays out: it
     * copies rows of the log, and a search would find the copy ahead of the turn.
     */
    logTurn(turn: Omit<KeyedRow, "tools">): void {
        const lived = this.main.mainTurn(turn.id);
        if (this.spec.memory !== "keyed" || lived === undefined) return;
        const tools = lived.exchanges.filter(({ name }) => !this.keyedTools().includes(name));
        this.keyedFile(TURNS_FILE, (path) => appendRow(path, { ...turn, tools }));
    }

    /** The log of a keyed arm as it stands. */
    keyedLog(): Buffer {
        return this.keyedFile(TURNS_FILE, readUnlinked);
    }

    /** The calls that the server of a keyed arm has answered. */
    keyedCalls(): Buffer {
        return this.keyedFile(CALLS_FILE, readUnlinked);
    }

    /** Copies a keyed arm's call log to its results, whose own `calls.jsonl` holds the model calls. */
    saveCallLog(): void {
        if (this.spec.memory !== "keyed") return;
        const saved = join(this.ctx.resultsDir, "keyed-calls.jsonl");
        writeFileSync(saved, this.keyedCalls());
    }

    get connectionFile(): string {
        return connectionFilePath(this.hostDataDir);
    }

    /**
     * The daemon's PID from its record, once the process at that PID runs the recorded
     * executable and started when the record says; a PID can be reused, and every Eidnara arm
     * runs the same fixture binary. The start-time rule matches the stale-record cleanup's.
     */
    hostPid(): number | undefined {
        try {
            const record = JSON.parse(
                readFileSync(
                    join(managedSubtreePath(this.hostDataDir), "rust-e2e-pids.json"),
                    "utf8",
                ),
            ) as { createdAtMs: number; pids: Array<{ pid: number; executable: string }> };
            const entry = record.pids[0];
            if (!entry) return undefined;
            const exe = readlinkSync(`/proc/${entry.pid}/exe`).replace(/ \(deleted\)$/, "");
            if (exe !== entry.executable) return undefined;
            const startedAt = processStartTimeMs(entry.pid);
            const recordedSecond = Math.floor(record.createdAtMs / 1_000) * 1_000;
            if (startedAt === null || Math.abs(startedAt - recordedSecond) > START_TOLERANCE_MS)
                return undefined;
            return entry.pid;
        } catch {
            return undefined;
        }
    }

    /**
     * A harness that exited would turn every later turn into an error row, and an Eidnara arm
     * whose daemon exited would fail open for the rest of the run; either ends the arm. So does a
     * turn of a keyed arm whose first request lacked one of its two tools, since both harnesses go
     * on without a server that does not start in time. A turn that ended in `error` ahead of its
     * first request says nothing of the tools.
     */
    assertAlive(key: string, error?: string): void {
        const alive = (pid: number | undefined) => pid !== undefined && running(pid);
        // Between two prompts the driver `command` runs no process.
        if (this.spec.harness !== "command" && !alive(this.harnessPid())) {
            throw new Error(`the harness is not running after turn ${key}`);
        }
        if (runsEidnara(this.spec) && !alive(this.hostPid())) {
            throw new Error(`the host is not running after turn ${key}`);
        }
        const offered = this.main.mainTurn(key)?.offered;
        if (this.spec.memory !== "keyed" || (error !== undefined && offered === undefined)) return;
        const missing = this.keyedTools().filter((name) => !offered?.includes(name));
        if (missing.length > 0) throw new Error(`turn ${key} offered no ${missing.join(", ")}`);
    }

    setTurn(scope: TurnScope | null): void {
        if (scope?.turn)
            for (const gateway of [this.main, this.closure])
                gateway.typing(scope.key, scope.turn.user);
        this.main.scope = scope;
        this.closure.scope = scope && {
            ...scope,
            turn: null,
            probe: null,
            deadlineAt: Number.POSITIVE_INFINITY,
        };
    }

    abstract openSession(index: number): Promise<void>;
    abstract prompt(text: string, timeoutMs: number): Promise<PromptResult>;
    abstract closeSession(): Promise<void>;
    abstract harnessPid(): number | undefined;
    abstract harnessDataDirs(): string[];
    abstract sessionId(): string | null;

    diskBytes(): { harness: number; eidnara: number; closures: number; keyedLog: number } {
        return {
            harness: this.harnessDataDirs().reduce((sum, dir) => sum + treeBytes(dir), 0),
            // An arm without a daemon has none of these files, which count 0.
            eidnara: treeBytes(join(this.hostDataDir, "eidnara")),
            closures: treeBytes(join(this.hostDataDir, "harness-closures")),
            keyedLog: this.spec.memory === "keyed" ? this.keyedLog().length : 0,
        };
    }

    private indexFiles(): string[] {
        const scan = { cwd: this.hostDataDir, absolute: true };
        return INDEXES.flatMap((place) => [
            ...new Bun.Glob(`${place}/search.sqlite`).scanSync(scan),
        ]);
    }

    /** Each search index that stands: its place in the daemon's data, its size with its log's, and when it was made. */
    indexes(): { name: string; bytes: number; made: number }[] {
        if (!this.host) return [];
        return this.indexFiles().flatMap((path) => {
            const [file, log] = ["", "-wal"].map((suffix) =>
                statSync(`${path}${suffix}`, { throwIfNoEntry: false }),
            );
            const name = relative(this.hostDataDir, dirname(path));
            // One that went since it was listed stood at no look.
            return file
                ? [{ name, bytes: file.size + (log?.size ?? 0), made: file.birthtimeMs }]
                : [];
        });
    }

    private storeFiles(): string[] {
        const stores = join(this.hostDataDir, "eidnara/context");
        return [...STORES.map((name) => join(stores, name)), ...this.indexFiles()];
    }

    private isIndex(path: string): boolean {
        return !path.startsWith(join(this.hostDataDir, "eidnara/context"));
    }

    /** What the daemon's stores hold, whatever stands in their logs; a store that is not there throws. */
    storeSize(): number {
        return this.storeFiles().reduce((bytes, path) => {
            try {
                return bytes + databaseBytes(path);
            } catch (error) {
                // The daemon takes an index away behind its listing, and never a store.
                const isGone = (error as NodeJS.ErrnoException).code === "ENOENT";
                if (isGone && this.isIndex(path)) return bytes;
                throw error;
            }
        }, 0);
    }

    /** What the daemon's stores hold on disk by kind; a store that is not there throws. */
    storeBytes(): { file: number; wal: number; shm: number } {
        const paths = this.storeFiles();
        const sum = (suffix: string) =>
            paths.reduce((total, path) => {
                const stat = statSync(`${path}${suffix}`, {
                    throwIfNoEntry: suffix === "" && !this.isIndex(path),
                });
                return total + (stat?.size ?? 0);
            }, 0);
        return { file: sum(""), wal: sum("-wal"), shm: sum("-shm") };
    }

    /** Every teardown step runs; a harness or host that would not stop fails the arm afterwards. */
    async stop(): Promise<void> {
        const failures: unknown[] = [];
        // A session that ends here is one that failed, and its calls say why.
        const closed = this.closeSession().finally(() => this.saveCallLog());
        await closed.catch((error) => failures.push(error));
        await this.host?.stop().catch((error) => failures.push(error));
        await this.main.stop();
        await this.closure.stop();
        if (failures.length > 0) throw failures[0];
    }
}

/** The stop reasons of an assistant message of Pi's that is whole: one that is `pending` or `deferred` is not. */
const STOPS: unknown[] = ["stop", "length", "toolUse", "error", "aborted"];

/**
 * The answer and failure of an attempt of a Pi turn, read from the messages of its `agent_end`. It throws where the
 * record has no list of messages that each name their role, or where its last assistant message is absent or lacks a
 * list of blocks that each name their type, the text of a text block, a stop reason of a message that is whole, or
 * has an error that is no text: Pi ends every attempt with an assistant message. A message of another role than
 * `assistant` is no answer, whatever role it names and
 * whatever it holds: Pi sends messages of roles of its own and of its extensions.
 */
export function piOutcome(messages: unknown): Omit<PromptResult, "ms"> {
    const isWhole = ({ type, text }: Record<string, unknown>) =>
        typeof type === "string" && (type !== "text" || typeof text === "string");
    if (!Array.isArray(messages)) throw new RpcOutputError("Pi sent an agent_end with no messages");
    if (messages.some((m) => typeof m?.role !== "string"))
        throw new RpcOutputError("Pi sent an agent_end with a message of no role");
    // The final assistant message is the turn's result; an earlier message's text would stand
    // in for a response that was aborted or failed.
    const assistants = messages.filter((m) => m.role === "assistant");
    const last = assistants[assistants.length - 1];
    const content = last ? last.content : [];
    if (!Array.isArray(content) || !content.every(isWhole))
        throw new RpcOutputError(
            "Pi sent an agent_end with an answer's block of no type or no text",
        );
    const { stopReason, errorMessage = "" } = last ?? {};
    if (!STOPS.includes(stopReason) || typeof errorMessage !== "string")
        throw new RpcOutputError(
            "Pi sent an agent_end with no answer that has a stop reason and a text for its error",
        );
    const texts = content.filter(({ type }) => type === "text").map(({ text }) => text);
    const answer = texts.join("\n").trim();
    const stop =
        last?.stopReason === "error"
            ? String(last.errorMessage || "error")
            : last?.stopReason === "aborted"
              ? "aborted"
              : undefined;
    return { answer, ...(stop ? { error: stop } : {}) };
}

export function inheritedHarnessEnv(source: NodeJS.ProcessEnv): Record<string, string> {
    const env: Record<string, string> = {};
    for (const [k, v] of Object.entries(source)) {
        if (v === undefined || isSensitiveEnvKey(k) || k.startsWith("EIDNARA_") || k === "NODE_ENV")
            continue;
        env[k] = v;
    }
    return env;
}

/** Pi's stdout carried a record outside the RPC protocol, so the arm's result channel is corrupt. */
class RpcOutputError extends Error {}

/** Pi's own answer refused a command. */
class RefusedError extends Error {}

/** Pi's words for a prompt that it refuses while a compaction runs that an extension asked for. */
const COMPACTING = "while compaction is in progress";

export function piArmLaunch(
    spec: Pick<ArmSpec, "memory">,
    piInstall: string,
    modelRef = MODEL_REF,
): { args: string[]; switches: Record<string, string> } {
    const args = [
        piClosureEntrypoint(piInstall),
        "--mode",
        "rpc",
        "--no-extensions",
        "--no-skills",
        "--no-prompt-templates",
        "--no-themes",
    ];
    if (runsEidnara(spec)) args.push("--extension", PI_PLUGIN_ROOT);
    // Pi gives its model no guidance of Eidnara's, so nothing else there names the tool.
    if (spec.memory === "eidnara_no_notes") args.push("--exclude-tools", "eidnara_note");
    // `--no-extensions` turns Pi's own MCP client off with the rest.
    if (spec.memory === "keyed") args.push("--extension", "builtin:mcp");
    args.push("--model", modelRef);
    // The main process writes its cache for five minutes, the duration that the reports price.
    return {
        args,
        switches: {
            NODE_DISABLE_COMPILE_CACHE: "1",
            JITI_FS_CACHE: "false",
            PI_CACHE_RETENTION: "short",
        },
    };
}

export class PiArm extends Arm {
    private rpc: PiRpcProcess | null = null;
    private sid: string | null = null;
    readonly agentDir: string;
    readonly configDir: string;
    readonly dataDir: string;

    constructor(spec: ArmSpec, ctx: ArmContext) {
        super(spec, ctx);
        this.agentDir = join(ctx.root, "home/.pi/agent");
        this.configDir = join(ctx.root, "home/config");
        this.dataDir = join(ctx.root, "home/data");
        for (const d of [
            this.agentDir,
            this.configDir,
            this.dataDir,
            join(ctx.root, "home/cache"),
        ]) {
            mkdirSync(d, { recursive: true });
        }
    }

    private writeConfigs(): void {
        const settings = {
            packages: [],
            defaultProvider: "amazon-bedrock",
            defaultModel: this.model.id,
            enabledModels: [this.modelRef],
            compaction: { enabled: true },
            retry: { enabled: true },
            defaultThinkingLevel: "off",
            quietStartup: true,
            enableInstallTelemetry: false,
        };
        writeFileSync(join(this.agentDir, "settings.json"), JSON.stringify(settings, null, 2));
        const models = {
            providers: {
                "amazon-bedrock": {
                    baseUrl: this.main.h2Url,
                    models: [
                        {
                            id: this.model.id,
                            name: "Claude Opus 5.6 (eval)",
                            api: "bedrock-converse-stream",
                            reasoning: false,
                            input: ["text"],
                            contextWindow: this.model.contextTokens,
                            maxTokens: this.model.outputTokens,
                            cost: PRICE,
                        },
                    ],
                },
            },
        };
        writeFileSync(join(this.agentDir, "models.json"), JSON.stringify(models, null, 2));
        if (runsEidnara(this.spec)) {
            const path = join(this.configDir, "eidnara", "eidnara.jsonc");
            mkdirSync(join(this.configDir, "eidnara"), { recursive: true });
            writeFileSync(path, JSON.stringify(eidnaraUserConfig(this), null, 2));
        }
        if (this.spec.memory === "keyed") {
            const [command, ...args] = this.keyedCommand();
            // Pi declares a `direct` tool to the model and holds the first prompt up to 10 s for its server.
            const mcpServers = { [KEYED_SERVER]: { command, args, exposure: "direct" } };
            writeFileSync(join(this.agentDir, "mcp.json"), JSON.stringify({ mcpServers }, null, 2));
        }
    }

    async openSession(_index: number): Promise<void> {
        const own = ["settings.json", "models.json", "mcp.json"];
        const places = own.map((name) => join(this.agentDir, name));
        this.checkPlaces([...places, join(this.configDir, "eidnara/eidnara.jsonc")]);
        this.writeConfigs();
        const { args, switches } = piArmLaunch(this.spec, ensurePiInstall(), this.modelRef);
        const env = inheritedHarnessEnv(process.env);
        Object.assign(env, DUMMY_AWS, {
            HOME: join(this.ctx.root, "home"),
            PI_CODING_AGENT_DIR: this.agentDir,
            XDG_CONFIG_HOME: this.configDir,
            XDG_DATA_HOME: this.dataDir,
            XDG_CACHE_HOME: join(this.ctx.root, "home/cache"),
            EIDNARA_LOG_PATH: join(this.ctx.root, "eidnara.log"),
            PI_OFFLINE: "1",
            PI_SKIP_VERSION_CHECK: "1",
            ...switches,
        });
        env.PATH = sandboxPath(this.spec);
        const node = join(nodeRoot(), "bin/node");
        const [command, argv] = this.ctx.sandboxDir
            ? [
                  ensureSandboxScript(this.ctx.sandboxDir),
                  [...sandboxKeep(this.spec, this.ctx.root), "--", node, ...args],
              ]
            : [node, args];
        const child = spawn(command, argv, {
            cwd: this.ctx.workdir,
            env,
            stdio: ["pipe", "pipe", "pipe"],
        });
        this.rpc = new PiRpcProcess(child, new PiRpcProtocol(), { stderrLimit: 20_000 });
        await Bun.sleep(300);
        const state = await this.command<{ sessionId?: string }>("get_state", {}, 120_000);
        this.sid = state.sessionId ?? null;
    }

    private async command<T>(
        method: string,
        params: Record<string, unknown>,
        timeoutMs: number,
        onResponse?: (answer: { success: boolean; data?: unknown }) => void,
    ): Promise<T> {
        const rpc = this.rpc;
        if (!rpc) throw new Error("pi not running");
        const response = await rpc.sendCommand<T>(method, params, { timeoutMs, onResponse });
        if (typeof response.success !== "boolean")
            throw new RpcOutputError(`Pi answered ${method} and did not say whether it succeeded`);
        if (response.success === false)
            throw new RefusedError(`${method} failed: ${JSON.stringify(response)}`);
        return response.data as T;
    }

    /**
     * Sends one prompt and waits until Pi has settled the run that it started for it. The row is what the run's last
     * attempt came to, with the time of that attempt's `agent_end`; a timeout where the deadline stopped the turn, with
     * the time until Pi had settled behind the abort; Pi's refusal of the prompt; or an error for a prompt that an
     * extension handled. A prompt that Pi refuses for a compaction goes out again inside the deadline and is no row by
     * itself. It throws, and the arm ends, where Pi does not stop behind its abort, where the channel to Pi breaks or Pi
     * is gone, and where a record of Pi's lacks what its documents put there.
     */
    async prompt(text: string, timeoutMs: number): Promise<PromptResult> {
        const rpc = this.rpc as PiRpcProcess;
        const started = performance.now();
        const cancel = new AbortController();
        // The schedule below ends every wait, so none expires by itself.
        const waitMs = longestWaitMs(timeoutMs);
        const next = (label: string, isIt = ({ type }: PiRpcEvent) => type === label) => {
            const opts = { timeoutMs: waitMs, label, signal: cancel.signal };
            const wait = rpc.waitForEvent(isIt, opts);
            wait.catch(() => undefined);
            return wait;
        };
        // The abort's request stays open for as long as the turn can last, so that its answer, which Pi gives once it is
        // idle, is no answer to no request in a turn behind this one.
        const stop = { abort: () => this.command("abort", {}, waitMs), drainMs: DRAIN_MS };
        // A retry or a recovery is one more attempt of the run, and `last` is what the last attempt came to, once it ended.
        let last: PromptResult | undefined;
        let isTaken = false;
        let isActive = false;
        let isCut = false;
        let mayRerun = false;
        let isOverdue = false;
        let isTimeout = false;
        const marks: Pick<PromptResult, "cutAttempts" | "lateEvents" | "refusedSends"> = {};
        const settled = next("agent_settled", ({ type = "", messages, willRetry, reason }) => {
            // Pi says that it took the prompt ahead of its run's `agent_start`, so a run's record ahead of that word, or
            // behind it and ahead of that start, is of another run, and so is an `agent_end` while no attempt runs. An
            // answer that reaches here is one to no request that is open.
            const isOfARun = ["agent_start", "agent_end", "agent_settled"].includes(type);
            const isRunning = isActive || type === "agent_start";
            const isOwn = isTaken && (isRunning || (!!last && type === "agent_settled"));
            if (type === "response" || (isOfARun && !isOwn)) {
                marks.lateEvents = (marks.lateEvents ?? 0) + 1;
                return false;
            }
            // Pi compacts for an overflow behind an attempt that failed or was cut, and then runs the turn again, unless
            // the compaction's end says that it does not.
            const isFailed = isCut || !!last?.error;
            const isRecovery = isTaken && isFailed && reason === "overflow";
            const reruns = type === "agent_start" || (isRecovery && type === "compaction_start");
            if (type === "agent_start") {
                isActive = true;
                if (isCut) marks.cutAttempts = (marks.cutAttempts ?? 0) + 1;
                last = undefined;
            } else if (type === "agent_end") {
                isActive = false;
                last = { ms: performance.now() - started, ...piOutcome(messages) };
                const said = (messages as PiRpcEvent[])
                    .filter((m) => m.role === "assistant")
                    .at(-1);
                isCut = said?.stopReason === "length";
                mayRerun = willRetry === true;
            } else if (isRecovery && type.startsWith("compaction_"))
                mayRerun = reruns || willRetry === true;
            // Pi answers an abort at once where the prompt's run has yet to start, and starts it all the same.
            if (isOverdue && reruns) {
                isTimeout = true;
                stop.abort().catch(() => undefined);
            }
            return type === "agent_settled";
        });
        /** The row of a prompt for which Pi started no run. Pi can run all the same, and the next prompt waits for it. */
        const unrun = (error: string) => {
            last = { answer: "", ms: performance.now() - started, error };
            return this.idle(next, waitMs);
        };
        /** A wait for the end of an attempt of the prompt's own run, which the wait for Pi to settle has read by then. */
        const ended = () =>
            next("agent_end", ({ type }) => isTaken && !!last && type === "agent_end");
        /** Sends the prompt until Pi takes it, and waits until Pi has settled its run or, where it started none, is idle. */
        const live = async (): Promise<void> => {
            const compacted = next("compaction_end");
            let taken: { disposition?: string } | undefined;
            try {
                taken = await this.command("prompt", { message: text }, waitMs, (answer) => {
                    const { disposition } = (answer.data ?? {}) as { disposition?: string };
                    isTaken = answer.success && disposition === "started";
                });
            } catch (error) {
                if (!(error instanceof RefusedError)) throw error;
                if (!error.message.includes(COMPACTING)) return unrun(String(error).slice(0, 2000));
                marks.refusedSends = (marks.refusedSends ?? 0) + 1;
                // Pi takes prompts again at this event, which an abort of the compaction brings too.
                await compacted;
                return isOverdue ? undefined : live();
            }
            if (taken?.disposition === "started") return void (await settled);
            if (taken?.disposition !== "handled")
                throw new RpcOutputError("Pi answered a prompt and named no disposition");
            return unrun("Pi started no run: an extension handled the prompt");
        };
        const work = live();
        try {
            if (!(await within(work, timeoutMs)).done) {
                isOverdue = true;
                // What ended in time stands, and Pi gets a deadline behind it to settle. An attempt is not the last one
                // where Pi has said that it runs the turn again, and an attempt that starts past here makes a timeout too.
                isTimeout = isActive || mayRerun || !last;
                // An attempt that runs is drained behind its abort. Where the last one has ended, the abort stops what Pi
                // was about to run, and Pi gets its deadline to settle as it does behind an answer.
                if (isTimeout && (isActive || !last))
                    await stopWithin(Promise.race([work, ended()]), stop);
                else if (isTimeout) stop.abort().catch(() => undefined);
                const settling = isTimeout || !last ? 0 : performance.now() - started - last.ms;
                await settleWithin(work, timeoutMs - settling, stop);
            }
            const ms = performance.now() - started;
            await work;
            // A line outside the RPC protocol on Pi's stdout, during startup or this turn, means
            // the plugin or the CLI broke the channel the arm reads its results through.
            const malformed = rpc.getMalformedLines();
            if (malformed.length > 0) {
                throw new RpcOutputError(
                    `Pi wrote ${malformed.length} line(s) outside the RPC protocol: ${malformed[0]?.slice(0, 200)}`,
                );
            }
            // A cut attempt that no other followed is counted here: the deadline came in what Pi did behind it.
            if (isTimeout && isCut && last) marks.cutAttempts = (marks.cutAttempts ?? 0) + 1;
            if (isTimeout) return { answer: "", ms, error: "timeout", timedOut: true, ...marks };
            if (!last) throw new RpcOutputError("Pi settled a run and sent no agent_end of it");
            return { ...last, ...marks };
        } catch (error) {
            if (error instanceof StillRunningError || error instanceof RpcOutputError) throw error;
            // A rejected turn can also leave the channel corrupt; the same check applies.
            const malformed = rpc.getMalformedLines();
            if (malformed.length > 0) {
                throw new RpcOutputError(
                    `Pi wrote ${malformed.length} line(s) outside the RPC protocol: ${malformed[0]?.slice(0, 200)}`,
                );
            }
            // A Pi that answers no more on its channel may still run, and one that is gone ends the arm by its own error.
            // What Pi refuses beside a prompt leaves unknown what it does.
            throw error;
        } finally {
            cancel.abort();
        }
    }

    /** Waits until Pi neither runs nor compacts by its own word: a handled prompt promises no `agent_settled`. */
    private async idle(next: (type: string) => Promise<unknown>, waitMs: number): Promise<void> {
        const change = Promise.race([next("agent_settled"), next("compaction_end")]);
        change.catch(() => undefined);
        const state = await this.command<Record<string, unknown> | undefined>(
            "get_state",
            {},
            waitMs,
        );
        const busy = [state?.isStreaming, state?.isCompacting];
        if (busy.some((is) => typeof is !== "boolean"))
            throw new RpcOutputError("Pi answered get_state and did not say whether it runs");
        if (busy.includes(true)) return change.then(() => this.idle(next, waitMs));
    }

    async closeSession(): Promise<void> {
        const rpc = this.rpc;
        if (!rpc) return;
        this.rpc = null;
        const { child } = rpc;
        if (child.exitCode !== null || child.signalCode !== null) return;
        child.stdin?.end();
        if (child.pid !== undefined) await stopOwnedTree(child.pid, 10_000);
        // A Pi process that survives its SIGKILL fails the arm; stop() reports it.
        await rpc.shutdown(5_000);
    }

    harnessPid(): number | undefined {
        return this.rpc?.child.pid;
    }

    harnessDataDirs(): string[] {
        return [join(this.agentDir, "sessions")];
    }

    sessionId(): string | null {
        return this.sid;
    }

    stderrTail(): string {
        return (this.rpc?.getStderr() ?? "").slice(-4000);
    }
}

interface OpencodePromptResponse {
    error?: unknown;
    data?: { parts?: Array<Record<string, unknown>>; info?: Record<string, unknown> };
}

export class OpencodeArm extends Arm {
    private oc: SpawnedOpencode | null = null;
    private servePid: number | undefined;
    private client: any = null;
    private sid: string | null = null;
    private env: { configDir: string; dataDir: string; cacheDir: string; workdir: string };

    constructor(spec: ArmSpec, ctx: ArmContext) {
        super(spec, ctx);
        const base = join(ctx.root, "home");
        this.env = {
            configDir: join(base, "config"),
            dataDir: join(base, "data"),
            cacheDir: join(base, "cache"),
            workdir: ctx.workdir,
        };
        for (const d of [this.env.configDir, this.env.dataDir, this.env.cacheDir])
            mkdirSync(d, { recursive: true });
    }

    async openSession(_index: number): Promise<void> {
        const extra: Record<string, unknown> = {
            model: this.modelRef,
            small_model: this.modelRef,
            share: "disabled",
        };
        if (!runsEidnara(this.spec)) {
            extra.plugin = [];
            extra.compaction = { auto: true, prune: true };
        }
        if (this.spec.memory === "keyed") {
            const server = { type: "local", command: this.keyedCommand(), enabled: true };
            extra.mcp = { [KEYED_SERVER]: server };
        }
        const sbin = join(this.ctx.root, "sbin");
        // The daemon's settings are written under the second name of two where a file of that name stands alone.
        const own = ["opencode.json", "eidnara/eidnara.jsonc", "eidnara/eidnara.json"];
        const places = own.map((name) => join(this.env.configDir, name));
        const launcher = join(sbin, "opencode");
        this.checkPlaces([...places, launcher]);
        mkdirSync(sbin, { recursive: true });
        // An old one keeps its mode, and one that does not run would leave the start to the PATH's own, with no sandbox.
        rmSync(launcher, { force: true });
        const binary = opencodeBinary();
        const launch = this.ctx.sandboxDir
            ? `exec ${ensureSandboxScript(this.ctx.sandboxDir)} ${sandboxKeep(this.spec, this.ctx.root).join(" ")} -- ${binary} "$@"`
            : `exec ${shellQuote(binary)} "$@"`;
        writeFileSync(launcher, `#!/bin/sh\nexport PATH=${sandboxPath(this.spec)}\n${launch}\n`, {
            mode: 0o755,
        });
        this.oc = await spawnOpencode({
            binary: launcher,
            mockProviderURL: this.main.http1Url,
            existingEnv: this.env,
            // An Eidnara arm brings its own host and no other arm has one.
            provisionHost: false,
            modelContextLimit: this.model.contextTokens,
            modelOutputLimit: this.model.outputTokens,
            modelId: this.model.id,
            bedrock: {
                baseURL: this.main.http1Url,
                region: DUMMY_AWS.AWS_REGION,
                model: this.model.id,
                anthropicSentinelURL: this.main.http1Url,
            },
            openCodeConfigExtra: extra,
            ...(runsEidnara(this.spec)
                ? {
                      eidnaraConfig: eidnaraUserConfig(this),
                      userHostConnectionFile: this.connectionFile,
                  }
                : {}),
            extraEnv: {
                ...DUMMY_AWS,
                // The catalog compiled into the pinned OpenCode is older than MODEL. A refresh in the
                // background, or a catalog that the caller's environment names, would change the model's
                // reasoning settings between sessions. /dev/null holds no catalog that parses, and this
                // server on 1.19.6 then reads the compiled one.
                OPENCODE_DISABLE_MODELS_FETCH: "1",
                OPENCODE_MODELS_PATH: "/dev/null",
                // OpenCode asks npm's registry at its first start in an arm and installs packages that no arm loads:
                // an arm that waits for them lives by what the registry serves in that minute. With the member the
                // start fetches nothing there and can install only what npm's cache already holds, the caller's
                // cache where its environment names one. The member stands in the environment of `opencode
                // serve`, so every process that the arm starts has it for the arm's whole life, a task's own `npm`
                // or `npx` among them, which then read npm's cache alone; those of a Pi arm do not. It is a setting
                // of npm's, which a command's own word on it overrides, and it closes no network. Where the
                // caller's npm user and global configuration name one file, npm's load throws, OpenCode goes on
                // with no npm options, and the switch then does nothing.
                npm_config_offline: "true",
                HOME: join(this.ctx.root, "home"),
                XDG_STATE_HOME: join(this.ctx.root, "home/state"),
                EIDNARA_LOG_PATH: join(this.ctx.root, "eidnara.log"),
                PATH: `${sbin}:${process.env.PATH ?? ""}`,
            },
        });
        const sdk = await import("@opencode-ai/sdk");
        this.client = sdk.createOpencodeClient({ baseUrl: this.oc.url });
        const created = await this.client.session.create({
            query: { directory: this.ctx.workdir },
        });
        if (!created.data)
            throw new Error(`session.create failed: ${JSON.stringify(created.error)}`);
        this.sid = created.data.id;
    }

    async prompt(text: string, timeoutMs: number): Promise<PromptResult> {
        const started = performance.now();
        const client = this.client;
        const sid = this.sid;
        try {
            const outcome = await settleWithin<OpencodePromptResponse>(
                client.session.prompt({
                    path: { id: sid },
                    body: {
                        model: { providerID: "amazon-bedrock", modelID: this.model.id },
                        parts: [{ type: "text", text }],
                    },
                }),
                timeoutMs,
                { abort: () => client.session.abort({ path: { id: sid } }), drainMs: DRAIN_MS },
            );
            const ms = performance.now() - started;
            if (outcome.timedOut) return { answer: "", ms, error: "timeout", timedOut: true };
            const result = outcome.value;
            if (result.error)
                return { answer: "", ms, error: JSON.stringify(result.error).slice(0, 2000) };
            const parts = (result.data?.parts ?? []) as Array<Record<string, unknown>>;
            const answer = parts
                .filter((p) => p.type === "text" && !p.synthetic)
                .map((p) => String(p.text))
                .join("\n");
            const info = result.data?.info as Record<string, unknown> | undefined;
            const error = info?.error ? JSON.stringify(info.error).slice(0, 2000) : undefined;
            return { answer, ms, ...(error ? { error } : {}) };
        } catch (error) {
            if (error instanceof StillRunningError) throw error;
            return {
                answer: "",
                ms: performance.now() - started,
                error: String(error).slice(0, 2000),
            };
        }
    }

    async closeSession(): Promise<void> {
        const oc = this.oc;
        const pid = this.harnessPid();
        this.oc = null;
        this.client = null;
        this.servePid = undefined;
        if (!oc) return;
        if (pid !== undefined) await stopOwnedTree(pid, 10_000);
        await oc.kill();
    }

    /** The `opencode serve` process for this arm's port, in the tree of the process that the arm started. */
    harnessPid(): number | undefined {
        if (!this.oc) return undefined;
        const port = String(this.oc.port);
        const serves = (pid: number): boolean => {
            try {
                const cmd = readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0");
                return cmd.includes("serve") && cmd.includes(port);
            } catch {
                return false;
            }
        };
        if (this.servePid !== undefined && serves(this.servePid)) return this.servePid;
        const started = this.oc.pid;
        const tree = started === undefined ? [] : [started, ...descendants(started)];
        this.servePid = tree.find(serves);
        return this.servePid;
    }

    harnessDataDirs(): string[] {
        return [join(this.env.dataDir, "opencode")];
    }

    sessionId(): string | null {
        return this.sid;
    }
}

export function makeArm(spec: ArmSpec, ctx: ArmContext): Arm {
    return spec.harness === "pi" ? new PiArm(spec, ctx) : new OpencodeArm(spec, ctx);
}

export function armRoot(base: string, name: string): string {
    const dir = join(base, name);
    mkdirSync(dir, { recursive: true, mode: 0o700 });
    return realpathSync(dir);
}

export const DEFAULT_ROOT = join(tmpdir(), "ab-eval");
