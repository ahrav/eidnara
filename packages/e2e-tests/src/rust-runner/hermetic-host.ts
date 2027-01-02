/**
 * Builds, starts, controls, and tears down the `direct_host_fixture` example from `crates/daemon`,
 * the directly composed host OpenCode's rust transform mode connects to during e2e runs.
 */

import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import {
    appendFileSync,
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
} from "node:fs";
import { createConnection, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import {
    type CompactionTiming,
    summarizeCompactionTiming,
} from "@eidnara/opencode/shared/compaction-timing";
import type { BindIdentity, HostClient } from "@eidnara/opencode/shared/host-client";
import { MODEL_EXECUTION_PROVIDERS } from "@eidnara/opencode/shared/host-client/credential-fingerprint";
import {
    connectionFilePath,
    managedSubtreePath,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import { probeCapabilities } from "@eidnara/shm-native";
import { within } from "../ab-eval/deadline";
import { publishJsonAtomically, requireOwnedPath } from "../atomic-publish";
import { waitForChildExit } from "../process-exit";
import { writeUserFile } from "../user-file";
import {
    cargoBuildExampleArgs,
    type DaemonExample,
    DIRECT_HOST_FIXTURE,
    invalidOverrideMessage,
    missingExampleTargets,
    prebuiltOverride,
    workspaceExampleBinary,
} from "./daemon-examples";
import { CONTROL_FILE } from "./data-root";
import { dialDaemon } from "./dial";
import { nameLeft, noteFixtureRoot, reasonToLeave, removeFixtureRoot } from "./fixture-root";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");
const PID_FILE = "rust-e2e-pids.json";
const MAX_LINE_BYTES = 64 * 1024;
const MAX_LOG_BYTES = 256 * 1024;
const STALE_PID_AGE_MS = 30 * 60 * 1_000;
/** How far the start of a recorded process, which `ps` tells in whole seconds, may lie from its record's time. */
export const START_TOLERANCE_MS = 5_000;
const SIGNAL_STATE_TIMEOUT_MS = 2_000;
const SIGNAL_STATE_POLL_MS = 10;
const EXPECTED_CATALOG = ["context", "local_embeddings", "model_execution"] as const;

interface RustE2ePidFile {
    createdAtMs: number;
    /** The user whose fixture wrote the record. */
    ownerUid: number | undefined;
    /** The process that started the fixture. Its start tells it from a later process under the same pid. */
    holder: { pid: number; startTicks: number | null };
    pids: Array<{ pid: number; role: "host-runtime"; executable: string }>;
}

export interface RustModePrereqs {
    ok: boolean;
    skipReason?: string;
}

export interface BackendCounters {
    started: number;
    completed: number;
    blocked: number;
    released: number;
    failed: number;
    cancelled: number;
    /** Frames a recording cassette refused as carrying a secret-shaped span; zero without a recording. */
    cassetteRefused: number;
}

interface ReadyRecord {
    status: "ready";
    catalog: ["context", "local_embeddings", "model_execution"];
}

/** One scenario's binding as the fixture's case script recorded it. */
export interface ScriptBinding {
    scenario: string;
    source: string;
    start: number;
    end: number;
    /** The first presented ordinal the binding left for a later firing, when there was one. */
    unprocessedFrom: number | null;
    /** SHA-256 of the exact answer text the fixture returned. */
    outputSha256: string;
}

/** The fixture's case script: its queue and how its entries were consumed. */
export interface ScriptStatus {
    corpusSha256: string;
    armed: boolean;
    remaining: number;
    bound: number;
    /** Delivered `filler` answers of compact fixture-authored segments. */
    filled: number;
    mismatched: number;
    exhausted: number;
    /** The importance the fixture gives filler and lead-in segments, and echo segments. */
    fillerImportance: number;
    echoImportance: number;
    bindings: ScriptBinding[];
}

/** One native corpus record: its role and its parts, as the corpus spells them. */
export interface ScriptMessage {
    info: { role: "user" | "assistant" } & Record<string, unknown>;
    parts: ({ id: string; type: string } & Record<string, unknown>)[];
}

/** The native records of a scenario's source and the probes that locate a raw leak of them. */
export interface ScriptSource {
    corpusSha256: string;
    case: string;
    scenario: string;
    source: string;
    messages: ScriptMessage[];
    /** Leading characters of every text block and settled tool output long enough to locate. */
    leakProbes: string[];
    /** The case's eligible memory examples. */
    memoryExamples: { id: string; category: string; text: string }[];
}

/** The kernel admission events the fixture's `memory-admission` control records. */
export type MemoryAdmissionEvent = "code_observed" | "explicit_reject" | "quarantine";

/** The kernel's admission decision for one recorded event. */
/**
 * One pass's auto-search decision: the hint frozen for `blockId` with the candidate rows the
 * ranking saw, matched, and selected, or the reason it skipped.
 */
export type UserHintPass =
    | {
          pass: "decided";
          blockId: string;
          hintText: string;
          window: number[];
          matched: number[];
          selected: number[];
      }
    | { pass: "skipped"; reason: string };

export interface MemoryAdmission {
    effectiveMaturity: string;
    disposition: string;
    visibility: string;
}

/** One selected read as `review.read` answers it. */
type ReviewRead = Record<string, unknown> & {
    causal_identity: string;
    proposal: Record<string, unknown>;
};

/** What the review command must read back after the fixture's `review-witness` control. */
export interface ReviewWitness {
    /** The originating decision's exact tokens as the selector read them. */
    target: {
        object_id: string;
        source_revision: number;
        known_as_of: number;
        commit_token: number;
    };
    /** The evidence under the two fixture forms. */
    evidence: string[];
    /** The project's completed outcomes as the ledger lists them, in the shape of `review.list` items. */
    outcomes: Record<string, unknown>[];
    /** Each fixture job's selected read and the evidence its causal inputs require. */
    fixture: { read: ReviewRead; requiredEvidence: string[] }[];
    /** Each production job's causal identity. */
    production: string[];
    providerRequests: number;
    providerConnections: number;
    productionAttempts: number;
}

type ControlCommand =
    | "backend-success"
    | "block-next-call"
    | "release-blocked-call"
    | "typed-failure"
    | "counters"
    | "history-summarizer-live"
    | "block-order-judging-live"
    | "script-cases"
    | "script-status"
    | "script-source"
    | "memory-admission"
    | "memory-seed"
    | "user-hint-outcome"
    | "review-witness"
    | "live-source-descriptors"
    | "source-capture-report"
    | "held-captures"
    | "review-drain"
    | "graceful-shutdown";

type PendingControl = {
    command: ControlCommand;
    resolve: (value: unknown) => void;
    reject: (error: Error) => void;
    timer: ReturnType<typeof setTimeout>;
};

/** When the process at `pid` started, in epoch milliseconds, read from `ps`; `null` without a live process, or where `ps` could not run. */
export function processStartTimeMs(pid: number): number | null {
    const result = spawnSync("ps", ["-o", "lstart=", "-p", String(pid)], {
        encoding: "utf8",
        // `ps` tells the time of its own zone, which under `bun test` is not the zone `Date.parse` reads in.
        env: { ...process.env, LC_ALL: "C", TZ: "UTC" },
        stdio: ["ignore", "pipe", "ignore"],
    });
    if (result.status !== 0 || typeof result.stdout !== "string") return null;
    const startedAt = Date.parse(`${result.stdout.trim()} UTC`);
    return Number.isFinite(startedAt) ? startedAt : null;
}

function processExecutable(pid: number): string | null {
    try {
        return realpathSync(`/proc/${pid}/exe`);
    } catch {
        const result = spawnSync("ps", ["-o", "command=", "-p", String(pid)], {
            encoding: "utf8",
            stdio: ["ignore", "pipe", "ignore"],
        });
        if (result.status !== 0 || typeof result.stdout !== "string") return null;
        const command = result.stdout.trim().split(/\s+/, 1)[0];
        if (!command) return null;
        try {
            return realpathSync(command);
        } catch {
            return null;
        }
    }
}

/** The fields of `/proc/<pid>/stat` from the state on; `null` where no such process is. */
function processStat(pid: number): string[] | null {
    let stat: string;
    try {
        stat = readFileSync(`/proc/${pid}/stat`, "utf8");
    } catch (error) {
        if (existsSync(`/proc/${pid}`)) throw error;
        return null;
    }
    // The parenthesized `comm` field can contain spaces and parentheses.
    // The state field is the first token after the last `)`.
    return stat
        .slice(stat.lastIndexOf(")") + 1)
        .trim()
        .split(/\s+/);
}

/**
 * When the process at `pid` started, in clock ticks since boot, which no step of the wall clock moves. `null` without a
 * process, and for one that has ended and waits for its parent.
 */
export function processStartTicks(pid: number): number | null {
    const stat = processStat(pid);
    return stat === null || stat[0] === "Z" ? null : Number(stat[19]);
}

/** `T` is stopped; every other state is not stopped. `null` means that no such process is. */
function processStopped(pid: number): boolean | null {
    const stat = processStat(pid);
    return stat && stat[0] === "T";
}

/**
 * `waitForProcessState` polls for the expected state after SIGSTOP or SIGCONT.
 * Signal delivery is asynchronous.
 * A state read immediately after `kill` can observe the previous process state.
 *
 * The timeout resolves so a state-confirmation failure does not mask the drill result.
 * Timing out while confirming the process state would report a harness failure instead of a mechanism failure.
 * The function resolves when the process state is unobservable so a harness failure does not mask the drill result.
 */
async function waitForProcessState(pid: number, stopped: boolean): Promise<void> {
    const deadline = Date.now() + SIGNAL_STATE_TIMEOUT_MS;
    for (;;) {
        const observed = processStopped(pid);
        if (observed === null || observed === stopped) return;
        if (Date.now() >= deadline) return;
        await new Promise((resolvePoll) => setTimeout(resolvePoll, SIGNAL_STATE_POLL_MS));
    }
}

function isStaleRustE2ePidRecord(createdAtMs: number, nowMs: number): boolean {
    return (
        Number.isFinite(createdAtMs) &&
        createdAtMs <= nowMs &&
        nowMs - createdAtMs >= STALE_PID_AGE_MS
    );
}

/**
 * Throws, with the reason, unless the record at `pidPath` is a file of this user in directories of this user, from the
 * entry of `scanned` down, with a data root that no other user can write. No other user can have put such a record there.
 */
function requireOwnRecordFile(pidPath: string, dataRoot: string, scanned: string): void {
    requireOwnedPath(dirname(pidPath), scanned);
    if ((lstatSync(dataRoot).mode & 0o022) !== 0) {
        throw new Error(`${dataRoot} can be written by others`);
    }
    const stat = lstatSync(pidPath);
    if (stat.isSymbolicLink()) throw new Error("it is a symbolic link");
    if (!stat.isFile() || stat.uid !== process.getuid?.()) {
        throw new Error("it is not a file owned by this user");
    }
    if ((stat.mode & 0o022) !== 0) throw new Error("it can be written by others");
    if (stat.size > MAX_LINE_BYTES) throw new Error("it is too large");
}

/**
 * Whether the sweep acts on `record`: it is stale and the process that started its fixture is gone. Throws, with the
 * reason, where the record does not name this user as its owner, a holder and its processes.
 */
function isAbandonedRecord(record: RustE2ePidFile | null, nowMs: number): boolean {
    if (typeof record?.ownerUid !== "number") throw new Error("it names no owner");
    if (record.ownerUid !== process.getuid?.()) throw new Error(`it is of user ${record.ownerUid}`);
    const { holder } = record;
    if (
        !(Number.isSafeInteger(holder?.pid) && holder.pid > 0 && Number.isFinite(holder.startTicks))
    ) {
        throw new Error("it names no holder");
    }
    if (!Array.isArray(record.pids)) throw new Error("it names no processes");
    return (
        isStaleRustE2ePidRecord(record.createdAtMs, nowMs) &&
        processStartTicks(holder.pid) !== holder.startTicks
    );
}

/**
 * Whether the process of `entry` runs: under its pid, started at its record's time, with its executable. Throws where
 * `ps` tells no start of a process that is there, since that shows neither.
 */
function runsAsRecorded(entry: RustE2ePidFile["pids"][number], createdAtMs: number): boolean {
    if (
        !Number.isInteger(entry?.pid) ||
        entry.pid <= 0 ||
        entry.role !== "host-runtime" ||
        typeof entry.executable !== "string"
    ) {
        return false;
    }
    const startedAt = processStartTimeMs(entry.pid);
    if (startedAt === null) {
        if (processStartTicks(entry.pid) === null) return false;
        throw new Error(`the start of process ${entry.pid} cannot be read`);
    }
    const recordedSecond = Math.floor(createdAtMs / 1_000) * 1_000;
    return (
        Math.abs(startedAt - recordedSecond) <= START_TOLERANCE_MS &&
        processExecutable(entry.pid) === entry.executable
    );
}

function readRecord(pidPath: string): RustE2ePidFile {
    try {
        return JSON.parse(readFileSync(pidPath, "utf8"));
    } catch (error) {
        throw error instanceof SyntaxError ? new Error("it is no JSON") : error;
    }
}

/**
 * Refuses a data root whose host still runs. A start there would put its own record in place of that host's, and a stop
 * of it would remove the root under the host.
 */
function requireNoHostOn(dataDir: string): void {
    const pidPath = join(managedSubtreePath(dataDir), PID_FILE);
    if (!existsSync(pidPath)) return;
    const { createdAtMs, pids } = readRecord(pidPath);
    if (pids.some((entry) => runsAsRecorded(entry, createdAtMs))) {
        throw new Error(`a fixture's host runs on ${dataDir}`);
    }
}

/** Whether an entry stands at `path`, also a link that leads nowhere. */
function entryStands(path: string): boolean {
    try {
        lstatSync(path);
        return true;
    } catch {
        return false;
    }
}

/** Runs `act` on the record at `pidPath`, where there is one. A record at which it throws is named with the reason. */
function onRecord(pidPath: string, act: () => void): void {
    if (!entryStands(pidPath)) return;
    try {
        act();
    } catch (error) {
        // A fixture that stops takes its record away.
        if (entryStands(pidPath)) nameLeft(pidPath, (error as Error).message);
    }
}

/**
 * Ends the processes that the fixtures of this user's dead runs left and removes their records. A record that is not
 * shown to be this user's is left and named, again at each start until its directory is removed by hand. One whose run
 * lives is left, and no process that it names is ended for another record.
 */
function reapRecordedRustProcesses(scanned = resolve(tmpdir()), nowMs = Date.now()): void {
    let dataRoots: string[];
    try {
        dataRoots = readdirSync(scanned, { withFileTypes: true })
            .filter((entry) => entry.isDirectory() && entry.name.startsWith("opencode-e2e-"))
            .map((entry) => join(scanned, entry.name, "data"))
            .sort();
    } catch {
        return;
    }
    const held = new Set<number>();
    const abandoned: Array<{ pidPath: string; record: RustE2ePidFile }> = [];
    for (const dataRoot of dataRoots) {
        const pidPath = join(managedSubtreePath(dataRoot), PID_FILE);
        onRecord(pidPath, () => {
            requireOwnRecordFile(pidPath, dataRoot, scanned);
            const record = readRecord(pidPath);
            if (isAbandonedRecord(record, nowMs)) abandoned.push({ pidPath, record });
            else for (const entry of record.pids) held.add(entry?.pid);
        });
    }
    for (const { pidPath, record } of abandoned) {
        onRecord(pidPath, () => {
            for (const entry of record.pids) {
                if (held.has(entry?.pid) || !runsAsRecorded(entry, record.createdAtMs)) continue;
                try {
                    process.kill(entry.pid, "SIGKILL");
                } catch (error) {
                    // The process can exit between the identity check and the signal.
                    if ((error as NodeJS.ErrnoException).code !== "ESRCH") throw error;
                }
            }
            rmSync(pidPath, { force: true });
        });
    }
}

export function detectRustModePrereqs(): RustModePrereqs {
    if (process.platform === "win32") {
        return {
            ok: false,
            skipReason: "direct host fixture requires Unix sockets",
        };
    }
    // `ModelExecutionComponent.initialize` rejects non-Linux targets because crash-ownership records and sweeps read `/proc` process identity.
    if (process.platform !== "linux") {
        return {
            ok: false,
            skipReason:
                "direct host fixture requires Linux: model_execution crash-ownership records depend on /proc process identity",
        };
    }
    if (!existsSync(join(REPO_ROOT, "Cargo.toml"))) {
        return {
            ok: false,
            skipReason: "current repository Cargo workspace is missing",
        };
    }
    const cargo = spawnSync("cargo", ["--version"], { stdio: "ignore" });
    if (cargo.error || cargo.status !== 0) {
        return { ok: false, skipReason: "cargo is not available on PATH" };
    }
    // `cargo metadata` resolves the whole workspace and identifies the target to build.
    // `--locked` makes a stale or missing `Cargo.lock` a detection failure instead of a lockfile rewrite.
    const metadata = spawnSync(
        "cargo",
        [
            "metadata",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
            join(REPO_ROOT, "Cargo.toml"),
        ],
        { encoding: "utf8" },
    );
    if (metadata.error || metadata.status !== 0 || typeof metadata.stdout !== "string") {
        return {
            ok: false,
            skipReason: "cargo workspace does not resolve (missing path dependencies?)",
        };
    }
    const unavailable = missingExampleTargets(metadata.stdout);
    if (unavailable.length > 0) {
        return {
            ok: false,
            skipReason: `${unavailable.map((example) => example.example).join(", ")} example is unavailable in this workspace`,
        };
    }
    // The plugin reaches the daemon only through the shared-memory channel, and OpenCode embeds the same Bun release this test runner uses, so a probe here predicts whether the plugin's channel can start inside OpenCode. A runtime that fails a gated mechanism skips the suite instead of reporting every pass as unchanged input; transfer prevention is reported by the probe, not gated.
    const capability = probeCapabilities();
    if (!capability.available) {
        return {
            ok: false,
            skipReason: `shared-memory channel unavailable on this runtime: ${capability.reason}`,
        };
    }
    return { ok: true };
}

function runCargo(args: string[]): Promise<{ ok: boolean; stderr: string }> {
    return new Promise((resolveRun) => {
        const child = spawn("cargo", args, {
            cwd: REPO_ROOT,
            stdio: ["ignore", "ignore", "pipe"],
        });
        let stderr = "";
        child.stderr?.on("data", (chunk: Buffer) => {
            stderr = `${stderr}${chunk.toString()}`.slice(-8_000);
        });
        child.once("error", () => resolveRun({ ok: false, stderr: "cargo spawn failed" }));
        child.once("exit", (code) => resolveRun({ ok: code === 0, stderr }));
    });
}

const exampleBuilds = new Map<string, Promise<string>>();

/**
 * Resolves a daemon example binary once per Bun process; Cargo caches builds across processes.
 * An `invalid` override throws; rejected builds are removed from the cache so later calls retry.
 */
export function buildDaemonExample(example: DaemonExample): Promise<string> {
    const key = example.prebuiltEnv;
    const cached = exampleBuilds.get(key);
    if (cached) return cached;
    const build = (async () => {
        const override = prebuiltOverride(process.env, example);
        if (override.kind === "invalid") {
            throw new Error(invalidOverrideMessage(example, override.path));
        }
        if (override.kind === "file") return override.path;
        const binary = workspaceExampleBinary(REPO_ROOT, example);
        const result = await runCargo(cargoBuildExampleArgs(example));
        if (!result.ok || !existsSync(binary)) {
            throw new Error(`${example.example} example build failed\n${result.stderr}`);
        }
        return binary;
    })();
    exampleBuilds.set(key, build);
    build.catch(() => exampleBuilds.delete(key));
    return build;
}

export function buildDirectHostFixture(): Promise<string> {
    return buildDaemonExample(DIRECT_HOST_FIXTURE);
}

function isSha256(value: unknown): value is string {
    return typeof value === "string" && /^[0-9a-f]{64}$/.test(value);
}

function isCount(value: unknown): value is number {
    return Number.isSafeInteger(value) && (value as number) >= 0;
}

function parseScriptBinding(value: unknown): ScriptBinding {
    const object = record(value);
    if (
        !object ||
        !exactKeys(object, [
            "end",
            "output_sha256",
            "scenario",
            "source",
            "start",
            "unprocessed_from",
        ]) ||
        typeof object.scenario !== "string" ||
        typeof object.source !== "string" ||
        !isCount(object.start) ||
        !isCount(object.end) ||
        !(object.unprocessed_from === null || isCount(object.unprocessed_from)) ||
        !isSha256(object.output_sha256)
    ) {
        throw new Error("fixture control script binding was malformed");
    }
    return {
        scenario: object.scenario,
        source: object.source,
        start: object.start,
        end: object.end,
        unprocessedFrom: object.unprocessed_from as number | null,
        outputSha256: object.output_sha256,
    };
}

function parseScriptStatus(value: unknown): ScriptStatus {
    const object = record(value);
    if (
        !object ||
        !exactKeys(object, [
            "armed",
            "bindings",
            "bound",
            "corpus_sha256",
            "echo_importance",
            "exhausted",
            "filled",
            "filler_importance",
            "mismatched",
            "remaining",
        ]) ||
        !isSha256(object.corpus_sha256) ||
        typeof object.armed !== "boolean" ||
        !isCount(object.remaining) ||
        !isCount(object.bound) ||
        !isCount(object.filled) ||
        !isCount(object.mismatched) ||
        !isCount(object.exhausted) ||
        !isCount(object.filler_importance) ||
        !isCount(object.echo_importance) ||
        !Array.isArray(object.bindings)
    ) {
        throw new Error("fixture control script status was malformed");
    }
    return {
        corpusSha256: object.corpus_sha256,
        armed: object.armed,
        remaining: object.remaining,
        bound: object.bound,
        filled: object.filled,
        mismatched: object.mismatched,
        exhausted: object.exhausted,
        fillerImportance: object.filler_importance,
        echoImportance: object.echo_importance,
        bindings: object.bindings.map(parseScriptBinding),
    };
}

function isScriptMessage(value: unknown): value is ScriptMessage {
    const message = record(value);
    const info = record(message?.info);
    return (
        (info?.role === "user" || info?.role === "assistant") &&
        Array.isArray(message?.parts) &&
        message.parts.every((part) => {
            const fields = record(part);
            return typeof fields?.id === "string" && typeof fields.type === "string";
        })
    );
}

function parseScriptSource(value: unknown): ScriptSource {
    const object = record(value);
    if (
        !object ||
        !exactKeys(object, [
            "case",
            "corpus_sha256",
            "leak_probes",
            "memory_examples",
            "messages",
            "scenario",
            "source",
        ]) ||
        !isSha256(object.corpus_sha256) ||
        typeof object.case !== "string" ||
        typeof object.scenario !== "string" ||
        typeof object.source !== "string" ||
        !Array.isArray(object.messages) ||
        !object.messages.every(isScriptMessage) ||
        !Array.isArray(object.leak_probes) ||
        !object.leak_probes.every((probe) => typeof probe === "string" && probe.length > 0) ||
        !Array.isArray(object.memory_examples) ||
        !object.memory_examples.every((example) => {
            const fields = record(example);
            return (
                fields !== null &&
                exactKeys(fields, ["category", "id", "text"]) &&
                typeof fields.id === "string" &&
                typeof fields.category === "string" &&
                typeof fields.text === "string"
            );
        })
    ) {
        throw new Error("fixture control script source was malformed");
    }
    return {
        corpusSha256: object.corpus_sha256,
        case: object.case,
        scenario: object.scenario,
        source: object.source,
        messages: object.messages,
        leakProbes: object.leak_probes as string[],
        memoryExamples: object.memory_examples as ScriptSource["memoryExamples"],
    };
}

function parseUserHintPass(value: unknown): UserHintPass {
    const object = record(value);
    if (object?.pass === "skipped" && typeof object.reason === "string") {
        return { pass: "skipped", reason: object.reason };
    }
    const trace = record(object?.trace);
    const rows = (key: string): number[] => {
        const list = trace?.[key];
        if (!Array.isArray(list) || !list.every((entry) => Number.isInteger(entry))) {
            throw new Error(`fixture control user hint trace ${key} was malformed`);
        }
        return list as number[];
    };
    if (
        object?.pass !== "decided" ||
        typeof object.block_id !== "string" ||
        typeof object.hint_text !== "string"
    ) {
        throw new Error("fixture control user hint outcome was malformed");
    }
    return {
        pass: "decided",
        blockId: object.block_id,
        hintText: object.hint_text,
        window: rows("window"),
        matched: rows("matched"),
        selected: rows("selected"),
    };
}

function parseReviewWitness(value: unknown): ReviewWitness {
    const malformed = () => new Error("fixture control review witness was malformed");
    const object = record(value);
    const target = record(object?.target);
    const counts = ["production_attempts", "provider_connections", "provider_requests"] as const;
    const strings = (entries: unknown): entries is string[] =>
        Array.isArray(entries) && entries.every((entry) => typeof entry === "string");
    if (
        !object ||
        !exactKeys(object, [
            "evidence",
            "fixture",
            "outcomes",
            "production",
            ...counts,
            "target",
        ]) ||
        !target ||
        !exactKeys(target, ["commit_token", "known_as_of", "object_id", "source_revision"]) ||
        typeof target.object_id !== "string" ||
        !["commit_token", "known_as_of", "source_revision"].every((key) =>
            Number.isSafeInteger(target[key]),
        ) ||
        !strings(object.evidence) ||
        !strings(object.production) ||
        !Array.isArray(object.outcomes) ||
        !object.outcomes.every((entry) => record(entry) !== null) ||
        !Array.isArray(object.fixture) ||
        !counts.every((key) => Number.isSafeInteger(object[key]))
    ) {
        throw malformed();
    }
    const fixture = object.fixture.map((entry) => {
        const job = record(entry);
        const read = record(job?.read);
        if (
            !job ||
            !exactKeys(job, ["read", "required_evidence"]) ||
            !read ||
            typeof read.causal_identity !== "string" ||
            !record(read.proposal) ||
            !strings(job.required_evidence)
        ) {
            throw malformed();
        }
        return { read: read as ReviewRead, requiredEvidence: job.required_evidence };
    });
    return {
        target: target as ReviewWitness["target"],
        evidence: object.evidence,
        outcomes: object.outcomes as Record<string, unknown>[],
        fixture,
        production: object.production,
        providerRequests: object.provider_requests as number,
        providerConnections: object.provider_connections as number,
        productionAttempts: object.production_attempts as number,
    };
}

function parseMemoryAdmission(value: unknown): MemoryAdmission {
    const object = record(value);
    if (
        !object ||
        !exactKeys(object, ["disposition", "effective_maturity", "visibility"]) ||
        typeof object.disposition !== "string" ||
        typeof object.effective_maturity !== "string" ||
        typeof object.visibility !== "string"
    ) {
        throw new Error("fixture control memory admission was malformed");
    }
    return {
        effectiveMaturity: object.effective_maturity,
        disposition: object.disposition,
        visibility: object.visibility,
    };
}

function exactKeys(value: Record<string, unknown>, expected: string[]): boolean {
    const actual = Object.keys(value).sort();
    return (
        actual.length === expected.length && actual.every((key, index) => key === expected[index])
    );
}

function record(value: unknown): Record<string, unknown> | null {
    return value !== null && typeof value === "object" && !Array.isArray(value)
        ? (value as Record<string, unknown>)
        : null;
}

function parseReadyRecord(line: Buffer): ReadyRecord {
    if (line.byteLength > MAX_LINE_BYTES)
        throw new Error("fixture readiness record exceeded 64 KiB");
    let parsed: unknown;
    try {
        parsed = JSON.parse(line.toString("utf8"));
    } catch {
        throw new Error("fixture readiness record was malformed");
    }
    const object = record(parsed);
    const priorFields = ["catalog", "status"];
    const measuredFields = ["catalog", "debug_assertions", "model_workers", "status"];
    if (!object || !(exactKeys(object, priorFields) || exactKeys(object, measuredFields))) {
        throw new Error("fixture readiness record had unknown fields");
    }
    const measured = "debug_assertions" in object;
    if (
        object.status !== "ready" ||
        !Array.isArray(object.catalog) ||
        (measured &&
            (typeof object.debug_assertions !== "boolean" ||
                !Number.isSafeInteger(object.model_workers)))
    ) {
        throw new Error("fixture readiness record was invalid");
    }
    if (
        object.catalog.length !== EXPECTED_CATALOG.length ||
        object.catalog.some((entry, index) => entry !== EXPECTED_CATALOG[index])
    ) {
        throw new Error("fixture readiness catalog was invalid");
    }
    return {
        status: "ready",
        catalog: ["context", "local_embeddings", "model_execution"],
    };
}

function verifyPublication(path: string, expectedMode: number): void {
    let publication: ReturnType<typeof lstatSync>;
    try {
        publication = lstatSync(path);
    } catch {
        throw new Error("direct host readiness preceded secure publication");
    }
    const uid = process.getuid?.();
    if (
        uid === undefined ||
        publication.uid !== uid ||
        (publication.mode & 0o777) !== expectedMode
    ) {
        throw new Error("direct host fixture published unsafe owner or permissions");
    }
}

function appendBounded(current: string, chunk: Buffer): string {
    return `${current}${chunk.toString()}`.slice(-MAX_LOG_BYTES);
}

class FixtureControlClient {
    private socket: Socket | null = null;
    private incoming = Buffer.alloc(0);
    private nextId = 1;
    private readonly pending = new Map<number, PendingControl>();
    private readonly responseIds = new Set<number>();
    private closed = false;

    constructor(
        private readonly path: string,
        private readonly timeoutMs = 5_000,
    ) {}

    async connect(): Promise<void> {
        if (this.socket) return;
        if (this.closed) throw new Error("fixture control client is closed");
        const socket = createConnection({ path: this.path });
        this.socket = socket;
        socket.on("data", (chunk: Buffer) => this.onData(chunk));
        socket.on("error", () => this.fail(new Error("fixture control connection failed")));
        socket.on("close", () => this.fail(new Error("fixture control connection closed")));
        await new Promise<void>((resolveConnect, rejectConnect) => {
            const timer = setTimeout(() => {
                socket.destroy();
                rejectConnect(new Error("fixture control connection timed out"));
            }, this.timeoutMs);
            socket.once("connect", () => {
                clearTimeout(timer);
                resolveConnect();
            });
            socket.once("error", () => {
                clearTimeout(timer);
                rejectConnect(new Error("fixture control connection failed"));
            });
        });
    }

    backendSuccess(): Promise<void> {
        return this.ack("backend-success");
    }

    blockNextCall(): Promise<void> {
        return this.ack("block-next-call");
    }

    async releaseBlockedCall(): Promise<boolean> {
        return this.parseAck(await this.request("release-blocked-call"));
    }

    typedFailure(): Promise<void> {
        return this.ack("typed-failure");
    }

    async counters(): Promise<BackendCounters> {
        return this.parseCounters(await this.request("counters"));
    }

    /** Whether a history_summarizer firing is still running for any session. */
    historySummarizerLive(): Promise<boolean> {
        return this.live("history-summarizer-live");
    }

    /** Whether a block-order judging run, which a drained capture queue starts, is still running for any project. */
    blockOrderJudgingLive(): Promise<boolean> {
        return this.live("block-order-judging-live");
    }

    private async live(
        command: "history-summarizer-live" | "block-order-judging-live",
    ): Promise<boolean> {
        const object = record(await this.request(command));
        if (!object || !exactKeys(object, ["live"]) || typeof object.live !== "boolean") {
            throw new Error(`fixture control ${command} answered a malformed liveness`);
        }
        return object.live;
    }

    /**
     * Queues corpus scenario IDs, or `filler` for one answer of compact fixture-authored
     * segments, for the next summarizer requests, replacing any earlier queue.
     */
    scriptCases(entries: readonly string[]): Promise<void> {
        return this.ack("script-cases", { entries: [...entries] });
    }

    async scriptStatus(): Promise<ScriptStatus> {
        return parseScriptStatus(await this.request("script-status"));
    }

    async scriptSource(scenario: string): Promise<ScriptSource> {
        return parseScriptSource(await this.request("script-source", { scenario }));
    }

    async memoryAdmission(objectId: string, event: MemoryAdmissionEvent): Promise<MemoryAdmission> {
        return parseMemoryAdmission(
            await this.request("memory-admission", { object_id: objectId, event }),
        );
    }

    /** The newest native-serving pass's auto-search decision, or null before any pass. */
    async userHintOutcome(): Promise<UserHintPass | null> {
        const object = record(await this.request("user-hint-outcome"));
        if (!object || !exactKeys(object, ["outcome"])) {
            throw new Error("fixture control user hint outcome was malformed");
        }
        return object.outcome === null ? null : parseUserHintPass(object.outcome);
    }

    async memorySeed(
        anchor: string,
        objectId: string,
        category: string,
        text: string,
    ): Promise<MemoryAdmission> {
        return parseMemoryAdmission(
            await this.request("memory-seed", { anchor, object_id: objectId, category, text }),
        );
    }

    /** Runs the fixture-class and production-class MemoryReviewer jobs for a MODULE root; the worker pass and its provider exchanges outlast the default control timeout. */
    async reviewWitness(projectRoot: string): Promise<ReviewWitness> {
        return parseReviewWitness(
            await this.request("review-witness", { project_root: projectRoot }, 30_000),
        );
    }

    /** Runs MemoryReviewer passes until one settles nothing; resolves the number of runs settled. Reviews run model requests, so the wait is the caller's `timeoutMs`. */
    async reviewDrain(timeoutMs: number): Promise<number> {
        const object = record(await this.request("review-drain", {}, timeoutMs));
        if (!object || typeof object.settled !== "number") {
            throw new Error("fixture control review drain was malformed");
        }
        return object.settled;
    }

    /** Every live message, tool, and repository-document descriptor at the kernel tip. The fixture gives the read a Kernel budget of five seconds, so the reply waits longer than that: a spent budget then arrives as a matched `kernel_unavailable` rejection, and not behind the client's own timer, which would close the client. */
    async liveSourceDescriptors(): Promise<LiveSourceDescriptor[]> {
        const rows = await this.request("live-source-descriptors", {}, 15_000);
        if (!Array.isArray(rows)) throw new Error("fixture control descriptors were malformed");
        return rows.map((row) => {
            const object = record(row);
            if (!object || typeof object.class !== "string" || !Array.isArray(object.identity)) {
                throw new Error("fixture control descriptor row was malformed");
            }
            const pairs = object.identity as unknown[];
            const valid = pairs.every(
                (pair) =>
                    Array.isArray(pair) &&
                    pair.length === 2 &&
                    pair.every((part) => typeof part === "string"),
            );
            if (!valid) throw new Error("fixture control descriptor identity was malformed");
            if (object.source_class !== null && typeof object.source_class !== "string") {
                throw new Error("fixture control descriptor admission was malformed");
            }
            return {
                class: object.class,
                identity: Object.fromEntries(pairs as [string, string][]),
                sourceClass: object.source_class,
            };
        });
    }

    /** The live `source_capture` metrics block the next health report renders, and whether capture has settled. */
    async sourceCaptureReport(): Promise<{ counters: Record<string, number>; idle: boolean }> {
        const object = record(await this.request("source-capture-report"));
        const report = record(object?.report);
        if (!object || !report || typeof object.idle !== "boolean") {
            throw new Error("fixture control source capture report was malformed");
        }
        const counters: Record<string, number> = {};
        for (const [name, value] of Object.entries(report)) {
            if (typeof value === "number" && Number.isFinite(value)) counters[name] = value;
        }
        return { counters, idle: object.idle };
    }

    /** The ids of what `memory.capture` was offered and holds back until a pass shows whose words it is. */
    async heldCaptures(timeoutMs: number): Promise<string[]> {
        const held = await this.request("held-captures", {}, timeoutMs);
        if (!Array.isArray(held) || !held.every((id) => typeof id === "string"))
            throw new Error("fixture control held captures were malformed");
        return held;
    }

    gracefulShutdown(): Promise<void> {
        return this.ack("graceful-shutdown");
    }

    close(): void {
        this.closed = true;
        const socket = this.socket;
        this.socket = null;
        socket?.destroy();
        this.fail(new Error("fixture control client is closed"));
    }

    private async ack(
        command: ControlCommand,
        parameters: Record<string, unknown> = {},
    ): Promise<void> {
        const result = await this.request(command, parameters);
        if (!this.parseAck(result)) throw new Error(`fixture control ${command} was not accepted`);
    }

    private request(
        command: ControlCommand,
        parameters: Record<string, unknown> = {},
        timeoutMs = this.timeoutMs,
    ): Promise<unknown> {
        if (!this.socket || this.closed)
            return Promise.reject(new Error("fixture control is unavailable"));
        if (this.nextId > Number.MAX_SAFE_INTEGER) {
            return Promise.reject(new Error("fixture control id space exhausted"));
        }
        const id = this.nextId++;
        const line = Buffer.from(
            `${JSON.stringify({ id, command: { ...parameters, name: command } })}\n`,
        );
        if (line.byteLength - 1 > MAX_LINE_BYTES) {
            return Promise.reject(new Error("fixture control request exceeded 64 KiB"));
        }
        return new Promise((resolveRequest, rejectRequest) => {
            const timer = setTimeout(() => {
                this.pending.delete(id);
                rejectRequest(new Error(`fixture control ${command} timed out`));
            }, timeoutMs);
            this.pending.set(id, {
                command,
                resolve: resolveRequest,
                reject: rejectRequest,
                timer,
            });
            this.socket?.write(line, (error) => {
                if (!error) return;
                const pending = this.pending.get(id);
                if (!pending) return;
                clearTimeout(pending.timer);
                this.pending.delete(id);
                pending.reject(new Error("fixture control write failed"));
            });
        });
    }

    private onData(chunk: Buffer): void {
        this.incoming = Buffer.concat([this.incoming, chunk]);
        for (;;) {
            const newline = this.incoming.indexOf(0x0a);
            if (newline < 0) {
                if (this.incoming.byteLength > MAX_LINE_BYTES) {
                    this.fail(new Error("fixture control response exceeded 64 KiB"));
                }
                return;
            }
            if (newline > MAX_LINE_BYTES) {
                this.fail(new Error("fixture control response exceeded 64 KiB"));
                return;
            }
            const line = this.incoming.subarray(0, newline);
            this.incoming = this.incoming.subarray(newline + 1);
            this.onLine(line);
            if (this.closed) return;
        }
    }

    private onLine(line: Buffer): void {
        let parsed: unknown;
        try {
            parsed = JSON.parse(line.toString("utf8"));
        } catch {
            this.fail(new Error("fixture control response was malformed"));
            return;
        }
        const object = record(parsed);
        if (
            !object ||
            !exactKeys(object, object.ok === true ? ["id", "ok", "result"] : ["error", "id", "ok"])
        ) {
            this.fail(new Error("fixture control response had unknown fields"));
            return;
        }
        const id = object.id;
        if (!Number.isSafeInteger(id) || (id as number) < 0) {
            this.fail(new Error("fixture control response id was invalid"));
            return;
        }
        const numericId = id as number;
        if (this.responseIds.has(numericId)) {
            this.fail(new Error("fixture control response id was duplicated"));
            return;
        }
        const pending = this.pending.get(numericId);
        if (!pending) {
            this.fail(new Error("fixture control response id did not match a request"));
            return;
        }
        this.responseIds.add(numericId);
        this.pending.delete(numericId);
        clearTimeout(pending.timer);
        if (object.ok !== true) {
            const error = record(object.error);
            const code = error?.code;
            if (!error || !exactKeys(error, ["code", "message"]) || typeof code !== "string") {
                pending.reject(new Error("fixture control failure response was malformed"));
                return;
            }
            pending.reject(new Error(`fixture control ${pending.command} rejected: ${code}`));
            return;
        }
        pending.resolve(object.result);
    }

    private parseAck(value: unknown): boolean {
        const object = record(value);
        if (!object || !exactKeys(object, ["accepted"]) || typeof object.accepted !== "boolean") {
            throw new Error("fixture control acknowledgement was malformed");
        }
        return object.accepted;
    }

    private parseCounters(value: unknown): BackendCounters {
        const object = record(value);
        const keys = [
            "blocked",
            "cancelled",
            "cassette_refused",
            "completed",
            "failed",
            "released",
            "started",
        ];
        if (!object || !exactKeys(object, keys)) {
            throw new Error("fixture control counters were malformed");
        }
        for (const key of keys) {
            if (!Number.isSafeInteger(object[key]) || (object[key] as number) < 0) {
                throw new Error("fixture control counters were malformed");
            }
        }
        return {
            started: object.started as number,
            completed: object.completed as number,
            blocked: object.blocked as number,
            released: object.released as number,
            failed: object.failed as number,
            cancelled: object.cancelled as number,
            cassetteRefused: object.cassette_refused as number,
        };
    }

    private fail(error: Error): void {
        for (const pending of this.pending.values()) {
            clearTimeout(pending.timer);
            pending.reject(error);
        }
        this.pending.clear();
        if (!this.closed) {
            this.closed = true;
            this.socket?.destroy();
            this.socket = null;
        }
    }
}

export interface HermeticHostOptions {
    /** The fixture and module store use the owner-only OpenCode XDG data root. */
    dataDir: string;
    fixtureBin: string;
    startTimeoutMs?: number;
    /** Extra environment for the fixture daemon, such as the fixture-only preparation lead. Its `PWD` is the directory that the daemon works in, in the place of the repository's root. */
    daemonEnv?: Record<string, string>;
    /** `daemonConfig` replaces the daemon's user-tier `eidnara.jsonc`. */
    daemonConfig?: Record<string, unknown>;
    /** `harnessRuntime` names a `--harness-runtime` file, so ModelExecution runs the real harness closures it lists. */
    harnessRuntime?: string;
    /** `productionSearchManifest` names a built payload's `payload-manifest.json`, so `eidnara_search` ranks through the production query route over that payload's embedding lane. */
    productionSearchManifest?: string;
    /** `credentialSource` is the envelope the status client derives its route's credential fingerprints from, as a harness plugin does. Its routes state then that no provider is called elsewhere, since the daemon calls a model only for a route that does. */
    credentialSource?: Record<string, string>;
}

/** One live source descriptor as the fixture reports it. */
export interface LiveSourceDescriptor {
    readonly class: string;
    readonly identity: Readonly<Record<string, string>>;
    /** The source class the Kernel admitted the descriptor under; `null` where it holds no admission. */
    readonly sourceClass: string | null;
}

type OptionalHostOptions = "harnessRuntime" | "credentialSource" | "productionSearchManifest";

/** What a route states of a harness that calls each provider at its own address. */
const NOT_MOVED = Object.fromEntries(
    MODEL_EXECUTION_PROVIDERS.map((provider) => [provider, "not_moved" as const]),
);

/** The direct-host fixture starts no provider or module subprocess. */
export class HermeticHostStack {
    readonly connectionFile: string;
    readonly controlPath: string;
    private readonly dataDir: string;
    private readonly fixtureBin: string;
    private readonly startTimeoutMs: number;
    private readonly daemonEnv: Record<string, string>;
    private readonly daemonConfig: Record<string, unknown>;
    private readonly harnessRuntime: string | undefined;
    private readonly productionSearchManifest: string | undefined;
    private readonly credentialSource: Record<string, string> | undefined;
    private readonly fixtureConfigDir: string;
    private readonly logPath: string;
    private readonly pidFilePath: string;
    private child: ChildProcess | null = null;
    private control: FixtureControlClient | null = null;
    private statusClient: HostClient | null = null;
    private statusClientPromise: Promise<HostClient> | null = null;
    private stdout = "";
    private stderr = "";
    /** Settles once the child's streams are closed, which can be behind its exit. */
    private output: Promise<void> = Promise.resolve();
    private isLogBroken = false;
    private pidFileCreatedAtMs = 0;
    private readonly holder = { pid: process.pid, startTicks: processStartTicks(process.pid) };
    /** Whether the root that this fixture noted is still its to remove. */
    private ownsRoot = false;

    private constructor(
        options: Required<Omit<HermeticHostOptions, OptionalHostOptions>> &
            Pick<HermeticHostOptions, OptionalHostOptions>,
    ) {
        this.dataDir = options.dataDir;
        this.fixtureBin = options.fixtureBin;
        this.startTimeoutMs = options.startTimeoutMs;
        this.daemonEnv = options.daemonEnv;
        this.daemonConfig = options.daemonConfig;
        this.harnessRuntime = options.harnessRuntime;
        // The fixture works in the repository's root, or in the directory that `daemonEnv` names as `PWD`, so a manifest path given relative to the caller's directory is resolved here.
        this.productionSearchManifest =
            options.productionSearchManifest === undefined
                ? undefined
                : resolve(options.productionSearchManifest);
        this.credentialSource = options.credentialSource;
        this.connectionFile = connectionFilePath(this.dataDir);
        this.controlPath = join(this.dataDir, CONTROL_FILE);
        this.fixtureConfigDir = join(this.dataDir, "fixture-config");
        this.logPath = join(managedSubtreePath(this.dataDir), "direct-host.log");
        this.pidFilePath = join(managedSubtreePath(this.dataDir), PID_FILE);
    }

    static async start(options: HermeticHostOptions): Promise<HermeticHostStack> {
        reapRecordedRustProcesses();
        requireNoHostOn(options.dataDir);
        const stack = new HermeticHostStack({
            ...options,
            startTimeoutMs: options.startTimeoutMs ?? 60_000,
            daemonEnv: options.daemonEnv ?? {},
            daemonConfig: options.daemonConfig ?? {
                history_summarizer: { module_model: "fixture/deterministic" },
                // Unrelated background extraction must not consume a drill's next-call fault.
                memory: { auto_capture: false },
            },
        });
        try {
            await stack.startHost();
            return stack;
        } catch (error) {
            // stop() throws when the child survives its teardown escalation.
            // The startup path ignores teardown errors so it rethrows the startup failure.
            // The PID record retains the surviving child's PID for reaping.
            await stack.stop().catch(() => undefined);
            throw error;
        }
    }

    async backendSuccess(): Promise<void> {
        await this.requireControl().backendSuccess();
    }

    async blockNextBackendCall(): Promise<void> {
        await this.requireControl().blockNextCall();
    }

    async releaseBlockedBackendCall(): Promise<boolean> {
        return this.requireControl().releaseBlockedCall();
    }

    async failNextBackendCall(): Promise<void> {
        await this.requireControl().typedFailure();
    }

    async backendCounters(): Promise<BackendCounters> {
        return this.requireControl().counters();
    }

    /** Queues corpus scenario IDs or `filler` entries for the fixture's next summarizer requests. */
    async scriptCases(entries: readonly string[]): Promise<void> {
        await this.requireControl().scriptCases(entries);
    }

    async scriptStatus(): Promise<ScriptStatus> {
        return this.requireControl().scriptStatus();
    }

    async scriptSource(scenario: string): Promise<ScriptSource> {
        return this.requireControl().scriptSource(scenario);
    }

    async historySummarizerLive(): Promise<boolean> {
        return this.requireControl().historySummarizerLive();
    }

    /** Whether the daemon still runs the judging a drained capture queue started; a driver that feeds sessions with capture on waits for it before it reads the next block. */
    async blockOrderJudgingLive(): Promise<boolean> {
        return this.requireControl().blockOrderJudgingLive();
    }

    /** Records one kernel admission event on an existing memory decision. */
    async memoryAdmission(objectId: string, event: MemoryAdmissionEvent): Promise<MemoryAdmission> {
        return this.requireControl().memoryAdmission(objectId, event);
    }

    async userHintOutcome(): Promise<UserHintPass | null> {
        return this.requireControl().userHintOutcome();
    }

    /** Commits a verified project memory into the project scope of the decision `anchor`. */
    async memorySeed(
        anchor: string,
        objectId: string,
        category: string,
        text: string,
    ): Promise<MemoryAdmission> {
        return this.requireControl().memorySeed(anchor, objectId, category, text);
    }

    /** Runs a fixture-class and a production-class MemoryReviewer job over the host's stores for the MODULE root `projectRoot`. */
    reviewWitness(projectRoot: string): Promise<ReviewWitness> {
        return this.requireControl().reviewWitness(projectRoot);
    }

    /** Runs the daemon's MemoryReviewer passes until one settles nothing, as a harness does between sessions, and resolves to the runs settled. */
    reviewDrain(timeoutMs = 600_000): Promise<number> {
        return this.requireControl().reviewDrain(timeoutMs);
    }

    liveSourceDescriptors(): Promise<LiveSourceDescriptor[]> {
        return this.requireControl().liveSourceDescriptors();
    }

    /**
     * Waits until every capture job has settled and returns the `source_capture` counters the
     * health report renders under `metrics.source_capture`.
     */
    async settledSourceCapture(timeoutMs = 30_000): Promise<Record<string, number>> {
        const deadline = Date.now() + timeoutMs;
        for (;;) {
            const { counters, idle } = await this.requireControl().sourceCaptureReport();
            if (idle) return counters;
            if (Date.now() > deadline) throw new Error("source capture never settled");
            await Bun.sleep(50);
        }
    }

    heldCaptures(timeoutMs: number): Promise<string[]> {
        return this.requireControl().heldCaptures(timeoutMs);
    }

    async backendRequestCount(): Promise<number> {
        return (await this.backendCounters()).started;
    }

    /** The session's compaction timing, read from `session.status` through the helper both `/eidnara-status` readers use. */
    async compactionTiming(
        sessionId: string,
        projectRoot: string,
    ): Promise<CompactionTiming | undefined> {
        return summarizeCompactionTiming(
            sessionId,
            projectRoot,
            await this.primaryStatus(sessionId, projectRoot, "session.status"),
        );
    }

    async primaryStatus(
        sessionId: string,
        projectRoot: string,
        method: "status" | "session.status" = "status",
        extra: Record<string, unknown> = {},
    ): Promise<Record<string, unknown>> {
        return this.contextRequest(
            { project_root: resolve(projectRoot), harness: "opencode", session: sessionId },
            { ...extra, method, session_id: sessionId },
        );
    }

    /**
     * `contextRequest` sends `body` on a Context route bound to `identity` and waits `timeoutMs` for
     * the answer, or as long as the client does by default.
     */
    async contextRequest(
        identity: BindIdentity,
        body: Record<string, unknown>,
        timeoutMs?: number,
    ): Promise<Record<string, unknown>> {
        const client = await this.ensureStatusClient(identity);
        let route: Awaited<ReturnType<HostClient["routeOpen"]>> | null = null;
        try {
            route = await client.routeOpen(
                { kind: "tool_provider", module_id: "context" },
                identity,
                this.credentialSource ? { addresses: NOT_MOVED } : {},
            );
            const response = await client.request(route, body, { timeoutMs });
            return record(response) ?? {};
        } catch (error) {
            if (this.statusClient === client) this.statusClient = null;
            await client.closeAsync().catch(() => undefined);
            throw error;
        } finally {
            if (route) await client.closeRoute(route).catch(() => undefined);
        }
    }

    /** The fixture's whole log file, which keeps the lines it writes at startup. */
    logFile(): string {
        try {
            return readFileSync(this.logPath, "utf8");
        } catch {
            return "";
        }
    }

    hostLog(): string {
        let file = "";
        try {
            file = readFileSync(this.logPath, "utf8").slice(-MAX_LOG_BYTES);
        } catch {}
        return `${this.stdout}${this.stderr}${file}`.slice(-MAX_LOG_BYTES);
    }

    /** The process id of the host that this stack runs, or `undefined` where it runs none. */
    hostPid(): number | undefined {
        const child = this.child;
        if (!child || child.exitCode !== null || child.signalCode !== null) return undefined;
        return child.pid;
    }

    async crashHost(): Promise<void> {
        await this.closeClients();
        const child = this.child;
        if (!child || child.pid === undefined) {
            this.child = null;
            return;
        }
        this.resumeBeforeTeardown(child);
        if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
        if (!(await waitForChildExit(child, 5_000))) {
            throw new Error("direct host fixture did not exit after SIGKILL");
        }
        if (this.child === child) this.child = null;
        this.persistPidFile();
    }

    async restartHost(): Promise<void> {
        await this.crashHost();
        await this.startHost();
    }

    /**
     * Stops the host by its signal for a clean stop and returns its exit status, or `null` where none ran or a signal ended
     * it. Behind it the log holds all that reached the host's stderr, unless `hasLostOutput`.
     */
    async terminateHost(): Promise<number | null> {
        await this.closeClients();
        const child = this.child;
        if (!child || child.pid === undefined) {
            this.child = null;
            await this.outputEnded();
            return null;
        }
        this.resumeBeforeTeardown(child);
        if (child.exitCode === null && child.signalCode === null) child.kill("SIGTERM");
        if (!(await waitForChildExit(child, 10_000))) {
            throw new Error("direct host fixture did not exit after SIGTERM");
        }
        await this.outputEnded();
        if (this.child === child) this.child = null;
        this.persistPidFile();
        return child.exitCode;
    }

    /** Whether a part of this host's output could not be written into its log. */
    hasLostOutput(): boolean {
        return this.isLogBroken;
    }

    private async outputEnded(): Promise<void> {
        if (!(await within(this.output, 5_000)).done)
            throw new Error("the output of the direct host fixture did not end behind its exit");
    }

    async pauseHost(): Promise<void> {
        const child = this.child;
        if (!child || child.exitCode !== null || child.signalCode !== null) return;
        child.kill("SIGSTOP");
        if (child.pid !== undefined) await waitForProcessState(child.pid, true);
    }

    async resumeHost(): Promise<void> {
        const child = this.child;
        if (!child || child.exitCode !== null || child.signalCode !== null) return;
        child.kill("SIGCONT");
        if (child.pid !== undefined) await waitForProcessState(child.pid, false);
    }

    /**
     * The teardown removes isolated state only after the child exits.
     */
    async stop(): Promise<void> {
        await this.closeStatusClient();
        const child = this.child;
        // A spawn failure leaves no PID to signal; treating it as live would exhaust every escalation timeout and preserve data the reaper cannot associate with a process.
        let exited =
            child === null ||
            child.pid === undefined ||
            child.exitCode !== null ||
            child.signalCode !== null;
        if (child && !exited) {
            this.resumeBeforeTeardown(child);
            try {
                await this.control?.gracefulShutdown();
            } catch {
                // A fixture that cannot answer the control command is stopped by signal below.
            }
            exited = await waitForChildExit(child, 5_000);
            if (!exited) {
                child.kill("SIGTERM");
                exited = await waitForChildExit(child, 5_000);
            }
            if (!exited) {
                child.kill("SIGKILL");
                exited = await waitForChildExit(child, 5_000);
            }
        }
        this.control?.close();
        this.control = null;
        if (!exited) {
            // `child` stays, so that a second stop does not take the surviving host for gone.
            // A surviving child's PID record remains in `dataDir` after failed teardown so the next run's reaper can identify and kill it.
            throw new Error("direct host fixture did not exit during teardown");
        }
        this.child = null;
        if (!this.ownsRoot) return;
        this.ownsRoot = false;
        removeFixtureRoot(this.dataDir);
    }

    private async startHost(): Promise<void> {
        await this.closeClients();
        mkdirSync(managedSubtreePath(this.dataDir), { recursive: true });
        noteFixtureRoot(this.dataDir, true);
        this.ownsRoot = true;
        chmodSync(this.dataDir, 0o700);
        const fixtureConfigRoot = join(this.fixtureConfigDir, "eidnara");
        const fixtureConfigPath = join(fixtureConfigRoot, "eidnara.jsonc");
        mkdirSync(fixtureConfigRoot, { recursive: true });
        chmodSync(this.fixtureConfigDir, 0o700);
        chmodSync(fixtureConfigRoot, 0o700);
        writeUserFile(fixtureConfigPath, JSON.stringify(this.daemonConfig));
        rmSync(this.logPath, { force: true });
        this.isLogBroken = false;
        this.stdout = "";
        this.stderr = "";
        this.pidFileCreatedAtMs = Date.now();
        this.persistPidFile();

        const args = ["--state-root", this.dataDir];
        if (this.harnessRuntime !== undefined) args.push("--harness-runtime", this.harnessRuntime);
        if (this.productionSearchManifest !== undefined) {
            args.push(
                "--query-route",
                "production",
                "--local-embeddings-manifest",
                this.productionSearchManifest,
            );
        }
        const child = spawn(this.fixtureBin, args, {
            cwd: this.daemonEnv.PWD ?? REPO_ROOT,
            env: {
                ...process.env,
                ...this.daemonEnv,
                NO_COLOR: "1",
                XDG_CONFIG_HOME: this.fixtureConfigDir,
            },
            stdio: ["ignore", "pipe", "pipe"],
        });
        this.child = child;
        this.output = new Promise((resolve) => child.once("close", () => resolve()));
        this.persistPidFile();
        let readyBuffer = Buffer.alloc(0);
        let readyResolve: ((record: ReadyRecord) => void) | null = null;
        let readyReject: ((error: Error) => void) | null = null;
        const readyPromise = new Promise<ReadyRecord>((resolveReady, rejectReady) => {
            readyResolve = resolveReady;
            readyReject = rejectReady;
        });
        child.stdout?.on("data", (chunk: Buffer) => {
            this.stdout = appendBounded(this.stdout, chunk);
            if (!readyResolve) return;
            readyBuffer = Buffer.concat([readyBuffer, chunk]);
            const newline = readyBuffer.indexOf(0x0a);
            if (newline < 0) {
                if (readyBuffer.byteLength > MAX_LINE_BYTES) {
                    readyReject?.(new Error("fixture readiness record exceeded 64 KiB"));
                    readyResolve = null;
                }
                return;
            }
            try {
                const parsed = parseReadyRecord(readyBuffer.subarray(0, newline));
                const resolve = readyResolve;
                readyResolve = null;
                resolve(parsed);
            } catch (error) {
                readyResolve = null;
                readyReject?.(
                    error instanceof Error ? error : new Error("fixture readiness failed"),
                );
            }
        });
        child.stderr?.on("data", (chunk: Buffer) => {
            this.stderr = appendBounded(this.stderr, chunk);
            try {
                appendFileSync(this.logPath, chunk);
            } catch {
                // Diagnostics never own fixture lifecycle.
                this.isLogBroken = true;
            }
        });
        child.once("error", () => readyReject?.(new Error("direct host fixture failed to start")));
        child.once("exit", (code, signal) => {
            if (this.child === child) this.child = null;
            this.persistPidFile();
            // The tail of stderr rides on the error because callers such as the incident runner
            // surface only the message, never the fixture log.
            const tail = this.stderr.trim().split("\n").slice(-3).join(" | ");
            readyReject?.(
                new Error(
                    `direct host fixture exited before readiness (code=${code} signal=${signal})${tail ? `: ${tail}` : ""}`,
                ),
            );
        });

        let timeoutHandle: ReturnType<typeof setTimeout> | null = null;
        const timeout = new Promise<never>((_, rejectTimeout) => {
            timeoutHandle = setTimeout(
                () => rejectTimeout(new Error("direct host fixture readiness timed out")),
                this.startTimeoutMs,
            );
        });
        try {
            await Promise.race([readyPromise, timeout]);
        } finally {
            if (timeoutHandle) clearTimeout(timeoutHandle);
        }

        verifyPublication(this.dataDir, 0o700);
        verifyPublication(this.controlPath, 0o600);
        verifyPublication(this.connectionFile, 0o600);

        // The control socket and catalog probe use independent sockets, so their handshakes run concurrently.
        const control = new FixtureControlClient(this.controlPath);
        const [connected, probed] = await Promise.allSettled([
            control.connect(),
            this.probeCatalog(),
        ]);
        if (connected.status === "fulfilled") this.control = control;
        if (connected.status === "rejected") throw connected.reason;
        if (probed.status === "rejected") throw probed.reason;
    }

    private async probeCatalog(): Promise<void> {
        // The list of host operations that this probe holds a daemon to is this build's own. The daemon of an earlier
        // release, which the older-store test starts by this name, is asked for a rule in its store and not for that list.
        if (this.fixtureBin === process.env.EIDNARA_E2E_RELEASE_FIXTURE) return;
        const probe = await dialDaemon({
            connectionFile: this.connectionFile,
        });
        try {
            const catalog = await probe.catalogList();
            const ids = catalog.map((entry) => entry.module_id);
            if (
                ids.length !== EXPECTED_CATALOG.length ||
                ids.some((entry, index) => entry !== EXPECTED_CATALOG[index])
            ) {
                throw new Error("direct host catalog probe failed");
            }
        } finally {
            await probe.closeAsync();
        }
    }

    /** A SIGSTOPped child defers SIGTERM until it resumes; SIGCONT first lets graceful teardown proceed. */
    private resumeBeforeTeardown(child: ChildProcess): void {
        if (child.exitCode === null && child.signalCode === null) child.kill("SIGCONT");
    }

    private requireControl(): FixtureControlClient {
        if (!this.control) throw new Error("direct host fixture control is unavailable");
        return this.control;
    }

    /**
     * The fixture reuses one status client and coalesces concurrent connections onto the in-flight attempt.
     * The `statusClientPromise` check prevents concurrent callers from creating clients before `statusClient` is assigned.
     */
    private async ensureStatusClient(identity: BindIdentity): Promise<HostClient> {
        if (this.statusClient) return this.statusClient;
        if (this.statusClientPromise) return await this.statusClientPromise;
        const connecting = (async (): Promise<HostClient> => {
            const client = await dialDaemon({
                connectionFile: this.connectionFile,
                identity,
                targetKind: "tool_provider",
                ...(this.credentialSource ? { credentialSource: this.credentialSource } : {}),
            });
            this.statusClient = client;
            return client;
        })();
        this.statusClientPromise = connecting;
        try {
            return await connecting;
        } finally {
            if (this.statusClientPromise === connecting) this.statusClientPromise = null;
        }
    }

    private async closeStatusClient(): Promise<void> {
        const connecting = this.statusClientPromise;
        this.statusClientPromise = null;
        if (connecting) await connecting.catch(() => undefined);
        const client = this.statusClient;
        this.statusClient = null;
        if (client) await client.closeAsync().catch(() => undefined);
    }

    private async closeClients(): Promise<void> {
        await this.closeStatusClient();
        this.control?.close();
        this.control = null;
    }

    private persistPidFile(): void {
        if (!this.pidFileCreatedAtMs) return;
        const pid = this.child?.pid;
        try {
            // The child's exit can come when another directory stands at the path, or none.
            if (reasonToLeave(this.dataDir) !== null) return;
            // In one step, so that the sweep of another run never reads half a record.
            publishJsonAtomically(
                {
                    createdAtMs: this.pidFileCreatedAtMs,
                    ownerUid: process.getuid?.(),
                    holder: this.holder,
                    pids:
                        typeof pid === "number" && pid > 0
                            ? [
                                  {
                                      pid,
                                      role: "host-runtime" as const,
                                      executable: realpathSync(this.fixtureBin),
                                  },
                              ]
                            : [],
                } satisfies RustE2ePidFile,
                this.pidFilePath,
            );
        } catch {}
    }
}

export const __hermeticHostTest = {
    FixtureControlClient,
    diagnostics(stack: HermeticHostStack): {
        stdout: string;
        stderr: string;
        retainedLog: string;
    } {
        // SAFETY: `HermeticHostStack` declares `stdout`, `stderr`, and `logPath` as private
        // string fields; this test-only view reads them without widening the public type.
        const internal = stack as unknown as {
            stdout: string;
            stderr: string;
            logPath: string;
        };
        let retainedLog = "";
        try {
            retainedLog = readFileSync(internal.logPath, "utf8").slice(-MAX_LOG_BYTES);
        } catch {}
        return { stdout: internal.stdout, stderr: internal.stderr, retainedLog };
    },
    isAbandonedRecord,
    isStaleRustE2ePidRecord,
    maxLineBytes: MAX_LINE_BYTES,
    parseReadyRecord,
    reapRecordedRustProcesses,
    stalePidAgeMs: STALE_PID_AGE_MS,
};
