import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import kernelHealthBlocks from "../../../../../crates/daemon/tests/fixtures/kernel-health-blocks.json";
import hostRelease from "../../../../../release/host-release.json";
import { type AuthenticatedPeer, type CatalogEntry, HostClient } from "../host-client";
import { evaluateCompatibility, WIRE_DIGEST } from "./compatibility";
import {
    awsCredentialsObservation,
    bedrockEndpointObservation,
    type CompatibilityProbeResult,
    createManagedLifecyclePolicy,
    kernelReadiness,
    local_embeddingsReadiness,
    type ManagedCompatibilityClient,
    managedProbes,
    memoryCaptureObservation,
    openFilesObservation,
    probeManagedStorage,
    readCompatibilitySnapshot,
    summarizerFailuresObservation,
} from "./managed-policy";
import { STORAGE_HARD_BUDGET_MS } from "./policy";

function entry(moduleId: string, moduleVersion = "0.1.0"): CatalogEntry {
    return {
        module_id: moduleId,
        module_version: moduleVersion,
        roles: [],
        control_ops: [],
    };
}

const catalog = [entry("context"), entry("local_embeddings"), entry("model_execution")];

function peer(daemonVer = hostRelease.versions.daemon, daemonId = 7): AuthenticatedPeer {
    return {
        daemonVer,
        daemonId: new Uint8Array([daemonId]),
        proof: "current",
    };
}

/**
 */
function wireEpochs(overrides: Record<string, unknown> = {}) {
    return {
        epochs: {
            memory_render_epoch: hostRelease.epochs.memory_render,
            history_segment_render_epoch: hostRelease.epochs.history_segment_render,
            profile_epoch: hostRelease.epochs.profile_claude_code_anthropic,
            tagger_epoch: hostRelease.epochs.tagger,
            state_sync_epoch: hostRelease.epochs.state_sync,
            ...overrides,
        },
    };
}

function client(options: {
    authenticated?: AuthenticatedPeer;
    catalog?: CatalogEntry[];
    status?: unknown;
    wireDigest?: string | null;
    model?: Record<string, unknown>;
    calls: string[];
}): ManagedCompatibilityClient {
    return {
        authenticated: options.authenticated ?? peer(),
        catalogList: async () => {
            options.calls.push("catalog.list");
            return options.catalog ?? catalog;
        },
        hostStatus: async () => {
            options.calls.push("host.status");
            const { wireDigest = WIRE_DIGEST } = options;
            return {
                health: "ok",
                ...(wireDigest === null ? {} : { wireDigest }),
                metrics: {
                    components: {
                        context: {
                            metrics: options.status ?? wireEpochs(),
                        },
                        ...(options.model && { model_execution: { metrics: options.model } }),
                    },
                },
            };
        },
    };
}

const HELD = { kind: "environment", state: "ready", consecutive_failures: 0 } as const;

function verdict(snapshot: Awaited<ReturnType<typeof readCompatibilitySnapshot>>) {
    return evaluateCompatibility({
        authenticatedPeer: snapshot.authenticatedPeer,
        wireDigest: snapshot.wireDigest,
        catalog: snapshot.catalog,
        epochs: snapshot.epochs,
    });
}

describe("managed authenticated compatibility probe", () => {
    // The probe's clock stands still until a test moves it, so that no test here goes by the speed of the host.
    let now = 0;
    let clock: ReturnType<typeof spyOn>;
    beforeEach(() => {
        now = 5_000;
        clock = spyOn(performance, "now").mockImplementation(() => now);
    });
    afterEach(() => {
        clock.mockRestore();
    });

    test("daemon mismatch sends no catalog or host status request", async () => {
        const calls: string[] = [];
        const snapshot = await readCompatibilitySnapshot(
            client({ authenticated: peer("eidnara-host/0.2.0"), calls }),
            now + 1_000,
        );

        expect(verdict(snapshot)).toMatchObject({
            ok: false,
            reason: "incompatible_daemon",
        });
        expect(snapshot.evaluatedThrough).toBe("daemon");
        expect(calls).toEqual([]);
    });

    test("module mismatch stops behind the catalog", async () => {
        const calls: string[] = [];
        const snapshot = await readCompatibilitySnapshot(
            client({
                catalog: catalog.map((candidate) =>
                    candidate.module_id === "model_execution"
                        ? entry("model_execution", "0.2.0")
                        : candidate,
                ),
                model: { bedrock_endpoint: "https://gw.corp", aws_credentials: HELD },
                calls,
            }),
            now + 1_000,
        );

        expect(verdict(snapshot)).toMatchObject({
            ok: false,
            reason: "incompatible_module",
        });
        expect(snapshot.bedrock_endpoint).toBe("https://gw.corp");
        expect(snapshot.aws_credentials).toEqual(HELD);
        expect(snapshot.evaluatedThrough).toBe("modules");
        expect(calls).toEqual(["host.status", "catalog.list"]);
    });

    test("a daemon with another wire word, or with none, is another build's ahead of its catalog", async () => {
        for (const wireDigest of [null, "0".repeat(64), WIRE_DIGEST.toUpperCase()]) {
            const calls: string[] = [];
            const snapshot = await readCompatibilitySnapshot(
                client({
                    catalog: [],
                    wireDigest,
                    model: { bedrock_endpoint: "https://gw.corp", aws_credentials: HELD },
                    calls,
                }),
                now + 1_000,
            );
            expect(snapshot.bedrock_endpoint).toBe("https://gw.corp");
            expect(snapshot.aws_credentials).toEqual(HELD);
            const model = { aws_credentials: { ...HELD, profile: "canary" } };
            const silent = await readCompatibilitySnapshot(
                client({ catalog: [], wireDigest, model, calls: [] }),
                now + 1_000,
            );
            expect(silent).not.toHaveProperty("bedrock_endpoint");
            expect(silent).not.toHaveProperty("aws_credentials");
            expect(verdict(snapshot)).toMatchObject({ ok: false, reason: "incompatible_daemon" });
            expect(snapshot.evaluatedThrough).toBe("daemon");
            expect(calls).toEqual(["host.status"]);
        }
    });

    test("a fully compatible daemon reaches the epoch stage and passes", async () => {
        const calls: string[] = [];
        const snapshot = await readCompatibilitySnapshot(client({ calls }), now + 1_000);

        expect(verdict(snapshot).ok).toBe(true);
        expect(snapshot.evaluatedThrough).toBe("epochs");
        expect(snapshot.epochs).toEqual({ ...hostRelease.epochs });
        expect(calls).toEqual(["host.status", "catalog.list"]);
    });

    test("the snapshot has what the daemon told of the way of its model calls, in its closed form alone", async () => {
        const told = (model?: Record<string, unknown>) =>
            readCompatibilitySnapshot(client({ model, calls: [] }), now + 1_000);
        const network = { taken: ["HTTPS_PROXY"], left_out: {} };
        expect(await told({ network, bedrock_endpoint: "https://gw.corp" })).toMatchObject({
            network,
            bedrock_endpoint: "https://gw.corp",
        });
        expect((await told({ network })).bedrock_endpoint).toBeNull();
        const address = "https://user:canary@gw.corp";
        for (const model of [
            undefined,
            { network: { ...network, taken: [address] }, bedrock_endpoint: address },
        ]) {
            const snapshot = await told(model);
            expect("network" in snapshot || "bedrock_endpoint" in snapshot).toBe(false);
        }
    });

    test("a host that has not published its first health snapshot is polled, not judged", async () => {
        // The host answers `{"components": {}}` until its first health probe lands.
        const calls: string[] = [];
        let reads = 0;
        const starting: ManagedCompatibilityClient = {
            authenticated: peer(),
            catalogList: async () => {
                calls.push("catalog.list");
                return catalog;
            },
            hostStatus: async () => {
                calls.push("host.status");
                reads += 1;
                return reads < 3
                    ? { health: "degraded", wireDigest: WIRE_DIGEST, metrics: { components: {} } }
                    : {
                          health: "ok",
                          wireDigest: WIRE_DIGEST,
                          metrics: { components: { context: { metrics: wireEpochs() } } },
                      };
            },
        };
        const snapshot = await readCompatibilitySnapshot(starting, now + 1_000);

        expect(verdict(snapshot).ok).toBe(true);
        expect(snapshot.epochs).toEqual({ ...hostRelease.epochs });
        expect(calls).toEqual(["host.status", "catalog.list", "host.status", "host.status"]);
    });

    test("a host still without a context component at the deadline is judged on the last read", async () => {
        const calls: string[] = [];
        const snapshot = await readCompatibilitySnapshot(
            {
                authenticated: peer(),
                catalogList: async () => {
                    calls.push("catalog.list");
                    return catalog;
                },
                hostStatus: async () => {
                    calls.push("host.status");
                    now += 60;
                    return {
                        health: "degraded",
                        wireDigest: WIRE_DIGEST,
                        metrics: { components: {} },
                    };
                },
            },
            now + 120,
        );

        expect(verdict(snapshot)).toMatchObject({ ok: false, reason: "incompatible_epochs" });
        expect(calls).toEqual(["host.status", "catalog.list", "host.status"]);
    });

    test("epoch mismatch uses one bounded host status request", async () => {
        const calls: string[] = [];
        const snapshot = await readCompatibilitySnapshot(
            client({
                status: wireEpochs({
                    state_sync_epoch: hostRelease.epochs.state_sync + 1,
                }),
                calls,
            }),
            now + 1_000,
        );

        expect(verdict(snapshot)).toMatchObject({
            ok: false,
            reason: "incompatible_epochs",
        });
        expect(snapshot.evaluatedThrough).toBe("epochs");
        expect(calls).toEqual(["host.status", "catalog.list"]);
    });

    test("daemon rotation rejects a mixed compatibility snapshot", async () => {
        const calls: string[] = [];
        let authenticated = peer();
        const rotating: ManagedCompatibilityClient = {
            get authenticated() {
                return authenticated;
            },
            catalogList: async () => {
                calls.push("catalog.list");
                authenticated = peer(hostRelease.versions.daemon, 8);
                return catalog;
            },
            hostStatus: async () => ({ health: "ok", wireDigest: WIRE_DIGEST, metrics: {} }),
        };

        await expect(readCompatibilitySnapshot(rotating, now + 1_000)).rejects.toThrow(
            "authenticated peer changed",
        );
        expect(calls).toEqual(["catalog.list"]);
    });

    test("detachment while the first request is pending sends no second one", async () => {
        const calls: string[] = [];
        const controller = new AbortController();
        const detaching = client({ calls });
        const status = detaching.hostStatus;
        detaching.hostStatus = async () => {
            controller.abort(new Error("detached"));
            return status();
        };

        await expect(
            readCompatibilitySnapshot(detaching, now + 1_000, controller.signal),
        ).rejects.toThrow("detached");
        expect(calls).toEqual(["host.status"]);
    });

    test("detachment during the first-snapshot wait sends no further host status request", async () => {
        const calls: string[] = [];
        let isReadNear = false;
        const controller = new AbortController();
        const starting: ManagedCompatibilityClient = {
            authenticated: peer(),
            catalogList: async () => {
                calls.push("catalog.list");
                return catalog;
            },
            hostStatus: async () => {
                calls.push("host.status");
                // The abort lands while the probe sleeps before its next read, 50 ms on. The timers fire in their
                // order also where all three are late.
                setTimeout(() => controller.abort(new Error("detached")), 5);
                setTimeout(() => {
                    isReadNear = true;
                }, 40);
                return { health: "degraded", wireDigest: WIRE_DIGEST, metrics: { components: {} } };
            },
        };
        const outcome = await readCompatibilitySnapshot(
            starting,
            now + 1_000,
            controller.signal,
        ).catch((error: Error) => ({ said: error.message, isReadNear }));
        // The sleep ended on the abort, not at the next read.
        expect(outcome).toEqual({ said: "detached", isReadNear: false });
        expect(calls).toEqual(["host.status", "catalog.list"]);
    });

    test("an expired probe deadline sends no catalog request", async () => {
        const calls: string[] = [];
        const expired = client({ calls });
        const status = expired.hostStatus;
        expired.hostStatus = async () => {
            now += 1;
            return status();
        };

        await expect(readCompatibilitySnapshot(expired, now + 1)).rejects.toThrow(
            "deadline expired",
        );
        expect(calls).toEqual(["host.status"]);
    });

    test("catalog collection spends only the time left until the probe deadline", async () => {
        const calls: string[] = [];
        const timeouts: Array<number | undefined> = [];
        const bounded = client({ calls });
        const status = bounded.hostStatus;
        bounded.hostStatus = async () => {
            now += 15;
            return status();
        };
        bounded.catalogList = async (options) => {
            calls.push("catalog.list");
            timeouts.push(options?.timeoutMs);
            return catalog;
        };

        await readCompatibilitySnapshot(bounded, now + 40);

        expect(timeouts).toEqual([25]);
    });

    test("an already-expired deadline sends no catalog request", async () => {
        const calls: string[] = [];
        await expect(readCompatibilitySnapshot(client({ calls }), now - 1)).rejects.toThrow(
            "deadline expired",
        );
        expect(calls).toEqual([]);
    });
});

describe("managed observational platform gate", () => {
    test("policy construction preserves each unsupported platform verdict", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-platform-"));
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
                const policy = createManagedLifecyclePolicy({
                    mode: "observational",
                    declaringModuleUrl: import.meta.url,
                    parentPackageName: "@eidnara/cli",
                    env: { XDG_DATA_HOME: root },
                    platformReaders,
                });
                for (const result of [await policy.status(), await policy.doctor()]) {
                    expect(result.reason).toBe("unsupported_platform");
                    expect(result.remediation).toBe("use_supported_platform");
                }
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("managed payload discovery", () => {
    const supportedLinux = {
        platform: "linux" as const,
        arch: "x64",
        kernelRelease: () => "6.8.0",
        glibcVersion: () => "2.39",
        procSelfFdUsable: () => true,
    };
    const admissionIo = {
        platform: "linux" as const,
        readMounts: () => "/dev/root / ext4 rw 0 0\n",
    };
    // Compiled Bun binaries load declaring modules from an embedded filesystem, so `orphanModuleUrl` has no ancestor `package.json`.
    const orphanModuleUrl = "file:///nonexistent-compiled-root/bin/main.js";

    // Mutating commands and `doctor` surface the bootstrap failure; `status` answers from the pre-native classifier instead.
    test("an explicit external root is examined without the declaring parent walk", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-data-"));
        const external = mkdtempSync(join(tmpdir(), "eidnara-managed-external-"));
        try {
            // The payload directory exists but carries no manifest, so resolution succeeds and verification is the first stage to fail.
            mkdirSync(
                join(external, "node_modules", ...hostRelease.packages.payloads[0].split("/")),
                {
                    recursive: true,
                },
            );
            const policy = createManagedLifecyclePolicy({
                mode: "mutating",
                declaringModuleUrl: orphanModuleUrl,
                parentPackageName: "@eidnara/cli",
                explicitExternalRoot: external,
                env: { XDG_DATA_HOME: root },
                platformReaders: supportedLinux,
                admissionIo,
            });
            expect((await policy.start()).reason).toBe("native_payload_invalid");
        } finally {
            rmSync(root, { recursive: true, force: true });
            rmSync(external, { recursive: true, force: true });
        }
    });

    test("without an external root the declaring parent walk still gates the layout", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-data-"));
        try {
            const policy = createManagedLifecyclePolicy({
                mode: "mutating",
                declaringModuleUrl: orphanModuleUrl,
                parentPackageName: "@eidnara/cli",
                env: { XDG_DATA_HOME: root },
                platformReaders: supportedLinux,
                admissionIo,
            });
            expect((await policy.start()).reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("a malformed descriptor between the module and its package stops the walk", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-data-"));
        const install = mkdtempSync(join(tmpdir(), "eidnara-managed-install-"));
        try {
            // The farther ancestor carries the requested name; the nearer descriptor is present but unparseable, so climbing past it would certify the farther install.
            writeFileSync(join(install, "package.json"), JSON.stringify({ name: "@eidnara/cli" }));
            const nested = join(install, "nested");
            mkdirSync(join(nested, "dist"), { recursive: true });
            writeFileSync(join(nested, "package.json"), "{ not json");
            const policy = createManagedLifecyclePolicy({
                mode: "mutating",
                declaringModuleUrl: pathToFileURL(join(nested, "dist", "main.js")).href,
                parentPackageName: "@eidnara/cli",
                env: { XDG_DATA_HOME: root },
                platformReaders: supportedLinux,
                admissionIo,
            });
            expect((await policy.start()).reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
            rmSync(install, { recursive: true, force: true });
        }
    });

    // Rejects a plain read of the descriptor, which waits for a writer for ever, and a walk that climbs past the pipe to
    // the package of that name above it, as one with no bound does past a descriptor that is too large. The start runs in a
    // process of its own, which the time limit ends.
    test("a_pipe_at_package_json_is_refused_and_not_read", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-pipe-"));
        try {
            const install = join(root, "install");
            const nested = join(install, "nested");
            mkdirSync(nested, { recursive: true });
            writeFileSync(join(install, "package.json"), JSON.stringify({ name: "@eidnara/cli" }));
            const descriptor = join(nested, "package.json");
            const options = {
                mode: "mutating",
                declaringModuleUrl: pathToFileURL(join(nested, "main.js")).href,
                parentPackageName: "@eidnara/cli",
                env: { XDG_DATA_HOME: join(root, "data") },
            };
            const script = `
                const { createManagedLifecyclePolicy } = await import(${JSON.stringify(join(import.meta.dir, "managed-policy.ts"))});
                const policy = createManagedLifecyclePolicy({
                    ...${JSON.stringify(options)},
                    platformReaders: {
                        platform: "linux",
                        arch: "x64",
                        kernelRelease: () => "6.8.0",
                        glibcVersion: () => "2.39",
                        procSelfFdUsable: () => true,
                    },
                    admissionIo: { platform: "linux", readMounts: () => "/dev/root / ext4 rw 0 0\\n" },
                });
                console.log((await policy.start()).reason);`;
            const makes = [
                () => execFileSync("mkfifo", [descriptor]),
                () =>
                    writeFileSync(descriptor, JSON.stringify({ type: "module" }).padEnd(1_048_577)),
            ];
            for (const make of makes) {
                make();
                const child = spawnSync(process.execPath, ["-e", script], {
                    encoding: "utf8",
                    killSignal: "SIGKILL",
                    timeout: 20_000,
                });
                expect([child.error, child.status, child.stdout, child.stderr]).toEqual([
                    undefined,
                    0,
                    "unsupported_install_layout\n",
                    "",
                ]);
                rmSync(descriptor);
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    }, 60_000);

    test("an unrelated readable descriptor still lets the walk reach the declaring package", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-data-"));
        const install = mkdtempSync(join(tmpdir(), "eidnara-managed-install-"));
        try {
            writeFileSync(join(install, "package.json"), JSON.stringify({ name: "@eidnara/cli" }));
            const nested = join(install, "dist");
            mkdirSync(nested, { recursive: true });
            writeFileSync(join(nested, "package.json"), JSON.stringify({ type: "module" }));
            const policyIn = (mode: "mutating" | "observational") =>
                createManagedLifecyclePolicy({
                    mode,
                    declaringModuleUrl: pathToFileURL(join(nested, "main.js")).href,
                    parentPackageName: "@eidnara/cli",
                    env: { XDG_DATA_HOME: root },
                    platformReaders: supportedLinux,
                    admissionIo,
                });
            const observing = policyIn("observational");
            expect((await observing.doctor()).reason).toBe("native_payload_missing");
            expect((await observing.status()).reason).toBe("not_running");
            // The walk found the declaring package; the failure is the payload lookup beneath it.
            expect((await policyIn("mutating").start()).reason).toBe("native_payload_missing");
        } finally {
            rmSync(root, { recursive: true, force: true });
            rmSync(install, { recursive: true, force: true });
        }
    });

    test("commands and probes read the environment the policy was built from", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-managed-data-"));
        try {
            const env: Record<string, string | undefined> = { XDG_DATA_HOME: root };
            const policy = createManagedLifecyclePolicy({
                mode: "mutating",
                declaringModuleUrl: orphanModuleUrl,
                parentPackageName: "@eidnara/cli",
                env,
                platformReaders: supportedLinux,
                admissionIo,
            });
            delete env.XDG_DATA_HOME;
            // A policy reading the live object would now resolve no data root at all.
            expect((await policy.start()).reason).toBe("unsupported_install_layout");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("managed probes", () => {
    test("the production storage probe rejects a failed read before its deadline", async () => {
        const connect = spyOn(HostClient, "connect");
        const statusClient = (hostStatus: () => Promise<unknown>) =>
            ({ authenticated: null, hostStatus, closeAsync: async () => {} }) as never;
        try {
            connect.mockRejectedValueOnce(new Error("setup socket refused"));
            await expect(probeManagedStorage("/srv/x", 1_000)).rejects.toThrow(
                "setup socket refused",
            );

            connect.mockResolvedValueOnce(
                statusClient(async () => {
                    throw new Error("host.status timed out");
                }),
            );
            await expect(probeManagedStorage("/srv/x", 1_000)).rejects.toThrow(
                "host.status timed out",
            );

            connect.mockResolvedValueOnce(
                statusClient(async () => ({
                    health: "degraded",
                    metrics: {
                        components: { context: { metrics: { storage_state: "unavailable" } } },
                    },
                })),
            );
            expect(await probeManagedStorage("/srv/x", 1_000)).toBe("unavailable");
        } finally {
            connect.mockRestore();
        }
    });
    const daemon = (id: number) => new Uint8Array([id]);
    const result = (daemonId: Uint8Array, storage: string | null): CompatibilityProbeResult => ({
        snapshot: {
            authenticatedPeer: {
                daemonVer: hostRelease.versions.daemon,
                daemonId,
                proof: "current",
            },
            catalog,
            epochs: {},
        },
        status:
            storage === null
                ? null
                : {
                      health: "ok",
                      metrics: {
                          components: { context: { metrics: { storage_state: storage } } },
                      },
                  },
    });

    test("every waiter of one compatibility probe reads its terminal storage observation", async () => {
        let polls = 0;
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "ready"),
            storage: async () => {
                polls += 1;
                return "unavailable";
            },
        });
        await probes.compatibilityProbe(1_000);
        const states = await Promise.all([
            probes.storageProbe(100, daemon(7)),
            probes.storageProbe(100, daemon(7)),
            probes.storageProbe(100, daemon(7)),
        ]);
        expect(states).toEqual(["ready", "ready", "ready"]);
        expect(polls).toBe(0);
    });

    test("a superseded compatibility probe that settles late cannot overwrite the newer record", async () => {
        let polls = 0;
        const releases: Array<(value: CompatibilityProbeResult) => void> = [];
        const probes = managedProbes({
            compatibility: () =>
                new Promise((resolve) => {
                    releases.push(resolve);
                }),
            storage: async () => {
                polls += 1;
                return "unavailable";
            },
        });
        const stale = probes.compatibilityProbe(1_000);
        const fresh = probes.compatibilityProbe(1_000);
        // The replacement answers first with `starting`; the abandoned probe then
        // settles with the older `ready` it saw on the same daemon.
        releases[1]?.(result(daemon(7), "starting"));
        await fresh;
        releases[0]?.(result(daemon(7), "ready"));
        await stale;

        // The storage probe polls instead of returning `ready` from the stale observation.
        expect(await probes.storageProbe(100, daemon(7))).toBe("unavailable");
        expect(polls).toBe(1);
    });

    test("a starting observation polls once for concurrent waiters", async () => {
        let polls = 0;
        const budgets: number[] = [];
        let release: (state: "ready") => void = () => {};
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "starting"),
            storage: (budgetMs) => {
                polls += 1;
                budgets.push(budgetMs);
                return new Promise((resolve) => {
                    release = resolve;
                });
            },
        });
        await probes.compatibilityProbe(1_000);
        const waiting = Promise.all([
            probes.storageProbe(100, daemon(7)),
            probes.storageProbe(100, daemon(7)),
        ]);
        expect(polls).toBe(1);
        // The shared poll runs on the hard budget, not the first waiter's.
        expect(budgets).toEqual([STORAGE_HARD_BUDGET_MS]);
        release("ready");
        expect(await waiting).toEqual(["ready", "ready"]);
        // The settled poll is evicted, so the next storage probe opens a fresh one.
        const fresh = probes.storageProbe(100, daemon(7));
        expect(polls).toBe(2);
        release("ready");
        expect(await fresh).toBe("ready");
    });

    test("a waiter that outlives its budget answers starting while longer waiters keep polling", async () => {
        let release: (state: "ready") => void = () => {};
        let aborted = false;
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "starting"),
            storage: (_budget, _expected, signal) => {
                signal?.addEventListener("abort", () => {
                    aborted = true;
                });
                return new Promise((resolve) => {
                    release = resolve;
                });
            },
        });
        await probes.compatibilityProbe(1_000);
        const patient = probes.storageProbe(60_000, daemon(7));
        expect(await probes.storageProbe(5, daemon(7))).toBe("starting");
        // The impatient waiter left, but the patient one still holds the poll open.
        expect(aborted).toBe(false);
        release("ready");
        expect(await patient).toBe("ready");
    });

    test("the shared poll is aborted and evicted when its last waiter leaves", async () => {
        let polls = 0;
        const signals: AbortSignal[] = [];
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "starting"),
            storage: (_budget, _expected, signal) => {
                polls += 1;
                if (signal !== undefined) signals.push(signal);
                return new Promise(() => {});
            },
        });
        await probes.compatibilityProbe(1_000);
        expect(await probes.storageProbe(5, daemon(7))).toBe("starting");
        expect(signals[0]?.aborted).toBe(true);
        // A later waiter must not join the abandoned poll.
        const next = probes.storageProbe(5, daemon(7));
        expect(polls).toBe(2);
        expect(await next).toBe("starting");
    });

    test("an aborted waiter leaves the shared poll at once", async () => {
        const signals: AbortSignal[] = [];
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "starting"),
            storage: (_budget, _expected, signal) => {
                if (signal !== undefined) signals.push(signal);
                return new Promise(() => {});
            },
        });
        await probes.compatibilityProbe(1_000);
        const patient = new AbortController();
        const canceled = new AbortController();
        const kept = probes.storageProbe(60_000, daemon(7), patient.signal);
        const dropped = probes.storageProbe(60_000, daemon(7), canceled.signal);

        canceled.abort();
        expect(await dropped).toBe("starting");
        // The other waiter still holds the poll open.
        expect(signals[0]?.aborted).toBe(false);

        patient.abort();
        expect(await kept).toBe("starting");
        // The last waiter left, so the poll is released without waiting out its budget.
        expect(signals[0]?.aborted).toBe(true);
    });

    test("an observation from another daemon is never reused", async () => {
        const polled: Array<Uint8Array | undefined> = [];
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "ready"),
            storage: async (_budget, expected) => {
                polled.push(expected);
                return "starting";
            },
        });
        await probes.compatibilityProbe(1_000);
        expect(await probes.storageProbe(100, daemon(8))).toBe("starting");
        expect(polled).toEqual([daemon(8)]);
    });

    test("a short-circuited compatibility probe leaves no observation to reuse", async () => {
        let polls = 0;
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), null),
            storage: async () => {
                polls += 1;
                return "unavailable";
            },
        });
        await probes.compatibilityProbe(1_000);
        expect(await probes.storageProbe(100, daemon(7))).toBe("unavailable");
        expect(polls).toBe(1);
    });

    test("polls for different daemons do not coalesce", async () => {
        const polled: Array<Uint8Array | undefined> = [];
        const probes = managedProbes({
            compatibility: async () => result(daemon(7), "starting"),
            storage: async (_budget, expected) => {
                polled.push(expected);
                return "starting";
            },
        });
        await probes.compatibilityProbe(1_000);
        await Promise.all([
            probes.storageProbe(100, daemon(7)),
            probes.storageProbe(100, daemon(8)),
        ]);
        expect(polled).toEqual([daemon(7), daemon(8)]);
    });
});

describe("kernel readiness from host.status metrics", () => {
    const readyBlock = {
        kernel_state: "ready",
        sampled_at_ms: 1_700_000_000_000,
        core_file_bytes: 4096,
        core_file_warn: false,
        artifact_usage_bytes: 0,
        artifact_cap_bytes: 1_048_576,
        artifact_warn: false,
        outbox_position_lag: 0,
        oldest_unconsumed_age_ms: 0,
        retained_outbox_rows: 0,
        required_consumer_count: 1,
        lag_threshold_tripped: false,
    };
    const metricsWith = (kernel: unknown) => ({
        components: {
            context: {
                metrics: {
                    storage_state: "ready",
                    ...(kernel === undefined ? {} : { kernel }),
                },
            },
        },
    });

    test("a missing block is unknown, never absent or healthy", () => {
        expect(kernelReadiness(metricsWith(undefined))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
        expect(kernelReadiness({})).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
    });

    test("a block without a valid kernel_state is unavailable", () => {
        expect(kernelReadiness(metricsWith({}))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
        expect(kernelReadiness(metricsWith({ kernel_state: "degraded" }))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
        expect(kernelReadiness(metricsWith("ready"))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
    });

    test("starting and unavailable states pass through with their reasons", () => {
        expect(kernelReadiness(metricsWith({ kernel_state: "starting" }))).toEqual({
            state: "starting",
            reason: "kernel_starting",
        });
        expect(
            kernelReadiness(
                metricsWith({
                    kernel_state: "unavailable",
                    unavailable_reason: "store_unsupported",
                }),
            ),
        ).toEqual({ state: "unavailable", reason: "kernel_unavailable" });
    });

    test("warn reasons rank lagging over capacity over no required consumer", () => {
        expect(
            kernelReadiness(
                metricsWith({
                    ...readyBlock,
                    artifact_warn: true,
                    required_consumer_count: 0,
                    lag_threshold_tripped: true,
                }),
            ),
        ).toEqual({ state: "ready", reason: "kernel_lagging" });
        expect(
            kernelReadiness(
                metricsWith({
                    ...readyBlock,
                    required_consumer_count: 0,
                    lag_threshold_tripped: true,
                }),
            ),
        ).toEqual({ state: "ready", reason: "kernel_lagging" });
        expect(
            kernelReadiness(
                metricsWith({ ...readyBlock, artifact_warn: true, required_consumer_count: 0 }),
            ),
        ).toEqual({ state: "ready", reason: "kernel_capacity_warn" });
    });

    test("a ready block within threshold and with a consumer is healthy", () => {
        expect(kernelReadiness(metricsWith(readyBlock))).toEqual({
            state: "ready",
            reason: "healthy",
        });
        // The sanitizer may drop invalid numeric fields; a bare ready state is
        // still healthy because neither warn signal is asserted.
        expect(kernelReadiness(metricsWith({ kernel_state: "ready" }))).toEqual({
            state: "ready",
            reason: "healthy",
        });
    });

    test("blocks a live daemon emits classify as the shared fixture names them", () => {
        const blocks: Record<string, unknown> = kernelHealthBlocks;
        for (const [block, reason] of [
            ["healthy", "healthy"],
            ["kernel_lagging", "kernel_lagging"],
            ["no_required_consumer", "no_required_consumer"],
            ["kernel_capacity_warn_core_file", "kernel_capacity_warn"],
            ["kernel_capacity_warn_artifact", "kernel_capacity_warn"],
        ]) {
            expect(kernelReadiness(metricsWith(blocks[block]))).toEqual({
                state: "ready",
                reason,
            });
        }
        expect(kernelReadiness(metricsWith(blocks.kernel_unavailable))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
    });

    test("the recorded latched block reads unavailable with the latch's reason, ahead of the lag it causes", () => {
        const latched: Record<string, unknown> = kernelHealthBlocks.kernel_ingestion_fail_closed;
        expect(latched.kernel_state).toBe("ready");
        const failClosed = {
            state: "unavailable",
            reason: "kernel_ingestion_fail_closed",
        } as const;
        expect(kernelReadiness(metricsWith(latched))).toEqual(failClosed);
        expect(
            kernelReadiness(
                metricsWith({ ...latched, lag_threshold_tripped: true, artifact_warn: true }),
            ),
        ).toEqual(failClosed);
        // Only `true` latches: a `false` member, or one the sanitizer would have dropped, reads as the rest says.
        for (const member of [false, undefined, "true", 1]) {
            expect(
                kernelReadiness(
                    metricsWith({ ...readyBlock, artifact_ingestion_fail_closed: member }),
                ),
            ).toEqual({ state: "ready", reason: "healthy" });
        }
        // On a block that is not ready the member changes nothing: `kernel_unavailable` precedes the latch's reason.
        const unavailable = {
            ...kernelHealthBlocks.kernel_unavailable,
            artifact_ingestion_fail_closed: true,
        };
        expect(kernelReadiness(metricsWith(unavailable))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
    });

    test("a count of damaged scopes reads ready with its reason, behind a refused commit and ahead of the lag", () => {
        const damaged: Record<string, unknown> = kernelHealthBlocks.kernel_scopes_unreadable;
        const warned = { state: "ready", reason: "kernel_scopes_unreadable" } as const;
        expect(kernelReadiness(metricsWith(damaged))).toEqual(warned);
        expect(kernelReadiness(metricsWith({ ...damaged, lag_threshold_tripped: true }))).toEqual(
            warned,
        );
        expect(
            kernelReadiness(metricsWith({ ...damaged, commit_refused_for_storage: true })),
        ).toEqual({ state: "ready", reason: "kernel_commit_refused_for_storage" });
        for (const count of [0, undefined, "1", true]) {
            expect(kernelReadiness(metricsWith({ ...damaged, unreadable_scopes: count }))).toEqual({
                state: "ready",
                reason: "healthy",
            });
        }
    });

    test("the recorded refused commit reads ready with its reason, first of the warnings and behind the latch", () => {
        const refused: Record<string, unknown> =
            kernelHealthBlocks.kernel_commit_refused_for_storage;
        const warned = { state: "ready", reason: "kernel_commit_refused_for_storage" } as const;
        const others = {
            lag_threshold_tripped: true,
            artifact_warn: true,
            required_consumer_count: 0,
        };
        expect(kernelReadiness(metricsWith(refused))).toEqual(warned);
        // The host drops a cause it does not know and keeps the flag.
        expect(
            kernelReadiness(metricsWith({ ...refused, commit_refusal_cause: undefined })),
        ).toEqual(warned);
        expect(kernelReadiness(metricsWith({ ...refused, ...others }))).toEqual(warned);
        expect(
            kernelReadiness(metricsWith({ ...refused, artifact_ingestion_fail_closed: true })),
        ).toEqual({ state: "unavailable", reason: "kernel_ingestion_fail_closed" });
        for (const member of [false, undefined, "true", 1]) {
            expect(
                kernelReadiness(metricsWith({ ...refused, commit_refused_for_storage: member })),
            ).toEqual({ state: "ready", reason: "healthy" });
        }
        // A failed or a stale sample's block carries the member too, and its state's own reason stands.
        const unavailable = {
            ...kernelHealthBlocks.kernel_unavailable,
            commit_refused_for_storage: true,
        };
        expect(kernelReadiness(metricsWith(unavailable))).toEqual({
            state: "unavailable",
            reason: "kernel_unavailable",
        });
        const starting = { kernel_state: "starting", commit_refused_for_storage: true };
        expect(kernelReadiness(metricsWith(starting))).toEqual({
            state: "starting",
            reason: "kernel_starting",
        });
    });
});

describe("local_embeddings readiness from host.status metrics", () => {
    const withLocalEmbeddings = (local_embeddings: unknown) => ({
        components: {
            context: { status: "ok", metrics: { storage_state: "ready" } },
            ...(local_embeddings === undefined ? {} : { local_embeddings }),
        },
    });

    test("an absent component is an unproven lane, not an unsupported one", () => {
        // The fixed profile reports `unsupported` as an explicit literal, so
        // omission is never read as proof of that state.
        expect(local_embeddingsReadiness(withLocalEmbeddings(undefined))).toEqual({
            state: "degraded",
            reason: "local_embeddings_degraded",
        });
        expect(local_embeddingsReadiness({})).toEqual({
            state: "degraded",
            reason: "local_embeddings_degraded",
        });
    });

    test("wire states pass through with their reasons", () => {
        for (const [state, expected] of [
            ["ready", { state: "ready", reason: "healthy" }],
            ["idle", { state: "idle", reason: "healthy" }],
            ["starting", { state: "starting", reason: "local_embeddings_starting" }],
            ["degraded", { state: "degraded", reason: "local_embeddings_degraded" }],
            ["unsupported", { state: "unsupported", reason: "local_embeddings_unsupported" }],
        ] as const) {
            expect(
                local_embeddingsReadiness(
                    withLocalEmbeddings({
                        status: "ok",
                        metrics: { local_embeddings_state: state },
                    }),
                ),
            ).toEqual(expected);
        }
    });

    test("a named component without a wire state is a failure, not an absent lane", () => {
        expect(
            local_embeddingsReadiness(withLocalEmbeddings({ status: "failing", metrics: {} })),
        ).toEqual({
            state: "degraded",
            reason: "local_embeddings_degraded",
        });
        expect(
            local_embeddingsReadiness(withLocalEmbeddings({ status: "ok", metrics: null })),
        ).toEqual({
            state: "degraded",
            reason: "local_embeddings_degraded",
        });
        expect(
            local_embeddingsReadiness(
                withLocalEmbeddings({
                    status: "degraded",
                    metrics: { local_embeddings_state: "unexpected" },
                }),
            ),
        ).toEqual({ state: "degraded", reason: "local_embeddings_degraded" });
    });
});

describe("managed summarizer observation", () => {
    test("the daemon's failed runs pass through from the context component, and any other shape is omitted", () => {
        const metrics = (summarizer_failures: unknown) => ({
            components: { context: { status: "ok", metrics: { summarizer_failures } } },
        });
        const failures = {
            pi: {
                model_chain_digest: "0a".repeat(32),
                models: [{ position: 1, cause: "refused" }],
            },
        };
        expect(summarizerFailuresObservation(metrics(failures))).toEqual(failures);
        for (const value of [undefined, null, {}, [failures.pi]]) {
            expect(summarizerFailuresObservation(metrics(value))).toBeUndefined();
        }
        expect(summarizerFailuresObservation({})).toBeUndefined();
    });
});

describe("managed capture queue observation", () => {
    test("the daemon's queue passes through from the context component, and a part of it is omitted", () => {
        const metrics = (memory_capture: unknown) => ({
            components: { context: { status: "ok", metrics: { memory_capture } } },
        });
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
        expect(memoryCaptureObservation(metrics(queue))).toEqual(queue);
        for (const value of [undefined, null, {}, [queue], { ...queue, stored: undefined }]) {
            expect(memoryCaptureObservation(metrics(value))).toBeUndefined();
        }
        expect(memoryCaptureObservation({})).toBeUndefined();
    });
});

describe("managed open files observation", () => {
    test("a limit that is too low passes through from the shared-memory block, and any other shape is omitted", () => {
        const open_files = { limit: 700, needed: 864 };
        expect(openFilesObservation({ state: "healthy", open_files })).toEqual(open_files);
        for (const block of [
            undefined,
            {},
            { open_files: null },
            { open_files: { limit: 864, needed: 864 } },
            { limit: 700, needed: 864 },
        ])
            expect(openFilesObservation(block)).toBeUndefined();
    });
});

describe("managed AWS credential observation", () => {
    const metrics = (aws_credentials: unknown) => ({
        components: { model_execution: { status: "ok", metrics: { aws_credentials } } },
    });

    test("a closed block passes through and any other block is omitted, never fabricated", () => {
        const block = { kind: "profile", state: "cooldown", consecutive_failures: 1 };
        expect(awsCredentialsObservation(metrics(block))).toEqual(block as never);
        for (const value of [
            undefined,
            null,
            { ...block, profile: "canary" },
            { state: "unknown" },
        ]) {
            expect(awsCredentialsObservation(metrics(value))).toBeUndefined();
        }
        expect(awsCredentialsObservation({})).toBeUndefined();
    });
});

describe("the daemon's Bedrock address", () => {
    test("is the public one only where the daemon reports its model calls without another", () => {
        const observed = (metrics: Record<string, unknown> | undefined) =>
            bedrockEndpointObservation({
                components: { model_execution: { status: "ok", metrics } },
            });
        expect(observed({ bedrock_endpoint: "https://gw.corp" })).toBe("https://gw.corp");
        expect(observed({})).toBeNull();
        expect(observed({ bedrock_endpoint: "https://u:canary@gw.corp" })).toBeUndefined();
        expect(observed(undefined)).toBeUndefined();
        expect(bedrockEndpointObservation({})).toBeUndefined();
    });
});
