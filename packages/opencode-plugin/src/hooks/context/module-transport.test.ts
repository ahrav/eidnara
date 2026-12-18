import { describe, expect, test } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    unlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import hostRelease from "../../../../../release/host-release.json";
import productionInputs from "../../../../../release/production-inputs.lock.json";
import {
    _resetProcessAwsSourceForTesting,
    Deadline,
    HostCallError,
    type HostClient,
    HostClientError,
    type HostClientOptions,
    MODEL_EXECUTION_CREDENTIAL_NAMES,
    MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES,
    processAwsSource,
    RouteHandle,
    SocketClosedError,
    StaleRouteHandleError,
    sameDaemonId,
    sourceClaimVersion,
} from "../../shared/host-client";
import { WaiterDetachedError } from "../../shared/host-lifecycle/policy";
import {
    __moduleTransportTest,
    buildManagedStartupEnvelope,
    createLazyManagedDemandStart,
    HostModuleTransport,
    harnessForParentPackage,
    isModuleCallBodyValid,
    managedCredentialSourceVersion,
} from "./module-transport";

const REPO_ROOT = join(import.meta.dir, "../../../../..");
/** A connection file path the transports below are built with and never read. */
const UNUSED_CONNECTION_FILE = join(tmpdir(), "unused-eidnara-host.json");

type TransportInternals = {
    client: HostClient | null;
    clientCacheOptions: HostClientOptions | null;
    connectionPromise: Promise<unknown> | null;
    connectionCertification: { expectedDaemonId?: Uint8Array } | null;
    routes: Map<string, { route: RouteHandle; generation: number }>;
    connectionGeneration: number;
    nextProbeMs: number;
    clientOptions(deadline?: Deadline): HostClientOptions;
    canonicalRoot(root: string): string;
    dispatchNextLaneWaiter(sessionId: string, lane: unknown): void;
    beforeDeadline<T>(
        operation: Promise<T>,
        deadline: Deadline,
        detail: string,
        makeError?: () => Error,
    ): Promise<T>;
    invalidateConnection(client?: HostClient | null): Promise<void>;
    ensureConnected(
        deadline: Deadline,
        signal?: AbortSignal,
    ): Promise<{ client: HostClient; expectedDaemonId?: Uint8Array }>;
    ensureRoute(
        sessionId: string,
        projectRoot: string,
        deadline: Deadline,
        signal?: AbortSignal,
        sessionClosed?: () => boolean,
    ): Promise<unknown>;
    call: HostModuleTransport["call"];
    prepareSession: HostModuleTransport["prepareSession"];
    closeSession: HostModuleTransport["closeSession"];
};

function internals(transport: HostModuleTransport): TransportInternals {
    return transport as unknown as TransportInternals;
}

/** A client exposing only `closeRoute`; `forgetRoute` reads nothing else. */
function closeRouteOnlyClient(closeRoute: (handle: RouteHandle) => Promise<void>): HostClient {
    return { closeRoute } as unknown as HostClient;
}

describe("HostModuleTransport forgetRoute", () => {
    test("closes the cached route on the host as it evicts the handle, without waiting on the close", () => {
        const transport = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const state = internals(transport);
        const closed: RouteHandle[] = [];
        state.client = closeRouteOnlyClient((handle) => {
            closed.push(handle);
            return new Promise<void>(() => {});
        });
        const route = new RouteHandle(7, 1);
        state.routes.set("session-a\0/repo/missing-project", { route, generation: 0 });

        transport.forgetRoute("session-a", "/repo/missing-project");

        expect(closed).toEqual([route]);
        expect(state.routes.size).toBe(0);
    });

    test("a route absent from the cache sends no close", () => {
        const transport = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const state = internals(transport);
        const closed: RouteHandle[] = [];
        state.client = closeRouteOnlyClient(async (handle) => {
            closed.push(handle);
        });

        transport.forgetRoute("session-a", "/repo/missing-project");

        expect(closed).toEqual([]);
    });
});

describe("HostModuleTransport shared connection wait", () => {
    test("each caller stops waiting at its own deadline without cancelling the shared flight", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const shared = new Promise<never>(() => {});
        transport.connectionPromise = shared;

        const outcome = await Promise.race([
            transport.ensureConnected(Deadline.start(5)).catch((error: unknown) => error),
            Bun.sleep(50).then(() => "still_waiting"),
        ]);

        expect(outcome).toMatchObject({ code: "ETIMEDOUT" });
        expect(transport.connectionPromise).toBe(shared);
    });

    test("each caller aborts its own wait without cancelling the shared flight", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const shared = new Promise<never>(() => {});
        transport.connectionPromise = shared;
        const controller = new AbortController();
        const reason = new Error("caller aborted");

        const waiting = transport.ensureConnected(Deadline.start(1_000), controller.signal);
        controller.abort(reason);

        await expect(waiting).rejects.toBe(reason);
        expect(transport.connectionPromise).toBe(shared);
    });

    // A second flight started after another caller's dial completed would overwrite `client`
    // unowned and make the first caller reject its otherwise valid response as a connection change.
    test("a demand that resumes after another caller connected adopts the live client instead of dialing", async () => {
        const daemonId = Uint8Array.from([1, 2, 3, 4]);
        const live = { authenticated: { daemonId } } as unknown as HostClient;
        let dialed = false;
        const transport = internals(
            new HostModuleTransport({
                demandStart: async () => {
                    // The faster caller finishes its dial while this demand is awaiting.
                    transport.client = live;
                    transport.connectionCertification = {
                        expectedDaemonId: Uint8Array.from(daemonId),
                    };
                    return { ok: true, storage: "ready", authenticatedDaemonId: daemonId };
                },
            }),
        );
        transport.clientOptions = () => {
            dialed = true;
            throw new Error("a second dial must not start");
        };

        const joined = await transport.ensureConnected(Deadline.start(1_000));

        expect(joined.client).toBe(live);
        expect(sameDaemonId(joined.expectedDaemonId, daemonId)).toBe(true);
        expect(dialed).toBe(false);
        expect(transport.client).toBe(live);
    });

    test("a speculative readiness refusal leaves the first foreground demand eligible", async () => {
        const daemonId = Uint8Array.from([1, 2, 3, 4]);
        const client = {
            authenticated: { daemonId },
            routeOpen: async () => new RouteHandle(9, 1),
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        let demands = 0;
        let transport: TransportInternals;
        transport = internals(
            new HostModuleTransport({
                demandStart: async () => {
                    if (++demands === 1)
                        return { ok: true, storage: "starting", reason: "starting" };
                    transport.client = client;
                    return {
                        ok: true,
                        storage: "ready",
                        reason: "healthy",
                        authenticatedDaemonId: daemonId,
                    };
                },
            }),
        );
        await expect(transport.prepareSession("s", "/tmp")).rejects.toMatchObject({
            code: "storage_starting",
        });
        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            }),
        ).resolves.toEqual({ ok: true });
        expect(demands).toBe(2);
    });

    test("a live client whose daemon differs from the resumed demand is invalidated, not adopted", async () => {
        const live = {
            authenticated: { daemonId: Uint8Array.from([9, 9, 9, 9]) },
            closeAsync: async () => {},
        } as unknown as HostClient;
        const transport = internals(
            new HostModuleTransport({
                demandStart: async () => {
                    transport.client = live;
                    return {
                        ok: true,
                        storage: "ready",
                        authenticatedDaemonId: Uint8Array.from([1, 2, 3, 4]),
                    };
                },
            }),
        );
        transport.clientOptions = () => {
            throw new Error("a second dial must not start");
        };

        await expect(transport.ensureConnected(Deadline.start(1_000))).rejects.toMatchObject({
            code: "ECONNRESET",
        });
        expect(transport.client).toBeNull();
    });
});

describe("waiter detach is not a connection failure", () => {
    // A detached waiter carries ETIMEDOUT so callers classifying retryability on `code` see a
    // timeout. If that also classified as a connection failure, the `call` catch would
    // invalidate the shared connection and bump the generation, and the still-connecting
    // owner's candidate would be evicted -- one caller's deadline would abort the connect for
    // every caller waiting on the same flight.
    test("a deadline or abort detach does not classify as a connection failure", () => {
        const detached = new WaiterDetachedError("deadline");
        expect(detached.code).toBe("ETIMEDOUT");
        expect(__moduleTransportTest.isConnectionFailure(detached)).toBe(false);
        expect(__moduleTransportTest.isConnectionFailure(new WaiterDetachedError("aborted"))).toBe(
            false,
        );
    });

    // The exclusion must be the class, not the code: a genuine ETIMEDOUT still invalidates.
    test("a plain ETIMEDOUT still classifies as a connection failure", () => {
        const error = Object.assign(new Error("connect timed out"), { code: "ETIMEDOUT" });
        expect(__moduleTransportTest.isConnectionFailure(error)).toBe(true);
    });
});

describe("module identity and send deadline", () => {
    test("the default module id is the daemon's default module id", () => {
        const rustSource = readFileSync(join(REPO_ROOT, "crates/daemon/src/lib.rs"), "utf8");
        const match = rustSource.match(/pub const DEFAULT_MODULE_ID: &str = "([a-z_-]+)";/);
        expect(match?.[1]).toBe(__moduleTransportTest.DEFAULT_MODULE_ID);
        expect(__moduleTransportTest.DEFAULT_MODULE_ID).toBe("context");
    });

    test("a caller-supplied timeout shortens but never lifts the five-second transform cap", async () => {
        expect(__moduleTransportTest.TRANSFORM_SEND_TIMEOUT_MS).toBe(5_000);
        const observed = new Map<string, number>();
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        transport.ensureRoute = async (sessionId, _projectRoot, deadline) => {
            observed.set(sessionId, deadline.remainingMs());
            throw new Error("stop before dialing");
        };
        const call = (sessionId: string, timeoutMs: number) =>
            transport
                .call({
                    sessionId,
                    projectRoot: "/tmp",
                    method: "transform",
                    body: { method: "transform" },
                    timeoutMs,
                })
                .catch(() => undefined);

        await call("longer", 15_000);
        await call("shorter", 1_000);

        expect(observed.get("longer")).toBeLessThanOrEqual(
            __moduleTransportTest.TRANSFORM_SEND_TIMEOUT_MS,
        );
        expect(observed.get("longer")).toBeGreaterThan(4_000);
        expect(observed.get("shorter")).toBeLessThanOrEqual(1_000);
    });
});

describe("route keys follow the filesystem", () => {
    test("a retargeted symlink root keys its new target, and a missing root keeps its last one", () => {
        const base = mkdtempSync(join(tmpdir(), "eidnara-transport-root-"));
        try {
            const projectA = join(base, "a");
            const projectB = join(base, "b");
            const current = join(base, "current");
            mkdirSync(projectA);
            mkdirSync(projectB);
            symlinkSync(projectA, current);
            const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
            expect(transport.canonicalRoot(current)).toBe(realpathSync.native(projectA));

            unlinkSync(current);
            symlinkSync(projectB, current);
            expect(transport.canonicalRoot(current)).toBe(realpathSync.native(projectB));

            unlinkSync(current);
            expect(transport.canonicalRoot(current)).toBe(realpathSync.native(projectB));
            expect(transport.canonicalRoot(join(base, "never-existed"))).toBe(
                join(base, "never-existed"),
            );
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });
});

describe("transient route-open rejections retry inside the deadline", () => {
    test("an allowlisted terminal code is retried and a later success is returned", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = { channel: 4, epoch: 1 } as unknown as RouteHandle;
        let attempts = 0;
        const client = {
            routeOpen: async () => {
                attempts += 1;
                if (attempts < 3) {
                    throw new HostCallError("terminal", "module is reloading", "module_reloading");
                }
                return route;
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const ensured = await transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
        expect(ensured).toMatchObject({ route });
        expect(attempts).toBe(3);
    });

    test("a non-allowlisted terminal code is not retried", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let attempts = 0;
        const client = {
            routeOpen: async () => {
                attempts += 1;
                throw new HostCallError("terminal", "no such target", "unknown_target");
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        await expect(
            transport.ensureRoute("s", "/tmp", Deadline.start(5_000)),
        ).rejects.toMatchObject({ code: "unknown_target" });
        expect(attempts).toBe(1);
    });
});

describe("a local close wins over recovery", () => {
    test("a body is not replayed after closeSession fenced the in-flight opening", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let opens = 0;
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const client = {
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    opens += 1;
                    finishOpen = resolve;
                }),
            closeRoute: async () => {},
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const call = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        await Bun.sleep(0);
        expect(opens).toBe(1);
        transport.closeSession("s");
        finishOpen?.({ channel: 9, epoch: 1 } as unknown as RouteHandle);

        await expect(call).rejects.toMatchObject({ code: "session_closed" });
        expect(opens).toBe(1);
    });

    test("a close during connection setup opens no replacement route", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let opens = 0;
        const client = {
            routeOpen: async () => {
                opens += 1;
                return { channel: 9, epoch: 1 } as unknown as RouteHandle;
            },
            closeRoute: async () => {},
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        transport.client = client;
        let finishConnect: (() => void) | undefined;
        transport.ensureConnected = async () => {
            await new Promise<void>((resolve) => {
                finishConnect = resolve;
            });
            return { client };
        };

        const call = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        await Bun.sleep(0);
        transport.closeSession("s");
        finishConnect?.();

        await expect(call).rejects.toMatchObject({ code: "session_closed" });
        expect(opens).toBe(0);
        expect(transport.routes.size).toBe(0);
    });

    test("a close during connection setup stops the body before it is written", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let requests = 0;
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: async () => {
                requests += 1;
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        let finishSetup: (() => void) | undefined;
        transport.ensureRoute = async (sessionId) => {
            await new Promise<void>((resolve) => {
                finishSetup = resolve;
            });
            return { client, route, routeKey: `${sessionId}\0/tmp`, generation: 0 };
        };

        const call = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.delete",
            body: { method: "session.delete" },
        });
        await Bun.sleep(0);
        transport.closeSession("s");
        finishSetup?.();

        await expect(call).rejects.toMatchObject({ code: "session_closed" });
        expect(requests).toBe(0);
    });

    test("reports a cached route for one session only", () => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const transport = internals(instance);
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        transport.routes.set("s\0/tmp", {
            route,
            generation: 0,
        });

        expect(instance.hasSessionRoute("s")).toBe(true);
        expect(instance.hasSessionRoute("other")).toBe(false);
    });

    test("a call queued behind the lane when the session closes does not send", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let requests = 0;
        let finishFirst: ((value: unknown) => void) | undefined;
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: () => {
                requests += 1;
                return new Promise<unknown>((resolve) => {
                    finishFirst = resolve;
                });
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureRoute = async (sessionId) => ({
            client,
            route,
            routeKey: `${sessionId}\0/tmp`,
            generation: 0,
        });

        const first = transport
            .call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            })
            .catch((error: unknown) => error);
        await Bun.sleep(0);
        expect(requests).toBe(1);
        const queued = transport
            .call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.delete",
                body: { method: "session.delete" },
            })
            .catch((error: unknown) => error);
        await Bun.sleep(0);
        transport.closeSession("s");
        finishFirst?.({ ok: true });

        // `closeSession` invalidates the connection under the in-flight call, so its late response is discarded too.
        expect(await first).toMatchObject({ code: "session_closed", kind: "outcome_unknown" });
        expect(await queued).toMatchObject({ code: "session_closed" });
        expect(requests).toBe(1);
    });

    test("a failed dispatch keeps the lane fenced by teardown after a route close", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const broken = Promise.withResolvers<never>();
        const started = Promise.withResolvers<void>();
        const teardown = Promise.withResolvers<void>();
        const route = new RouteHandle(9, 1);
        const closed: RouteHandle[] = [];
        let sent = 0;
        const client = {
            closeRoute: async (handle: RouteHandle) => {
                closed.push(handle);
            },
            request: () => {
                if (++sent > 1) return Promise.resolve({ ok: true });
                started.resolve();
                return broken.promise;
            },
        } as unknown as HostClient;
        transport.client = client;
        const routeKey = "s\0" + transport.canonicalRoot("/tmp");
        transport.routes.set(routeKey, { route, generation: 0 });
        transport.ensureRoute = async () => ({
            client,
            route: sent === 0 ? route : new RouteHandle(10, 1),
            routeKey,
            generation: 0,
        });
        let retired: HostClient | null | undefined;
        transport.invalidateConnection = (failed) => {
            retired = failed;
            return teardown.promise;
        };
        const call = () =>
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        const first = call().catch((error: unknown) => error);
        await started.promise;
        transport.closeSession("s");
        expect(closed).toEqual([route]);
        const failed = new HostCallError("outcome_unknown", "connection lost", "ECONNRESET");
        broken.reject(failed);
        expect(await first).toMatchObject({
            code: "session_closed",
            kind: "outcome_unknown",
            cause: failed,
        });
        expect(retired).toBe(client);
        const next = call();
        await Bun.sleep(0);
        expect(sent).toBe(1);
        teardown.resolve();
        await expect(next).resolves.toEqual({ ok: true });
        expect(sent).toBe(2);
    });

    test("a call started after closeSession can use the lane after active work settles", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let requests = 0;
        let finishFirst: ((value: unknown) => void) | undefined;
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        const client = {
            closeRoute: async () => {},
            request: () => {
                requests += 1;
                if (requests === 1) {
                    return new Promise<unknown>((resolve) => {
                        finishFirst = resolve;
                    });
                }
                return Promise.resolve({ deleted: true });
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.routes.set(`s\0${transport.canonicalRoot("/tmp")}`, { route, generation: 0 });
        transport.ensureRoute = async (sessionId) => ({
            client,
            route: requests === 0 ? route : new RouteHandle(10, 1),
            routeKey: `${sessionId}\0${transport.canonicalRoot("/tmp")}`,
            generation: 0,
        });

        const active = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.wrapup",
            body: { method: "session.wrapup" },
        });
        await Bun.sleep(0);
        transport.closeSession("s");
        const deletion = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.delete",
            body: { method: "session.delete" },
        });
        finishFirst?.({ wrapped: true });

        expect(await active).toEqual({ wrapped: true });
        expect(await deletion).toEqual({ deleted: true });
        expect(requests).toBe(2);
    });
});

describe("credential rotation during a route bind", () => {
    test("the route binds and is cached under one credential snapshot even if the environment moves mid-bind", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const credentialName = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[credentialName];
        const sources: Array<Record<string, string | undefined> | undefined> = [];
        const opened: RouteHandle[] = [];
        const client = {
            routeOpen: async (
                _target: unknown,
                _identity: unknown,
                options: { credentialSource?: Record<string, string | undefined> },
            ) => {
                sources.push(options.credentialSource);
                const route = { channel: opened.length + 1, epoch: 1 } as unknown as RouteHandle;
                opened.push(route);
                // A rotation lands while the bind is in flight and reverts before it settles (ABA).
                process.env[credentialName] = `${previous ?? ""}rotated`;
                await Bun.sleep(0);
                if (previous === undefined) delete process.env[credentialName];
                else process.env[credentialName] = previous;
                return route;
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });
        try {
            const ensured = await transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
            expect(opened).toHaveLength(1);
            expect(ensured).toMatchObject({ route: opened[0] });
            // The facade received a frozen snapshot, not the live environment.
            expect(sources[0]).toBeDefined();
            expect(Object.isFrozen(sources[0])).toBe(true);
            expect(sources[0]?.[credentialName]).toBe(previous);
            const again = await transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
            expect(again).toMatchObject({ route: opened[0] });
            expect(opened).toHaveLength(1);
        } finally {
            if (previous === undefined) delete process.env[credentialName];
            else process.env[credentialName] = previous;
        }
    });
});

describe("route opening observes the caller's abort", () => {
    test("a route that binds after the transport deadline is closed, not stranded", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const closed: RouteHandle[] = [];
        const client = {
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    finishOpen = resolve;
                }),
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const outcome = await transport
            .ensureRoute("s", "/tmp", Deadline.start(10))
            .catch((error: unknown) => error);
        expect(outcome).toMatchObject({ code: "ETIMEDOUT" });

        const late = { channel: 5, epoch: 1 } as unknown as RouteHandle;
        finishOpen?.(late);
        await Bun.sleep(0);
        expect(closed).toEqual([late]);
    });

    test("an abort while routeOpen is pending settles the caller and lets the open finish into the cache", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const route = { channel: 3, epoch: 1 } as unknown as RouteHandle;
        const client = {
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    finishOpen = resolve;
                }),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const controller = new AbortController();
        const reason = new Error("caller gave up");
        const waiting = transport.ensureRoute(
            "s",
            "/tmp",
            Deadline.start(10_000),
            controller.signal,
        );
        await Bun.sleep(0);
        expect(finishOpen).toBeDefined();
        controller.abort(reason);
        await expect(waiting).rejects.toBe(reason);

        expect(finishOpen).toBeDefined();
        finishOpen?.(route);
        await Bun.sleep(0);
        const cached = await transport.ensureRoute("s", "/tmp", Deadline.start(10_000));
        expect(cached).toMatchObject({ route });
    });

    test("a joiner of a shared opening times out on its own deadline", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const client = {
            routeOpen: () => new Promise<RouteHandle>(() => {}),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const controller = new AbortController();
        const first = transport.ensureRoute("s", "/tmp", Deadline.start(30_000), controller.signal);
        await Bun.sleep(0);
        controller.abort(new Error("first gave up"));
        await first.catch(() => undefined);

        const joined = await Promise.race([
            transport.ensureRoute("s", "/tmp", Deadline.start(20)).catch((error: unknown) => error),
            Bun.sleep(500).then(() => "still_waiting"),
        ]);
        expect(joined).toMatchObject({ code: "ETIMEDOUT" });
        // The joiner's expiry is its own; it must not read as a connection failure.
        expect(joined).toBeInstanceOf(WaiterDetachedError);
        expect(__moduleTransportTest.isConnectionFailure(joined)).toBe(false);
    });

    test("a close during route-open backoff stops the next bind attempt", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let attempts = 0;
        const client = {
            routeOpen: async () => {
                attempts += 1;
                throw new HostCallError("terminal", "module is reloading", "module_reloading");
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const opening = transport
            .ensureRoute("s", "/tmp", Deadline.start(5_000))
            .catch((error: unknown) => error);
        await Bun.sleep(0);
        expect(attempts).toBe(1);
        transport.closeSession("s");
        const outcome = await opening;
        expect(outcome).toMatchObject({ code: "route_open_withdrawn" });
        expect(attempts).toBe(1);
    });

    test("an opening bound under older credentials is fenced, not joined", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const opens: Array<(route: RouteHandle) => void> = [];
        const closed: RouteHandle[] = [];
        const client = {
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    opens.push(resolve);
                }),
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });
        const credentialName = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[credentialName];
        try {
            const controller = new AbortController();
            const first = transport.ensureRoute(
                "s",
                "/tmp",
                Deadline.start(10_000),
                controller.signal,
            );
            await Bun.sleep(0);
            controller.abort(new Error("first gave up"));
            await first.catch(() => undefined);
            expect(opens).toHaveLength(1);

            process.env[credentialName] = `${previous ?? ""}rotated`;
            const second = transport.ensureRoute("s", "/tmp", Deadline.start(10_000));
            await Bun.sleep(0);
            expect(opens).toHaveLength(1);

            const staleRoute = { channel: 1, epoch: 1 } as unknown as RouteHandle;
            const freshRoute = { channel: 2, epoch: 1 } as unknown as RouteHandle;
            opens[0]?.(staleRoute);
            await Bun.sleep(0);
            expect(opens).toHaveLength(2);
            opens[1]?.(freshRoute);
            expect(await second).toMatchObject({ route: freshRoute });
            await Bun.sleep(0);
            expect(closed).toEqual([staleRoute]);
        } finally {
            if (previous === undefined) delete process.env[credentialName];
            else process.env[credentialName] = previous;
        }
    });
});

describe("possibly sent bodies fence the session lane", () => {
    test("an expired budget is refused before the body reaches the facade", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let requests = 0;
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: async () => {
                requests += 1;
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureRoute = async (sessionId, _root, deadline) => {
            // The open settles only once the operation budget is gone.
            await Bun.sleep(deadline.remainingMs() + 5);
            return { client, route, routeKey: `${sessionId}\0/tmp`, generation: 0 };
        };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                timeoutMs: 40,
            }),
        ).rejects.toMatchObject({ kind: "not_sent", code: "deadline_expired" });
        expect(requests).toBe(0);
    });

    test("the lane stays held until the superseded connection's teardown settles", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let releaseTeardown: (() => void) | undefined;
        const teardown = new Promise<void>((resolve) => {
            releaseTeardown = resolve;
        });
        transport.invalidateConnection = () => teardown;
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: () =>
                Promise.reject(
                    new HostCallError("outcome_unknown", "deadline after send", "request_deadline"),
                ),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureRoute = async () => ({
            client,
            route,
            routeKey: "s\0/tmp",
            generation: 0,
        });

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            }),
        ).rejects.toMatchObject({ kind: "outcome_unknown" });

        let secondSettled = false;
        const second = transport
            .call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                timeoutMs: 200,
            })
            .catch((error: unknown) => error)
            .finally(() => {
                secondSettled = true;
            });
        await Bun.sleep(20);
        expect(secondSettled).toBe(false);
        releaseTeardown?.();
        await second;
        expect(secondSettled).toBe(true);
    });

    test("the lane stays held until a client that a generation read retired has closed", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let finishClose: (() => void) | undefined;
        const closing = new Promise<void>((resolve) => {
            finishClose = resolve;
        });
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const client = {
            isClosed: false,
            closeAsync: () => closing,
            request: () => {
                // Another holder closes the shared client while the request is in flight, and a generation read retires it on this transport.
                client.isClosed = true;
                expect((transport as unknown as HostModuleTransport).generation).toBe(1);
                return Promise.reject(
                    new HostCallError("outcome_unknown", "deadline after send", "request_deadline"),
                );
            },
        };
        const shared = client as unknown as HostClient;
        transport.client = shared;
        transport.clientCacheOptions = transport.clientOptions();
        const replacement = {
            isClosed: false,
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        let routeOpenings = 0;
        transport.ensureRoute = async () => {
            routeOpenings += 1;
            if (routeOpenings === 1) {
                return { client: shared, route, routeKey: "s\0/tmp", generation: 0 };
            }
            // The call after the retirement dials a live client under the generation the retirement advanced to.
            transport.client = replacement;
            return { client: replacement, route, routeKey: "s\0/tmp", generation: 1 };
        };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            }),
        ).rejects.toMatchObject({ kind: "outcome_unknown" });

        let secondSettled = false;
        const second = transport
            .call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                timeoutMs: 2_000,
            })
            .finally(() => {
                secondSettled = true;
            });
        await Bun.sleep(20);
        expect(secondSettled).toBe(false);
        finishClose?.();
        // The second call enters the lane once the retired client has closed and is answered on the replacement; the failure after the send leaves the generation where the retirement put it.
        await expect(second).resolves.toEqual({ ok: true });
        expect((transport as unknown as HostModuleTransport).generation).toBe(1);
    });
});

describe("call policy is keyed off the body it forwards", () => {
    test("accepts the eidnara_note facade body and normal method-discriminated bodies", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const bodies: unknown[] = [];
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: async (_route: RouteHandle, body: unknown) => {
                bodies.push(body);
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureRoute = async (sessionId) => ({
            client,
            route,
            routeKey: `${sessionId}\0/tmp`,
            generation: 0,
        });
        const facadeBody = { name: "eidnara_note", arguments: { action: "read" } };
        const normalBody = { method: "session.status" };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "eidnara_note",
                body: facadeBody,
            }),
        ).resolves.toEqual({ ok: true });
        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: normalBody,
            }),
        ).resolves.toEqual({ ok: true });
        expect(bodies).toEqual([facadeBody, normalBody]);
    });

    test("rejects malformed eidnara_note facade bodies before route resolution", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let ensured = 0;
        transport.ensureRoute = async () => {
            ensured += 1;
            throw new Error("must not be reached");
        };
        const invalidBodies = [
            { method: "eidnara_note", name: "eidnara_note", arguments: {} },
            { name: "other", arguments: {} },
            { name: "eidnara_note" },
            { name: "eidnara_note", arguments: [] },
            { name: "eidnara_note", arguments: {}, extra: true },
        ];

        for (const body of invalidBodies) {
            expect(isModuleCallBodyValid("eidnara_note", body)).toBe(false);
            await expect(
                transport.call({
                    sessionId: "s",
                    projectRoot: "/tmp",
                    method: "eidnara_note",
                    body,
                }),
            ).rejects.toBeInstanceOf(TypeError);
        }
        expect(ensured).toBe(0);
    });

    test("a body naming a different method is rejected before any deadline is chosen", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let ensured = 0;
        transport.ensureRoute = async () => {
            ensured += 1;
            throw new Error("must not be reached");
        };
        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.wrapup",
                body: { method: "transform" },
            }),
        ).rejects.toBeInstanceOf(TypeError);
        await expect(
            transport.call({ sessionId: "s", projectRoot: "/tmp", method: "transform", body: "x" }),
        ).rejects.toBeInstanceOf(TypeError);
        expect(ensured).toBe(0);
    });
});

describe("connection backoff is not a connection failure", () => {
    test("one expired connection-file snapshot deadline leaves the next dial unthrottled, two in a row back off", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const expired = Object.assign(new Error("connection file snapshot deadline expired"), {
            name: "ConnectionFileError",
            code: "deadline_expired",
        });
        transport.clientOptions = () => {
            throw expired;
        };
        await expect(transport.ensureConnected(Deadline.start(1_000))).rejects.toBe(expired);
        expect(transport.nextProbeMs).toBe(0);
        await expect(transport.ensureConnected(Deadline.start(1_000))).rejects.toBe(expired);
        expect(transport.nextProbeMs).toBeGreaterThan(performance.now());
        transport.nextProbeMs = 0;

        const refused = Object.assign(new Error("refused"), { code: "ECONNREFUSED" });
        transport.clientOptions = () => {
            throw refused;
        };
        await expect(transport.ensureConnected(Deadline.start(1_000))).rejects.toBe(refused);
        expect(transport.nextProbeMs).toBeGreaterThan(performance.now());
    });

    test("an active backoff propagates without a generation change", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        transport.nextProbeMs = performance.now() + 60_000;
        const before = transport.connectionGeneration;
        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).rejects.toMatchObject({ code: "EIDNARA_HOST_CONNECTION_BACKOFF" });
        expect(transport.connectionGeneration).toBe(before);
    });
});

describe("generation-sensitive not-sent outcomes", () => {
    function fakeRoute(transport: TransportInternals, request: () => Promise<unknown>) {
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const client = { request } as unknown as HostClient;
        transport.client = client;
        transport.ensureRoute = async () => ({
            client,
            route,
            routeKey: "s\0/tmp",
            generation: 0,
        });
        return { client, route };
    }

    test("a pre-send refusal without route or connection turnover propagates", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const refusal = new HostCallError("not_sent", "admission refused", "memory_cap");
        fakeRoute(transport, () => Promise.reject(refusal));

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).rejects.toBe(refusal);
    });

    test("an over-limit body refusal propagates without route or connection turnover", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const refusal = new HostCallError(
            "not_sent",
            "frame body length 67108865 exceeds max 67108864",
            "frame_body_too_large",
        );
        fakeRoute(transport, () => Promise.reject(refusal));
        let invalidations = 0;
        transport.invalidateConnection = async () => {
            invalidations += 1;
        };
        const before = transport.connectionGeneration;

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).rejects.toBe(refusal);
        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            }),
        ).rejects.toBe(refusal);
        expect(invalidations).toBe(0);
        expect(transport.connectionGeneration).toBe(before);
    });

    test("a stale route handle reports a generation change", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let route: RouteHandle | undefined;
        fakeRoute(transport, () => Promise.reject(new StaleRouteHandleError(route as RouteHandle)));
        route = { channel: 7, epoch: 1 } as unknown as RouteHandle;

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).resolves.toMatchObject({ transport_status: "connection_generation_changed" });
    });

    test("a request the facade refuses on a closed client reports a generation change", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        fakeRoute(transport, () =>
            Promise.reject(new HostClientError("client closed", "client_closed")),
        );
        const before = transport.connectionGeneration;

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).resolves.toEqual({
            transport_status: "connection_generation_changed",
            previous_generation: before,
            current_generation: before + 1,
        });
    });

    test("a failure before the route of a connection another holder retired keeps its replacement open", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const retired = { isClosed: true } as unknown as HostClient;
        const replacement = { isClosed: false } as unknown as HostClient;
        transport.client = retired;
        const before = transport.connectionGeneration;
        transport.ensureRoute = async () => {
            // While this call waits for its route, a generation read retires the closed client and another call dials its replacement.
            expect((transport as unknown as HostModuleTransport).generation).toBe(before + 1);
            transport.client = replacement;
            throw Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
        };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).resolves.toEqual({
            transport_status: "connection_generation_changed",
            previous_generation: before,
            current_generation: before + 1,
        });
        expect(transport.client).toBe(replacement);
    });

    test("a connection that fails while its route opens is retired after the attempt retired an earlier one", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const rotated = {} as unknown as HostClient;
        const dialed = {
            routeOpen: () =>
                Promise.reject(Object.assign(new Error("socket hang up"), { code: "ECONNRESET" })),
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = rotated;
        const before = transport.connectionGeneration;
        transport.ensureConnected = async () => {
            // The attempt finds the cached client's daemon replaced, retires it, and dials.
            if (transport.client === rotated) {
                void transport.invalidateConnection(rotated);
                transport.client = dialed;
            }
            if (transport.client !== dialed) throw new Error("no daemon to dial");
            return { client: dialed };
        };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).resolves.toEqual({
            transport_status: "connection_generation_changed",
            previous_generation: before,
            current_generation: before + 2,
        });
        expect(transport.client).toBeNull();
    });

    test("a route opening that fails on a client another holder retired keeps the replacement open", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const replacement = {} as unknown as HostClient;
        const retired = {
            routeOpen: async () => {
                // While the route opens, another holder retires this client and a second call dials its replacement.
                void transport.invalidateConnection(retired);
                transport.client = replacement;
                throw Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = retired;
        const before = transport.connectionGeneration;
        transport.ensureConnected = async () => ({ client: retired });

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).resolves.toEqual({
            transport_status: "connection_generation_changed",
            previous_generation: before,
            current_generation: before + 1,
        });
        expect(transport.client).toBe(replacement);
    });

    test("a route the host closes while it opens is opened again on the same connection", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        let opens = 0;
        const client = {
            routeOpen: async () => {
                opens += 1;
                if (opens === 1) {
                    throw new HostCallError("terminal", "route closed by the host", "route_gone");
                }
                return route;
            },
            closeRoute: async () => {},
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        transport.client = client;
        const before = transport.connectionGeneration;
        transport.ensureConnected = async () => ({ client });

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).resolves.toEqual({ ok: true });
        expect(opens).toBe(2);
        expect(transport.client).toBe(client);
        expect(transport.connectionGeneration).toBe(before);
    });

    test("a request the facade refuses on a closed client is sent once on the next connection", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const closed = {
            request: () => Promise.reject(new HostClientError("client closed", "client_closed")),
        } as unknown as HostClient;
        let sent = 0;
        const live = {
            request: async () => {
                sent += 1;
                return { ok: true };
            },
        } as unknown as HostClient;
        const clients = [closed, live];
        transport.ensureRoute = async () => {
            const client = clients.shift() ?? live;
            transport.client = client;
            return {
                client,
                route,
                routeKey: "s\0/tmp",
                generation: transport.connectionGeneration,
            };
        };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            }),
        ).resolves.toEqual({ ok: true });
        expect(sent).toBe(1);
    });

    test("an answer that arrives after the transport retired its connection is an unknown outcome", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        fakeRoute(transport, async () => {
            // Another caller retires the connection while the daemon is answering.
            await transport.invalidateConnection();
            return { ok: true };
        });

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            }),
        ).rejects.toMatchObject({ kind: "outcome_unknown", code: "connection_changed" });
    });

    test("a body built under an older generation is not sent once the route settles on a newer one", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let sent = 0;
        fakeRoute(transport, async () => {
            sent += 1;
            return { ok: true };
        });
        // The route settles on generation 0 (the fake's), so a body built under 3 was overtaken in the lane.
        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
                expectedGeneration: 3,
            }),
        ).resolves.toEqual({
            transport_status: "connection_generation_changed",
            previous_generation: 3,
            current_generation: 0,
        });
        expect(sent).toBe(0);

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
                expectedGeneration: 0,
            }),
        ).resolves.toEqual({ ok: true });
        expect(sent).toBe(1);
    });
});

describe("managed startup envelope harness closures", () => {
    const parents: readonly string[] = hostRelease.packages.parents;
    const resolveWithin = (root: string) => (path: string) => path.replace(/^\/proc\/self/, root);

    test("the closure harness names are exactly the lock's harnesses", () => {
        expect([...__moduleTransportTest.CLOSURE_HARNESSES].sort()).toEqual(
            Object.keys(productionInputs.harnesses).sort(),
        );
    });

    test("every parent package the contract names maps to at most one harness", () => {
        expect(harnessForParentPackage("@eidnara/opencode")).toBe("opencode");
        expect(harnessForParentPackage("@eidnara/pi")).toBe("pi");
        expect(harnessForParentPackage("@eidnara/cli")).toBeNull();
        for (const parent of parents) expect(() => harnessForParentPackage(parent)).not.toThrow();
    });

    test("a package outside packages.parents cannot build an envelope", () => {
        expect(() => buildManagedStartupEnvelope("@other/plugin", {})).toThrow(/parent package/);
    });

    test("@eidnara/opencode carries the OpenCode closure when its executable anchors resolve", () => {
        const closure = __moduleTransportTest.lockedHarnessClosure("opencode");
        const anchor = closure.anchors.runtime;
        if (!anchor) throw new Error("opencode closure names no runtime anchor");
        const envelope = buildManagedStartupEnvelope(
            "@eidnara/opencode",
            { OPENAI_API_KEY: "secret", PATH: "/poisoned" },
            `/proc/self/${anchor.source_path}`,
            undefined,
            resolveWithin("/opt/opencode"),
        );
        expect(envelope).toEqual({
            schema: 2,
            opencode: {
                manifest_sha256: productionInputs.harnesses.opencode.closure.sha256,
                source_roots: { runtime: "/opt/opencode" },
            },
            credentials: { OPENAI_API_KEY: "secret" },
        });
    });

    test("a parent without a harness, or an anchor that does not resolve, yields a bare envelope rather than a guess", () => {
        for (const [parent, executable] of [
            ["@eidnara/cli", "/opt/anything/bin/eidnara"],
            ["@eidnara/opencode", "/somewhere/else/binary"],
        ] as const) {
            const envelope = buildManagedStartupEnvelope(
                parent,
                {},
                executable,
                undefined,
                (path) => path,
            );
            expect(envelope, parent).toEqual({ schema: 2 });
        }
    });

    test("a route version derives from the process-captured selector for every credential snapshot", () => {
        const saved = {
            HOME: process.env.HOME,
            AWS_PROFILE: process.env.AWS_PROFILE,
            AWS_REGION: process.env.AWS_REGION,
        };
        process.env.HOME = "/home/u";
        process.env.AWS_PROFILE = "corp";
        process.env.AWS_REGION = "us-east-1";
        _resetProcessAwsSourceForTesting();
        try {
            expect(processAwsSource().mode).toBe("profile");
            // A credential snapshot carries provider rows only, so a selector read from it would fall back to environment mode.
            const snapshot = {
                AWS_ACCESS_KEY_ID: "AKIA",
                AWS_SECRET_ACCESS_KEY: "s",
                AWS_REGION: "us-east-1",
            };
            expect(managedCredentialSourceVersion(snapshot)).toBe(
                sourceClaimVersion("opencode", snapshot, processAwsSource()),
            );
            expect(managedCredentialSourceVersion(snapshot)).toBe(
                managedCredentialSourceVersion({ ...process.env, ...snapshot }),
            );
        } finally {
            for (const [name, value] of Object.entries(saved)) {
                if (value === undefined) delete process.env[name];
                else process.env[name] = value;
            }
            _resetProcessAwsSourceForTesting();
        }
    });

    test("an inadmissible selector refuses the envelope as harness_unavailable", () => {
        for (const env of [
            { HOME: "/home/u", AWS_PROFILE: "", AWS_REGION: "us-east-1" },
            { HOME: "/home/u", AWS_PROFILE: "corp" },
            { HOME: "relative", AWS_PROFILE: "corp", AWS_REGION: "us-east-1" },
        ]) {
            let thrown: unknown;
            try {
                buildManagedStartupEnvelope(
                    "@eidnara/cli",
                    env,
                    "/bin/x",
                    undefined,
                    (path) => path,
                );
            } catch (error) {
                thrown = error;
            }
            expect((thrown as { code?: string }).code, JSON.stringify(env)).toBe(
                "harness_unavailable",
            );
        }
    });

    test("a managed route reports an inadmissible selector through the demand start's onRefusal", async () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-selector-refusal-"));
        const saved = {
            HOME: process.env.HOME,
            AWS_PROFILE: process.env.AWS_PROFILE,
            AWS_REGION: process.env.AWS_REGION,
            XDG_DATA_HOME: process.env.XDG_DATA_HOME,
        };
        process.env.HOME = dir;
        process.env.AWS_PROFILE = "corp";
        delete process.env.AWS_REGION;
        process.env.XDG_DATA_HOME = join(dir, "data");
        _resetProcessAwsSourceForTesting();
        const reasons: string[] = [];
        try {
            const transport = internals(
                new HostModuleTransport({
                    demandStart: createLazyManagedDemandStart({
                        declaringModuleUrl: pathToFileURL(join(dir, "dist", "index.js")).href,
                        parentPackageName: "@eidnara/opencode",
                        onRefusal: (reason) => reasons.push(reason),
                    }),
                }),
            );
            await expect(
                transport.ensureRoute("session", dir, Deadline.start(1_000)),
            ).rejects.toMatchObject({ code: "harness_unavailable" });
            expect(reasons).toEqual(["harness_unavailable"]);
        } finally {
            for (const [name, value] of Object.entries(saved)) {
                if (value === undefined) delete process.env[name];
                else process.env[name] = value;
            }
            _resetProcessAwsSourceForTesting();
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a profile-mode owner sends its selector and no static AWS row, and only kept values meet the cap", () => {
        const env = {
            HOME: "/home/u",
            AWS_PROFILE: "corp",
            AWS_REGION: "us-east-1",
            AWS_ACCESS_KEY_ID: "AKIA",
            AWS_SECRET_ACCESS_KEY: "s",
            AWS_SESSION_TOKEN: "t".repeat(MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES + 1),
            OPENAI_API_KEY: "secret",
        };
        expect(
            buildManagedStartupEnvelope("@eidnara/cli", env, "/bin/x", undefined, (path) => path),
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
            buildManagedStartupEnvelope(
                "@eidnara/cli",
                { ...env, AWS_PROFILE: undefined },
                "/bin/x",
                undefined,
                (path) => path,
            ),
        ).toThrow(/size cap/);
    });

    test("the lock's anchors name the manifest's executable, interpreter, or entrypoint node", () => {
        for (const [harness, spec] of Object.entries(productionInputs.harnesses)) {
            const manifest = JSON.parse(
                readFileSync(join(REPO_ROOT, spec.closure.manifest_path), "utf8"),
            ) as {
                executable: string | null;
                interpreter: string | null;
                entrypoint: string | null;
                source_roots: string[];
                nodes: Array<{ path: string; source_root: string; source_path: string }>;
            };
            const closure = __moduleTransportTest.lockedHarnessClosure(
                harness as "opencode" | "pi",
            );
            expect(Object.keys(closure.anchors).sort()).toEqual([...manifest.source_roots].sort());
            for (const [root, anchor] of Object.entries(closure.anchors)) {
                const expectedPath = manifest[anchor.from];
                const node = manifest.nodes.find(
                    (candidate) =>
                        candidate.path === expectedPath && candidate.source_root === root,
                );
                expect(node?.source_path, `${harness}/${root}`).toBe(anchor.source_path);
            }
        }
    });
});

describe("HostModuleTransport prepareSession", () => {
    test("retirement holds one route slot and releases it after acknowledgement", async () => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const transport = internals(instance);
        const retired = Promise.withResolvers<boolean>();
        let opened = 0;
        transport.client = {
            routeOpen: async () => new RouteHandle(++opened, 1),
            closeRoute: async () => {},
            closeRouteUntilGone: () => ({ sent: Promise.resolve(), settled: retired.promise }),
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        for (let index = 0; index < 1024; index += 1) {
            await instance.prepareSession(`owned-${index}`, "/project");
        }
        instance.closeSession("owned-0");
        await expect(instance.prepareSession("successor", "/project")).rejects.toMatchObject({
            code: "EBUSY",
        });
        expect(opened).toBe(1024);
        await expect(
            instance.call({
                sessionId: "owned-1",
                projectRoot: "/project",
                method: "session.status",
                body: { method: "session.status" },
            }),
        ).resolves.toEqual({ ok: true });
        expect(opened).toBe(1024);
        retired.resolve(true);
        await Bun.sleep(0);
        await expect(instance.prepareSession("successor", "/project")).resolves.toBeUndefined();
        expect(opened).toBe(1025);
    });

    test.each([
        1, 64, 65, 1024,
    ])("a verified replacement releases %s unconfirmed route closes", async (count) => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const state = internals(instance);
        const daemonA = Uint8Array.from([1, 2, 3]);
        const daemonB = Uint8Array.from([4, 5, 6]);
        let current = daemonA;
        let proven: RouteHandle | undefined;
        const probes: RouteHandle[] = [];
        let openings = 0;
        let sends = 0;
        const closed = new Set<RouteHandle>();
        const owners = new Map<RouteHandle, Uint8Array>();
        const client = {
            get authenticated() {
                return { daemonId: current };
            },
            authenticatedRouteDaemon: (route: RouteHandle) => owners.get(route),
            hasAcknowledgedRouteRetirement: () => false,
            routeRetired: async (handle: RouteHandle) => {
                probes.push(handle);
                return handle === proven;
            },
            isRouteLive: (route: RouteHandle) => !closed.has(route),
            routeOpen: async () => {
                const route = new RouteHandle(++openings, 1);
                owners.set(route, current);
                return route;
            },
            closeRoute: async () => {},
            closeRouteUntilGone: (route: RouteHandle) => {
                if (closed.has(route)) throw new StaleRouteHandleError(route);
                return { sent: Promise.resolve(), settled: Promise.resolve(false) };
            },
            request: async () => {
                sends += 1;
                return { ok: true };
            },
        } as unknown as HostClient;
        state.client = client;
        state.ensureConnected = async () => ({ client });
        for (let index = 0; index < count; index += 1) {
            const id = `session-${index}`;
            await instance.prepareSession(id, "/project-a");
        }
        if (count === 1) for (const route of owners.keys()) closed.add(route);
        for (let index = 0; index < count; index += 1) instance.closeSession(`session-${index}`);
        const call = (sessionId: string) =>
            instance.call({
                sessionId,
                projectRoot: "/project-b",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            });
        const session = "session-0";
        await expect(call(session)).rejects.toMatchObject({ code: "route_open_withdrawn" });
        expect(openings).toBe(count);
        expect(sends).toBe(0);
        instance.disconnect();
        state.client = client;
        await expect(call(session)).rejects.toMatchObject({ code: "route_open_withdrawn" });
        expect(openings).toBe(count);
        expect(sends).toBe(0);
        if (count >= 64) {
            if (count === 1024) {
                probes.length = 0;
                await expect(call("unrelated")).rejects.toMatchObject({ code: "EBUSY" });
                expect(probes.map((route) => route.channel)).toEqual([1, 2, 3, 4]);
                expect(openings).toBe(count);
                expect(sends).toBe(0);
                proven = [...owners.keys()][4];
                probes.length = 0;
            }
            await expect(call("unrelated")).resolves.toEqual({ ok: true });
        }
        if (count === 1024) expect(probes).toEqual([proven]);
        if (count === 65) {
            proven = [...owners.keys()][count - 1];
            await expect(call(`session-${count - 1}`)).resolves.toEqual({ ok: true });
        }
        instance.disconnect();
        current = daemonB;
        state.client = client;
        await expect(call(session)).resolves.toEqual({ ok: true });
        const successors = count === 1 ? 1 : count === 65 ? 3 : 2;
        expect(openings).toBe(count + successors);
        expect(sends).toBe(successors);
    });

    test("a pending preparation fences another root through the exact retirement acknowledgement", async () => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const state = internals(instance);
        const bind = Promise.withResolvers<RouteHandle>();
        const retired = Promise.withResolvers<boolean>();
        const closing = Promise.withResolvers<void>();
        const a = new RouteHandle(9, 1);
        const b = new RouteHandle(10, 1);
        const opened: string[] = [];
        const sent: RouteHandle[] = [];
        state.client = {
            routeOpen: async (_target: unknown, id: { project_root: string }) => {
                opened.push(id.project_root);
                return id.project_root === "/project-a" ? bind.promise : b;
            },
            closeRoute: async () => {},
            closeRouteUntilGone: (handle: RouteHandle) => {
                expect(handle).toBe(a);
                closing.resolve();
                return { sent: Promise.resolve(), settled: retired.promise };
            },
            request: async (handle: RouteHandle) => {
                sent.push(handle);
                return { ok: true };
            },
        } as unknown as HostClient;
        const abort = new AbortController();
        const old = instance
            .prepareSession("s", "/project-a", abort.signal)
            .catch((error: unknown) => error);
        await Bun.sleep(0);
        abort.abort();
        expect(await old).toBe(abort.signal.reason);
        const call = (timeoutMs: number) =>
            instance.call({
                sessionId: "s",
                projectRoot: "/project-b",
                method: "session.status",
                body: { method: "session.status" },
                timeoutMs,
            });
        await expect(call(60)).rejects.toBeInstanceOf(WaiterDetachedError);
        expect(opened).toEqual(["/project-a"]);
        bind.resolve(a);
        await closing.promise;
        await expect(call(60)).rejects.toBeInstanceOf(WaiterDetachedError);
        expect(opened).toEqual(["/project-a"]);
        expect(sent).toEqual([]);
        retired.resolve(true);
        await expect(call(1000)).resolves.toEqual({ ok: true });
        expect(opened).toEqual(["/project-a", "/project-b"]);
        expect(sent).toEqual([b]);
    });

    test("withdrawal closes only a settled preparation that has not been used", async () => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const state = internals(instance);
        let opened = 0;
        const finished = Promise.withResolvers<void>();
        const closed: RouteHandle[] = [];
        const a = new RouteHandle(9, 1);
        const b = new RouteHandle(10, 1);
        state.client = {
            routeOpen: async () => (++opened === 1 ? a : b),
            closeRoute: async () => {},
            closeRouteUntilGone: (handle: RouteHandle) => {
                closed.push(handle);
                return { sent: Promise.resolve(), settled: finished.promise };
            },
            request: async (handle: RouteHandle) => ({ channel: handle.channel }),
        } as unknown as HostClient;
        const abortA = new AbortController();
        await instance.prepareSession("s", "/project-a", abortA.signal);
        abortA.abort();
        expect(closed).toEqual([a]);
        const abortB = new AbortController();
        const preparing = instance.prepareSession("s", "/project-b", abortB.signal);
        await Bun.sleep(0);
        expect(opened).toBe(1);
        finished.resolve();
        await preparing;
        const call = () =>
            state.call({
                sessionId: "s",
                projectRoot: "/project-b",
                method: "session.status",
                body: { method: "session.status" },
            });
        expect(await call()).toEqual({ channel: b.channel });
        abortB.abort();
        expect(await call()).toEqual({ channel: b.channel });
        expect(closed).toEqual([a]);
        expect(opened).toBe(2);
    });

    test("opens the session's route so the session's first call sends on it without a second open", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = { channel: 5, epoch: 1 } as unknown as RouteHandle;
        let opens = 0;
        const sent: unknown[] = [];
        const client = {
            routeOpen: async () => {
                opens += 1;
                return route;
            },
            closeRoute: async () => {},
            request: async (handle: RouteHandle, body: unknown) => {
                sent.push({ handle, body });
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        await (transport as unknown as HostModuleTransport).prepareSession("s", "/tmp");
        expect(opens).toBe(1);
        expect(sent).toEqual([]);
        expect(transport.routes.size).toBe(1);

        await transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        expect(opens).toBe(1);
        expect(sent).toEqual([{ handle: route, body: { method: "session.status" } }]);
    });

    test("a refused route open is tried once, and the session's first call opens the route with its own retries", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        let opens = 0;
        const sent: string[] = [];
        const client = {
            routeOpen: async () => {
                opens += 1;
                if (opens <= 2) {
                    throw new HostCallError("terminal", "module is reloading", "module_reloading");
                }
                return route;
            },
            closeRoute: async () => {},
            request: async (_handle: RouteHandle, body: { method: string }) => {
                sent.push(body.method);
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        await expect(
            (transport as unknown as HostModuleTransport).prepareSession("s", "/tmp"),
        ).rejects.toThrow("module is reloading");
        expect(opens).toBe(1);
        expect(transport.routes.size).toBe(0);

        await transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        expect(opens).toBe(3);
        expect(sent).toEqual(["session.status"]);
    });

    test("an abort of the preparation's signal while it waits for the lane ends it with no route open", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let answer: () => void = () => {};
        const answered = new Promise<void>((resolve) => {
            answer = resolve;
        });
        let opens = 0;
        const route = { channel: 8, epoch: 1 } as unknown as RouteHandle;
        const client = {
            routeOpen: async () => {
                opens += 1;
                return route;
            },
            closeRoute: async () => {},
            request: async () => {
                await answered;
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });
        const ahead = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        await Bun.sleep(0);
        const abort = new AbortController();
        const preparation = (transport as unknown as HostModuleTransport).prepareSession(
            "s",
            "/tmp",
            abort.signal,
        );
        abort.abort(new Error("session released"));
        await expect(preparation).rejects.toThrow("session released");
        answer();
        await ahead;
        expect(opens).toBe(1);
    });

    test("a close while the preparation connects fences the session and keeps the shared connection", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let opens = 0;
        const client = {
            routeOpen: async () => {
                opens += 1;
                return { channel: 9, epoch: 1 } as unknown as RouteHandle;
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = client;
        const connected = Promise.withResolvers<void>();
        transport.ensureConnected = async () => {
            await connected.promise;
            return { client };
        };
        let invalidations = 0;
        transport.invalidateConnection = async () => {
            invalidations += 1;
        };

        const preparation = transport.prepareSession("s", "/tmp");
        await Bun.sleep(0);
        transport.closeSession("s");
        connected.resolve();
        await expect(preparation).rejects.toMatchObject({ code: "session_closed" });
        expect(invalidations).toBe(0);
        expect(opens).toBe(0);
        expect(transport.routes.size).toBe(0);
    });

    test("a close while the preparation opens the route leaves no route cached", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const closed: RouteHandle[] = [];
        const client = {
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    finishOpen = resolve;
                }),
            closeRoute: async (handle: RouteHandle) => {
                closed.push(handle);
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const preparation = (transport as unknown as HostModuleTransport).prepareSession(
            "s",
            "/tmp",
        );
        await Bun.sleep(0);
        transport.closeSession("s");
        const route = { channel: 6, epoch: 1 } as unknown as RouteHandle;
        finishOpen?.(route);

        await expect(preparation).rejects.toMatchObject({ code: "session_closed" });
        expect(transport.routes.size).toBe(0);
        expect(closed).toEqual([route]);
    });

    test("closing immediately after preparation takes the lane skips dialing", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const client = {} as HostClient;
        transport.client = client;
        let dials = 0;
        let invalidations = 0;
        transport.ensureConnected = async () => {
            dials += 1;
            return { client };
        };
        transport.invalidateConnection = async () => {
            invalidations += 1;
        };

        const preparing = transport.prepareSession("s", "/tmp");
        transport.closeSession("s");
        await expect(preparing).rejects.toMatchObject({ code: "session_closed" });
        expect(dials).toBe(0);
        expect(invalidations).toBe(0);
    });

    test("closing a call still waiting to connect leaves the shared client open", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const bothConnecting = Promise.withResolvers<void>();
        const connected = Promise.withResolvers<{ client: HostClient }>();
        const opened: string[] = [];
        const client = {
            routeOpen: async (_target: unknown, identity: { session: string }) => {
                opened.push(identity.session);
                return new RouteHandle(9, 1);
            },
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        transport.connectionPromise = connected.promise;
        const ensureConnected = transport.ensureConnected.bind(transport);
        let entrants = 0;
        transport.ensureConnected = (deadline, signal) => {
            const waiting = ensureConnected(deadline, signal);
            if (++entrants === 2) bothConnecting.resolve();
            return waiting;
        };
        const call = (sessionId: string) =>
            transport.call({
                sessionId,
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        const a = call("s");
        const b = call("other");
        await bothConnecting.promise;
        transport.closeSession("s");
        expect(transport.connectionPromise).toBe(connected.promise);
        expect(transport.connectionGeneration).toBe(0);
        transport.client = client;
        connected.resolve({ client });
        await expect(a).rejects.toMatchObject({ code: "session_closed" });
        await expect(b).resolves.toEqual({ ok: true });
        expect(opened).toEqual(["other"]);
    });

    test.each([
        "deadline",
        "route gone",
        "terminal diagnostic",
        "pending capacity",
    ] as const)("a preparation's %s leaves its peer live", async (end) => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE, "context", 80);
        const transport = internals(instance);
        const bind = Promise.withResolvers<RouteHandle>();
        const started = Promise.withResolvers<void>();
        const peerStarted = Promise.withResolvers<void>();
        const peer = Promise.withResolvers<{ ok: true }>();
        const late = new RouteHandle(8, 1);
        const closed: RouteHandle[] = [];
        const client = {
            routeOpen: (_target: unknown, identity: { session: string }) => {
                if (identity.session === "s") {
                    started.resolve();
                    return bind.promise;
                }
                return Promise.resolve(new RouteHandle(9, 1));
            },
            request: () => {
                peerStarted.resolve();
                return peer.promise;
            },
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
            },
        } as unknown as HostClient;
        transport.client = client;
        const other = transport.call({
            sessionId: "other",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
            timeoutMs: 1000,
        });
        await peerStarted.promise;
        const setup = transport.prepareSession("s", "/tmp").catch((error: unknown) => error);
        await started.promise;
        const codes = {
            deadline: "ETIMEDOUT",
            "route gone": "route_gone",
            "terminal diagnostic": "bind_rejected",
            "pending capacity": "pending_capacity",
        };
        if (end !== "deadline")
            bind.reject(
                new HostCallError(
                    end === "pending capacity" ? "not_sent" : "terminal",
                    "connection closed",
                    codes[end],
                ),
            );
        expect(await setup).toMatchObject({ code: codes[end] });
        if (end === "deadline") {
            bind.resolve(late);
            await Bun.sleep(0);
        }
        peer.resolve({ ok: true });
        await expect(other).resolves.toEqual({ ok: true });
        expect(closed).toEqual(end === "deadline" ? [late] : []);
        expect(transport.connectionGeneration).toBe(0);
        expect(instance.hasSessionRoute("s")).toBe(false);
    });

    test("a route selected before connection retirement cannot dispatch on the old client", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        let sent = 0;
        const client = {
            routeOpen: async () => new RouteHandle(9, 1),
            request: async () => {
                sent += 1;
            },
        } as unknown as HostClient;
        transport.client = client;
        const ensure = transport.ensureRoute.bind(transport);
        transport.ensureRoute = async (...args) => {
            const route = await ensure(...args);
            void transport.invalidateConnection(client);
            return route;
        };
        const result = await transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
            generationSensitive: true,
        });
        expect(result).toEqual({
            transport_status: "connection_generation_changed",
            previous_generation: 0,
            current_generation: 1,
        });
        expect(sent).toBe(0);
    });

    test("a socket-shaped abort from a pre-send waiter keeps the connection live", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const bind = Promise.withResolvers<RouteHandle>();
        const entered = Promise.withResolvers<void>();
        let sent = 0;
        const client = {
            routeOpen: () => {
                entered.resolve();
                return bind.promise;
            },
            request: async () => {
                sent += 1;
            },
        } as unknown as HostClient;
        transport.client = client;
        const abort = new AbortController();
        const pending = transport
            .call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                signal: abort.signal,
            })
            .catch((error: unknown) => error);
        await entered.promise;
        const reason = Object.assign(new Error("caller deadline"), { code: "ETIMEDOUT" });
        abort.abort(reason);
        expect(await pending).toBe(reason);
        bind.resolve(new RouteHandle(9, 1));
        expect(sent).toBe(0);
        expect(transport.connectionGeneration).toBe(0);
    });

    test.each([
        "stale_route_handle",
        "route_closed",
        "route_gone",
    ])("a terminal handler reply %s preserves the route without replay", async (code) => {
        const state = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = new RouteHandle(9, 1);
        const terminal = new HostCallError("terminal", "handler refused", code);
        const sent: RouteHandle[] = [];
        let opened = 0;
        state.client = {
            routeOpen: async () => {
                opened += 1;
                return route;
            },
            request: async (handle: RouteHandle) => {
                sent.push(handle);
                if (sent.length === 1) throw terminal;
                return { ok: true };
            },
        } as unknown as HostClient;
        const call = () =>
            state.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        await expect(call().catch((error: unknown) => error)).resolves.toBe(terminal);
        expect(sent).toEqual([route]);
        await expect(call()).resolves.toEqual({ ok: true });
        expect(sent).toEqual([route, route]);
        expect(opened).toBe(1);
        expect(state.connectionGeneration).toBe(0);
    });

    test.each([
        "request",
        "generation sensitive",
        "preparation",
        "backoff",
        "forgotten",
    ] as const)("a longer-lived %s joiner shares the physical bind after owner detachment", async (purpose) => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const transport = internals(instance);
        const bind = Promise.withResolvers<RouteHandle>();
        const entered = Promise.withResolvers<void>();
        const retired = Promise.withResolvers<void>();
        const first = new RouteHandle(9, 1);
        const fresh = new RouteHandle(10, 1);
        const sent: RouteHandle[] = [];
        const closed: RouteHandle[] = [];
        let opens = 0;
        transport.client = {
            routeOpen: () => {
                if (++opens > 1) return Promise.resolve(fresh);
                entered.resolve();
                return bind.promise;
            },
            request: async (route: RouteHandle) => {
                sent.push(route);
                return { ok: true };
            },
            closeRoute: async () => {},
            closeRouteUntilGone: (route: RouteHandle) => {
                closed.push(route);
                return { sent: Promise.resolve(), settled: retired.promise };
            },
        } as unknown as HostClient;
        const call = (timeoutMs: number, generationSensitive = false) =>
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                timeoutMs,
                generationSensitive,
            });
        const owner = call(80).catch((error: unknown) => error);
        await entered.promise;
        expect(await owner).toBeInstanceOf(WaiterDetachedError);
        const pending =
            purpose === "preparation"
                ? transport.prepareSession("s", "/tmp")
                : call(2_000, purpose !== "request");
        const observed = pending.catch((error: unknown) => error);
        await Bun.sleep(0);
        expect(opens).toBe(1);
        if (purpose === "forgotten") instance.forgetRoute("s", "/tmp");
        if (purpose === "backoff")
            bind.reject(new HostCallError("terminal", "reloading", "module_reloading"));
        else bind.resolve(first);
        if (purpose === "forgotten") {
            await Bun.sleep(0);
            expect(closed).toEqual([first]);
            expect(opens).toBe(1);
            expect(sent).toEqual([]);
            retired.resolve();
            expect(await observed).toMatchObject({ code: "route_open_withdrawn" });
        } else if (purpose === "preparation") {
            expect(await observed).toBeUndefined();
            expect(sent).toEqual([]);
            await expect(call(1_000)).resolves.toEqual({ ok: true });
            expect(sent).toEqual([first]);
        } else {
            expect(await observed).toEqual({ ok: true });
            expect(sent).toEqual([purpose === "backoff" ? fresh : first]);
        }
        expect(opens).toBe(purpose === "backoff" ? 2 : 1);
        expect(transport.connectionGeneration).toBe(0);
    });

    test("a route-only Goodbye preserves an unknown send while another session completes", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const a = new RouteHandle(8, 1);
        const b = new RouteHandle(9, 1);
        const gone = Promise.withResolvers<never>();
        const peer = Promise.withResolvers<{ ok: true }>();
        const entered = Promise.withResolvers<void>();
        let sent = 0;
        transport.client = {
            routeOpen: async (_target: unknown, identity: { session: string }) =>
                identity.session === "a" ? a : b,
            request: (route: RouteHandle) => {
                if (++sent === 2) entered.resolve();
                return route === a ? gone.promise : peer.promise;
            },
        } as unknown as HostClient;
        const call = (sessionId: string) =>
            transport.call({
                sessionId,
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        const failed = call("a").catch((error: unknown) => error);
        const other = call("b");
        await entered.promise;
        const error = new HostCallError("outcome_unknown", "route gone", "route_gone");
        gone.reject(error);
        expect(await failed).toBe(error);
        expect(transport.routes.has(`a\0${transport.canonicalRoot("/tmp")}`)).toBe(false);
        peer.resolve({ ok: true });
        await expect(other).resolves.toEqual({ ok: true });
        expect(transport.connectionGeneration).toBe(0);
        expect(sent).toBe(2);
    });

    test("forgetting a selected route fences dispatch before a session close", async () => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const transport = internals(instance);
        const route = new RouteHandle(9, 1);
        const closed: RouteHandle[] = [];
        let sent = 0;
        const client = {
            routeOpen: async () => route,
            request: async () => {
                sent += 1;
            },
            closeRoute: async (handle: RouteHandle) => {
                closed.push(handle);
            },
        } as unknown as HostClient;
        transport.client = client;
        const ensure = transport.ensureRoute.bind(transport);
        transport.ensureRoute = async (...args) => {
            const selected = await ensure(...args);
            instance.forgetRoute("s", "/tmp");
            return selected;
        };
        const result = await transport
            .call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            })
            .catch((error: unknown) => error);
        instance.closeSession("s");
        expect(result).toMatchObject({ kind: "not_sent", code: "route_open_withdrawn" });
        expect(sent).toBe(0);
        expect(closed).toEqual([route]);
        expect(transport.connectionGeneration).toBe(0);
    });

    test("a preparation closed at FIFO promotion leaves another session's request live", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const requestA = Promise.withResolvers<{ ok: true }>();
        const requestB = Promise.withResolvers<{ ok: true }>();
        const opened: string[] = [];
        const client = {
            routeOpen: async (_target: unknown, identity: { session: string }) => {
                opened.push(identity.session);
                return new RouteHandle(opened.length, 1);
            },
            closeRoute: async () => {},
            request: (route: RouteHandle) =>
                route.channel === 1 ? requestA.promise : requestB.promise,
        } as unknown as HostClient;
        transport.client = client;
        const call = (sessionId: string) =>
            transport.call({
                sessionId,
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        const a = call("s");
        const b = call("other");
        await Bun.sleep(0);
        expect(opened).toEqual(["s", "other"]);
        expect(transport.routes.delete(`s\0${transport.canonicalRoot("/tmp")}`)).toBe(true);
        const queued = transport.prepareSession("s", "/tmp").catch((error: unknown) => error);
        const dispatch = transport.dispatchNextLaneWaiter.bind(transport);
        let promoted = false;
        transport.dispatchNextLaneWaiter = (id, lane) => {
            dispatch(id, lane);
            if (id === "s" && !promoted) {
                promoted = true;
                transport.closeSession(id);
            }
        };
        requestA.resolve({ ok: true });
        await expect(a).resolves.toEqual({ ok: true });
        await expect(queued).resolves.toMatchObject({ code: "session_closed" });
        requestB.resolve({ ok: true });
        await expect(b).resolves.toEqual({ ok: true });
        expect(promoted).toBe(true);
        expect(opened).toEqual(["s", "other"]);
        expect(transport.connectionGeneration).toBe(0);
    });

    test.each([
        "request",
        "preparation",
        "aborted preparation",
    ] as const)("a failed %s bind retires its client after withdrawal", async (purpose) => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const bound = Promise.withResolvers<RouteHandle>();
        const started = Promise.withResolvers<void>();
        const client = {
            routeOpen: () => {
                started.resolve();
                return bound.promise;
            },
            request: () => {
                throw new Error("unexpected dispatch");
            },
        } as unknown as HostClient;
        const retired: Array<HostClient | null | undefined> = [];
        transport.client = client;
        const invalidate = transport.invalidateConnection.bind(transport);
        transport.invalidateConnection = async (failed) => {
            retired.push(failed);
            await invalidate(failed);
        };
        const abort = new AbortController();
        const opening =
            purpose !== "request"
                ? transport.prepareSession("s", "/tmp", abort.signal)
                : transport.call({
                      sessionId: "s",
                      projectRoot: "/tmp",
                      method: "session.status",
                      body: { method: "session.status" },
                  });
        const a = opening.catch((error: unknown) => error);
        await started.promise;
        const reason = new Error("preparation withdrawn");
        if (purpose === "aborted preparation") abort.abort(reason);
        else transport.closeSession("s");
        bound.reject(new SocketClosedError("bind socket failed"));
        if (purpose === "aborted preparation") expect(await a).toBe(reason);
        else expect(await a).toMatchObject({ code: "session_closed" });
        await Bun.sleep(0);
        expect(retired).toEqual([client]);
    });

    test.each([
        "close",
        "forget",
    ] as const)("%s accounts for a stale route before a duplicate session close", async (operation) => {
        const instance = new HostModuleTransport(UNUSED_CONNECTION_FILE);
        const transport = internals(instance);
        const aRoute = new RouteHandle(9, 1);
        const bRoute = new RouteHandle(10, 1);
        const aReply = Promise.withResolvers<{ ok: true }>();
        const bReply = Promise.withResolvers<{ ok: true }>();
        const bothSent = Promise.withResolvers<void>();
        const closed: RouteHandle[] = [];
        let sent = 0;
        const client = {
            routeOpen: async (_target: unknown, identity: { session: string }) =>
                identity.session === "a" ? aRoute : bRoute,
            request: (route: RouteHandle) => {
                if (++sent === 2) bothSent.resolve();
                return route === aRoute ? aReply.promise : bReply.promise;
            },
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
                throw Object.assign(new Error("stale"), { name: "StaleRouteHandleError" });
            },
        } as unknown as HostClient;
        transport.client = client;
        const call = (sessionId: string) =>
            transport.call({
                sessionId,
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        const a = call("a");
        const b = call("b");
        await bothSent.promise;
        if (operation === "forget") instance.forgetRoute("a", "/tmp");
        else instance.closeSession("a");
        instance.closeSession("a");
        await Bun.sleep(0);
        expect(transport.connectionGeneration).toBe(0);
        expect(closed).toEqual([aRoute]);
        aReply.resolve({ ok: true });
        bReply.resolve({ ok: true });
        await expect(a).resolves.toEqual({ ok: true });
        await expect(b).resolves.toEqual({ ok: true });
        expect(sent).toBe(2);
    });

    test.each([
        "close",
        "forget",
    ] as const)("a bind withdrawn by %s leaves the shared client live", async (operation) => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const bound = Promise.withResolvers<RouteHandle>();
        const late = new RouteHandle(9, 1);
        const closed: RouteHandle[] = [];
        const client = {
            routeOpen: async (_target: unknown, identity: { session: string }) =>
                identity.session === "s" ? bound.promise : new RouteHandle(10, 1),
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
            },
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        transport.client = client;
        const call = (sessionId: string) =>
            transport.call({
                sessionId,
                projectRoot: "/tmp",
                method: "session.status",
                body: { method: "session.status" },
            });
        const a =
            operation === "close"
                ? call("s")
                : transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
        await Bun.sleep(0);
        if (operation === "close") transport.closeSession("s");
        else (transport as unknown as HostModuleTransport).forgetRoute("s", "/tmp");
        bound.resolve(late);
        await expect(a).rejects.toMatchObject({
            code: operation === "close" ? "session_closed" : "route_open_withdrawn",
        });
        await expect(call("other")).resolves.toEqual({ ok: true });
        expect(closed).toEqual([late]);
        expect(transport.connectionGeneration).toBe(0);
    });

    test("aborting during a shared dial leaves the connection available to another session", async () => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const shared = Promise.withResolvers<{ client: HostClient }>();
        transport.connectionPromise = shared.promise;
        const opened: string[] = [];
        const client = {
            routeOpen: async (_target: unknown, identity: { session: string }) => {
                opened.push(identity.session);
                return new RouteHandle(9, 1);
            },
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        const abort = new AbortController();
        const reason = new Error("preparation replaced");
        const preparing = transport.prepareSession("s", "/tmp", abort.signal);
        await Bun.sleep(0);
        abort.abort(reason);
        await expect(preparing.catch((error: unknown) => error)).resolves.toBe(reason);
        const entered = Promise.withResolvers<void>();
        const ensureConnected = transport.ensureConnected.bind(transport);
        transport.ensureConnected = (deadline, signal) => {
            const connecting = ensureConnected(deadline, signal);
            entered.resolve();
            return connecting;
        };
        const request = transport.call({
            sessionId: "other",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        await entered.promise;
        expect(opened).toEqual([]);
        transport.client = client;
        shared.resolve({ client });
        await expect(request).resolves.toEqual({ ok: true });
        expect(opened).toEqual(["other"]);
        expect(transport.connectionGeneration).toBe(0);
    });

    test.each([
        "late success",
        "retryable refusal",
    ] as const)("an aborted preparation leaves its successor a fresh bind after %s", async (outcome) => {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const abandoned = Promise.withResolvers<RouteHandle>();
        const route = new RouteHandle(9, 1);
        const late = new RouteHandle(7, 1);
        const closed: RouteHandle[] = [];
        let opens = 0;
        let requests = 0;
        const client = {
            routeOpen: async () => {
                opens += 1;
                if (opens === 1) return abandoned.promise;
                if (outcome === "retryable refusal" && opens === 2) {
                    throw new HostCallError("terminal", "module reloading", "module_reloading");
                }
                return route;
            },
            closeRoute: async (handle: RouteHandle) => {
                closed.push(handle);
            },
            request: async (handle: RouteHandle) => {
                expect(handle).toBe(route);
                requests += 1;
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        const controller = new AbortController();
        const preparing = transport.prepareSession("s", "/tmp", controller.signal);
        await Bun.sleep(0);
        expect(opens).toBe(1);
        const reason = new Error("preparation replaced");
        controller.abort(reason);
        await expect(preparing.catch((error: unknown) => error)).resolves.toBe(reason);
        const request = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.status",
            body: { method: "session.status" },
        });
        await Bun.sleep(0);
        expect(opens).toBe(1);
        if (outcome === "late success") abandoned.resolve(late);
        else
            abandoned.reject(new HostCallError("terminal", "module reloading", "module_reloading"));
        await expect(request).resolves.toEqual({ ok: true });
        await Bun.sleep(0);
        expect(requests).toBe(1);
        expect(opens).toBe(outcome === "late success" ? 2 : 3);
        expect(closed).toEqual(outcome === "late success" ? [late] : []);
        expect([...transport.routes.values()].map((entry) => entry.route)).toEqual([route]);
    });
});

describe("HostModuleTransport session lane behind a capture call", () => {
    function laneTransport(captureAnswered: Promise<void>) {
        const transport = internals(new HostModuleTransport(UNUSED_CONNECTION_FILE));
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        const sent: string[] = [];
        const client = {
            routeOpen: async () => route,
            closeRoute: async () => {},
            request: async (_handle: RouteHandle, body: { method: string }) => {
                sent.push(body.method);
                if (body.method === "memory.capture.next") await captureAnswered;
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });
        const call = (method: "memory.capture.next" | "transform.boundary", timeoutMs: number) =>
            (transport as unknown as HostModuleTransport).call({
                sessionId: "s",
                projectRoot: "/tmp",
                method,
                body: { method },
                timeoutMs,
            });
        return { call, sent };
    }

    test("a pass queued behind a drain call that publishes is sent once that call answers", async () => {
        let answer: () => void = () => {};
        const captureAnswered = new Promise<void>((resolve) => {
            answer = resolve;
        });
        const { call, sent } = laneTransport(captureAnswered);
        const capture = call("memory.capture.next", 30_000);
        const pass = call("transform.boundary", 1_000);
        await Bun.sleep(150);
        expect(sent).toEqual(["memory.capture.next"]);
        answer();
        await capture;
        await pass;
        expect(sent).toEqual(["memory.capture.next", "transform.boundary"]);
    });

    test("a pass whose discovery read expires behind that call declines while queued and sends nothing", async () => {
        let answer: () => void = () => {};
        const captureAnswered = new Promise<void>((resolve) => {
            answer = resolve;
        });
        const { call, sent } = laneTransport(captureAnswered);
        const capture = call("memory.capture.next", 30_000);
        await expect(call("transform.boundary", 200)).rejects.toThrow(
            "module transport deadline expired while queued",
        );
        expect(sent).toEqual(["memory.capture.next"]);
        answer();
        await capture;
    });
});
