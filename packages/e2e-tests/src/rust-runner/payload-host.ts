import { type ChildProcessWithoutNullStreams, spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { text } from "node:stream/consumers";
import {
    connectionFilePath,
    coordinationDirPath,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import { waitFor } from "../harness-primitives";
import { waitForChildExit } from "../process-exit";
import type { HarnessHost } from "../rust-harness";
import { SEARCH_ADMISSION_RECORDS } from "./daemon-examples";
import { dialDaemon } from "./dial";
import { buildDaemonExample } from "./hermetic-host";

export const PAYLOAD_DIR_ENV = "EIDNARA_E2E_PAYLOAD_DIR";

const LAUNCHER = "payload/bin/eidnara-host";
const BUNDLE_MANIFEST = "payload/model/gte-modernbert-base-f32/manifest.json";
const PAYLOAD_MANIFEST = "payload-manifest.json";
const MAX_LOG_BYTES = 16 * 1024;
/** Longer than a start may take that copies the payload. */
const LAUNCHER_MS = 300_000;
/** For how long a stop that found a start under way is begun again. */
const STOP_BUSY_MS = 60_000;
/** For how long a seeding is sent again. */
const SEED_MS = 30_000;

export function missingPayloadFiles(payloadDir: string): string[] {
    return [LAUNCHER, BUNDLE_MANIFEST, PAYLOAD_MANIFEST].filter(
        (file) => !existsSync(join(payloadDir, file)),
    );
}

/** The digest `--payload-manifest-digest` carries: SHA-256 of the manifest without its final newline. */
export function payloadManifestDigest(payloadDir: string): string {
    const bytes = readFileSync(join(payloadDir, PAYLOAD_MANIFEST));
    const body = bytes.at(-1) === 0x0a ? bytes.subarray(0, -1) : bytes;
    return createHash("sha256").update(body).digest("hex");
}

/** The `search_admission` block of `session.status`: `admitted`, or `refused` with the gate's code. */
export interface SearchAdmission {
    state: string;
    reason?: string;
}

/** One request over a Context route bound to `projectRoot` on the host behind `connectionFile`; the route and the connection are closed before the answer returns. */
async function contextRequest(
    connectionFile: string,
    projectRoot: string,
    sessionId: string,
    body: Record<string, unknown>,
): Promise<unknown> {
    const identity = {
        project_root: resolve(projectRoot),
        harness: "opencode",
        session: sessionId,
    };
    const client = await dialDaemon({
        connectionFile,
        identity,
        targetKind: "tool_provider",
    });
    try {
        const route = await client.routeOpen(
            { kind: "tool_provider", module_id: "context" },
            identity,
        );
        try {
            return await client.request(route, { ...body, session_id: sessionId });
        } finally {
            await client.closeRoute(route).catch(() => undefined);
        }
    } finally {
        await client.closeAsync().catch(() => undefined);
    }
}

/** The `search_admission` block `session.status` reports for a session of `projectRoot` on the host behind `connectionFile`. */
export async function searchAdmission(
    connectionFile: string,
    projectRoot: string,
    sessionId: string,
): Promise<SearchAdmission | undefined> {
    const status = (await contextRequest(connectionFile, projectRoot, sessionId, {
        method: "session.status",
    })) as { search_admission?: SearchAdmission } | null;
    return status?.search_admission;
}

/** The `progress` block of `search.lifecycle.status`: the projection's lag behind the kernel tip and the slice loop's rebuild outcomes. */
export interface SearchProgress {
    tip: number | null;
    checkpoint: number | null;
    lag_commits: number | null;
    rebuilds: { recorded: number; completed: number; renewed: number };
    blocked: string | null;
}

/** The `status` answer of `search.lifecycle.status`. */
export interface SearchLifecycleStatus {
    kind: "status";
    record: { state: string; cause?: string };
    admission: SearchAdmission;
    progress: SearchProgress;
}

/** Whether `answer` is the `status` answer, which alone carries `record` and `progress`; any other value, a `null` or a body of another shape among them, is not. */
export function isSearchLifecycleStatus(answer: unknown): answer is SearchLifecycleStatus {
    if (typeof answer !== "object" || answer === null) return false;
    const { kind, record, admission, progress } = answer as Record<string, unknown>;
    return (
        kind === "status" &&
        typeof record === "object" &&
        record !== null &&
        typeof admission === "object" &&
        admission !== null &&
        typeof progress === "object" &&
        progress !== null
    );
}

/** `search.lifecycle.status` of the host behind `connectionFile`, asked over a route bound to `projectRoot`: the wire answer as received, for `isSearchLifecycleStatus` to judge. */
export async function searchLifecycleStatus(
    connectionFile: string,
    projectRoot: string,
    sessionId: string,
): Promise<unknown> {
    return contextRequest(connectionFile, projectRoot, sessionId, {
        method: "search.lifecycle.status",
        project_root: resolve(projectRoot),
    });
}

/** Whether `answer` is the status of a projection that is Current, admitted, at the kernel tip and not blocked. A blocked claim source leaves a memory out of a projection that is at the tip. */
export function isSearchCaughtUp(answer: unknown): answer is SearchLifecycleStatus {
    return (
        isSearchLifecycleStatus(answer) &&
        answer.record.state === "current" &&
        answer.admission.state === "admitted" &&
        answer.progress.lag_commits === 0 &&
        answer.progress.blocked === null
    );
}

/** Polls `search.lifecycle.status` until `isSearchCaughtUp` holds of it, and returns that status. */
export async function waitForSearchCaughtUp(
    host: { connectionFile: string; hostLog(): string },
    projectRoot: string,
    sessionId: string,
    timeoutMs: number,
): Promise<SearchLifecycleStatus> {
    const deadline = Date.now() + timeoutMs;
    let last: unknown;
    while (Date.now() < deadline) {
        last = await searchLifecycleStatus(host.connectionFile, projectRoot, sessionId);
        if (isSearchCaughtUp(last)) return last;
        await Bun.sleep(500);
    }
    throw new Error(
        `the search projection did not catch up within ${timeoutMs}ms: ${JSON.stringify(last ?? null)}\n${host.hostLog()}`,
    );
}

/** Polls `session.status` until the session's search admission reads `admitted`. */
export async function waitForSearchAdmitted(
    host: { connectionFile: string; hostLog(): string },
    projectRoot: string,
    sessionId: string,
    timeoutMs: number,
): Promise<void> {
    const deadline = Date.now() + timeoutMs;
    let last: SearchAdmission | undefined;
    while (Date.now() < deadline) {
        last = await searchAdmission(host.connectionFile, projectRoot, sessionId);
        if (last?.state === "admitted") return;
        await Bun.sleep(500);
    }
    throw new Error(
        `search admission did not open within ${timeoutMs}ms: ${JSON.stringify(last ?? null)}\n${host.hostLog()}`,
    );
}

/** A new memory of `workspace`, written under the caller's name `writeId` for that one write. */
interface Seed {
    workspace: string;
    writeId: string;
    content: { category: string; summary: string; rationale: string };
}

/** The members that a seeding reads of a gateway's answer. The last two stand where `outcome` is `written`. */
interface SeedAnswer {
    handle?: string;
    refusal?: string;
    outcome?: string;
    key: string;
    revision: number;
}

interface CommandResult {
    status: number | null;
    stdout: string;
    stderr: string;
}

export class PayloadHost implements HarnessHost {
    readonly connectionFile: string;
    private readonly launcher: string;

    private constructor(
        private readonly dataDir: string,
        private readonly payloadDir: string,
    ) {
        this.connectionFile = connectionFilePath(dataDir);
        this.launcher = join(payloadDir, LAUNCHER);
    }

    static start(dataDir: string, payloadDir: string): PayloadHost {
        const host = new PayloadHost(resolve(dataDir), resolve(payloadDir));
        const started = host.lifecycle([
            "start",
            "--payload-dir",
            host.payloadDir,
            "--payload-manifest-digest",
            payloadManifestDigest(host.payloadDir),
        ]);
        if (started.status !== 0 || !started.stdout.includes('"ok":true')) {
            const log = host.hostLog();
            // A daemon the launcher spawned before reporting failure is stopped here, since the harness receives no host to tear down.
            host.lifecycle(["stop"]);
            throw new Error(`payload host did not start: ${describe(started)}\n${log}`);
        }
        return host;
    }

    /** The host of a data root on which a harness starts the daemon itself, from its own install. */
    static startedByHarness(dataDir: string, payloadDir: string): PayloadHost {
        return new PayloadHost(resolve(dataDir), resolve(payloadDir));
    }

    async installSearchAdmission(): Promise<void> {
        const generator = await buildDaemonExample(SEARCH_ADMISSION_RECORDS);
        const out = mkdtempSync(join(tmpdir(), "eidnara-admission-"));
        try {
            const written = spawnSync(generator, [join(this.payloadDir, BUNDLE_MANIFEST), out], {
                encoding: "utf8",
            });
            if (written.status !== 0) {
                throw new Error(`admission records were not written: ${describe(written)}`);
            }
            const installed = this.lifecycle([
                "install-search-admission",
                join(out, "runtime-manifest.json"),
                join(out, "campaign-evidence.json"),
            ]);
            if (installed.status !== 0 || installed.stdout.trim() !== "installed") {
                throw new Error(`admission records were not installed: ${describe(installed)}`);
            }
        } finally {
            rmSync(out, { recursive: true, force: true });
        }
    }

    async waitForAdmitted(
        projectRoot: string,
        sessionId: string,
        timeoutMs: number,
    ): Promise<void> {
        await waitForSearchAdmitted(this, projectRoot, sessionId, timeoutMs);
    }

    /** `eidnara-host gateway` of the payload's launcher under this host's data root, its standard streams piped. */
    gateway(
        limits: { signal?: AbortSignal; timeout?: number } = {},
    ): ChildProcessWithoutNullStreams {
        return spawn(this.launcher, ["gateway"], {
            env: this.env(),
            killSignal: "SIGKILL",
            ...limits,
        });
    }

    /**
     * Writes one memory by the contract's `write` and returns its key and revision. Where the gateway answers one of the
     * three retryable words, as while the store starts or while no connection to the daemon is free, the same write is sent
     * again on a new gateway: its `write_id` keeps one that took effect behind an `unavailable` from taking effect twice.
     * Every other answer fails the seeding at once, `denied` among them, which a workspace gets whose memory is turned off.
     */
    async seed(seed: Seed, signal?: AbortSignal): Promise<{ key: string; revision: number }> {
        const deadline = Date.now() + SEED_MS;
        let attempt = 0;
        let last = "";
        const send = async () => {
            attempt += 1;
            const limits = { signal, timeout: Math.max(1, deadline - Date.now()) };
            const { outcome, refusal, key, revision } = await this.sendSeed(seed, attempt, limits);
            if (outcome === "written") return { key, revision };
            last = outcome ?? refusal ?? "nothing it can read";
            if (["unavailable", "daemon_busy", "daemon_unreachable"].includes(last))
                return undefined;
            throw new Error(`the seeding was answered ${last}`);
        };
        return waitFor(
            "the seeding",
            send,
            SEED_MS,
            () => `last answer: ${last}\n${this.hostLog()}`,
        );
    }

    /** The answer to the `write` of `seed` on a gateway of its own, or the one to its Bind where that is refused. */
    private async sendSeed(
        { workspace, writeId, content }: Seed,
        attempt: number,
        limits: { signal: AbortSignal | undefined; timeout: number },
    ): Promise<SeedAnswer> {
        limits.signal?.throwIfAborted();
        const gateway = this.gateway(limits);
        // A gateway that was ended or closed its input gives no answer, which `ask` reports. Of one that did not start
        // Bun ends no stream and emits no exit.
        gateway.on("error", () => undefined);
        gateway.stdin.on("error", () => undefined);
        if (gateway.pid === undefined) throw new Error("the seeding's gateway did not start");
        const log = text(gateway.stderr);
        const answers = createInterface({ input: gateway.stdout })[Symbol.asyncIterator]();
        const ask = async (request: object): Promise<SeedAnswer> => {
            gateway.stdin.write(`${JSON.stringify(request)}\n`);
            const { value, done } = await answers.next();
            limits.signal?.throwIfAborted();
            if (done) throw new Error(`the seeding's gateway gave no answer: ${await log}`);
            return JSON.parse(value) as SeedAnswer;
        };
        try {
            const bind = {
                request_id: `seed-bind-${attempt}`,
                versions: [2],
                workspace,
                principal: "seeder",
                host_session: "seeding",
                sources: ["memory"],
                operations: ["write"],
            };
            const bound = await ask({ bind });
            if (bound.handle === undefined) return bound;
            const write = {
                request_id: `seed-write-${attempt}`,
                handle: bound.handle,
                source: "memory",
                write_id: writeId,
                deadline_ms: 5_000,
                put: { content },
            };
            return await ask({ write });
        } finally {
            gateway.stdin.end();
            await waitForChildExit(gateway, limits.timeout);
        }
    }

    hostLog(): string {
        try {
            return readFileSync(
                join(coordinationDirPath(this.dataDir), "eidnara.log"),
                "utf8",
            ).slice(-MAX_LOG_BYTES);
        } catch {
            return "";
        }
    }

    async stop(): Promise<void> {
        const deadline = Date.now() + STOP_BUSY_MS;
        let stopped = this.lifecycle(["stop"]);
        // A start holds the lifecycle lock to its end, and it can outlive the harness that asked for it.
        while (stopped.stdout.includes('"reason":"lifecycle_busy"') && Date.now() < deadline) {
            await Bun.sleep(500);
            stopped = this.lifecycle(["stop"]);
        }
        if (stopped.status !== 0) {
            throw new Error(`payload host did not stop: ${describe(stopped)}`);
        }
        rmSync(this.dataDir, { recursive: true, force: true });
    }

    private lifecycle(args: string[]): CommandResult {
        return spawnSync(this.launcher, args, {
            encoding: "utf8",
            env: this.env(),
            timeout: LAUNCHER_MS,
        });
    }

    private env(): Record<string, string> {
        return {
            PATH: process.env.PATH ?? "/usr/bin:/bin",
            XDG_DATA_HOME: this.dataDir,
            EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
        };
    }
}

function describe(result: CommandResult): string {
    return `exit ${result.status}: ${result.stdout.trim()} ${result.stderr.trim()}`.slice(0, 4096);
}
