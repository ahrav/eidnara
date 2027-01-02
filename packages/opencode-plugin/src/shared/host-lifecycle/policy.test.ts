import { describe, expect, mock, onTestFinished, spyOn, test } from "bun:test";
import * as childProcess from "node:child_process";
import { EventEmitter } from "node:events";
import * as fs from "node:fs";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    openSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { pathToFileURL } from "node:url";
import kernelHealthBlocks from "../../../../../crates/daemon/tests/fixtures/kernel-health-blocks.json";
import hostRelease from "../../../../../release/host-release.json";
import { createLazyManagedDemandStart } from "../../hooks/context/module-transport";
import { everyLogCall } from "../../testing/every-log-call";
import { leaveLink, linkedSentence } from "../../testing/linked-directory";
import { mountNotTold, mountTable, noProgramRuns } from "../../testing/mount-table";
import { waitFor } from "../../testing/rpc-websocket";
import { refusingInstall, UPDATED_SENTENCE } from "../../testing/updated-package";
import type { CatalogEntry } from "../host-client";
import { log } from "../logger";
import { shellQuote } from "../shell-quote";
import type { PlatformReaders, StagingFault } from "./bootstrap";
import { WIRE_DIGEST } from "./compatibility";
import { parseDaemonResult } from "./contract";
import * as hostLifecycle from "./index";
import {
    buildManagedCredentialEnvelope,
    kernelReadiness,
    managedProbes,
    managedStartupDefaults,
} from "./managed-policy";
import type { NativeStartupEnvelope } from "./native-launcher";
import {
    aggregateForTarget,
    configLocationEnv,
    HostLifecyclePolicy,
    OBSERVATION_HARD_BUDGET_MS,
    OUTER_AGGREGATE_MS,
    STORAGE_HARD_BUDGET_MS,
    type StorageReadiness,
    type WaiterDetachedError,
    zoneName,
} from "./policy";
import { createStartRefusalAnnouncer } from "./start-notice";
import { setSessionOutdated, unconfirmedDaemon } from "./unconfirmed-daemon";

function tempDir(prefix: string): string {
    return mkdtempSync(path.join(os.tmpdir(), prefix));
}

/** A handshake-authenticated peer at a given daemon version. */
function authenticatedPeerAt(daemonVer: string) {
    return { daemonVer, daemonId: new Uint8Array([7]), proof: "current" as const };
}

let counter = 0;

/** What `status` and `doctor` add for a daemon that runs and gave no report. */
const NO_REPORT = {
    id: "readiness.transport",
    status: "warn",
    reason: "host_status_unobserved",
    remediation: "inspect_daemon_process",
} as const;

function startResultJson(command: string): string {
    const mutating = command === "start" || command === "restart";
    return JSON.stringify({
        schema: "eidnara.daemon/v1",
        command,
        ok: true,
        state: "running",
        reason: mutating ? "started" : "healthy",
        remediation: null,
        // A successful restart must carry its commit evidence, so a fixture that
        // reported null here would be rejected by the parser and land as
        // `internal_error` — passing any test that only checks `command`.
        effects: command === "restart" ? { stop_committed: true, start_committed: true } : null,
        readiness: { transport: { state: "ready", reason: "healthy" } },
        checks: [],
        versions: {
            release: "0.38.0",
            // Only a successful start or restart authenticates the running code.
            proof: mutating ? "current" : null,
            daemon: "eidnara-host/0.1.0",
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
    });
}

function missingPayloadResultJson(): string {
    return JSON.stringify({
        schema: "eidnara.daemon/v1",
        command: "start",
        ok: false,
        state: "stopped",
        reason: "native_payload_missing",
        remediation: "install_native_payload",
        effects: null,
        readiness: null,
        checks: [],
        versions: {
            release: "0.38.0",
            proof: null,
            daemon: null,
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
    });
}

function restartResultJson(): string {
    return JSON.stringify({
        ...JSON.parse(startResultJson("restart")),
        reason: "started",
        effects: { stop_committed: true, start_committed: true },
    });
}

function harnessUnavailableResultJson(): string {
    const base = JSON.parse(startResultJson("start"));
    return JSON.stringify({
        ...base,
        ok: false,
        state: "running",
        reason: "harness_unavailable",
        readiness: null,
        // A failed start authenticates nothing.
        versions: { ...base.versions, proof: null },
    });
}

/** A fake eidnara-host recording each invocation and emitting one result. */
function fakeBinary(
    dir: string,
    options: { sleepSeconds?: number } = {},
): {
    binary: string;
    invocationLog: string;
} {
    counter += 1;
    const invocationLog = path.join(dir, `invocations-${counter}.log`);
    writeFileSync(invocationLog, "");
    const binary = path.join(dir, `fake-eidnara-host-${counter}.sh`);
    const sleep = options.sleepSeconds ? `sleep ${options.sleepSeconds}\n` : "";
    writeFileSync(
        binary,
        `#!/bin/sh\necho "$1" >> ${shellQuote(invocationLog)}\n${sleep}case "$1" in\n` +
            // The real binary accepts the `probe` argv but answers `status`,
            // the contracted name for the read-only observation. A fixture that
            // echoed `probe` back would only prove the client agrees with
            // itself.
            `  probe) echo '${startResultJson("status").replace("started", "healthy")}';;\n` +
            // Restart is its own case rather than a sed of the start payload:
            // it is the one command whose success must carry effects, and the
            // rewrite could not add them.
            `  restart) echo '${startResultJson("restart")}';;\n` +
            `  *) echo '${startResultJson("start")}' | sed "s/\\"command\\":\\"start\\"/\\"command\\":\\"$1\\"/";;\n` +
            "esac\nexit 0\n",
    );
    chmodSync(binary, 0o700);
    return { binary, invocationLog };
}

function invocations(logPath: string): string[] {
    return readFileSync(logPath, "utf8").split("\n").filter(Boolean);
}

function policyFor(
    options: ConstructorParameters<typeof HostLifecyclePolicy>[0],
): HostLifecyclePolicy {
    return new HostLifecyclePolicy({
        platformReaders: {
            platform: "linux",
            arch: "x64",
            kernelRelease: () => "6.1.0",
            glibcVersion: () => "2.34",
            procSelfFdUsable: () => true,
        },
        compatibilityProbe: async () => compatibleObservation(),
        ...options,
    });
}

function catalogEntry(moduleId: string, moduleVersion = "0.1.0"): CatalogEntry {
    return {
        module_id: moduleId,
        module_version: moduleVersion,
        roles: [],
        control_ops: [],
    };
}

const compatibleCatalog = [
    catalogEntry("context"),
    catalogEntry("local_embeddings"),
    catalogEntry("model_execution"),
];

function compatibleObservation() {
    return {
        authenticatedPeer: authenticatedPeerAt(hostRelease.versions.daemon),
        wireDigest: WIRE_DIGEST,
        catalog: compatibleCatalog,
        epochs: { ...hostRelease.epochs },
    };
}

/** A Linux host whose kernel sits below the contract floor. */
function unsupportedPlatformReaders(): PlatformReaders {
    return {
        platform: "linux",
        arch: "x64",
        kernelRelease: () => "4.17.0",
        glibcVersion: () => "2.34",
        procSelfFdUsable: () => true,
    };
}

describe("pre-native outcomes", () => {
    test("no absolute root: unavailable/no_data_dir, restart effects false,false", async () => {
        const policy = policyFor({ env: { HOME: "relative-home" } });
        for (const op of ["start", "stop", "status", "doctor"] as const) {
            const result = await policy[op]();
            expect(result.state).toBe("unavailable");
            expect(result.reason).toBe("no_data_dir");
            expect(result.remediation).toBe("set_data_directory");
            expect(result.ok).toBe(false);
            expect(result.effects).toBeNull();
        }
        const restart = await policy.restart();
        expect(restart.state).toBe("unavailable");
        expect(restart.effects).toEqual({ stop_committed: false, start_committed: false });
    });

    test("a rejected filesystem is unsupported_filesystem with the classifier state", async () => {
        const root = tempDir("eidnara-policy-fs-");
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                admissionIo: {
                    platform: "linux",
                    readMounts: () => `remote:/x / nfs4 rw 0 0\n`,
                },
            });
            const result = await policy.status();
            expect(result.reason).toBe("unsupported_filesystem");
            expect(result.remediation).toBe("set_data_directory");
            expect(result.state).toBe("stopped");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("unsupported platforms fail every command before native invocation", async () => {
        const root = tempDir("eidnara-policy-platform-");
        const { binary, invocationLog } = fakeBinary(root);
        try {
            for (const platformReaders of [
                {
                    platform: "linux" as const,
                    arch: "x64",
                    kernelRelease: () => "4.17.0",
                    glibcVersion: () => "2.34",
                    procSelfFdUsable: () => true,
                },
                {
                    platform: "darwin" as const,
                    arch: "arm64",
                    kernelRelease: () => "23.0.0",
                    glibcVersion: () => null,
                    procSelfFdUsable: () => false,
                },
                {
                    platform: "linux" as const,
                    arch: "arm64",
                    kernelRelease: () => "6.8.0",
                    glibcVersion: () => "2.39",
                    procSelfFdUsable: () => true,
                },
            ]) {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    platformReaders,
                });
                for (const operation of ["start", "status", "doctor"] as const) {
                    const result = await policy[operation]();
                    expect(result.reason).toBe("unsupported_platform");
                    expect(result.remediation).toBe("use_supported_platform");
                    expect(result.ok).toBe(false);
                }
            }
            expect(invocations(invocationLog)).toEqual([]);
            // Without a launch target the platform rejection still outranks the
            // no-probe classifier: an unrunnable host has no daemon state.
            const noTarget = policyFor({
                env: { XDG_DATA_HOME: root },
                platformReaders: unsupportedPlatformReaders(),
            });
            const status = await noTarget.status();
            expect(status.reason).toBe("unsupported_platform");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("an invalid AWS selector becomes a startup refusal", () => {
        expect(managedStartupDefaults({ HOME: "/home/u", AWS_PROFILE: "corp" })).toEqual({
            startupRefusal: "harness_unavailable",
        });
        const key = "k";
        for (const env of [{}, { AWS_PROFILE: "" }])
            expect(managedStartupDefaults({ ...env, OPENAI_API_KEY: key }, {})).toEqual({
                defaultStartupEnvelope: { schema: 2, credentials: { OPENAI_API_KEY: key } },
            });
    });

    test("a startup refusal fails start and restart locally and leaves stop and status native", async () => {
        const root = tempDir("eidnara-policy-startup-refusal-");
        try {
            const { binary, invocationLog } = fakeBinary(root);
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                startupRefusal: "harness_unavailable",
            });
            for (const operation of ["start", "restart"] as const) {
                const result = await policy[operation]();
                expect(result.ok).toBe(false);
                expect(result.reason).toBe("harness_unavailable");
            }
            expect(invocations(invocationLog)).toEqual([]);
            await policy.stop();
            await policy.status();
            expect(invocations(invocationLog).length).toBeGreaterThanOrEqual(2);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("filesystem rejection keeps precedence over unsupported platform", async () => {
        const root = tempDir("eidnara-policy-platform-fs-precedence-");
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                admissionIo: {
                    platform: "linux",
                    readMounts: () => "remote:/x / nfs4 rw 0 0\n",
                },
                platformReaders: unsupportedPlatformReaders(),
            });
            for (const operation of ["status", "doctor"] as const) {
                expect((await policy[operation]()).reason).toBe("unsupported_filesystem");
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("observational commands without a trusted bootstrap (U3 scenario 21)", () => {
    test("wholly absent roots are stopped/not_running with no mutation", async () => {
        const root = tempDir("eidnara-policy-absent-");
        try {
            const policy = policyFor({ env: { XDG_DATA_HOME: root } });
            const status = await policy.status();
            expect(status.state).toBe("stopped");
            expect(status.reason).toBe("not_running");
            const doctor = await policy.doctor();
            expect(doctor.state).toBe("stopped");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("doctor names the package that cannot be used, and what its step knew; status does not", async () => {
        const root = tempDir("eidnara-policy-package-");
        try {
            const directory = path.join(root, "eidnara", "host-bootstrap", "0.1.0");
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                bootstrapFailure: "native_payload_invalid",
                stagingFault: { directory, fault: "it is open to other users" },
            });
            const doctor = await policy.doctor();
            expect(doctor).toMatchObject({
                command: "doctor",
                ok: false,
                state: "stopped",
                reason: "native_payload_invalid",
                remediation: "reinstall_eidnara",
            });
            expect(policy.obstacle(doctor)).toContain(`into '${directory}': it is open to other`);
            // The result is what `--json` prints, and it holds no path.
            expect(JSON.stringify(doctor)).not.toContain(root);
            const status = await policy.status();
            expect(status.reason).toBe("not_running");
            expect(policy.obstacle(status)).toBeUndefined();
            expect(policy.obstacle({ ...doctor, ok: true })).toBeUndefined();
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("residual roots are wedged/native_probe_unavailable and untouched", async () => {
        const root = tempDir("eidnara-policy-residual-");
        try {
            const coordination = path.join(root, ".eidnara-coordination");
            mkdirSync(coordination);
            writeFileSync(path.join(coordination, "transaction.lock"), "");
            const before = readFileSync(path.join(coordination, "transaction.lock"));
            const policy = policyFor({ env: { XDG_DATA_HOME: root } });
            const status = await policy.status();
            expect(status.state).toBe("wedged");
            expect(status.reason).toBe("native_probe_unavailable");
            expect(status.remediation).toBe("run_daemon_restart");
            expect(readFileSync(path.join(coordination, "transaction.lock"))).toEqual(before);
            // Nothing is wrong with the package: this build has only not run here, and the text names the step.
            const known = policy.obstacle(status) ?? "";
            expect(known).toContain("has not started or stopped a daemon here yet");
            expect(known).toContain("run `eidnara daemon stop`");
            const damaged = policyFor({
                env: { XDG_DATA_HOME: root },
                bootstrapFailure: "native_payload_invalid",
            });
            expect(damaged.obstacle(await damaged.status())).toBeUndefined();
            leaveLink(path.join(root, "eidnara", "run"), path.join(root, "disk"));
            const said = linkedSentence(fs.realpathSync(root), "eidnara/run");
            expect(policy.obstacle(await policy.status())).toBe(said);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("mutating commands without any launch target fail with the package reason", async () => {
        const root = tempDir("eidnara-policy-nopayload-");
        try {
            const policy = policyFor({ env: { XDG_DATA_HOME: root } });
            const result = await policy.start();
            expect(result.reason).toBe("native_payload_missing");
            expect(result.remediation).toBe("install_native_payload");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("native invocation mapping", () => {
    test("managed credential envelopes include only bounded ModelExecution credential names", () => {
        expect(
            buildManagedCredentialEnvelope({
                OPENAI_API_KEY: "secret",
                PATH: "/poisoned",
                EMPTY: "",
            }),
        ).toEqual({
            schema: 2,
            credentials: { OPENAI_API_KEY: "secret" },
        });
    });

    test("a profile-mode credential envelope carries the selector and no static AWS row", () => {
        expect(
            buildManagedCredentialEnvelope({
                HOME: "/home/u",
                AWS_PROFILE: "corp",
                AWS_REGION: "us-east-1",
                AWS_ACCESS_KEY_ID: "AKIA",
                AWS_SECRET_ACCESS_KEY: "s",
                OPENAI_API_KEY: "secret",
            }),
        ).toEqual({
            schema: 2,
            credentials: { OPENAI_API_KEY: "secret" },
            aws_source: {
                kind: "profile",
                profile: "corp",
                region: "us-east-1",
                config_file: "/home/u/.aws/config",
                credentials_file: "/home/u/.aws/credentials",
                sso_cache_root: "/home/u/.aws/sso/cache",
            },
        });
        expect(() =>
            buildManagedCredentialEnvelope({ HOME: "/home/u", AWS_PROFILE: "corp" }),
        ).toThrow(/AWS_REGION/);
    });

    test("native current validation precedes one deferred certified package lookup", async () => {
        const root = tempDir("eidnara-policy-fallback-");
        const invocationLog = path.join(root, "fallback-invocations.log");
        const binary = path.join(root, "fallback-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$*" >> ${shellQuote(invocationLog)}\n` +
                `if [ "$2" != "--payload-dir" ]; then echo '${missingPayloadResultJson()}'; exit 1; fi\n` +
                `echo '${startResultJson("start")}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        let lookups = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                payloadDirFallback: () => {
                    lookups += 1;
                    return "/qualified/package";
                },
            });

            const result = await policy.start();

            expect(result.reason).toBe("started");
            expect(lookups).toBe(1);
            expect(readFileSync(invocationLog, "utf8").trim().split("\n")).toEqual([
                "start",
                "start --payload-dir /qualified/package",
            ]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the fallback retry spends what the first launch left, not a fresh aggregate", async () => {
        // The aggregate is one request-to-transport bound for the command. A
        // first launch that answers `native_payload_missing`, plus the package
        // lookup that follows it, both spend from it — so handing the retry the
        // full aggregate again would let one `start` run twice the budget its
        // platform was qualified for.
        const root = tempDir("eidnara-policy-fallback-budget-");
        const invocationLog = path.join(root, "budget-invocations.log");
        const binary = path.join(root, "budget-eidnara-host.sh");
        // The retry's two seconds fit a fresh aggregate but not the residual.
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$*" >> ${shellQuote(invocationLog)}\n` +
                `if [ "$2" != "--payload-dir" ]; then sleep 1; echo '${missingPayloadResultJson()}'; exit 1; fi\n` +
                `sleep 2\necho '${startResultJson("start")}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        const LOOKUP_MS = 500;
        const AGGREGATE_MS = 3_000;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: AGGREGATE_MS,
                payloadDirFallback: () => {
                    // Stands in for resolving and hashing the certified package,
                    // which is synchronous on the real path.
                    const until = Date.now() + LOOKUP_MS;
                    while (Date.now() < until) {
                        /* burn budget before the retry */
                    }
                    return "/qualified/package";
                },
            });

            const started = Date.now();
            const result = await policy.start();
            const elapsed = Date.now() - started;

            // Both invocations happened, so the retry really did run.
            expect(readFileSync(invocationLog, "utf8").trim().split("\n")).toEqual([
                "start",
                "start --payload-dir /qualified/package",
            ]);
            // A fresh aggregate would let the retry return `started` after about 3.5 seconds.
            expect(result.reason).toBe("startup_timeout");
            expect(elapsed).toBeGreaterThanOrEqual(AGGREGATE_MS - 100);
            expect(elapsed).toBeLessThan(AGGREGATE_MS + 500);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 30_000);

    test("status and doctor route through the native probe of the trusted target", async () => {
        const root = tempDir("eidnara-policy-native-");
        const { binary, invocationLog } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const status = await policy.status();
            expect(status.command).toBe("status");
            expect(status.state).toBe("running");
            const doctor = await policy.doctor();
            expect(doctor.command).toBe("doctor");
            expect(invocations(invocationLog)).toEqual(["probe", "probe"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a link is not named in the place of a cause that no link brings about", () => {
        const root = fs.realpathSync(tempDir("eidnara-policy-own-cause-"));
        onTestFinished(() => rmSync(root, { recursive: true, force: true }));
        const bootstrap = path.join(root, "eidnara", "host-bootstrap");
        const context = linkedSentence(root, "eidnara/context");
        leaveLink(path.join(root, "eidnara", "context"), path.join(root, "disk"));
        const env = { XDG_DATA_HOME: root };
        const told = (reason: string, stagingFault?: StagingFault) =>
            policyFor({ env, stagingFault }).obstacle({
                ...JSON.parse(startResultJson("start")),
                ok: false,
                reason,
            });
        expect(told("wedged")).toBe(context);
        expect(told("data_dir_too_long")).toContain("Set XDG_DATA_HOME to a shorter");
        expect(told("unsupported_filesystem")).toContain("runs no program or is unsupported");
        for (const reason of [
            "data_dir_too_long",
            "unsupported_filesystem",
            "unsupported_platform",
            "unsupported_install_layout",
            "insufficient_storage",
            "connections_full",
            "incompatible_daemon",
            "incompatible_module",
            "incompatible_epochs",
            "local_embeddings_degraded",
        ])
            expect(told(reason) ?? "").not.toContain("symbolic link");

        // A command with a path that is not shown as it is spelled would name another one.
        const unshown = path.join(root, "da\u00a0ta");
        leaveLink(path.join(unshown, "eidnara", "context"), path.join(root, "disk"));
        const wedged = { ...JSON.parse(startResultJson("start")), ok: false, reason: "wedged" };
        expect(policyFor({ env: { XDG_DATA_HOME: unshown } }).obstacle(wedged)).toBe(
            linkedSentence(unshown, "eidnara/context", { isShown: false }),
        );

        // The launcher never came to the link where it recorded a directory ahead of it. Where the reason is another one,
        // that directory is not told, and the link is.
        const open = { directory: bootstrap, fault: "it is open to other users" };
        expect(told("native_payload_invalid", open)).toContain(
            `${bootstrap}': it is open to other`,
        );
        expect(told("not_running", open)).toBe(context);
        const above = { directory: path.dirname(root), fault: "it cannot be read" };
        expect(told("data_dir_insecure", above)).toContain(
            `${above.directory}': it cannot be read`,
        );
        // A link at the directory that it recorded is the cause.
        fs.symlinkSync(path.join(root, "disk"), bootstrap);
        const linked = { directory: bootstrap, fault: "ENOTDIR: not a directory" };
        const said = linkedSentence(root, "eidnara/host-bootstrap");
        expect(told("native_payload_invalid", linked)).toBe(said);
        // A file in the place of a directory ahead of the link is what stands in the way.
        rmSync(bootstrap);
        fs.writeFileSync(path.join(root, "eidnara", "harness-closures"), "no directory");
        expect(told("wedged")).toContain("A daemon hangs, or one of Eidnara's own directories");
    });

    test("a store that did not open names a link that can keep it from opening, and no other", () => {
        const root = fs.realpathSync(tempDir("eidnara-policy-of-store-"));
        onTestFinished(() => rmSync(root, { recursive: true, force: true }));
        const told = (reason: string) =>
            policyFor({ env: { XDG_DATA_HOME: root } }).obstacle({
                ...JSON.parse(startResultJson("start")),
                ok: false,
                reason,
            });
        const ofStore = [
            "storage_starting",
            "storage_unavailable",
            "kernel_starting",
            "kernel_unavailable",
        ];
        // A model's run alone opens that one.
        leaveLink(path.join(root, "eidnara", "model_execution", "cwd"), path.join(root, "disk"));
        expect(ofStore.map(told)).toEqual(Array(4).fill(undefined));
        expect(told("not_running")).toBe(linkedSentence(root, "eidnara/model_execution/cwd"));
        leaveLink(path.join(root, "eidnara", "context", "kernel"), path.join(root, "disk"));
        const kernel = linkedSentence(root, "eidnara/context/kernel");
        expect(ofStore.map(told)).toEqual([undefined, undefined, kernel, kernel]);
        rmSync(path.join(root, "eidnara", "context"), { recursive: true });
        leaveLink(path.join(root, "eidnara", "context"), path.join(root, "disk"));
        const context = linkedSentence(root, "eidnara/context");
        expect([...ofStore, "not_running"].map(told)).toEqual(Array(5).fill(context));
    });

    // Each stands for a daemon: the name of its program, and its data root's log for its output. None is asked for by a name.
    test("where a link keeps the stop from a daemon, the one of this data root is named by its number", async () => {
        const scratch = fs.realpathSync(tempDir("eidnara-policy-ends-"));
        onTestFinished(() => rmSync(scratch, { recursive: true, force: true }));
        const daemonOf = (root: string) => {
            const coordination = path.join(root, ".eidnara-coordination");
            mkdirSync(coordination, { recursive: true });
            const log = fs.openSync(path.join(coordination, "eidnara.log"), "a");
            const child = childProcess.spawn("sleep", ["300"], {
                argv0: "eidnara-host",
                stdio: ["ignore", log, log],
            });
            fs.closeSync(log);
            const ended = new Promise((resolve) => child.once("exit", resolve));
            const end = () => {
                child.kill();
                return ended;
            };
            onTestFinished(() => void end());
            return { pid: child.pid, end };
        };
        const [root, other] = [path.join(scratch, "data"), path.join(scratch, "other")];
        const answer = { ...JSON.parse(startResultJson("stop")), ok: false, reason: "wedged" };
        const policy = policyFor({ env: { XDG_DATA_HOME: root } });
        const own = daemonOf(root);
        daemonOf(other);
        leaveLink(path.join(root, "eidnara"), path.join(scratch, "disk"));
        const said = (place: string, pid?: number) => linkedSentence(root, place, { daemon: pid });
        expect(policy.obstacle(answer)).toBe(said("eidnara", own.pid));
        // A notice can be read when the number is another process's.
        const isNotice = true;
        const notice = linkedSentence(root, "eidnara", { isNotice });
        expect(policy.obstacle(answer, isNotice)).toBe(notice);

        // The log goes with its directory: on the same disk it stays the file that the daemon holds, and elsewhere that
        // file is gone and another stands there.
        const coordination = path.join(root, ".eidnara-coordination");
        const moved = path.join(scratch, "coordination");
        fs.renameSync(coordination, moved);
        fs.symlinkSync(moved, coordination);
        expect(policy.obstacle(answer)).toBe(said(".eidnara-coordination", own.pid));
        rmSync(coordination);
        fs.renameSync(moved, coordination);
        rmSync(coordination, { recursive: true });
        mkdirSync(moved);
        fs.writeFileSync(path.join(moved, "eidnara.log"), "a copy");
        fs.symlinkSync(moved, coordination);
        expect(policy.obstacle(answer)).toBe(said(".eidnara-coordination", own.pid));

        // Two that fit, or none, and no number stands there.
        rmSync(coordination);
        const second = daemonOf(root);
        expect(policy.obstacle(answer)).toBe(said("eidnara"));
        await own.end();
        expect(policy.obstacle(answer)).toBe(said("eidnara", second.pid));
        await second.end();
        expect(policy.obstacle(answer)).toBe(said("eidnara"));
        // The log of a daemon in a container can have the same name, and is another file.
        const log = path.join(root, ".eidnara-coordination", "eidnara.log");
        const named = spyOn(fs, "readlinkSync").mockReturnValue(log as never);
        onTestFinished(() => named.mockRestore());
        expect(policy.obstacle(answer)).toBe(said("eidnara"));
        expect(named).toHaveBeenCalled();
    });

    // The daemon serves its report while it tries a store behind a link again and again, until its time for that is up.
    test.each([
        ["eidnara/context", "storage", "starting", "storage_starting", "wait_and_retry"],
        ["eidnara/context", "storage", "unavailable", "storage_unavailable", "inspect_storage"],
        ["eidnara/context/kernel", "kernel", "starting", "kernel_starting", "wait_and_retry"],
        [
            "eidnara/context/kernel/leases",
            "kernel",
            "starting",
            "kernel_starting",
            "wait_and_retry",
        ],
        [
            "eidnara/context/kernel/artifacts/objects",
            "kernel",
            "starting",
            "kernel_starting",
            "wait_and_retry",
        ],
        [
            "eidnara/context/kernel/artifacts/tmp",
            "kernel",
            "starting",
            "kernel_starting",
            "wait_and_retry",
        ],
        [
            "eidnara/context/kernel/artifacts",
            "kernel",
            "unavailable",
            "kernel_unavailable",
            "inspect_storage",
        ],
    ] as const)("a link at %s is named beside a %s that is %s", async (place, component, state, reason, remediation) => {
        const root = fs.realpathSync(tempDir("eidnara-policy-linked-"));
        try {
            const moved = path.join(root, "disk");
            leaveLink(path.join(root, "data", place), moved);
            const { binary } = fakeBinary(root);
            const ready = { state: "ready", reason: "healthy" } as const;
            const readiness = { transport: ready, storage: ready, kernel: ready };
            const policy = policyFor({
                env: { XDG_DATA_HOME: path.join(root, "data") },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    readiness: { ...readiness, [component]: { state, reason } },
                }),
            });
            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result).toMatchObject({ ok: false, state: "running", reason, remediation });
                const said = linkedSentence(path.join(root, "data"), place);
                expect(policy.obstacle(result)).toBe(said);
                expect(JSON.stringify(result)).not.toContain(root);
            }
            expect(fs.readdirSync(moved)).toEqual([]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status and doctor derive health from authenticated component readiness", async () => {
        const root = tempDir("eidnara-policy-readiness-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    readiness: {
                        transport: { state: "ready", reason: "healthy" },
                        storage: { state: "unavailable", reason: "storage_unavailable" },
                        local_embeddings: {
                            state: "degraded",
                            reason: "local_embeddings_degraded",
                        },
                    },
                }),
            });

            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(false);
                expect(result.reason).toBe("storage_unavailable");
                expect(result.readiness?.storage?.state).toBe("unavailable");
                expect(result.readiness?.local_embeddings?.state).toBe("degraded");
                expect(result.versions.daemon).toBe("eidnara-host/0.1.0");
                expect(result.checks.map((check) => [check.id, check.status])).toEqual([
                    ["compatibility.daemon", "pass"],
                    ["compatibility.epochs", "pass"],
                    ["compatibility.modules", "pass"],
                    ["readiness.local_embeddings", "fail"],
                    ["readiness.storage", "fail"],
                    ["readiness.transport", "pass"],
                ]);
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test.each([
        ["idle", "healthy", "pass"],
        ["unsupported", "local_embeddings_unsupported", "skip"],
    ] as const)("status and doctor pass a daemon whose embedding lane is %s", async (state, reason, status) => {
        const root = tempDir("eidnara-policy-readiness-idle-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    readiness: {
                        transport: { state: "ready", reason: "healthy" },
                        storage: { state: "ready", reason: "healthy" },
                        local_embeddings: { state, reason },
                    },
                }),
            });

            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(true);
                expect(result.reason).toBe("healthy");
                expect(result.versions.wire).toBe(WIRE_DIGEST);
                expect(result.readiness?.local_embeddings?.state).toBe(state);
                expect(
                    result.checks.find((check) => check.id === "readiness.local_embeddings"),
                ).toEqual({ id: "readiness.local_embeddings", status, reason, remediation: null });
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status of another build's daemon tells its Bedrock address and keeps the refusal", async () => {
        const root = tempDir("eidnara-policy-foreign-");
        const { binary } = fakeBinary(root);
        const wire = "0".repeat(64);
        const native = JSON.parse(startResultJson("status"));
        const refused = {
            ...native,
            ok: false,
            reason: "incompatible_daemon",
            remediation: "align_versions",
            readiness: null,
            versions: { ...native.versions, wire },
        };
        writeFileSync(binary, `#!/bin/sh\necho '${JSON.stringify(refused)}'\nexit 1\n`);
        const settings = {
            network: { taken: [], left_out: {} },
            bedrock_endpoint: "https://gw.corp",
            aws_credentials: { kind: "environment", state: "ready", consecutive_failures: 0 },
        };
        const readiness = { transport: { state: "ready", reason: "healthy" } } as const;
        try {
            for (const isRead of [true, false]) {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => {
                        if (!isRead) throw new Error("the daemon is full");
                        const seen = { wireDigest: wire, evaluatedThrough: "daemon" } as const;
                        return { ...compatibleObservation(), ...seen, ...settings, readiness };
                    },
                });
                const status = await policy.status();
                const told = isRead ? settings : {};
                expect(status).toMatchObject({ ok: false, reason: "incompatible_daemon", ...told });
                expect(status.versions.wire).toBe(wire);
                const ids = status.checks.map((check) => check.id);
                expect(ids.includes("readiness.transport")).toBe(isRead);
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status and doctor ask for the payload of their own build, and tell another one's report beside the refusal", async () => {
        const root = tempDir("eidnara-policy-another-payload-");
        const { binary } = fakeBinary(root);
        const own = "a".repeat(64);
        const healthy = startResultJson("status");
        const check = {
            id: "artifact.current_generation",
            status: "fail",
            reason: "native_payload_invalid",
            remediation: "reinstall_eidnara",
        } as const;
        const refused = JSON.stringify({
            ...JSON.parse(healthy),
            ok: false,
            reason: check.reason,
            remediation: check.remediation,
            checks: [check],
        });
        writeFileSync(
            binary,
            `#!/bin/sh\ncase "$*" in\n*" --payload-manifest-digest ${own}") echo '${refused}'; exit 1 ;;\nesac\necho '${healthy}'\n`,
        );
        const readiness = { storage: { state: "ready", reason: "healthy" } } as const;
        try {
            for (const payloadManifestDigest of [own, undefined]) {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({ ...compatibleObservation(), readiness }),
                    ...(payloadManifestDigest === undefined ? {} : { payloadManifestDigest }),
                });
                const isAnother = payloadManifestDigest !== undefined;
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.state).toBe("running");
                    expect(result.ok).toBe(!isAnother);
                    expect(result.reason).toBe(isAnother ? check.reason : "healthy");
                    const ids = result.checks.map(({ id }) => id);
                    expect(ids.includes(check.id)).toBe(isAnother);
                    expect(ids).toContain("readiness.storage");
                }
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status and doctor pass no component that calls itself healthy in a state that is not", async () => {
        const root = tempDir("eidnara-policy-readiness-contradiction-");
        const { binary } = fakeBinary(root);
        try {
            for (const state of ["unavailable", "idle"]) {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({
                        ...compatibleObservation(),
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state, reason: "healthy" },
                            local_embeddings: { state: "idle", reason: "healthy" },
                        },
                    }),
                });
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.ok).toBe(false);
                    const failed = result.checks.filter((check) => check.status === "fail");
                    expect(failed.map((check) => check.id)).toEqual(["readiness.storage"]);
                }
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("status and doctor classify kernel readiness as pass, warn, or fail", async () => {
        const cases = [
            {
                kernel: { state: "ready", reason: "healthy" },
                status: "pass",
                ok: true,
                remediation: null,
            },
            {
                kernel: { state: "ready", reason: "kernel_commit_refused_for_storage" },
                status: "warn",
                ok: true,
                remediation: "inspect_storage",
            },
            {
                kernel: { state: "ready", reason: "kernel_lagging" },
                status: "warn",
                ok: true,
                remediation: "inspect_kernel_projector",
            },
            {
                kernel: { state: "ready", reason: "kernel_capacity_warn" },
                status: "warn",
                ok: true,
                remediation: "inspect_storage",
            },
            {
                kernel: { state: "ready", reason: "no_required_consumer" },
                status: "warn",
                ok: true,
                remediation: null,
            },
            {
                kernel: { state: "starting", reason: "kernel_starting" },
                status: "fail",
                ok: false,
                remediation: "wait_and_retry",
            },
            {
                kernel: { state: "unavailable", reason: "kernel_unavailable" },
                status: "fail",
                ok: false,
                remediation: "inspect_storage",
            },
        ] as const;
        for (const { kernel, status, ok, remediation } of cases) {
            const root = tempDir(`eidnara-policy-kernel-${kernel.reason}-`);
            const { binary } = fakeBinary(root);
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({
                        ...compatibleObservation(),
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state: "ready", reason: "healthy" },
                            local_embeddings: { state: "ready", reason: "healthy" },
                            kernel,
                        },
                    }),
                });
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.ok).toBe(ok);
                    // A warn-class kernel reason never becomes the result reason.
                    expect(result.reason).toBe(ok ? "healthy" : kernel.reason);
                    expect(result.readiness?.kernel).toEqual(kernel);
                    expect(result.checks.find((check) => check.id === "readiness.kernel")).toEqual({
                        id: "readiness.kernel",
                        status,
                        reason: kernel.reason,
                        remediation,
                    });
                    // The rendered result must round-trip through the strict parser.
                    expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
                }
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        }
    });

    test("a latched artifact store fails status and doctor with its reason and the remedy of a restart", async () => {
        const latchedMetrics = {
            components: {
                context: {
                    metrics: {
                        storage_state: "ready",
                        kernel: kernelHealthBlocks.kernel_ingestion_fail_closed,
                    },
                },
            },
        };
        const root = tempDir("eidnara-policy-kernel-latched-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    readiness: {
                        transport: { state: "ready", reason: "healthy" },
                        storage: { state: "ready", reason: "healthy" },
                        // A failing reason that ranks behind the latch leaves the latch the result's reason.
                        local_embeddings: {
                            state: "degraded",
                            reason: "local_embeddings_degraded",
                        },
                        kernel: kernelReadiness(latchedMetrics),
                    },
                }),
            });
            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(false);
                expect(result.state).toBe("running");
                expect(result.reason).toBe("kernel_ingestion_fail_closed");
                expect(result.remediation).toBe("run_daemon_restart");
                expect(result.checks.find((check) => check.id === "readiness.kernel")).toEqual({
                    id: "readiness.kernel",
                    status: "fail",
                    reason: "kernel_ingestion_fail_closed",
                    remediation: "run_daemon_restart",
                });
                expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a limit on open files that is too low reaches the result and changes no verdict", async () => {
        const root = tempDir("eidnara-policy-open-files-");
        const { binary } = fakeBinary(root);
        try {
            const open_files = { limit: 700, needed: 864 };
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    open_files,
                    readiness: {
                        transport: { state: "ready", reason: "healthy" },
                        storage: { state: "ready", reason: "healthy" },
                        local_embeddings: { state: "ready", reason: "healthy" },
                    },
                }),
            });
            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(true);
                expect(result.open_files).toEqual(open_files);
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the summarizer's failed runs reach the result and change no verdict", async () => {
        const root = tempDir("eidnara-policy-summarizer-");
        const { binary } = fakeBinary(root);
        try {
            const summarizer_failures = {
                pi: {
                    model_chain_digest: "0a".repeat(32),
                    models: [{ position: 1, cause: "refused" }],
                },
            };
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    summarizer_failures,
                    readiness: {
                        transport: { state: "ready", reason: "healthy" },
                        storage: { state: "ready", reason: "healthy" },
                        local_embeddings: { state: "ready", reason: "healthy" },
                    },
                }),
            });
            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(true);
                expect(result.summarizer_failures).toEqual(summarizer_failures);
                expect(parseDaemonResult(JSON.stringify(result)).summarizer_failures).toEqual(
                    summarizer_failures,
                );
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the capture queue reaches the result, and neither it nor its absence changes a verdict", async () => {
        const root = tempDir("eidnara-policy-capture-queue-");
        const { binary } = fakeBinary(root);
        const queue = {
            waiting: 3,
            leased: 1,
            retrying: 2,
            paused: 1,
            prepared: 0,
            oldest_pending_age_ms: 93_600_000,
            next_pause_end_in_ms: 1_767_000,
            stored: 12,
            given_up: 1,
            ended: 0,
            refused: 16,
            sampled_at_ms: 1_798_337_218_984,
        };
        try {
            for (const memory_capture of [queue, undefined]) {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({
                        ...compatibleObservation(),
                        ...(memory_capture === undefined ? {} : { memory_capture }),
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state: "ready", reason: "healthy" },
                            local_embeddings: { state: "ready", reason: "healthy" },
                        },
                    }),
                });
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.ok).toBe(true);
                    expect(result.checks.filter(({ status }) => status === "fail")).toEqual([]);
                    expect("memory_capture" in result).toBe(memory_capture !== undefined);
                    expect(parseDaemonResult(JSON.stringify(result)).memory_capture).toEqual(
                        memory_capture,
                    );
                }
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the AWS credential observation is advisory and never changes the readiness verdict", async () => {
        const root = tempDir("eidnara-policy-aws-credentials-");
        const { binary } = fakeBinary(root);
        try {
            for (const state of hostRelease.aws_credentials.states) {
                const aws_credentials = {
                    kind: "profile",
                    state,
                    consecutive_failures: 3,
                } as const;
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({
                        ...compatibleObservation(),
                        aws_credentials: aws_credentials as never,
                        bedrock_endpoint: "https://gw.corp",
                        network: { taken: ["NO_PROXY"], left_out: {} },
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state: "ready", reason: "healthy" },
                            local_embeddings: { state: "ready", reason: "healthy" },
                        },
                    }),
                });
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.ok).toBe(true);
                    expect(result.reason).toBe("healthy");
                    expect(result.aws_credentials).toEqual(aws_credentials as never);
                    expect(result.bedrock_endpoint).toBe("https://gw.corp");
                    expect(result.network).toEqual({ taken: ["NO_PROXY"], left_out: {} });
                    expect(parseDaemonResult(JSON.stringify(result)).aws_credentials).toEqual(
                        aws_credentials as never,
                    );
                }
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a component still starting carries the state its promoted reason requires", async () => {
        const cases = [
            { component: "transport", record: { state: "starting", reason: "starting" } },
            { component: "storage", record: { state: "starting", reason: "starting" } },
            { component: "local_embeddings", record: { state: "starting", reason: "starting" } },
            { component: "kernel", record: { state: "starting", reason: "starting" } },
        ] as const;
        for (const { component, record } of cases) {
            const root = tempDir(`eidnara-policy-${component}-starting-`);
            const { binary } = fakeBinary(root);
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({
                        ...compatibleObservation(),
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state: "ready", reason: "healthy" },
                            local_embeddings: { state: "ready", reason: "healthy" },
                            kernel: { state: "ready", reason: "healthy" },
                            [component]: record,
                        },
                    }),
                });
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.ok).toBe(false);
                    expect(result.reason).toBe("starting");
                    expect(result.state).toBe("starting");
                    expect(result.remediation).toBe("wait_and_retry");
                    expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
                }
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        }
    });

    test("status and doctor surface authenticated daemon, module, and epoch mismatches", async () => {
        const cases = [
            {
                reason: "incompatible_daemon",
                observation: {
                    ...compatibleObservation(),
                    authenticatedPeer: authenticatedPeerAt("eidnara-host/0.2.0"),
                },
                failedCheck: "compatibility.daemon",
            },
            {
                reason: "incompatible_module",
                observation: {
                    ...compatibleObservation(),
                    catalog: compatibleCatalog.map((entry) =>
                        entry.module_id === "context" ? catalogEntry("context", "0.2.0") : entry,
                    ),
                },
                failedCheck: "compatibility.modules",
            },
            {
                reason: "incompatible_epochs",
                observation: {
                    ...compatibleObservation(),
                    epochs: {
                        ...hostRelease.epochs,
                        state_sync: hostRelease.epochs.state_sync + 1,
                    },
                },
                failedCheck: "compatibility.epochs",
            },
        ] as const;

        for (const { reason, observation, failedCheck } of cases) {
            const root = tempDir(`eidnara-policy-${reason}-`);
            const { binary, invocationLog } = fakeBinary(root);
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    readinessProbe: async () => ({
                        ...observation,
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state: "ready", reason: "healthy" },
                            local_embeddings: { state: "ready", reason: "healthy" },
                        },
                    }),
                });

                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.ok).toBe(false);
                    expect(result.state).toBe("running");
                    expect(result.reason).toBe(reason);
                    expect(result.remediation).toBe("align_versions");
                    expect(result.checks.find((check) => check.id === failedCheck)).toMatchObject({
                        status: "fail",
                        reason,
                    });
                }
                expect(invocations(invocationLog)).toEqual(["probe", "probe"]);
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        }
    });

    test("a short-circuited probe reports no check for an unobserved component", async () => {
        const root = tempDir("eidnara-policy-unobserved-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                // The daemon stage failed, so host.status never ran: only the
                // handshake-proven transport state is reported.
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    authenticatedPeer: authenticatedPeerAt("eidnara-host/0.2.0"),
                    catalog: [],
                    epochs: {},
                    evaluatedThrough: "daemon" as const,
                    readiness: { transport: { state: "ready", reason: "healthy" } },
                }),
            });

            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.reason).toBe("incompatible_daemon");
                const ids = result.checks.map((check) => check.id);
                expect(ids).toContain("compatibility.daemon");
                // Never observed, so they must not be asserted as failures that
                // would point remediation away from the version mismatch.
                expect(ids).not.toContain("readiness.storage");
                expect(ids).not.toContain("readiness.local_embeddings");
                // Stages the probe never reached emit no verdict either.
                expect(ids).not.toContain("compatibility.modules");
                expect(ids).not.toContain("compatibility.epochs");
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a failing readiness probe keeps the observation it already proved and says it got no report", async () => {
        // The native probe child already answered and was validated, so a
        // readiness failure on top of it must not be reported as an internal
        // error for a daemon this call verifiably observed. Same rule the
        // storage probe follows: degrade, never erase a successful observation.
        const root = tempDir("eidnara-policy-readiness-failure-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => {
                    throw new Error("route collapsed mid-probe");
                },
            });
            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(true);
                expect(result.state).toBe("running");
                expect(result.reason).not.toBe("internal_error");
                // The native result's own readiness survives untouched, and the only
                // probe-derived check is the warning that the daemon gave no report.
                expect(result.readiness?.storage).toBeUndefined();
                expect(result.readiness?.local_embeddings).toBeUndefined();
                const added = result.checks.filter(({ id }) => id.startsWith("readiness."));
                expect(added).toEqual([NO_REPORT]);
                expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the readiness probe is bounded by what the probe child left of the aggregate", async () => {
        // The aggregate is a request-to-transport bound shared with the child, so
        // the probe gets the residual rather than a fresh full budget. The floor
        // is also load-bearing: it must never hand out a token 1ms budget, which
        // would start a probe that can only fail.
        const root = tempDir("eidnara-policy-readiness-residual-");
        const CHILD_MS = 1_000;
        // Under the probe's own bound plus the child's runtime, so that the residual decides.
        const AGGREGATE_MS = 5_500;
        const { binary } = fakeBinary(root, { sleepSeconds: CHILD_MS / 1_000 });
        const budgets: number[] = [];
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: AGGREGATE_MS,
                readinessProbe: async (budgetMs) => {
                    budgets.push(budgetMs);
                    return {
                        ...compatibleObservation(),
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                        },
                    };
                },
            });
            const result = await policy.status();
            expect(result.ok).toBe(true);
            expect(budgets).toHaveLength(1);
            // The child's second of runtime came out of the aggregate.
            expect(budgets[0]).toBeLessThan(AGGREGATE_MS - CHILD_MS + 1);
            // And a real budget was handed over, not the old 1ms floor.
            expect(budgets[0]).toBeGreaterThan(1);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("the readiness probe of a silent daemon gets its own bound, not the whole aggregate", async () => {
        const root = tempDir("eidnara-policy-readiness-bound-");
        const { binary } = fakeBinary(root);
        const budgets: number[] = [];
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 60_000,
                readinessProbe: async (budgetMs) => {
                    budgets.push(budgetMs);
                    throw new Error("no answer");
                },
            });
            await policy.status();
            await policy.doctor();
            expect(budgets).toEqual([OBSERVATION_HARD_BUDGET_MS, OBSERVATION_HARD_BUDGET_MS]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("the reported readiness reason follows contract precedence, not check-id order", async () => {
        const root = tempDir("eidnara-policy-readiness-precedence-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    readiness: {
                        // `readiness.storage` sorts before `readiness.transport`,
                        // but `authentication_failed` outranks `storage_unavailable`
                        // in the release contract's failing-reason precedence.
                        transport: { state: "unavailable", reason: "authentication_failed" },
                        storage: { state: "unavailable", reason: "storage_unavailable" },
                        local_embeddings: {
                            state: "degraded",
                            reason: "local_embeddings_degraded",
                        },
                    },
                }),
            });

            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(false);
                expect(result.reason).toBe("authentication_failed");
                expect(result.remediation).toBe("inspect_daemon_process");
                // The check list itself stays sorted by id: the v1 result
                // requires lexicographically sorted unique check ids.
                expect(result.checks.map((check) => check.id)).toEqual([
                    "compatibility.daemon",
                    "compatibility.epochs",
                    "compatibility.modules",
                    "readiness.local_embeddings",
                    "readiness.storage",
                    "readiness.transport",
                ]);
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a readiness probe that ignores its budget cannot hold status past the aggregate", async () => {
        const root = tempDir("eidnara-policy-readiness-budget-");
        const { binary } = fakeBinary(root);
        try {
            const budgets: number[] = [];
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 750,
                readinessProbe: (budgetMs) => {
                    budgets.push(budgetMs);
                    return new Promise<never>(() => {});
                },
            });
            const unprobed = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 750,
            });
            for (const command of ["status", "doctor"] as const) {
                const startedAt = performance.now();
                const result = await policy[command]();
                const elapsed = performance.now() - startedAt;
                // The aggregate deadline drops only readiness; native status remains healthy.
                expect(elapsed).toBeLessThan(750 + 500);
                const native = await unprobed[command]();
                expect(result).toEqual({ ...native, checks: [...native.checks, NO_REPORT] });
                expect(result.ok).toBe(true);
                expect(result.reason).toBe("healthy");
            }
            expect(budgets).toHaveLength(2);
            for (const budget of budgets) expect(budget).toBeLessThanOrEqual(750);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a readiness probe whose synchronous prefix outlasts the aggregate is dropped", async () => {
        const root = tempDir("eidnara-policy-readiness-sync-prefix-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 750,
                readinessProbe: (budgetMs) => {
                    const until = performance.now() + budgetMs + 200;
                    while (performance.now() < until) {
                        // spin
                    }
                    return Promise.resolve({
                        ...compatibleObservation(),
                        readiness: {
                            transport: { state: "ready", reason: "healthy" },
                            storage: { state: "unavailable", reason: "storage_unavailable" },
                        },
                    });
                },
            });
            for (const command of ["status", "doctor"] as const) {
                const result = await policy[command]();
                // The stale observation is refused; the native probe's verdict stands alone.
                expect(result.ok).toBe(true);
                expect(result.reason).toBe("healthy");
                expect(
                    result.checks.find((check) => check.id === "readiness.storage"),
                ).toBeUndefined();
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a compatibility verdict beyond the reported stage still fails status and doctor", async () => {
        const root = tempDir("eidnara-policy-verdict-beyond-stage-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                readinessProbe: async () => ({
                    ...compatibleObservation(),
                    // The daemon stage passed and the probe stopped there, yet the
                    // snapshot carries mismatched epochs.
                    epochs: { ...compatibleObservation().epochs, tagger: 99 },
                    evaluatedThrough: "daemon" as const,
                    readiness: { transport: { state: "ready", reason: "healthy" } },
                }),
            });
            for (const result of [await policy.status(), await policy.doctor()]) {
                expect(result.ok).toBe(false);
                expect(result.reason).toBe("incompatible_epochs");
                expect(result.remediation).toBe("align_versions");
                // The unreached stage is still not asserted as a check.
                expect(
                    result.checks.find((check) => check.id === "compatibility.epochs"),
                ).toBeUndefined();
                expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("restart resolves the certified payload before one native transaction", async () => {
        const root = tempDir("eidnara-policy-restart-payload-");
        const invocationLog = path.join(root, "restart-invocations.log");
        const binary = path.join(root, "restart-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$*" >> ${shellQuote(invocationLog)}\necho '${restartResultJson()}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        let lookups = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                payloadDirFallback: () => {
                    lookups += 1;
                    return "/qualified/package";
                },
            });
            const result = await policy.restart();
            expect(result.effects).toEqual({
                stop_committed: true,
                start_committed: true,
            });
            expect(lookups).toBe(1);
            expect(readFileSync(invocationLog, "utf8").trim()).toBe(
                "restart --payload-dir /qualified/package",
            );
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a joiner with a non-finite deadline is rejected without cancelling the start", async () => {
        // Gating only the create path left joiners reaching raceWaiter, where a
        // non-finite budget survives the residual subtraction and setTimeout
        // coerces it to 1ms. The discriminating case is a shared start that
        // settles inside one microtask drain: the joiner then ADOPTS the result
        // on an invalid budget instead of being rejected, so identical input
        // resolves or rejects purely on whether another demand was in flight.
        // launchTarget: null gives exactly that — start() returns a local result
        // without spawning.
        const root = tempDir("eidnara-policy-joiner-deadline-");
        try {
            const policy = policyFor({ env: { XDG_DATA_HOME: root }, launchTarget: null });
            // Created in the same tick, so the joiners below observe it in flight.
            const creator = policy.demandStart({
                origin: "managed-default",
                capability: "context",
                deadlineMs: 20_000,
            });
            expect(policy.inflightStartCount).toBe(1);

            const joinerOutcomes: string[] = [];
            for (const deadlineMs of [Number.NaN, Number.POSITIVE_INFINITY, 0, -5]) {
                try {
                    const outcome = await policy.demandStart({
                        origin: "managed-default",
                        capability: "context",
                        deadlineMs,
                    });
                    joinerOutcomes.push(`adopted:${outcome.result.reason}`);
                } catch (error) {
                    joinerOutcomes.push(`detached:${(error as WaiterDetachedError).cause_kind}`);
                }
            }
            // Every joiner is rejected; none adopts a result it had no budget for.
            expect(joinerOutcomes).toEqual([
                "detached:deadline",
                "detached:deadline",
                "detached:deadline",
                "detached:deadline",
            ]);

            // Rejecting joiners is not cancelling: the creator's start still
            // resolves, which is the detach-only guarantee this design requires.
            const outcome = await creator;
            expect(outcome.result.reason).toBe("native_payload_missing");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 30_000);

    test("an already-inactive first demand never spawns the daemon", async () => {
        // `start()` is async, but its synchronous prefix runs all the way through
        // runNativeLifecycle to spawn() before the first await. Detaching only
        // inside raceWaiter would therefore leave a mutating child running for a
        // caller that was already gone, with no live waiter to own it.
        const root = tempDir("eidnara-policy-inactive-demand-");
        try {
            const { binary, invocationLog } = fakeBinary(root);
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const aborted = AbortSignal.abort();
            let abortKind: string | null = null;
            try {
                await policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    signal: aborted,
                });
            } catch (error) {
                abortKind = (error as WaiterDetachedError).cause_kind;
            }
            expect(abortKind).toBe("aborted");

            let deadlineKind: string | null = null;
            try {
                await policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs: 0,
                });
            } catch (error) {
                deadlineKind = (error as WaiterDetachedError).cause_kind;
            }
            expect(deadlineKind).toBe("deadline");

            // Non-finite budgets are inactive too, not generous: NaN stays NaN
            // through the residual subtraction, and setTimeout coerces both NaN
            // and Infinity to a 1ms delay, so the waiter would detach at once
            // and leave the start unowned.
            for (const deadlineMs of [Number.NaN, Number.POSITIVE_INFINITY]) {
                let kind: string | null = null;
                try {
                    await policy.demandStart({
                        origin: "managed-default",
                        capability: "context",
                        deadlineMs,
                    });
                } catch (error) {
                    kind = (error as WaiterDetachedError).cause_kind;
                }
                expect(kind).toBe("deadline");
            }

            // The load-bearing assertion: no native invocation happened at all.
            expect(invocations(invocationLog)).toEqual([]);
            expect(policy.inflightStartCount).toBe(0);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("preflight time is deducted from the native aggregate", async () => {
        // The aggregate is a request-to-transport bound, so a slow synchronous
        // preflight must shrink the child's share of it rather than being
        // followed by a fresh full budget. Exhausting it entirely is this
        // command's timeout, and nothing was spawned, so a restart reports no
        // committed effects rather than unknown ones.
        const root = tempDir("eidnara-policy-preflight-budget-");
        try {
            const { binary, invocationLog } = fakeBinary(root);
            const SYNC_MS = 300;
            const slowGate: PlatformReaders = {
                platform: "linux",
                arch: "x64",
                kernelRelease: () => "6.1.0",
                glibcVersion: () => {
                    const until = Date.now() + SYNC_MS;
                    while (Date.now() < until) {}
                    return "2.34";
                },
                procSelfFdUsable: () => true,
            };
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                platformReaders: slowGate,
                // Smaller than the preflight cost, so the residual is exhausted.
                outerAggregateMs: SYNC_MS / 3,
            });
            const result = await policy.start();
            expect(result.reason).toBe("startup_timeout");
            expect(result.ok).toBe(false);
            // No child was spawned: the budget was gone before the launch.
            expect(invocations(invocationLog)).toEqual([]);

            // A restart on the same exhausted path reports nothing committed,
            // not unknown effects.
            const restartPolicy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                platformReaders: slowGate,
                outerAggregateMs: SYNC_MS / 3,
            });
            const restart = await restartPolicy.restart();
            expect(restart.reason).toBe("startup_timeout");
            expect(restart.effects).toEqual({ stop_committed: false, start_committed: false });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("each qualified target gets the aggregate it was qualified for", () => {
        expect(aggregateForTarget("linux-x64-gnu")).toBe(OUTER_AGGREGATE_MS);
    });

    test("an explicit aggregate still overrides the platform default", async () => {
        // The override is what every other test in this file relies on, so it
        // must keep winning over the platform-derived value.
        const root = tempDir("eidnara-policy-aggregate-override-");
        try {
            const { binary } = fakeBinary(root, { sleepSeconds: 30 });
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 400,
            });
            const started = Date.now();
            const result = await policy.start();
            // 400ms beat both platform defaults, so the child was killed at the
            // injected deadline rather than at 15s or 60s.
            expect(Date.now() - started).toBeLessThan(10_000);
            expect(result.reason).toBe("startup_timeout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a demand runs the platform readers once, inside the start's preflight", async () => {
        const root = tempDir("eidnara-policy-readers-once-");
        const { binary } = fakeBinary(root);
        let kernelReads = 0;
        try {
            const policy = new HostLifecyclePolicy({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                platformReaders: {
                    platform: "linux",
                    arch: "x64",
                    kernelRelease: () => {
                        kernelReads += 1;
                        return "6.1.0";
                    },
                    glibcVersion: () => "2.34",
                    procSelfFdUsable: () => true,
                },
                compatibilityProbe: async () => compatibleObservation(),
                storageProbe: async () => "ready",
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(outcome.result.reason).toBe("started");
            expect(kernelReads).toBe(1);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("restart is one native transaction, never TS stop+start", async () => {
        const root = tempDir("eidnara-policy-restart-");
        const { binary, invocationLog } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const result = await policy.restart();
            expect(result.command).toBe("restart");
            // Asserting `command` alone would pass even when the native payload
            // was rejected, because `launchFailure` also stamps the caller's
            // command onto its `internal_error` result. The outcome fields are
            // what prove the native restart was actually accepted.
            expect(result.ok).toBe(true);
            expect(result.reason).toBe("started");
            expect(result.effects).toEqual({ stop_committed: true, start_committed: true });
            expect(invocations(invocationLog)).toEqual(["restart"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("restart sends the default credential envelope", async () => {
        const root = tempDir("eidnara-policy-restart-envelope-");
        const envelopeLog = path.join(root, "restart-envelope.json");
        const binary = path.join(root, "restart-envelope-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\ncat > ${shellQuote(envelopeLog)}\necho '${restartResultJson()}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                defaultStartupEnvelope: {
                    schema: 2,
                    credentials: { OPENAI_API_KEY: "preserved-secret" },
                },
            });
            const result = await policy.restart();
            expect(result.ok).toBe(true);
            expect(JSON.parse(readFileSync(envelopeLog, "utf8"))).toEqual({
                schema: 2,
                credentials: { OPENAI_API_KEY: "preserved-secret" },
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("demand-start coalescing and detachment (U3 scenarios 15-16)", () => {
    test("a latched artifact store starts nothing more: one start, no stop, restart, or second start", async () => {
        const root = tempDir("eidnara-policy-demand-latched-");
        const { binary, invocationLog } = fakeBinary(root);
        let storagePolls = 0;
        try {
            // The shared probes the Pi adapter and the OpenCode plugin both build, over a daemon whose status
            // carries the latch: its demand start reads storage readiness alone.
            const probes = managedProbes({
                compatibility: async () => ({
                    snapshot: compatibleObservation(),
                    status: {
                        health: "ok",
                        metrics: {
                            components: {
                                context: {
                                    metrics: {
                                        storage_state: "ready",
                                        kernel: kernelHealthBlocks.kernel_ingestion_fail_closed,
                                    },
                                },
                            },
                        },
                    },
                }),
                storage: async () => {
                    storagePolls += 1;
                    return "ready";
                },
            });
            let readinessProbes = 0;
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: probes.compatibilityProbe,
                storageProbe: probes.storageProbe,
                readinessProbe: async () => {
                    readinessProbes += 1;
                    throw new Error("a demand start reads no kernel readiness");
                },
            });
            const outcomes = await Promise.all(
                (["context", "local_embeddings"] as const).map((capability) =>
                    policy.demandStart({ origin: "managed-default", capability }),
                ),
            );
            for (const outcome of outcomes) {
                expect(outcome.result.ok).toBe(true);
                expect(outcome.result.reason).toBe("started");
            }
            // The context demand reads storage ready, so neither integration refuses its start on the latch.
            expect(outcomes.map((outcome) => outcome.storage)).toEqual(["ready", null]);
            expect(invocations(invocationLog).filter((command) => command !== "probe")).toEqual([
                "start",
            ]);
            expect(storagePolls).toBe(0);
            expect(readinessProbes).toBe(0);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
    test("compatibility mismatch blocks readiness without stop, restart, or a second start", async () => {
        const cases = [
            {
                reason: "incompatible_daemon",
                observation: {
                    ...compatibleObservation(),
                    authenticatedPeer: authenticatedPeerAt("eidnara-host/0.2.0"),
                },
            },
            {
                reason: "incompatible_module",
                observation: {
                    ...compatibleObservation(),
                    catalog: compatibleCatalog.map((entry) =>
                        entry.module_id === "local_embeddings"
                            ? catalogEntry("local_embeddings", "0.2.0")
                            : entry,
                    ),
                },
            },
            {
                reason: "incompatible_epochs",
                observation: {
                    ...compatibleObservation(),
                    epochs: {
                        ...hostRelease.epochs,
                        memory_render: hostRelease.epochs.memory_render - 1,
                    },
                },
            },
        ] as const;

        for (const { reason, observation } of cases) {
            const root = tempDir(`eidnara-policy-demand-${reason}-`);
            const { binary, invocationLog } = fakeBinary(root);
            let storageProbes = 0;
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    compatibilityProbe: async () => observation,
                    storageProbe: async () => {
                        storageProbes += 1;
                        return "ready";
                    },
                });
                const outcome = await policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                });

                expect(outcome.result.ok).toBe(false);
                expect(outcome.result.state).toBe("running");
                expect(outcome.result.reason).toBe(reason);
                expect(outcome.result.remediation).toBe("align_versions");
                expect(outcome.storage).toBeNull();
                expect(storageProbes).toBe(0);
                expect(invocations(invocationLog)).toEqual(["start"]);
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        }
    });

    test("concurrent demands share one compatibility probe", async () => {
        const root = tempDir("eidnara-policy-probe-coalesce-");
        const { binary } = fakeBinary(root);
        let probes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: async () => {
                    probes += 1;
                    await new Promise((resolve) => setTimeout(resolve, 5));
                    return compatibleObservation();
                },
            });

            // The snapshot describes the daemon incarnation, not the requesting
            // capability, so distinct capabilities still share one probe.
            const outcomes = await Promise.all([
                policy.demandStart({ origin: "managed-default", capability: "context" }),
                policy.demandStart({ origin: "managed-default", capability: "local_embeddings" }),
            ]);

            for (const outcome of outcomes) {
                expect(outcome.result.ok).toBe(true);
                expect(outcome.authenticatedDaemonId).toEqual(new Uint8Array([7]));
            }
            expect(probes).toBe(1);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the shared compatibility probe budget does not come from the creating waiter", async () => {
        const root = tempDir("eidnara-policy-probe-budget-");
        const { binary } = fakeBinary(root);
        const budgets: number[] = [];
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 30_000,
                compatibilityProbe: async (budgetMs) => {
                    budgets.push(budgetMs);
                    return compatibleObservation();
                },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
                deadlineMs: 5_000,
            });

            // Every waiter joins whichever probe exists, so a nearly expired
            // caller must not mint one too short for the long-lived waiters that
            // join it — they would read the truncated failure as an unproven
            // compatibility claim while still holding ample time. The caller's own
            // deadline still bounds its wait through `raceDetached`.
            expect(budgets).toEqual([30_000]);
            expect(outcome.result.ok).toBe(true);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the demand's compatibility wait is bounded by what the start left of the aggregate", async () => {
        const root = tempDir("eidnara-policy-compat-residual-");
        const { binary } = fakeBinary(root, { sleepSeconds: 1 });
        let storageProbes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 2_000,
                compatibilityProbe: () => new Promise<never>(() => {}),
                storageProbe: async () => {
                    storageProbes += 1;
                    return "ready";
                },
            });
            const startedAt = performance.now();
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            const elapsed = performance.now() - startedAt;
            expect(elapsed).toBeLessThan(2_000 + 1_000);
            expect(outcome.result.ok).toBe(false);
            expect(outcome.result.reason).toBe("native_probe_unavailable");
            expect(storageProbes).toBe(0);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a deadline beyond the timer limit waits for the result instead of detaching at once", async () => {
        const root = tempDir("eidnara-policy-huge-deadline-");
        const { binary } = fakeBinary(root, { sleepSeconds: 1 });
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async () => "ready",
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
                // Above the 32-bit signed millisecond limit `setTimeout` honors.
                deadlineMs: 2_147_483_648 * 4,
            });
            expect(outcome.result.reason).toBe("started");
            expect(outcome.storage).toBe("ready");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a compatibility probe that ignores its budget is bounded by the policy aggregate", async () => {
        const root = tempDir("eidnara-policy-probe-hang-");
        const { binary, invocationLog } = fakeBinary(root);
        let storageProbes = 0;
        let compatibilityProbes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 750,
                compatibilityProbe: () => {
                    compatibilityProbes += 1;
                    return new Promise<never>(() => {});
                },
                storageProbe: async () => {
                    storageProbes += 1;
                    return "ready";
                },
            });
            const startedAt = performance.now();
            // No caller deadline: the policy's own aggregate must end the wait,
            // and expiring it is an unproven claim rather than a detachment.
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(performance.now() - startedAt).toBeLessThan(750 + 1_000);
            expect(outcome.result.ok).toBe(false);
            expect(outcome.result.reason).toBe("native_probe_unavailable");
            expect(outcome.authenticatedDaemonId).toBeUndefined();
            expect(outcome.storage).toBeNull();
            expect(storageProbes).toBe(0);
            expect(invocations(invocationLog)).toEqual(["start"]);

            // The expired probe was evicted, so the next demand starts a fresh one.
            await policy.demandStart({ origin: "managed-default", capability: "context" });
            expect(compatibilityProbes).toBe(2);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a compatibility probe outlived by a restart is rejected and not joined", async () => {
        const root = tempDir("eidnara-policy-probe-generation-");
        const { binary, invocationLog } = fakeBinary(root);
        const releases: Array<() => void> = [];
        let storageProbes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: () =>
                    new Promise((resolve) => {
                        releases.push(() => resolve(compatibleObservation()));
                    }),
                storageProbe: async () => {
                    storageProbes += 1;
                    return "ready";
                },
            });
            const first = policy.demandStart({ origin: "managed-default", capability: "context" });
            while (releases.length === 0) await new Promise((r) => setTimeout(r, 5));

            // Restart replaces the daemon while its compatibility probe is in flight.
            const restarted = await policy.restart();
            expect(restarted.reason).toBe("started");

            // The later demand starts a probe against the new incarnation.
            const second = policy.demandStart({ origin: "managed-default", capability: "context" });
            while (releases.length < 2) await new Promise((r) => setTimeout(r, 5));
            expect(releases).toHaveLength(2);

            for (const release of releases) release();
            const [a, b] = await Promise.all([first, second]);

            expect(a.result.ok).toBe(false);
            expect(a.result.reason).toBe("native_probe_unavailable");
            expect(a.authenticatedDaemonId).toBeUndefined();
            expect(b.result.ok).toBe(true);
            expect(b.storage).toBe("ready");
            // Only the demand certified against the live incarnation reached storage.
            expect(storageProbes).toBe(1);
            expect(invocations(invocationLog)).toEqual(["start", "restart", "start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a start that finds the daemon already running does not invalidate a pending probe", async () => {
        const root = tempDir("eidnara-policy-probe-already-running-");
        const invocationLog = path.join(root, "already-running-invocations.log");
        const binary = path.join(root, "already-running-eidnara-host.sh");
        const alreadyRunning = JSON.stringify({
            ...JSON.parse(startResultJson("start")),
            reason: "already_running",
        });
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$1" >> ${shellQuote(invocationLog)}\n` +
                `if [ "$(wc -l < ${invocationLog})" -gt 1 ]; then echo '${alreadyRunning}'; else echo '${startResultJson("start")}'; fi\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        let compatibilityProbes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: async () => {
                    compatibilityProbes += 1;
                    await new Promise((resolve) => setTimeout(resolve, 1_000));
                    return compatibleObservation();
                },
            });
            const first = policy.demandStart({ origin: "managed-default", capability: "context" });
            // The second demand runs after the first start settles but before
            // its compatibility probe completes, so its start answers `already_running`.
            await new Promise((resolve) => setTimeout(resolve, 400));
            const second = policy.demandStart({ origin: "managed-default", capability: "context" });
            const [a, b] = await Promise.all([first, second]);
            expect(invocations(invocationLog)).toEqual(["start", "start"]);
            expect(a.result.ok).toBe(true);
            expect(b.result.ok).toBe(true);
            expect(compatibilityProbes).toBe(1);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a mutation whose child never ran does not invalidate a pending probe", async () => {
        const root = tempDir("eidnara-policy-probe-no-child-");
        const { binary, invocationLog } = fakeBinary(root);
        let release: () => void = () => {};
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                // A relative payload directory is rejected before any spawn.
                payloadDirFallback: () => "relative/package",
                compatibilityProbe: () =>
                    new Promise((resolve) => {
                        release = () => resolve(compatibleObservation());
                    }),
            });
            const demand = policy.demandStart({ origin: "managed-default", capability: "context" });
            await new Promise((resolve) => setTimeout(resolve, 300));
            const restarted = await policy.restart();
            expect(restarted.reason).toBe("internal_error");
            expect(restarted.effects).toEqual({ stop_committed: false, start_committed: false });

            release();
            const outcome = await demand;
            // The daemon was left exactly as the start found it, so the probe stands.
            expect(outcome.result.ok).toBe(true);
            expect(outcome.result.reason).toBe("started");
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a restart that committed no effects does not invalidate a pending probe", async () => {
        const root = tempDir("eidnara-policy-probe-restart-no-effects-");
        const invocationLog = path.join(root, "no-effects-invocations.log");
        const binary = path.join(root, "no-effects-eidnara-host.sh");
        // `restart` fails before touching the daemon and says so in its effects.
        const failedRestart = JSON.stringify({
            ...JSON.parse(startResultJson("restart")),
            ok: false,
            reason: "authentication_failed",
            remediation: "inspect_daemon_process",
            effects: { stop_committed: false, start_committed: false },
            versions: { ...JSON.parse(startResultJson("restart")).versions, proof: null },
        });
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$1" >> ${shellQuote(invocationLog)}\n` +
                `if [ "$1" = "restart" ]; then echo '${failedRestart}'; exit 1; fi\n` +
                `echo '${startResultJson("start")}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        let release: () => void = () => {};
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: () =>
                    new Promise((resolve) => {
                        release = () => resolve(compatibleObservation());
                    }),
            });
            const demand = policy.demandStart({ origin: "managed-default", capability: "context" });
            await new Promise((resolve) => setTimeout(resolve, 300));
            const restarted = await policy.restart();
            expect(restarted.reason).toBe("authentication_failed");
            expect(restarted.effects).toEqual({ stop_committed: false, start_committed: false });

            release();
            const outcome = await demand;
            expect(outcome.result.ok).toBe(true);
            expect(outcome.result.reason).toBe("started");
            expect(invocations(invocationLog)).toEqual(["start", "restart"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test.each([
        ["data_dir_insecure", "secure_data_directory"],
        ["data_dir_too_long", "set_data_directory"],
        ["no_data_dir", "set_data_directory"],
    ] as const)(
        "a stop that a refused data root ended does not invalidate a pending probe: %s",
        async (reason, remediation) => {
            const root = tempDir("eidnara-policy-probe-refused-root-");
            const invocationLog = path.join(root, "refused-root-invocations.log");
            const binary = path.join(root, "refused-root-eidnara-host.sh");
            const refusedStop = JSON.stringify({
                ...JSON.parse(startResultJson("stop")),
                ok: false,
                state: "unavailable",
                reason,
                remediation,
                readiness: null,
            });
            writeFileSync(
                binary,
                `#!/bin/sh\necho "$1" >> ${shellQuote(invocationLog)}\n` +
                    `if [ "$1" = "stop" ]; then echo '${refusedStop}'; exit 1; fi\n` +
                    `echo '${startResultJson("start")}'\nexit 0\n`,
            );
            chmodSync(binary, 0o700);
            let release: (() => void) | undefined;
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                    compatibilityProbe: () =>
                        new Promise((resolve) => {
                            release = () => resolve(compatibleObservation());
                        }),
                });
                const demand = policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                });
                while (release === undefined)
                    await new Promise((resolve) => setTimeout(resolve, 10));
                const stopped = await policy.stop();
                expect(stopped.reason).toBe(reason);
                expect(stopped.effects).toBeNull();

                release();
                const outcome = await demand;
                expect(outcome.result.reason).toBe("started");
                expect(invocations(invocationLog)).toEqual(["start", "stop"]);
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        },
        20_000,
    );

    test("the second call of a start does not run a launcher that the disk refused behind the first", async () => {
        const root = tempDir("eidnara-policy-refused-launcher-");
        const invocationLog = path.join(root, "refused-invocations.log");
        const binary = path.join(root, "refused-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$*" >> ${shellQuote(invocationLog)}\necho '${missingPayloadResultJson()}'\nexit 1\n`,
        );
        chmodSync(binary, 0o700);
        const fd = openSync(binary, "r");
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: {
                    kind: "retained-fd",
                    fd,
                    retained: { fd, path: binary, sha256: "0".repeat(64), directory: root },
                    payloadManifestDigest: undefined,
                },
                payloadDirFallback: () => {
                    chmodSync(binary, 0o400);
                    return "/qualified/package";
                },
            });
            const result = await policy.start();
            expect(result).toMatchObject({ ok: false, reason: "native_payload_invalid" });
            expect(invocations(invocationLog)).toEqual(["start"]);
            expect(policy.hasLaunchTarget).toBe(false);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a fallback lookup that exhausts the budget after a found payload is a timeout", async () => {
        const root = tempDir("eidnara-policy-fallback-exhausts-");
        const invocationLog = path.join(root, "exhaust-invocations.log");
        const binary = path.join(root, "exhaust-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$*" >> ${shellQuote(invocationLog)}\necho '${missingPayloadResultJson()}'\nexit 1\n`,
        );
        chmodSync(binary, 0o700);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 500,
                payloadDirFallback: () => {
                    const until = Date.now() + 700;
                    while (Date.now() < until) {
                        // spin
                    }
                    return "/qualified/package";
                },
            });
            const result = await policy.start();
            // The found payload disproves `native_payload_missing`, but no retry budget remains.
            expect(result.reason).toBe("startup_timeout");
            expect(result.effects).toBeNull();
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a deadline spent before spawn reports known effects, not unknown ones", async () => {
        const root = tempDir("eidnara-policy-pre-spawn-timeout-");
        const { binary, invocationLog } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 300,
            });
            // Serializing this envelope exceeds the aggregate deadline before any child exists.
            const slowEnvelope = {
                toJSON() {
                    const until = performance.now() + 400;
                    while (performance.now() < until) {
                        // spin
                    }
                    return { schema: 2 };
                },
            } as unknown as NativeStartupEnvelope;
            const restarted = await policy.restart(slowEnvelope);
            expect(restarted.reason).toBe("startup_timeout");
            // No process existed, so both effects are known false rather than null.
            expect(restarted.effects).toEqual({ stop_committed: false, start_committed: false });
            expect(invocations(invocationLog)).toEqual([]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a failed compatibility probe becomes a typed closed result, not a raw rejection", async () => {
        const root = tempDir("eidnara-policy-probe-failure-");
        const { binary, invocationLog } = fakeBinary(root);
        let storageProbes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: async () => {
                    throw new Error("authenticated peer changed during compatibility probe");
                },
                storageProbe: async () => {
                    storageProbes += 1;
                    return "ready";
                },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });

            // An unproven compatibility claim authorizes no application traffic,
            // and callers act on the reason rather than an unclassified throw.
            expect(outcome.result.ok).toBe(false);
            expect(outcome.result.reason).toBe("native_probe_unavailable");
            expect(outcome.result.remediation).toBe("run_daemon_restart");
            expect(outcome.authenticatedDaemonId).toBeUndefined();
            expect(outcome.storage).toBeNull();
            expect(storageProbes).toBe(0);
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("managed demand without a compatibility probe fails closed", async () => {
        const root = tempDir("eidnara-policy-no-compat-probe-");
        const { binary, invocationLog } = fakeBinary(root);
        let storageProbes = 0;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: undefined,
                storageProbe: async () => {
                    storageProbes += 1;
                    return "ready";
                },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });

            // The native start succeeded, but nothing certified the incarnation.
            // A certified daemon ID is required before probing storage;
            // otherwise `undefined` disables client fencing.
            expect(outcome.result.ok).toBe(false);
            expect(outcome.result.reason).toBe("native_probe_unavailable");
            expect(outcome.result.remediation).toBe("run_daemon_restart");
            // The native start's `proof: "current"` is withdrawn with its success.
            expect(outcome.result.versions.proof).toBeNull();
            expect(() => parseDaemonResult(JSON.stringify(outcome.result))).not.toThrow();
            expect(outcome.authenticatedDaemonId).toBeUndefined();
            expect(outcome.storage).toBeNull();
            expect(storageProbes).toBe(0);
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("storage readiness read on another incarnation is refused, not reported", async () => {
        const root = tempDir("eidnara-policy-storage-rotation-");
        const { binary, invocationLog } = fakeBinary(root);
        const expectations: Array<Uint8Array | undefined> = [];
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                compatibilityProbe: async () => compatibleObservation(),
                storageProbe: async (_budgetMs, expectedDaemonId) => {
                    expectations.push(expectedDaemonId);
                    throw new Error(
                        "storage probe observed a different daemon than compatibility certified",
                    );
                },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });

            // The probe is told which incarnation was certified. If readiness
            // cannot be observed there, compatibility remains proven but storage
            // stays unavailable and application traffic remains blocked.
            expect(expectations).toEqual([new Uint8Array([7])]);
            expect(outcome.result.ok).toBe(true);
            expect(outcome.storage).toBe("unavailable");
            expect(outcome.storageReported).toBe(false);
            expect(outcome.authenticatedDaemonId).toEqual(new Uint8Array([7]));
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("managed harness mismatch never preempts the running daemon", async () => {
        const root = tempDir("eidnara-policy-converge-");
        const invocationLog = path.join(root, "converge-invocations.log");
        const binary = path.join(root, "converge-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\necho "$1" >> ${shellQuote(invocationLog)}\n` +
                `if [ "$1" = "start" ]; then echo '${harnessUnavailableResultJson()}'; exit 1; fi\n` +
                `echo '${restartResultJson()}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
                startupEnvelope: {
                    schema: 2,
                    credentials: { OPENAI_API_KEY: "shared-secret" },
                },
            });
            expect(outcome.result.command).toBe("start");
            expect(outcome.result.reason).toBe("harness_unavailable");
            expect(outcome.result.effects).toBeNull();
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("non-managed origins are refused before any work", async () => {
        const policy = policyFor({ env: { HOME: "/nonexistent-home" } });
        for (const origin of ["explicit", "injected"] as const) {
            let rejected = false;
            try {
                await policy.demandStart({ origin, capability: "context" });
            } catch {
                rejected = true;
            }
            expect(rejected).toBe(true);
        }
    });

    test("concurrent managed demands share one native start across capabilities and the default envelope", async () => {
        const root = tempDir("eidnara-policy-coalesce-");
        const { binary, invocationLog } = fakeBinary(root, { sleepSeconds: 1 });
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                defaultStartupEnvelope: { schema: 2, credentials: { KEY: "default" } },
                storageProbe: async () => "ready",
            });
            const outcomes = await Promise.all([
                policy.demandStart({ origin: "managed-default", capability: "context" }),
                policy.demandStart({ origin: "managed-default", capability: "context" }),
                // One daemon serves every capability, so a capability-keyed second
                // start would race the first for the transaction lock.
                policy.demandStart({ origin: "managed-default", capability: "local_embeddings" }),
                // An omitted envelope is the default envelope, so an explicit copy joins.
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: { schema: 2, credentials: { KEY: "default" } },
                }),
            ]);
            for (const outcome of outcomes) expect(outcome.result.reason).toBe("started");
            expect(outcomes[0]?.storage).toBe("ready");
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("coalesced demands report one attempt for a shared refused start", async () => {
        const root = tempDir("eidnara-policy-coalesce-attempt-");
        const binary = path.join(root, "refusing-eidnara-host.sh");
        writeFileSync(binary, `#!/bin/sh\nsleep 1\necho '${missingPayloadResultJson()}'\nexit 1\n`);
        chmodSync(binary, 0o700);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const shared = await Promise.all([
                policy.demandStart({ origin: "managed-default", capability: "context" }),
                policy.demandStart({ origin: "managed-default", capability: "context" }),
                policy.demandStart({ origin: "managed-default", capability: "local_embeddings" }),
            ]);
            for (const outcome of shared) {
                expect(outcome.result.reason).toBe("native_payload_missing");
                expect(outcome.attempt).toBeDefined();
            }
            expect(new Set(shared.map((outcome) => outcome.attempt)).size).toBe(1);
            const later = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(later.attempt).toBeDefined();
            expect(later.attempt).not.toBe(shared[0]?.attempt);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("demands coalesce only when their startup envelopes are the same request", async () => {
        const root = tempDir("eidnara-policy-coalesce-envelope-");
        const { binary, invocationLog } = fakeBinary(root, { sleepSeconds: 1 });
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async () => "ready",
            });
            const [a, b, c, d] = await Promise.all([
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: { schema: 2, credentials: { A: "1", B: "2" } },
                }),
                // Same envelope, different key order: one request, so it joins.
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: { schema: 2, credentials: { B: "2", A: "1" } },
                }),
                // An optional field set to `undefined` is omitted on the wire, so requests with and without the field join.
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: { schema: 2, credentials: { A: "1", B: "2" }, pi: undefined },
                }),
                // Different credentials require a separate native `start` request.
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: { schema: 2, credentials: { A: "1", B: "changed" } },
                }),
            ]);
            expect(a.result.reason).toBe("started");
            expect(b.result.reason).toBe("started");
            expect(c.result.reason).toBe("started");
            expect(d.result.reason).toBe("started");
            expect(invocations(invocationLog)).toEqual(["start", "start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a detaching waiter neither cancels the start nor blocks later waiters", async () => {
        const root = tempDir("eidnara-policy-detach-");
        const { binary, invocationLog } = fakeBinary(root, { sleepSeconds: 1 });
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const controller = new AbortController();
            const cancelled = policy.demandStart({
                origin: "managed-default",
                capability: "context",
                signal: controller.signal,
            });
            const deadline = policy.demandStart({
                origin: "managed-default",
                capability: "context",
                deadlineMs: 50,
            });
            const survivor = policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            controller.abort();
            let cancelledKind: string | null = null;
            try {
                await cancelled;
            } catch (error) {
                cancelledKind = (error as WaiterDetachedError).cause_kind;
            }
            let deadlineKind: string | null = null;
            try {
                await deadline;
            } catch (error) {
                deadlineKind = (error as WaiterDetachedError).cause_kind;
            }
            expect(cancelledKind).toBe("aborted");
            expect(deadlineKind).toBe("deadline");
            const outcome = await survivor;
            expect(outcome.result.reason).toBe("started");
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("the caller deadline also bounds storage readiness", async () => {
        // The waiter has already cleared its timer and detached its abort
        // listener by the time the start resolves, so the storage probe needs a
        // bound of its own or it would keep `demandStart` pending forever with
        // nothing watching. Expiry remains caller detachment even though the
        // shared start itself succeeded.
        const root = tempDir("eidnara-policy-storage-deadline-");
        const { binary } = fakeBinary(root);
        const budgets: number[] = [];
        const CALLER_BUDGET_MS = 1_000;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async (budgetMs) => {
                    budgets.push(budgetMs);
                    // Outlasts both the caller budget and STORAGE_HARD_BUDGET_MS.
                    await new Promise((resolve) => setTimeout(resolve, 30_000));
                    return "ready";
                },
            });
            await expect(
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs: CALLER_BUDGET_MS,
                }),
            ).rejects.toMatchObject({
                name: "WaiterDetachedError",
                cause_kind: "deadline",
            });
            // The caller's residual budget bounded the probe, not the 5s hard cap.
            expect(budgets).toHaveLength(1);
            expect(budgets[0]).toBeLessThanOrEqual(CALLER_BUDGET_MS);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("caller cancellation during storage readiness stays detached", async () => {
        const root = tempDir("eidnara-policy-storage-abort-");
        const { binary } = fakeBinary(root);
        const controller = new AbortController();
        let probeSignal: AbortSignal | undefined;
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: (_budgetMs, _expectedDaemonId, signal) => {
                    probeSignal = signal;
                    queueMicrotask(() => controller.abort());
                    return new Promise<never>(() => {});
                },
            });

            await expect(
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    signal: controller.signal,
                }),
            ).rejects.toMatchObject({
                name: "WaiterDetachedError",
                cause_kind: "aborted",
            });
            expect(probeSignal).toBe(controller.signal);
            expect(probeSignal?.aborted).toBe(true);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("the waiter budget is spent from the call, not from after preflight", async () => {
        // `start()` is async, but its synchronous prefix — root resolution,
        // filesystem admission, and the platform gate — runs inside the
        // `this.start()` call, before the promise reaches the waiter. If the
        // waiter armed the full `deadlineMs` at that point, a caller whose
        // budget was already spent would still be handed a successful result.
        const root = tempDir("eidnara-policy-residual-");
        try {
            const { binary } = fakeBinary(root, {});
            const SYNC_MS = 400;
            const slowGate: PlatformReaders = {
                platform: "linux",
                arch: "x64",
                kernelRelease: () => "6.1.0",
                glibcVersion: () => {
                    const until = Date.now() + SYNC_MS;
                    while (Date.now() < until) {
                        /* burn the caller's budget before the waiter attaches */
                    }
                    return "2.34";
                },
                procSelfFdUsable: () => true,
            };
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                platformReaders: slowGate,
            });
            let kind: string | null = null;
            let accepted: string | null = null;
            try {
                const outcome = await policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs: SYNC_MS / 4,
                });
                accepted = outcome.result.reason;
            } catch (error) {
                kind = (error as WaiterDetachedError).cause_kind;
            }
            // The budget was already gone when the waiter attached, so it must
            // detach rather than accept the start that lands right after.
            expect(accepted).toBeNull();
            expect(kind).toBe("deadline");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a start begins for a caller whose time went into its preparation, and for none who came without", async () => {
        const real = performance.now.bind(performance);
        for (const slow of ["the policy", "the settings", "the key"]) {
            const root = tempDir("eidnara-policy-spent-preparation-");
            const { binary, invocationLog } = fakeBinary(root, { sleepSeconds: 1 });
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async () => "ready",
            });
            let ahead = 0;
            const takesLong = (part: string): void => {
                if (part === slow) ahead += 4_000;
            };
            const clock = spyOn(performance, "now").mockImplementation(() => real() + ahead);
            const factory = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockImplementation(
                () => {
                    takesLong("the policy");
                    return policy;
                },
            );
            const starter = () =>
                createLazyManagedDemandStart({
                    declaringModuleUrl: pathToFileURL(path.join(root, "dist", "index.js")).href,
                    parentPackageName: "@eidnara/opencode",
                    startedEnvironment: () => {
                        takesLong("the settings");
                        return {};
                    },
                });
            const demand = { origin: "managed-default", capability: "context" } as const;
            const slowly = {
                ...demand,
                deadlineMs: 3_000,
                startupEnvelope: {
                    toJSON() {
                        takesLong("the key");
                        return { schema: 2 };
                    },
                } as unknown as NativeStartupEnvelope,
            };
            const late = { name: "WaiterDetachedError", cause_kind: "deadline" };
            try {
                for (const deadlineMs of [0, -5, Number.NaN, Number.POSITIVE_INFINITY])
                    await expect(starter()({ ...slowly, deadlineMs })).rejects.toMatchObject(late);
                await expect(
                    starter()({ ...slowly, signal: AbortSignal.abort() }),
                ).rejects.toMatchObject({ ...late, cause_kind: "aborted" });
                expect([slow, policy.inflightStartCount]).toEqual([slow, 0]);

                const start = starter();
                await expect(start(slowly)).rejects.toMatchObject(late);
                expect([slow, policy.inflightStartCount]).toEqual([slow, 1]);
                clock.mockImplementation(real);
                const joined = await start({ ...demand, startupEnvelope: { schema: 2 } });
                expect(joined).toMatchObject({ ok: true, reason: "started", storage: "ready" });
                expect(invocations(invocationLog)).toEqual(["start"]);
            } finally {
                factory.mockRestore();
                clock.mockRestore();
                rmSync(root, { recursive: true, force: true });
            }
        }
    }, 20_000);

    test("a start that fails is one line of the log, with nobody left to wait for it and with two who do", async () => {
        const root = tempDir("eidnara-policy-failed-start-line-");
        const binary = path.join(root, "refusing-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\nsleep 0.3\necho '${harnessUnavailableResultJson()}'\nexit 1\n`,
        );
        chmodSync(binary, 0o700);
        const policy = policyFor({
            env: { XDG_DATA_HOME: root },
            launchTarget: { kind: "test-binary", path: binary },
        });
        const warned = spyOn(log, "warn").mockImplementation(() => undefined);
        const demand = { origin: "managed-default", capability: "context" } as const;
        const line = (reason: string) => [
            `[managed-start] a start of the daemon failed: ${reason}`,
        ];
        try {
            await expect(policy.demandStart({ ...demand, deadlineMs: 20 })).rejects.toMatchObject({
                cause_kind: "deadline",
            });
            expect(warned.mock.calls).toEqual([]);
            while (policy.inflightStartCount > 0) await Bun.sleep(5);
            expect(warned.mock.calls).toEqual([line("harness_unavailable")]);

            const waiting = await Promise.all([
                policy.demandStart(demand),
                policy.demandStart(demand),
            ]);
            expect(waiting.map(({ result }) => result.reason)).toEqual([
                "harness_unavailable",
                "harness_unavailable",
            ]);
            expect(warned.mock.calls.slice(1)).toEqual([line("harness_unavailable")]);

            // What a start throws can hold a path.
            const thrown = spyOn(policy, "start").mockRejectedValue(new Error(root));
            await expect(policy.demandStart(demand)).resolves.toMatchObject({
                result: { reason: "startup_timeout" },
            });
            expect(warned.mock.calls.slice(2)).toEqual([line("internal_error")]);

            thrown.mockResolvedValue(parseDaemonResult(startResultJson("start")));
            await policy.demandStart(demand);
            expect(warned).toHaveBeenCalledTimes(3);
        } finally {
            warned.mockRestore();
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("an envelope whose serialization spends the aggregate never spawns a start", async () => {
        const root = tempDir("eidnara-policy-slow-envelope-aggregate-");
        const { binary, invocationLog } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 200,
            });
            // The coalescing key serializes first, so it consumes the aggregate before launcher serialization.
            let serialized = false;
            const slowEnvelope = {
                toJSON() {
                    if (!serialized) {
                        serialized = true;
                        const until = performance.now() + 350;
                        while (performance.now() < until) {
                            // spin
                        }
                    }
                    return { schema: 2 };
                },
            } as unknown as NativeStartupEnvelope;
            // No caller deadline: the policy aggregate is the only bound.
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
                startupEnvelope: slowEnvelope,
            });
            expect(outcome.result.reason).toBe("startup_timeout");
            expect(outcome.result.ok).toBe(false);
            expect(invocations(invocationLog)).toEqual([]);
            expect(policy.inflightStartCount).toBe(0);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("the shared start is bounded by what the demand's aggregate has left", async () => {
        const root = tempDir("eidnara-policy-start-within-aggregate-");
        const { binary, invocationLog } = fakeBinary(root, { sleepSeconds: 1 });
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 600,
            });
            // Key serialization consumes 300 ms of the demand's 600 ms aggregate; the start receives a fresh aggregate.
            let serialized = false;
            const slowEnvelope = {
                toJSON() {
                    if (!serialized) {
                        serialized = true;
                        const until = performance.now() + 300;
                        while (performance.now() < until) {
                            // spin
                        }
                    }
                    return { schema: 2 };
                },
            } as unknown as NativeStartupEnvelope;
            const startedAt = performance.now();
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
                startupEnvelope: slowEnvelope,
            });
            // The demand answers at its own aggregate, not after the start's.
            expect(performance.now() - startedAt).toBeLessThan(600 + 250);
            expect(outcome.result.reason).toBe("startup_timeout");
            // The start launched despite the demand timeout.
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a stateful envelope serializer cannot coalesce demands that would launch differently", async () => {
        const root = tempDir("eidnara-policy-stateful-envelope-");
        const stdinLog = path.join(root, "stdin.log");
        const binary = path.join(root, "stateful-eidnara-host.sh");
        writeFileSync(
            binary,
            `#!/bin/sh\ncat >> ${shellQuote(stdinLog)}\necho >> ${shellQuote(stdinLog)}\nsleep 1\necho '${startResultJson("start")}'\nexit 0\n`,
        );
        chmodSync(binary, 0o700);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async () => "ready",
            });
            // `shifty` returns one credential set on its first serialization and another on later serializations.
            const shifty = (first: string, later: string) => {
                let calls = 0;
                return {
                    toJSON() {
                        calls += 1;
                        return { schema: 2, credentials: { KEY: calls === 1 ? first : later } };
                    },
                } as unknown as NativeStartupEnvelope;
            };
            const [a, b] = await Promise.all([
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: shifty("same", "alpha"),
                }),
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: shifty("same", "beta"),
                }),
            ]);
            expect(a.result.reason).toBe("started");
            expect(b.result.reason).toBe("started");
            // The two demands use their first serialization as the coalescing key, and the child receives that snapshot rather than a second serialization.
            const received = readFileSync(stdinLog, "utf8").trim().split("\n");
            expect(received).toEqual([JSON.stringify({ schema: 2, credentials: { KEY: "same" } })]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("an envelope serializer that aborts the caller never spawns a start", async () => {
        const root = tempDir("eidnara-policy-envelope-aborts-");
        const { binary, invocationLog } = fakeBinary(root);
        const controller = new AbortController();
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const abortingEnvelope = {
                toJSON() {
                    controller.abort();
                    return { schema: 2 };
                },
            } as unknown as NativeStartupEnvelope;
            await expect(
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    signal: controller.signal,
                    startupEnvelope: abortingEnvelope,
                }),
            ).rejects.toMatchObject({ name: "WaiterDetachedError", cause_kind: "aborted" });
            expect(invocations(invocationLog)).toEqual([]);
            expect(policy.inflightStartCount).toBe(0);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("an envelope with no JSON form never shares a start", async () => {
        const root = tempDir("eidnara-policy-cyclic-envelope-");
        const { binary, invocationLog } = fakeBinary(root, { sleepSeconds: 1 });
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async () => "ready",
            });
            // A cyclic object's fallback identity can equal a valid envelope's literal `self` value.
            const cyclic: Record<string, unknown> = { schema: 2 };
            cyclic.credentials = { KEY: "x" };
            cyclic.self = cyclic;
            const valid = {
                schema: 2,
                credentials: { KEY: "x" },
                self: "[Circular]",
            } as unknown as NativeStartupEnvelope;
            const [a, b] = await Promise.all([
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: valid,
                }),
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    startupEnvelope: cyclic as unknown as NativeStartupEnvelope,
                }),
            ]);
            expect(a.result.reason).toBe("started");
            // The launcher rejects the unserializable envelope before any spawn.
            expect(b.result.reason).toBe("internal_error");
            expect(invocations(invocationLog)).toEqual(["start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("an already-expired deadline detaches instead of taking a settled result", async () => {
        // This root resolution fails synchronously, so the shared start is
        // already settled when the waiter attaches and only the guard can stop
        // its microtask from beating the timer.
        const policy = policyFor({ env: { HOME: "relative-home" } });
        for (const deadlineMs of [0, -50]) {
            let kind: string | null = null;
            try {
                await policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs,
                });
            } catch (error) {
                kind = (error as WaiterDetachedError).cause_kind;
            }
            expect(kind).toBe("deadline");
        }
    });

    test("settled shared promises are evicted: a later demand starts again", async () => {
        const root = tempDir("eidnara-policy-evict-");
        const { binary, invocationLog } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            await policy.demandStart({ origin: "managed-default", capability: "context" });
            expect(policy.inflightStartCount).toBe(0);
            await policy.demandStart({ origin: "managed-default", capability: "context" });
            expect(invocations(invocationLog)).toEqual(["start", "start"]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("storage readiness rides the outcome for context capability only", async () => {
        const root = tempDir("eidnara-policy-storage-");
        const { binary } = fakeBinary(root);
        try {
            const probes: number[] = [];
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: async (budgetMs) => {
                    probes.push(budgetMs);
                    return "starting";
                },
            });
            const magic = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(magic.storage).toBe("starting");
            expect(probes).toEqual([5_000]);
            const local_embeddings = await policy.demandStart({
                origin: "managed-default",
                capability: "local_embeddings",
            });
            expect(local_embeddings.storage).toBeNull();
            expect(probes).toEqual([5_000]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("an unwired storage probe reports unavailable, never ready", async () => {
        const root = tempDir("eidnara-policy-storage-default-");
        const { binary } = fakeBinary(root);
        try {
            // No storageProbe: the gate must not authorize a body on a daemon
            // whose storage state was never examined.
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(outcome.result.ok).toBe(true);
            expect(outcome.storage).toBe("unavailable");
            expect(outcome.storageReported).toBe(false);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a hanging storage probe under the policy's own cap degrades to unavailable", async () => {
        const root = tempDir("eidnara-policy-storage-hard-cap-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: () => new Promise<never>(() => {}),
            });
            // No caller deadline: the storage cap expiring makes storage
            // unavailable rather than detaching the caller.
            const startedAt = performance.now();
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(performance.now() - startedAt).toBeGreaterThanOrEqual(
                STORAGE_HARD_BUDGET_MS - 50,
            );
            expect(outcome.result.reason).toBe("started");
            expect(outcome.storage).toBe("unavailable");
            expect(outcome.storageReported).toBe(false);
            expect(outcome.authenticatedDaemonId).toEqual(new Uint8Array([7]));
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a synchronously throwing storage probe degrades to unavailable", async () => {
        const root = tempDir("eidnara-policy-storage-throw-sync-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                // Throws before it ever returns a promise, so no rejection
                // handler on the probe can catch it.
                storageProbe: () => {
                    throw new Error("probe exploded synchronously");
                },
            });
            const outcome = await policy.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(outcome.result.reason).toBe("started");
            expect(outcome.storage).toBe("unavailable");
            expect(outcome.storageReported).toBe(false);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("only a daemon-reported unavailable store reaches onStorageUnavailable", async () => {
        const root = tempDir("eidnara-policy-storage-reported-");
        const { binary } = fakeBinary(root);
        let probe: () => Promise<StorageReadiness> = async () => {
            throw new Error("host.status did not answer");
        };
        const policy = policyFor({
            env: { XDG_DATA_HOME: root },
            launchTarget: { kind: "test-binary", path: binary },
            storageProbe: () => probe(),
        });
        const factory = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(
            policy,
        );
        const reported: string[] = [];
        try {
            const start = createLazyManagedDemandStart({
                declaringModuleUrl: pathToFileURL(path.join(root, "dist", "index.js")).href,
                parentPackageName: "@eidnara/opencode",
                onStorageUnavailable: () => reported.push("storage_unavailable"),
            });
            const demand = { origin: "managed-default" as const, capability: "context" as const };

            expect((await start(demand)).storage).toBe("unavailable");
            expect(reported).toEqual([]);

            probe = async () => "unavailable";
            expect((await start(demand)).storage).toBe("unavailable");
            expect(reported).toEqual(["storage_unavailable"]);
        } finally {
            factory.mockRestore();
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a storage probe whose synchronous prefix outlasts the caller deadline detaches", async () => {
        const root = tempDir("eidnara-policy-storage-sync-prefix-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: () => {
                    const until = performance.now() + 1_200;
                    while (performance.now() < until) {
                        // spin
                    }
                    return Promise.resolve("ready" as const);
                },
            });
            await expect(
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs: 1_000,
                }),
            ).rejects.toMatchObject({
                name: "WaiterDetachedError",
                cause_kind: "deadline",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a storage probe that rejects after its waiter detached raises no unhandled rejection", async () => {
        const unhandled: unknown[] = [];
        const onUnhandled = (reason: unknown): void => {
            unhandled.push(reason);
        };
        process.on("unhandledRejection", onUnhandled);
        const root = tempDir("eidnara-policy-storage-late-reject-");
        const { binary } = fakeBinary(root);
        const laterRejection = () =>
            new Promise<never>((_resolve, reject) => {
                setTimeout(() => reject(new Error("host.status did not answer")), 20);
            });
        try {
            const controller = new AbortController();
            const aborted = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: () => {
                    controller.abort();
                    return laterRejection();
                },
            });
            await expect(
                aborted.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    signal: controller.signal,
                }),
            ).rejects.toMatchObject({ name: "WaiterDetachedError", cause_kind: "aborted" });

            const expired = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                storageProbe: () => {
                    const until = performance.now() + 1_200;
                    while (performance.now() < until) {
                        // spin
                    }
                    return laterRejection();
                },
            });
            await expect(
                expired.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs: 1_000,
                }),
            ).rejects.toMatchObject({ name: "WaiterDetachedError", cause_kind: "deadline" });
            await new Promise((resolve) => setTimeout(resolve, 100));
        } finally {
            process.off("unhandledRejection", onUnhandled);
            rmSync(root, { recursive: true, force: true });
        }
        expect(unhandled).toEqual([]);
    }, 20_000);

    test("a storage probe that answers after the caller deadline still detaches", async () => {
        const root = tempDir("eidnara-policy-storage-at-deadline-");
        const { binary } = fakeBinary(root);
        try {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                // The probe blocks the event loop past its deadline so its resolution microtask runs before the policy deadline timer.
                storageProbe: (budgetMs) =>
                    new Promise((resolve) => {
                        const budgetEndsAt = performance.now() + budgetMs;
                        setTimeout(() => {
                            while (performance.now() < budgetEndsAt + 30) {
                                // spin
                            }
                            resolve("starting");
                        }, budgetMs - 20);
                    }),
            });
            await expect(
                policy.demandStart({
                    origin: "managed-default",
                    capability: "context",
                    deadlineMs: 800,
                }),
            ).rejects.toMatchObject({
                name: "WaiterDetachedError",
                cause_kind: "deadline",
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);
});

describe("native result labeling and indeterminate effects", () => {
    test("a child answering a different command is internal_error, not relabeled", async () => {
        const root = tempDir("eidnara-policy-mislabel-");
        try {
            // Always answers `stop`, whatever it was asked. `stop` is inside the
            // contract's command union, so the payload parses and the
            // disagreement is caught by the label check rather than by the
            // schema.
            const binary = path.join(root, "mislabeling-host.sh");
            writeFileSync(
                binary,
                `#!/bin/sh\necho '${startResultJson("stop").replace("started", "stopped")}'\nexit 0\n`,
            );
            chmodSync(binary, 0o700);
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            const result = await policy.start();
            expect(result.command).toBe("start");
            expect(result.ok).toBe(false);
            expect(result.reason).toBe("internal_error");
            // Never a `restart` payload wearing a `start` label.
            expect(result.effects).toBeNull();
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a start whose child gives another command's valid answer is internal_error", async () => {
        const root = tempDir("eidnara-policy-another-answer-");
        try {
            expect(parseDaemonResult(restartResultJson()).command).toBe("restart");
            const binary = path.join(root, "restarting-host.sh");
            writeFileSync(binary, `#!/bin/sh\necho '${restartResultJson()}'\n`);
            chmodSync(binary, 0o700);
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
            });
            expect(await policy.start()).toMatchObject({
                command: "start",
                ok: false,
                reason: "internal_error",
                effects: null,
            });
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a start that another signal ended ahead of its deadline has run out of its time, and no other command has", async () => {
        const root = tempDir("eidnara-policy-cut-by-a-signal-");
        try {
            const binary = path.join(root, "cut-host.sh");
            for (const signal of ["KILL", "TERM"]) {
                writeFileSync(binary, `#!/bin/sh\nkill -${signal} $$\n`);
                chmodSync(binary, 0o700);
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                });
                for (const op of ["start", "restart", "stop", "status", "doctor"] as const) {
                    const result = await policy[op]();
                    expect([signal, result]).toMatchObject([
                        signal,
                        {
                            command: op,
                            ok: false,
                            state: "stopped",
                            reason: op === "start" ? "startup_timeout" : "internal_error",
                            effects: null,
                        },
                    ]);
                    expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
                }
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);

    test("a child killed at the deadline reports the reason its command earned", async () => {
        const root = tempDir("eidnara-policy-timeout-reasons-");
        try {
            const binary = path.join(root, "hanging-host.sh");
            writeFileSync(binary, "#!/bin/sh\nsleep 30\n");
            chmodSync(binary, 0o700);
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs: 250,
            });
            const expected = {
                start: { reason: "startup_timeout", state: "stopped" },
                restart: { reason: "startup_timeout", state: "stopped" },
                // A synthesized `shutdown_timeout` takes `stopping`, which asserts no daemon observation; `stopped` fails parser validation.
                stop: { reason: "shutdown_timeout", state: "stopping" },
                // A read-only probe ran out of time; no startup was attempted.
                status: { reason: "native_probe_unavailable", state: "stopped" },
                doctor: { reason: "native_probe_unavailable", state: "stopped" },
            } as const;
            for (const op of ["start", "restart", "stop", "status", "doctor"] as const) {
                const result = await policy[op]();
                expect(result.command).toBe(op);
                expect(result.reason).toBe(expected[op].reason);
                expect(result.state).toBe(expected[op].state);
                // A deadline kill leaves a restart's effects unknown, never false,false.
                expect(result.effects).toBeNull();
                expect(() => parseDaemonResult(JSON.stringify(result))).not.toThrow();
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);
});

describe("a start whose copy is not done at its minute", () => {
    test("goes on behind its answer, and who waited or came beside it is told so", async () => {
        const root = tempDir("eidnara-policy-late-copy-");
        const store = path.join(root, "eidnara", "lifecycle", "generations");
        const [copy, whole] = [path.join(store, "tmp-0123456789abcdef"), path.join(store, "whole")];
        mkdirSync(store, { recursive: true, mode: 0o700 });
        chmodSync(path.join(root, "eidnara"), 0o700);
        const busy = { state: "stopped", reason: "lifecycle_busy", remediation: "wait_and_retry" };
        const binary = path.join(root, "copying-host.sh");
        writeFileSync(
            binary,
            "#!/bin/sh\ntrap '' USR1\n" +
                `if [ -e ${copy} ]; then echo '${JSON.stringify({ ...JSON.parse(missingPayloadResultJson()), ...busy })}'; exit 1; fi\n` +
                `mkdir ${copy}\nsleep 0.8\nmv ${copy} ${whole}\n`,
        );
        chmodSync(binary, 0o700);
        const policy = (outerAggregateMs: number) =>
            policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                outerAggregateMs,
            });
        const copies = "A copy of the daemon's files is not finished.";
        const warned = spyOn(log, "warn").mockImplementation(() => undefined);
        try {
            const first = policy(300);
            const late = await first.demandStart({
                origin: "managed-default",
                capability: "context",
            });
            expect(late.result.reason).toBe("startup_timeout");
            while (first.inflightStartCount > 0) await Bun.sleep(5);
            const second = policy(5_000);
            const refused = await second.start();
            expect(refused.reason).toBe("lifecycle_busy");
            for (const [asked, result] of [
                [first, late.result],
                [second, refused],
            ] as const)
                expect(asked.obstacle(result)).toStartWith(copies);
            expect(warned.mock.calls).toEqual([
                [
                    expect.stringContaining(
                        `[managed-start] a start of the daemon failed: startup_timeout. ${copies}`,
                    ),
                ],
            ]);

            while (!existsSync(whole)) await Bun.sleep(10);
            // A name that no launcher gives says nothing.
            mkdirSync(path.join(store, "tmp-0123"));
            expect(second.obstacle(refused)).toBeUndefined();
            rmSync(whole, { recursive: true });
            // A restart has stopped a daemon or will, so none runs on behind its answer.
            expect((await policy(300).restart()).reason).toBe("startup_timeout");
            await Bun.sleep(900);
            expect(existsSync(whole)).toBe(false);
        } finally {
            warned.mockRestore();
            rmSync(root, { recursive: true, force: true });
        }
    }, 20_000);
});

describe("an update behind this process", () => {
    const demand = { origin: "managed-default", capability: "context" } as const;
    type Install = ReturnType<typeof refusingInstall>;

    /** What a refused start says where no daemon runs, once `act` has had the install. */
    async function saidAfter(act: (install: Install) => unknown): Promise<string | undefined> {
        const root = tempDir("eidnara-policy-update-");
        try {
            await act(refusingInstall(root));
            return unconfirmedDaemon("stopped", "native_payload_invalid");
        } finally {
            setSessionOutdated(false);
            rmSync(root, { recursive: true, force: true });
        }
    }

    test.each([
        ["another manifest", ({ update }: Install) => update(), UPDATED_SENTENCE],
        ["the manifest it began with", () => undefined, undefined],
        [
            "that manifest without its last newline, which no digest counts",
            ({ manifest }: Install) =>
                writeFileSync(manifest, readFileSync(manifest, "utf8").trimEnd()),
            undefined,
        ],
        [
            "that manifest with a second last newline, of which the digest counts one",
            ({ manifest }: Install) =>
                writeFileSync(manifest, `${readFileSync(manifest, "utf8")}\n`),
            UPDATED_SENTENCE,
        ],
        ["no manifest", ({ manifest }: Install) => rmSync(manifest), undefined],
        [
            "a directory in the manifest's place",
            ({ manifest }: Install) => {
                rmSync(manifest);
                mkdirSync(manifest);
            },
            undefined,
        ],
    ])("a refused start finds %s", async (_name, change, said) => {
        for (const reason of ["native_payload_invalid", "incompatible_daemon"] as const) {
            const found = await saidAfter(async (install) => {
                install.refuse("stopped", reason);
                change(install);
                expect((await install.policy().demandStart(demand)).result.reason).toBe(reason);
            });
            expect([reason, found]).toEqual([reason, said]);
        }
    });

    test("ten policies that start at once on a new root and are refused for the build tell of no update", async () => {
        const found = await saidAfter(async (install) => {
            install.refuse("stopped", "native_payload_invalid");
            const starts = Array.from({ length: 10 }, () => install.policy().demandStart(demand));
            const reasons = (await Promise.all(starts)).map(({ result }) => result.reason);
            expect(reasons).toEqual(Array(10).fill("native_payload_invalid"));
        });
        expect(found).toBeUndefined();
    });

    test("only a start that is refused for the build looks at the manifest, and an update that is taken back counts no more", async () => {
        const found = await saidAfter(async (install) => {
            const policy = install.policy();
            const before = readFileSync(install.manifest);
            install.update();
            install.refuse("stopped", "insufficient_storage");
            await policy.demandStart(demand);
            expect(unconfirmedDaemon("stopped", "incompatible_daemon")).toBeUndefined();
            install.refuse("running", "incompatible_daemon");
            await policy.demandStart(demand);
            expect(unconfirmedDaemon("running", "incompatible_daemon")).toBe(UPDATED_SENTENCE);
            expect(unconfirmedDaemon(undefined, "incompatible_daemon")).toBeUndefined();
            rmSync(install.manifest);
            await policy.demandStart(demand);
            expect(unconfirmedDaemon("running", "incompatible_daemon")).toBe(UPDATED_SENTENCE);
            writeFileSync(install.manifest, before);
            await policy.demandStart(demand);
        });
        expect(found).toBeUndefined();
    });

    test("demands that wait for one start share its look", async () => {
        const found = await saidAfter(async (install) => {
            const policy = install.policy();
            install.update();
            install.refuse("stopped", "native_payload_invalid");
            const reads = spyOn(fs, "openSync");
            try {
                const waits = [policy.demandStart(demand), policy.demandStart(demand)];
                await Promise.all(waits);
                const looks = reads.mock.calls.filter(([file]) => file === install.manifest);
                expect(looks).toHaveLength(1);
            } finally {
                reads.mockRestore();
            }
        });
        expect(found).toBe(UPDATED_SENTENCE);
    });

    test("a caller that leaves ahead of the answer does not end the look", async () => {
        const found = await saidAfter(async (install) => {
            install.update();
            install.refuse("stopped", "native_payload_invalid");
            const gone = install.policy().demandStart({ ...demand, deadlineMs: 1 });
            await expect(gone).rejects.toThrow();
            const said = () => unconfirmedDaemon("stopped", "native_payload_invalid");
            await waitFor(() => said() !== undefined, "the look");
        });
        expect(found).toBe(UPDATED_SENTENCE);
    });

    test("a start that a compatible daemon comes of ends it", async () => {
        const found = await saidAfter(async (install) => {
            const { binary } = fakeBinary(path.dirname(path.dirname(install.manifest)));
            setSessionOutdated(true);
            const { result } = await install
                .policy({
                    launchTarget: { kind: "test-binary", path: binary },
                    compatibilityProbe: async () => compatibleObservation(),
                })
                .demandStart(demand);
            expect(result.ok).toBe(true);
        });
        expect(found).toBeUndefined();
    });

    test("a daemon that starts and is of another build counts as a refused start", async () => {
        const found = await saidAfter(async (install) => {
            const { binary } = fakeBinary(path.dirname(path.dirname(install.manifest)));
            install.update();
            const { result } = await install
                .policy({
                    launchTarget: { kind: "test-binary", path: binary },
                    compatibilityProbe: async () => ({
                        ...compatibleObservation(),
                        wireDigest: "of another build",
                    }),
                })
                .demandStart(demand);
            expect(result.reason).toBe("incompatible_daemon");
        });
        expect(found).toBe(UPDATED_SENTENCE);
    });
});

describe("the zone handed to the daemon", () => {
    test("the zone is that of the start, whatever has been set since", () => {
        const now = { HOME: "/home/u", TZ: "Asia/Tokyo", PATH: "/bin" };
        expect(configLocationEnv(now, { TZ: "America/Los_Angeles" })).toEqual({
            HOME: "/home/u",
            TZ: "America/Los_Angeles",
        });
        expect(configLocationEnv(now, {})).toEqual({ HOME: "/home/u" });
        expect(configLocationEnv({ HOME: "relative" }, { TZ: "Europe/Berlin" })).toEqual({
            TZ: "Europe/Berlin",
        });
    });

    // A home that no reader reads goes to the daemon as it is, so that it reads none either. Rejects a start that leaves the
    // variable out, whose daemon would go by the file under `HOME`.
    test("a home that was not decoded or leads nowhere is handed on beside a usable one", () => {
        for (const home of ["/home/u/cfg-\uFFFD", "/home/u/missing/../cfg"])
            expect(configLocationEnv({ HOME: "/home/u", XDG_CONFIG_HOME: home }, {})).toEqual({
                HOME: "/home/u",
                XDG_CONFIG_HOME: home,
            });
    });

    test("a zone is a name, also where a colon or the path of its file stands for it, and no other file is named", () => {
        for (const [value, name] of [
            ["Europe/Berlin", "Europe/Berlin"],
            [":Europe/Berlin", "Europe/Berlin"],
            ["/usr/share/zoneinfo/Europe/Berlin", "Europe/Berlin"],
            [":/usr/share/zoneinfo/posix/Europe/Berlin", "Europe/Berlin"],
            ["/nix/store/tz/share/zoneinfo/UTC", "UTC"],
            ["CET-1CEST,M3.5.0,M10.5.0/3", "CET-1CEST,M3.5.0,M10.5.0/3"],
            [undefined, undefined],
            ["", undefined],
            [":", undefined],
            ["/usr/share/zoneinfo/", undefined],
            ["/etc/localtime", undefined],
            [":/home/u/zone", undefined],
            ["../../home/u/zone", undefined],
            ["/usr/share/zoneinfo/../../../home/u/zone", undefined],
        ])
            expect([value, zoneName(value)]).toEqual([value, name]);
    });
});

describe("a start that begins a new store", () => {
    const STARTED = startResultJson("start");
    const demand = { origin: "managed-default", capability: "context" } as const;

    /**
     * A policy over a data home that is a link to a directory which is not there, and the directory of its store. The
     * launcher makes the store as the daemon does, and then gives `answer`, once nothing holds it.
     */
    function overNoStore(
        answer: string,
        options: ConstructorParameters<typeof HostLifecyclePolicy>[0] = {},
    ) {
        const scratch = fs.realpathSync(tempDir("eidnara-policy-new-store-"));
        const at = (name: string) => path.join(scratch, name);
        const store = at("unmounted/eidnara/context");
        fs.symlinkSync(at("unmounted"), at("data-home"));
        writeFileSync(at("calls"), "");
        writeFileSync(at("answer.json"), answer);
        writeFileSync(
            at("launcher.sh"),
            `#!/bin/sh
cd ${shellQuote(scratch)} || exit 1
echo "$1" >> calls
until [ ! -e held ] || ! kill -0 "$PPID" 2>/dev/null; do sleep 0.01; done
{ mkdir -p unmounted/eidnara/context && : > unmounted/eidnara/context/store.db; } 2>/dev/null
cat answer.json
grep -q '"ok":true' answer.json`,
            { mode: 0o700 },
        );
        const policy = policyFor({
            env: { XDG_DATA_HOME: at("data-home") },
            launchTarget: { kind: "test-binary", path: at("launcher.sh") },
            storageProbe: async () => "ready",
            ...options,
        });
        const hold = () => writeFileSync(at("held"), "");
        const letGo = () => rmSync(at("held"), { force: true });
        const ends = () => waitFor(() => policy.inflightStartCount === 0, "the end of the start");
        onTestFinished(async () => {
            letGo();
            await ends();
            rmSync(scratch, { recursive: true, force: true });
        });
        return { policy, store, hold, letGo, ends, starts: () => invocations(at("calls")).length };
    }

    /** Has each look for the file of `store` begin with `slip`, and counts them. Every other look is the disk's. */
    function slipIntoLook(store: string, slip: () => void) {
        const real = fs.lstatSync;
        const looks: string[] = [];
        const spy = spyOn(fs, "lstatSync").mockImplementation(((file, options) => {
            if (file === path.join(store, "store.db")) {
                looks.push(file);
                slip();
            }
            return real(file, options);
        }) as typeof fs.lstatSync);
        onTestFinished(() => spy.mockRestore());
        return looks;
    }

    // Rejects a look behind the start, which finds the store that the daemon made, one for the directory, in which OpenCode
    // has written by then, one that takes each failed look for a new store, one through a link, behind which the daemon opens
    // none, a word on a start that made no daemon, and a member of the result.
    test.each([
        ["start", "nothing", "started", true],
        ["restart", "nothing", "started", true],
        ["start", "a directory without a store", "started", true],
        ["start", "a store", "started", false],
        ["start", "a directory that is closed", "started", false],
        ["start", "a file where a directory belongs", "started", false],
        ["start", "a link to nothing", "started", false],
        ["start", "a link to a directory", "started", false],
        ["start", "nothing", "already_running", false],
        ["start", "nothing", "harness_unavailable", false],
    ] as const)("%s over %s, answered with %s: %p", async (command, found, reason, isNew) => {
        const answer =
            reason === "harness_unavailable"
                ? harnessUnavailableResultJson()
                : startResultJson(command).replace('"started"', `"${reason}"`);
        const { policy, store } = overNoStore(answer);
        if (found !== "nothing") mkdirSync(path.dirname(store), { recursive: true });
        if (found === "a file where a directory belongs") writeFileSync(store, "");
        else if (found.startsWith("a link")) fs.symlinkSync("elsewhere", store);
        else if (found !== "nothing") mkdirSync(store);
        if (found === "a link to a directory") mkdirSync(path.join(store, "../elsewhere"));
        if (found === "a store") writeFileSync(path.join(store, "store.db"), "");
        const looks = slipIntoLook(store, () => {
            if (found === "a directory that is closed")
                throw Object.assign(new Error("EACCES: permission denied"), { code: "EACCES" });
        });
        const result = await policy[command]();
        expect(policy.newStore(result)).toBe(isNew ? store : undefined);
        expect(JSON.parse(JSON.stringify(result))).toEqual(JSON.parse(answer));
        if (found === "a directory that is closed") expect(looks).toHaveLength(1);
    });

    // Rejects a look whose time nobody counts: the launcher then begins behind the end of the command's time.
    test.each([
        "start",
        "restart",
    ] as const)("a %s whose time went into the look starts nothing", async (command) => {
        const { policy, store, starts } = overNoStore(startResultJson(command));
        const real = performance.now.bind(performance);
        let ahead = 0;
        const clock = spyOn(performance, "now").mockImplementation(() => real() + ahead);
        onTestFinished(() => clock.mockRestore());
        const looks = slipIntoLook(store, () => {
            ahead = OUTER_AGGREGATE_MS;
        });
        const result = await policy[command]();
        expect([result.reason, looks.length, starts()]).toEqual(["startup_timeout", 1, 0]);
        expect(result.effects).toEqual(
            command === "restart" ? { stop_committed: false, start_committed: false } : null,
        );
        expect(policy.newStore(result)).toBeUndefined();
    });

    // Rejects a callback whose failure nobody catches, which would end the harness.
    const fail = (): never => {
        throw new Error("/srv/data");
    };
    test.each([
        ["throws", fail],
        ["rejects", async () => fail()],
    ])("costs its word alone where the callback %s", async (_how, fails) => {
        const unhandled = mock(() => undefined);
        process.on("unhandledRejection", unhandled);
        onTestFinished(() => void process.off("unhandledRejection", unhandled));
        const warned = spyOn(log, "warn").mockImplementation(() => undefined);
        onTestFinished(() => warned.mockRestore());
        const onNewStore = mock(fails);
        const { policy, store, hold, letGo, ends } = overNoStore(STARTED);
        const asked = { ...demand, onNewStore };
        const outcome = await policy.demandStart(asked);
        expect(outcome).toMatchObject({ result: { reason: "started" }, storage: "ready" });
        // Once more behind a caller that has left.
        rmSync(store, { recursive: true });
        hold();
        const late = { cause_kind: "deadline" };
        await expect(policy.demandStart({ ...asked, deadlineMs: 20 })).rejects.toMatchObject(late);
        letGo();
        await ends();
        await new Promise((resolve) => setImmediate(resolve));
        expect(onNewStore.mock.calls).toEqual([[store], [store]] as never);
        expect(unhandled).not.toHaveBeenCalled();
        const line = ["[managed-start] a new store was not told"];
        expect(warned.mock.calls).toEqual([line, line]);
    });

    /** A session over `policy`: its demand start, each store that its callback hears of, and what the person is told. */
    function sessionOver(policy: HostLifecyclePolicy) {
        const factory = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(
            policy,
        );
        onTestFinished(() => factory.mockRestore());
        const logs = everyLogCall(spyOn);
        onTestFinished(logs.restore);
        const heard: string[] = [];
        const told: unknown[] = [];
        const announcer = createStartRefusalAnnouncer(() => ({}), "pi");
        announcer.listen((...message) => void told.push(message));
        const start = createLazyManagedDemandStart({
            declaringModuleUrl: import.meta.url,
            parentPackageName: "@eidnara/pi",
            startedEnvironment: () => ({}),
            onNewStore: (directory) => {
                heard.push(directory);
                announcer.newStore(directory);
            },
        });
        return { start, heard, told, logs };
    }

    /** The notice as it is shown and as it is logged. Eidnara is not off with it. */
    const NOTICE = [
        expect.stringContaining("/unmounted/eidnara/context and begins a new, empty one."),
        "Eidnara found no store and begins a new, empty one.",
        false,
    ];

    // Rejects a word to each demand that waits, and one at every start.
    test("tells ten demands of a session once, and a second start tells nothing", async () => {
        const { policy, store, hold, letGo, starts } = overNoStore(STARTED);
        const { start, heard, told, logs } = sessionOver(policy);
        hold();
        const ten = Array.from({ length: 10 }, () => start(demand));
        letGo();
        for (const outcome of await Promise.all(ten))
            expect(outcome).toMatchObject({ ok: true, reason: "started" });
        expect(heard).toEqual([store]);
        expect(told).toEqual([NOTICE]);
        await start(demand);
        expect([starts(), heard.length]).toEqual([2, 1]);
        expect(logs.text()).not.toContain(store);
    });

    // Rejects a word that is made from the caller's outcome, since neither caller gets one.
    test("tells of it where the caller left before the start answered", async () => {
        const { policy, hold, letGo, ends } = overNoStore(STARTED);
        const { start, told } = sessionOver(policy);
        hold();
        const late = { cause_kind: "deadline" };
        await expect(start({ ...demand, deadlineMs: 20 })).rejects.toMatchObject(late);
        expect(told).toEqual([]);
        letGo();
        await ends();
        expect(told).toEqual([NOTICE]);
    });

    // Rejects one that is made from the start which a caller's error carries: behind the start's end it carries none.
    test("tells of it where the caller leaves while the new daemon is asked for its build", async () => {
        const build = Promise.withResolvers<ReturnType<typeof compatibleObservation>>();
        onTestFinished(() => build.resolve(compatibleObservation()));
        const compatibilityProbe = mock(() => build.promise);
        const { policy } = overNoStore(STARTED, { compatibilityProbe });
        const { start, told } = sessionOver(policy);
        const caller = new AbortController();
        const left = start({ ...demand, signal: caller.signal });
        await waitFor(() => compatibilityProbe.mock.calls.length === 1, "the look at the build");
        caller.abort();
        await expect(left).rejects.toMatchObject({ cause_kind: "aborted" });
        expect(told).toEqual([NOTICE]);
    });
});

describe("a data root on which no program may run", () => {
    const saidOf = (root: string) => noProgramRuns(shellQuote(root));
    const NOEXEC = (root: string) => mountTable(root, "rw,noexec");

    /** Runs `body` with a data root, and a launcher below it whose file has `mode`. */
    async function withRoot(
        mode: number,
        body: (root: string, launcher: { binary: string; invocationLog: string }) => Promise<void>,
    ): Promise<void> {
        const root = fs.realpathSync(tempDir("eidnara-policy-exec-"));
        try {
            const launcher = fakeBinary(root);
            chmodSync(launcher.binary, mode);
            await body(root, launcher);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }

    // A file without the right to execute is refused with the errno that a `noexec` mount gives. Rejects an answer for the
    // daemon's own binary alone, and a notice or a result that sends the user to report a bug.
    test.each([
        ["the system refuses to run the launcher's copy", 0o600, undefined],
        ["the mount table has it as noexec", 0o700, NOEXEC],
    ] as const)("%s: each command and the notice name the root and what to set", async (_, mode, mounts) => {
        await withRoot(mode, async (root, { binary, invocationLog }) => {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                ...(mounts && {
                    admissionIo: { platform: "linux", readMounts: () => mounts(root) },
                }),
            });
            for (const command of ["start", "stop", "restart", "status", "doctor"] as const) {
                const result = await policy[command]();
                expect(result).toMatchObject({
                    command,
                    ok: false,
                    state: "stopped",
                    reason: "unsupported_filesystem",
                    remediation: "set_data_directory",
                    // Nothing was run.
                    effects:
                        command === "restart"
                            ? { stop_committed: false, start_committed: false }
                            : null,
                });
                expect(JSON.stringify(result)).not.toContain(root);
                expect(policy.obstacle(result)).toBe(saidOf(root));
            }
            expect(invocations(invocationLog)).toEqual([]);

            const announcer = createStartRefusalAnnouncer(() => ({}), "opencode");
            const seen: [string, string][] = [];
            announcer.listen((notice, logged) => seen.push([notice, logged]));
            const demand = () =>
                policy.demandStart({ origin: "managed-default", capability: "local_embeddings" });
            const { result: refused } = await demand();
            const { reason, remediation, state } = refused;
            announcer.refused(reason, remediation, undefined, state, policy.obstacle(refused));
            const lead =
                "Eidnara is off in this process: its daemon did not start (unsupported_filesystem). Suggested fix: set data directory.";
            const doctor = "Run `eidnara doctor --harness opencode` for details.";
            expect(seen).toEqual([[`${lead} ${saidOf(root)} ${doctor}`, `${lead} ${doctor}`]]);

            // The next demand tries again, and serves once the cause is gone.
            if (mode === 0o600) {
                expect(invocations(invocationLog)).toEqual([]);
                chmodSync(binary, 0o700);
                expect((await demand()).result.ok).toBe(true);
                expect(invocations(invocationLog)).toEqual(["start"]);
            }
        });
    });

    // Rejects a text that blames the file system where nothing told of it, and one that has the user move the data root.
    test.each([
        [
            "cannot be read",
            () => {
                throw new Error("EACCES");
            },
        ],
        ["holds no mount of the data root", () => "proc /proc proc rw 0 0\n"],
    ] as const)("a table of mounts that %s has a text of its own", async (_, readMounts) => {
        await withRoot(0o700, async (root, { binary, invocationLog }) => {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: binary },
                admissionIo: { platform: "linux", readMounts },
            });
            for (const command of ["start", "doctor"] as const) {
                const result = await policy[command]();
                expect(result.reason).toBe("unsupported_filesystem");
                expect(policy.obstacle(result)).toBe(mountNotTold(shellQuote(root)));
                expect(JSON.stringify(result)).not.toContain(root);
            }
            expect(invocations(invocationLog)).toEqual([]);
        });
    });

    /** The start and the doctor of a policy whose launcher `spawn` runs in its place. */
    async function answersWith(spawn: () => childProcess.ChildProcess): Promise<string[]> {
        const answers: string[] = [];
        await withRoot(0o700, async (root, { binary }) => {
            const spawned = spyOn(childProcess, "spawn").mockImplementation(spawn as never);
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: { kind: "test-binary", path: binary },
                });
                for (const command of ["start", "doctor"] as const) {
                    const { reason, remediation } = await policy[command]();
                    answers.push(`${reason} ${remediation}`);
                }
                expect(spawned).toHaveBeenCalledTimes(2);
            } finally {
                spawned.mockRestore();
            }
        });
        return answers;
    }
    const coded = (code: string) => Object.assign(new Error(`spawn ${code}`), { code });
    const thrown = (code: string) => () => {
        throw coded(code);
    };
    const FILE_SYSTEM = "unsupported_filesystem set_data_directory";
    const OTHER = "internal_error report_bug";

    // Node.js throws EPERM in the call, and tells EACCES by the event. Rejects a code that is kept at one of the two places.
    test("a refusal that the spawn throws counts as one that it tells by its event", async () => {
        expect(await answersWith(thrown("EPERM"))).toEqual([FILE_SYSTEM, FILE_SYSTEM]);
        expect(await answersWith(thrown("EACCES"))).toEqual([FILE_SYSTEM, FILE_SYSTEM]);
    });

    // Another process can take the copy's right to be run behind the last look at it. Rejects the file system's reason for
    // such a copy, and the lost copy's for one that kept the right.
    test.each([
        ["start", true],
        ["start", false],
        ["doctor", true],
        ["doctor", false],
    ] as const)("%s: a copy that has just lost the right to be run (%p) keeps its own answer", async (command, isLost) => {
        await withRoot(0o700, async (root, { binary }) => {
            const fd = openSync(binary, "r");
            const spawned = spyOn(childProcess, "spawn").mockImplementation((() => {
                if (isLost) fs.fchmodSync(fd, 0o400);
                throw coded("EPERM");
            }) as never);
            try {
                const policy = policyFor({
                    env: { XDG_DATA_HOME: root },
                    launchTarget: {
                        kind: "retained-fd",
                        fd,
                        retained: { fd, path: binary, sha256: "", directory: "" },
                    } as never,
                });
                const result = await policy[command]();
                expect(`${result.reason} ${result.remediation}`).toBe(
                    isLost ? "native_payload_invalid reinstall_eidnara" : FILE_SYSTEM,
                );
                expect(policy.obstacle(result)).toContain(
                    isLost ? "the disk refused the launcher's copy" : saidOf(root),
                );
                expect(policy.hasLaunchTarget).toBe(!isLost);
                expect(spawned).toHaveBeenCalledTimes(1);
            } finally {
                spawned.mockRestore();
                if (!isLost) fs.closeSync(fd);
            }
        });
    });

    // Rejects each failed spawn read as the file system's, and a signal that a running launcher does not take read as a
    // launcher that did not run.
    test("every other failure of that spawn stays an internal error", async () => {
        await withRoot(0o700, async (root) => {
            const policy = policyFor({
                env: { XDG_DATA_HOME: root },
                launchTarget: { kind: "test-binary", path: path.join(root, "absent") },
            });
            for (const command of ["start", "doctor"] as const) {
                const result = await policy[command]();
                expect(`${result.reason} ${result.remediation}`).toBe(OTHER);
                expect(policy.obstacle(result)).toBeUndefined();
            }
        });
        expect(await answersWith(thrown("ENOEXEC"))).toEqual([OTHER, OTHER]);
        const ran = () => {
            const child = new EventEmitter();
            queueMicrotask(() => {
                child.emit("spawn");
                child.emit("error", coded("EPERM"));
            });
            return child as childProcess.ChildProcess;
        };
        expect(await answersWith(ran)).toEqual([OTHER, OTHER]);
    });
});
