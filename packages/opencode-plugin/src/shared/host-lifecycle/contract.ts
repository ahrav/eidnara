/**
 *
 * Unknown fields, out-of-union values, unsorted check lists, and exit/result disagreements throw `ContractViolation`.
 * Invalid input throws `ContractViolation` instead of being cast.
 */

import { lstatSync } from "node:fs";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { parseShownEndpoint, type ShownEndpoint } from "../bedrock";
import { type NetworkReport, parseNetworkReport } from "../network-report";
import { type OpenFilesShortage, parseOpenFiles } from "../open-files";
import { isHeldStrictly } from "../safe-ancestor";
import { type AwsCredentialsHealth, parseAwsCredentialsBlock } from "../source-health";
import { type FailedRuns, parseFailedRuns } from "../summarizer-failure";
import type {
    CheckId,
    CheckStatus,
    DaemonCommand,
    DaemonState,
    FailingReason,
    NonFailingReason,
    Remediation,
} from "./contract-vocabulary";
import { coordinationDirPath, isSafeAncestor, runtimeDirPath } from "./paths";

export type {
    CheckId,
    CheckStatus,
    DaemonCommand,
    DaemonState,
    FailingReason,
    HarnessUnavailableReason,
    KernelReadinessState,
    LocalEmbeddingsReadinessState,
    NonFailingReason,
    Remediation,
    StorageReadinessState,
    TransportReadinessState,
} from "./contract-vocabulary";
export type DaemonReason = FailingReason | NonFailingReason;

export const DAEMON_RESULT_SCHEMA = hostRelease.cli.result_schema;

const COMMANDS = new Set<string>(hostRelease.cli.commands);
const STATES = new Set<string>(hostRelease.cli.states);
const CHECK_IDS = new Set<string>(hostRelease.cli.check_ids);
const CHECK_STATUSES = new Set<string>(hostRelease.cli.check_statuses);
const REMEDIATIONS = new Set<string>(hostRelease.cli.remediations);
const FAILING_REASONS = new Map<string, { precedence: number; remediation: string | null }>(
    hostRelease.cli.reasons.failing_by_precedence.map((entry, index) => [
        entry.id,
        { precedence: index + 1, remediation: entry.remediation ?? null },
    ]),
);
const NON_FAILING_REASONS = new Set<string>(hostRelease.cli.reasons.non_failing);
const WARN_REMEDIATIONS = new Map<string, string>(
    Object.entries(hostRelease.cli.reasons.warn_remediations),
);
const READINESS_STATES: Record<string, ReadonlySet<string>> = {
    transport: new Set(hostRelease.cli.readiness_states.transport),
    storage: new Set(hostRelease.cli.readiness_states.storage),
    local_embeddings: new Set(hostRelease.cli.readiness_states.local_embeddings),
    kernel: new Set(hostRelease.cli.readiness_states.kernel),
};

export function isDaemonReason(value: string): value is DaemonReason {
    return FAILING_REASONS.has(value) || NON_FAILING_REASONS.has(value);
}

/** Failing reasons have 1-based precedence; lower values win. Non-failing reasons have null precedence. */
export function reasonPrecedence(reason: DaemonReason): number | null {
    return FAILING_REASONS.get(reason)?.precedence ?? null;
}

// `shutdown_timeout` carries the state the stop phase last observed; the binary reports `running` when the shutdown request's commit is uncertain, and when the daemon gave the handshake no answer so no shutdown request was sent (at `stop`, or at `restart` before its stop).
const FIXED_REASON_STATES: Partial<Record<DaemonReason, readonly [DaemonState, ...DaemonState[]]>> =
    {
        healthy: ["running"],
        started: ["running"],
        already_running: ["running"],
        stopped: ["stopped"],
        already_stopped: ["stopped"],
        not_running: ["stopped"],
        no_data_dir: ["unavailable"],
        data_dir_too_long: ["unavailable"],
        data_dir_insecure: ["unavailable"],
        starting: ["starting"],
        stopping: ["stopping"],
        wedged: ["wedged"],
        shutdown_timeout: ["stopping", "running"],
    };

/** The top-level states a reason admits, or `undefined` when the reason leaves the state free. */
export function statesForReason(
    reason: DaemonReason,
): readonly [DaemonState, ...DaemonState[]] | undefined {
    return FIXED_REASON_STATES[reason];
}

/** Where a reason admits several states, the first is the one that asserts no daemon observation. */
export function fixedStateForReason(reason: DaemonReason): DaemonState | undefined {
    return FIXED_REASON_STATES[reason]?.[0];
}

/**
 * For `harness_unavailable`, this function returns null because remediation depends on the subreason.
 * Warn-class non-failing reasons resolve through `warn_remediations`; every other non-failing reason has none.
 */
export function remediationForReason(reason: DaemonReason): Remediation | null {
    const entry = FAILING_REASONS.get(reason);
    if (!entry) return (WARN_REMEDIATIONS.get(reason) as Remediation | undefined) ?? null;
    return (entry.remediation as Remediation | null) ?? null;
}

/**
 * A start that ran out of its budget and a compatibility probe that missed the policy budget after a successful start are both retried by the next demand.
 */
export const RETRIED_TIMEOUT_REASONS: ReadonlySet<string> = new Set([
    "startup_timeout",
    "native_probe_unavailable",
]);

export function isPersistentStartRefusal(reason: string): boolean {
    if (RETRIED_TIMEOUT_REASONS.has(reason)) return false;
    return !(isDaemonReason(reason) && remediationForReason(reason) === "wait_and_retry");
}

/** `harness_unavailable` permits only `null` or `restart_with_supported_harness` remediation. */
function remediationFitsReason(reason: DaemonReason, remediation: string | null): boolean {
    if (reason === "harness_unavailable") {
        return remediation === null || remediation === "restart_with_supported_harness";
    }
    return remediation === remediationForReason(reason);
}

/**
 * `no_data_dir`, `data_dir_too_long` and `data_dir_insecure` denote a data root that does not resolve or is refused. The binary's `envelope_failure_result` pairs the other two with the probed state, which is `unavailable` when the probe finds no usable data root.
 */
const UNAVAILABLE_REASONS: ReadonlySet<string> = new Set([
    "no_data_dir",
    "data_dir_too_long",
    "data_dir_insecure",
    "harness_unavailable",
    "internal_error",
]);

const HARNESS_REASONS = new Map<string, string | null>(
    hostRelease.harness_unavailable.reasons_by_precedence.map((entry) => [
        entry.id,
        entry.remediation ?? null,
    ]),
);

/**
 * Unknown harness subreasons throw a violation instead of using a guessed remediation.
 */
export function harnessRemediationFor(subreason: string): Remediation | null {
    if (!HARNESS_REASONS.has(subreason)) {
        throw new ContractViolation(`unknown harness_unavailable_reason: ${bounded(subreason)}`);
    }
    return (HARNESS_REASONS.get(subreason) as Remediation | null) ?? null;
}

export interface ReadinessRecord {
    state: string;
    reason: DaemonReason;
}

export interface DaemonReadiness {
    transport?: ReadinessRecord;
    storage?: ReadinessRecord;
    local_embeddings?: ReadinessRecord;
    kernel?: ReadinessRecord;
}

export interface DaemonCheck {
    id: CheckId;
    status: CheckStatus;
    reason: DaemonReason;
    remediation: Remediation | null;
}

export interface RestartEffects {
    stop_committed: boolean;
    start_committed: boolean;
}

export interface DaemonVersions {
    release: string | null;
    /** The binary emits `"current"` only on a successful `start` or `restart`. */
    proof: "current" | null;
    daemon: string | null;
    /** The running daemon's wire word, `null` where it names none; absent in an answer that this package makes itself. */
    wire?: string | null;
    context: string | null;
    local_embeddings: string | null;
    model_execution: string | null;
}

/* */
export interface DaemonResultV1 {
    schema: string;
    command: DaemonCommand;
    ok: boolean;
    state: DaemonState;
    reason: DaemonReason;
    remediation: Remediation | null;
    effects: RestartEffects | null;
    readiness: DaemonReadiness | null;
    /** An advisory cached observation; it never authorizes dispatch. */
    aws_credentials?: AwsCredentialsHealth;
    /** Where the daemon's Bedrock calls through Pi go, without what could hold a key. Absent where the daemon did not tell. */
    bedrock_endpoint?: ShownEndpoint;
    /** The models that gave the summarizer nothing, as `host.status` names them; absent where the daemon knows of none. */
    summarizer_failures?: FailedRuns;
    /** The names of the user's network settings that the daemon has. */
    network?: NetworkReport;
    /** Where the daemon may open fewer files than it needs, as `host.status` says it. */
    open_files?: OpenFilesShortage;
    /** Where no daemon runs and a staging temp stands: how far the payload's copy into the data root is. A start makes it (`lifecycle_busy`) or left it. */
    staging?: StagingProgress;
    checks: DaemonCheck[];
    versions: DaemonVersions;
}

/** The bytes that the newest staging temp holds, and the bytes that its start copies in all. */
export interface StagingProgress {
    staged_bytes: number;
    total_bytes: number;
}

function parseStaging(value: unknown): StagingProgress | undefined {
    if (typeof value !== "object" || value === null || Array.isArray(value)) return undefined;
    const { staged_bytes, total_bytes, ...other } = value as Record<string, unknown>;
    const counts = [staged_bytes, total_bytes];
    if (Object.keys(other).length > 0 || !counts.every((count) => Number.isSafeInteger(count)))
        return undefined;
    return counts.every((count) => (count as number) >= 0)
        ? { staged_bytes: staged_bytes as number, total_bytes: total_bytes as number }
        : undefined;
}

/* */
export class ContractViolation extends Error {
    constructor(message: string) {
        super(message);
        this.name = "ContractViolation";
    }
}

const MAX_DETAIL_LEN = 80;

function bounded(value: string): string {
    return value.length > MAX_DETAIL_LEN ? `${value.slice(0, MAX_DETAIL_LEN)}…` : value;
}

function fail(detail: string): never {
    throw new ContractViolation(`daemon result rejected: ${detail}`);
}

function requireExactKeys(record: Record<string, unknown>, expected: string[], what: string): void {
    const keys = Object.keys(record).sort();
    const sorted = [...expected].sort();
    if (keys.length !== sorted.length || keys.some((key, i) => key !== sorted[i])) {
        fail(`${what} has an unexpected key set`);
    }
}

function requireObject(value: unknown, what: string): Record<string, unknown> {
    if (typeof value !== "object" || value === null || Array.isArray(value)) {
        fail(`${what} is not an object`);
    }
    return value as Record<string, unknown>;
}

function nullableString(value: unknown, what: string): string | null {
    if (value === null || value === undefined) return null;
    if (typeof value !== "string" || value.length === 0 || value.length > 256) {
        fail(`${what} is not a bounded nonempty string or null`);
    }
    return value;
}

// Authentication-frame literals from `docs/host-wire-protocol.md`.
const MAX_AUTH_MESSAGE_LEN = 4096;
const DAEMON_ID_LEN = 16;
const NONCE_LEN = 32;
const PROOF_LEN = 32;

/** Uses the widest JSON byte-array encodings to bound every real `ServerProof` frame carrying `daemonVer`. */
function serverProofMessageBytes(daemonVer: string): number {
    return Buffer.byteLength(
        JSON.stringify({
            daemon_id: new Array(DAEMON_ID_LEN).fill(255),
            server_nonce: new Array(NONCE_LEN).fill(255),
            daemon_ver: daemonVer,
            server_proof: new Array(PROOF_LEN).fill(255),
        }),
    );
}

function nullableWireDigest(value: unknown): string | null {
    if (value === null) return null;
    if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) {
        fail("versions.wire is not a SHA-256 digest");
    }
    return value;
}

function nullableDaemonVersion(value: unknown): string | null {
    if (value === null || value === undefined) return null;
    if (
        typeof value !== "string" ||
        value.length === 0 ||
        serverProofMessageBytes(value) > MAX_AUTH_MESSAGE_LEN
    ) {
        fail("versions.daemon does not fit the authentication frame");
    }
    return value;
}

function parseReadinessRecord(value: unknown, component: string): ReadinessRecord {
    const record = requireObject(value, `readiness.${component}`);
    requireExactKeys(record, ["state", "reason"], `readiness.${component}`);
    const state = record.state;
    const states = READINESS_STATES[component];
    if (typeof state !== "string" || !states || !states.has(state)) {
        fail(`readiness.${component}.state is outside its closed set`);
    }
    const reason = record.reason;
    if (typeof reason !== "string" || !isDaemonReason(reason)) {
        fail(`readiness.${component}.reason is outside the closed reason union`);
    }
    // Component states admit explicit reason sets instead of a blanket failing/non-failing split.
    // `ready` accepts only non-failing reasons.
    // `unsupported` may pair with `local_embeddings_unsupported` without failing.
    // `starting` accepts only failing reasons.
    // `non-ready` does not imply a failing reason: `idle` is healthy, and `unsupported` can be non-failing.
    const allowed = {
        transport: {
            ready: ["healthy"],
            starting: ["starting", "lifecycle_busy"],
            unavailable: ["startup_timeout", "publication_missing", "authentication_failed"],
        },
        storage: {
            ready: ["healthy"],
            starting: ["storage_starting", "starting"],
            unavailable: ["storage_unavailable"],
        },
        local_embeddings: {
            ready: ["healthy"],
            idle: ["healthy"],
            starting: ["local_embeddings_starting", "starting"],
            degraded: ["local_embeddings_degraded"],
            unsupported: ["local_embeddings_unsupported"],
        },
        kernel: {
            ready: [
                "healthy",
                "kernel_commit_refused_for_storage",
                "kernel_lagging",
                "kernel_capacity_warn",
                "no_required_consumer",
            ],
            starting: ["kernel_starting", "starting"],
            unavailable: ["kernel_unavailable", "kernel_ingestion_fail_closed"],
        },
    } as const;
    const componentAllowed = allowed[component as keyof typeof allowed] as
        | Record<string, readonly string[]>
        | undefined;
    if (!componentAllowed?.[state]?.includes(reason)) {
        if (state === "ready" && !NON_FAILING_REASONS.has(reason)) {
            fail(`readiness.${component} is ready with a failing reason`);
        }
        fail(`readiness.${component} state contradicts its reason`);
    }
    return { state, reason };
}

/**
 * The parser validates the native binary's stdout as one v1 result.
 * The input must contain one JSON object; `JSON.parse` rejects trailing non-whitespace input.
 * The result must have the exact v1 key set, and each value must belong to its closed union.
 * `readiness` and `shared_memory` are optional keys.
 */
export function parseDaemonResult(stdoutText: string): DaemonResultV1 {
    const trimmed = stdoutText.trim();
    if (trimmed.length === 0) fail("empty output");
    let parsed: unknown;
    try {
        parsed = JSON.parse(trimmed);
    } catch {
        fail("output is not a single JSON value");
    }
    const record = requireObject(parsed, "result");
    const resultKeys = [
        "schema",
        "command",
        "ok",
        "state",
        "reason",
        "remediation",
        "effects",
        "checks",
        "versions",
    ];
    // `crates/daemon/src/bin/eidnara-host.rs` serializes no `readiness` field: component readiness is a `host.status` observation, not a CLI verdict. A result that carries the key is still validated in full.
    if ("readiness" in record) resultKeys.push("readiness");
    if ("shared_memory" in record) resultKeys.push("shared_memory");
    if ("aws_credentials" in record) resultKeys.push("aws_credentials");
    if ("summarizer_failures" in record) resultKeys.push("summarizer_failures");
    if ("open_files" in record) resultKeys.push("open_files");
    if ("bedrock_endpoint" in record) resultKeys.push("bedrock_endpoint");
    if ("network" in record) resultKeys.push("network");
    if ("staging" in record) resultKeys.push("staging");
    requireExactKeys(record, resultKeys, "result");
    const staging =
        record.staging === undefined
            ? undefined
            : (parseStaging(record.staging) ?? fail("staging is outside its closed shape"));
    const told = record.bedrock_endpoint;
    const bedrockEndpoint =
        told === undefined || told === null
            ? told
            : (parseShownEndpoint(told) ?? fail("bedrock_endpoint is outside its closed form"));
    const network =
        record.network === undefined
            ? undefined
            : (parseNetworkReport(record.network) ?? fail("network is outside its closed shape"));
    const awsCredentials =
        record.aws_credentials === undefined
            ? undefined
            : (parseAwsCredentialsBlock(record.aws_credentials) ??
              fail("aws_credentials is outside its closed shape"));
    const summarizerFailures =
        record.summarizer_failures === undefined
            ? undefined
            : (parseFailedRuns(record.summarizer_failures) ??
              fail("summarizer_failures is outside its closed shape"));
    const openFiles =
        record.open_files === undefined
            ? undefined
            : (parseOpenFiles(record.open_files) ?? fail("open_files is outside its closed shape"));
    if (record.schema !== DAEMON_RESULT_SCHEMA) fail("schema is not eidnara.daemon/v1");
    if (record.shared_memory !== undefined && record.shared_memory !== null) {
        fail("shared_memory diagnostics are not supported by this release");
    }
    const command = record.command;
    // The binary accepts `probe` in argv but returns `status`.
    // A result containing `probe` is nonconforming because the binary returns `status`.
    if (typeof command !== "string" || !COMMANDS.has(command)) {
        fail("command is outside the closed union");
    }
    if (typeof record.ok !== "boolean") fail("ok is not a boolean");
    const state = record.state;
    if (typeof state !== "string" || !STATES.has(state)) {
        fail("state is outside the closed union");
    }
    const reason = record.reason;
    if (typeof reason !== "string" || !isDaemonReason(reason)) {
        fail("reason is outside the closed union");
    }
    // `ok` equals whether the reason is non-failing.
    if (record.ok !== NON_FAILING_REASONS.has(reason)) {
        fail("ok disagrees with reason class");
    }
    if (state === "unavailable" && !UNAVAILABLE_REASONS.has(reason)) {
        fail("unavailable is legal only with an unresolved-data-root reason");
    }
    const remediation = record.remediation;
    if (
        remediation !== null &&
        (typeof remediation !== "string" || !REMEDIATIONS.has(remediation))
    ) {
        fail("remediation is outside the closed union");
    }
    const expectedOk = NON_FAILING_REASONS.has(reason);
    if (record.ok !== expectedOk) {
        fail("ok contradicts the selected reason");
    }
    if (!remediationFitsReason(reason, remediation as string | null)) {
        fail("remediation does not match its reason");
    }
    // Non-failing top-level verdicts require a fixed daemon state; component-only
    // reasons such as `kernel_lagging` are rejected here.
    if (NON_FAILING_REASONS.has(reason) && statesForReason(reason) === undefined) {
        fail("a component-only reason is not a top-level verdict");
    }
    const expectedStates = statesForReason(reason);
    if (expectedStates !== undefined && !expectedStates.includes(state as DaemonState)) {
        fail("state contradicts the selected reason");
    }
    // A success verdict names the effect its command produced, so one command cannot borrow another's.
    const successReasons: Record<string, readonly string[]> = {
        start: ["started", "already_running"],
        restart: ["started"],
        stop: ["stopped", "already_stopped"],
        status: ["healthy"],
        doctor: ["healthy"],
    };
    if (record.ok && !successReasons[command]?.includes(reason)) {
        fail("a successful result carries a verdict its command cannot produce");
    }
    let effects: RestartEffects | null = null;
    if (record.effects !== null) {
        if (command !== "restart") fail("effects are restart-only");
        const rawEffects = requireObject(record.effects, "effects");
        requireExactKeys(rawEffects, ["stop_committed", "start_committed"], "effects");
        if (
            typeof rawEffects.stop_committed !== "boolean" ||
            typeof rawEffects.start_committed !== "boolean"
        ) {
            fail("effects fields are not booleans");
        }
        effects = {
            stop_committed: rawEffects.stop_committed,
            start_committed: rawEffects.start_committed,
        };
        //
        if (record.ok && !effects.start_committed) {
            fail("a successful restart must report a committed start");
        }
        if (record.ok && (state !== "running" || reason !== "started")) {
            fail("a successful restart contradicts its start effect");
        }
    } else if (command === "restart" && record.ok) {
        //
        fail("a successful restart must carry its effects");
    }
    let readiness: DaemonReadiness | null = null;
    if (record.readiness !== null && record.readiness !== undefined) {
        const rawReadiness = requireObject(record.readiness, "readiness");
        readiness = {};
        for (const [component, value] of Object.entries(rawReadiness)) {
            const normalized = component === "shared_memory" ? "transport" : component;
            if (
                normalized !== "transport" &&
                normalized !== "storage" &&
                normalized !== "local_embeddings" &&
                normalized !== "kernel"
            ) {
                fail("readiness carries an unknown component");
            }
            if (readiness[normalized] !== undefined) {
                fail("readiness carries duplicate transport components");
            }
            readiness[normalized] = parseReadinessRecord(value, normalized);
        }
    }
    if (!Array.isArray(record.checks) || record.checks.length > CHECK_IDS.size) {
        fail("checks is not a bounded array");
    }
    const checks: DaemonCheck[] = record.checks.map((raw) => {
        const check = requireObject(raw, "check");
        requireExactKeys(check, ["id", "status", "reason", "remediation"], "check");
        const id = check.id;
        if (typeof id !== "string" || !CHECK_IDS.has(id)) {
            fail("check id is outside the closed union");
        }
        const status = check.status;
        if (typeof status !== "string" || !CHECK_STATUSES.has(status)) {
            fail("check status is outside the closed union");
        }
        const checkReason = check.reason;
        if (typeof checkReason !== "string" || !isDaemonReason(checkReason)) {
            fail("check reason is outside the closed union");
        }
        //
        if (status === "pass" && !NON_FAILING_REASONS.has(checkReason)) {
            fail("a passing check carries a failing reason");
        }
        if (status === "fail" && NON_FAILING_REASONS.has(checkReason)) {
            fail("a failing check carries a non-failing reason");
        }
        const checkRemediation = check.remediation;
        if (
            checkRemediation !== null &&
            (typeof checkRemediation !== "string" || !REMEDIATIONS.has(checkRemediation))
        ) {
            fail("check remediation is outside the closed union");
        }
        if (status === "pass" && !NON_FAILING_REASONS.has(checkReason)) {
            fail("a passing check carries a failing reason");
        }
        if (status === "fail" && NON_FAILING_REASONS.has(checkReason)) {
            fail("a failing check carries a non-failing reason");
        }
        if (!remediationFitsReason(checkReason, checkRemediation as string | null)) {
            fail("check remediation contradicts its reason");
        }
        return {
            id: id as CheckId,
            status: status as CheckStatus,
            reason: checkReason as DaemonReason,
            remediation: checkRemediation as Remediation | null,
        };
    });
    for (let i = 1; i < checks.length; i++) {
        const prev = checks[i - 1] as DaemonCheck;
        const current = checks[i] as DaemonCheck;
        if (prev.id >= current.id) fail("checks are not lexicographically sorted unique ids");
    }
    if (record.ok && checks.some((check) => check.status === "fail")) {
        fail("successful result contains a failed check");
    }
    const rawVersions = requireObject(record.versions, "versions");
    const { wire, ...otherVersions } = rawVersions;
    requireExactKeys(
        otherVersions,
        ["release", "proof", "daemon", "context", "local_embeddings", "model_execution"],
        "versions",
    );
    const proof = nullableString(rawVersions.proof, "versions.proof");
    if (proof !== null && proof !== "current") {
        fail("versions.proof is outside its closed literal");
    }
    // Only an authenticated, successful start or restart vouches for the running code; status and stop never authenticate.
    const provesCurrent = record.ok && (command === "start" || command === "restart");
    if (proof === "current" && !provesCurrent) {
        fail("versions.proof claims current from a result that cannot authenticate");
    }
    const versions: DaemonVersions = {
        release: nullableString(rawVersions.release, "versions.release"),
        proof,
        daemon: nullableDaemonVersion(rawVersions.daemon),
        ...(wire === undefined ? {} : { wire: nullableWireDigest(wire) }),
        context: nullableString(rawVersions.context, "versions.context"),
        local_embeddings: nullableString(rawVersions.local_embeddings, "versions.local_embeddings"),
        model_execution: nullableString(rawVersions.model_execution, "versions.model_execution"),
    };
    return {
        schema: DAEMON_RESULT_SCHEMA,
        command: command as DaemonCommand,
        ok: record.ok,
        state: state as DaemonState,
        reason: reason as DaemonReason,
        remediation: (remediation as Remediation | null) ?? null,
        effects,
        readiness,
        ...(awsCredentials === undefined ? {} : { aws_credentials: awsCredentials }),
        ...(bedrockEndpoint === undefined ? {} : { bedrock_endpoint: bedrockEndpoint }),
        ...(summarizerFailures === undefined ? {} : { summarizer_failures: summarizerFailures }),
        ...(network === undefined ? {} : { network }),
        ...(openFiles === undefined ? {} : { open_files: openFiles }),
        ...(staging === undefined ? {} : { staging }),
        checks,
        versions,
    };
}

/**
 */
export function exitAgreesWithResult(exitCode: number, result: DaemonResultV1): boolean {
    if (exitCode === 0) return result.ok;
    if (exitCode === 1) return !result.ok;
    return false;
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

export type PreNativeRootsClassification =
    | { kind: "absent" }
    | { kind: "residual" }
    | {
          kind: "hazard";
          hazard:
              | "symlink"
              | "special"
              | "access_error"
              | "race"
              | "unsafe_ancestor"
              | "parent_component";
      };

type ProbeOutcome =
    | "absent"
    | "directory"
    | "symlink"
    | "special"
    | "access_error"
    | "unsafe_ancestor";

function probeEntry(entryPath: string): ProbeOutcome {
    const absolute = path.resolve(entryPath);
    const { root } = path.parse(absolute);
    const components = path.relative(root, absolute).split(path.sep).filter(Boolean);
    let current = root;
    for (let index = -1; index < components.length; index++) {
        if (index >= 0) current = path.join(current, components[index] as string);
        try {
            const stat = lstatSync(current);
            if (stat.isSymbolicLink()) return "symlink";
            if (!stat.isDirectory()) return "special";
            if (index < components.length - 1 && !isSafeAncestor(stat, isHeldStrictly(current)))
                return "unsafe_ancestor";
        } catch (error) {
            const code = (error as NodeJS.ErrnoException).code;
            if (code === "ENOENT") return "absent";
            if (code === "ENOTDIR") return "special";
            return "access_error";
        }
    }
    return "directory";
}

/**
 *
 */
export function classifyPreNativeRoots(dataRoot: string): PreNativeRootsClassification {
    if (dataRoot.split(path.sep).includes("..")) {
        return { kind: "hazard", hazard: "parent_component" };
    }
    const entries = [coordinationDirPath(dataRoot), runtimeDirPath(dataRoot)];
    const first = entries.map(probeEntry);
    const second = entries.map(probeEntry);
    for (let i = 0; i < entries.length; i++) {
        if (first[i] !== second[i]) return { kind: "hazard", hazard: "race" };
    }
    for (const outcome of second) {
        if (outcome === "symlink") return { kind: "hazard", hazard: "symlink" };
        if (outcome === "special") return { kind: "hazard", hazard: "special" };
        if (outcome === "access_error") return { kind: "hazard", hazard: "access_error" };
        if (outcome === "unsafe_ancestor") return { kind: "hazard", hazard: "unsafe_ancestor" };
    }
    if (second.every((outcome) => outcome === "absent")) return { kind: "absent" };
    return { kind: "residual" };
}

/* */
export function preNativeState(classification: PreNativeRootsClassification): DaemonState {
    return classification.kind === "absent" ? "stopped" : "wedged";
}

/**
 */
export function probeFallbackVerdict(classification: PreNativeRootsClassification): {
    state: DaemonState;
    reason: DaemonReason;
} {
    if (classification.kind === "absent") return { state: "stopped", reason: "not_running" };
    return { state: "wedged", reason: "native_probe_unavailable" };
}
