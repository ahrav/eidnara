import { afterEach, beforeEach, describe, expect, jest, mock, spyOn, test } from "bun:test";
import {
    chmodSync,
    cpSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    unlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, posix } from "node:path";
import { pathToFileURL } from "node:url";
import hostRelease from "../../../../../release/host-release.json";
import productionInputs from "../../../../../release/production-inputs.lock.json";
import { FLUSH_STATUS_TIMEOUT_MS } from "../../shared/flush-answer";
import { _resetHarnessForTesting, setHarness } from "../../shared/harness";
import { anyRelease } from "../../shared/harness-closure-fit";
import {
    _resetProcessAwsSourceForTesting,
    Deadline,
    HostCallError,
    HostClient,
    HostClientError,
    type HostClientOptions,
    MODEL_EXECUTION_CREDENTIAL_NAMES,
    MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES,
    type ProviderAddresses,
    processAwsSource,
    type RequestOptions,
    RouteHandle,
    StaleRouteHandleError,
    sameDaemonId,
    sourceClaimVersion,
} from "../../shared/host-client";
import {
    closeProcessHostClients,
    leaseProcessHostClient,
    type ProcessClientLease,
} from "../../shared/host-client/owner";
import { waitUntil } from "../../shared/host-client/test-support/frame-channel-contract";
import * as hostLifecycle from "../../shared/host-lifecycle";
import { WIRE_DIGEST } from "../../shared/host-lifecycle/compatibility";
import { remediationForReason } from "../../shared/host-lifecycle/contract";
import { fetchedPiPath, fetchedPiRoots } from "../../shared/host-lifecycle/paths";
import { HostLifecyclePolicy, WaiterDetachedError } from "../../shared/host-lifecycle/policy";
import { createStartRefusalAnnouncer } from "../../shared/host-lifecycle/start-notice";
import { KernelClient } from "../../shared/kernel-client";
import { FakeKernel } from "../../shared/kernel-client-testing/fake-kernel";
import { createMemoryCaptureCheckpoint, flushMemoryCapture } from "../../shared/memory-capture";
import { runMemoryMarkCommand } from "../../shared/memory-mark-command";
import { createReviewClassifierPump } from "../../shared/memory-review-classifier";
import { NOT_TOLD } from "../../shared/moved-address";
import { type DaemonWay, networkNotice } from "../../shared/network-report";
import { type AddressSource, sourceFor, watchAddresses } from "../../shared/provider-address";
import { CAPTURE_QUEUE } from "../../testing/capture-queue-block";
import { answerOf } from "../../testing/command-answer";
import { ALICE, memoryReadsAs } from "../../testing/named-person";
import { onStoppedClock } from "../../testing/stopped-clock";
import { createEidnaraCommandHandler } from "./command-handler";
import { createKernelTransport } from "./kernel-transport";
import {
    __moduleTransportTest,
    answersLater,
    buildManagedStartupEnvelope,
    configureManagedDemandStart,
    configurePrincipal,
    createHostModuleClient,
    createLazyManagedDemandStart,
    gotNoAnswer,
    HostModuleTransport,
    harnessForParentPackage,
    isModuleCallBodyValid,
    type ManagedDemandResult,
    type ManagedDemandStart,
    managedCredentialSourceVersion,
    withheldRunner,
} from "./module-transport";
import type { ModuleMethod } from "./module-wire";
import { TransformCaptureAdmission } from "./transform-capture";
import { createTransformSessionClient, type TransformPassSource } from "./transform-session-client";

const REPO_ROOT = join(import.meta.dir, "../../../../..");

/** `host.status` of a daemon of this build. */
const ownBuildStatus = async () => ({
    health: "ok" as const,
    metrics: {},
    wireDigest: WIRE_DIGEST,
});
const ownBuild = {
    authenticated: { daemonVer: "test", daemonId: Uint8Array.of(1) },
    hostStatus: ownBuildStatus,
};

type TransportInternals = {
    client: HostClient | null;
    lease: ProcessClientLease | null;
    connectionFile: string;
    connectionPromise: Promise<unknown> | null;
    waitingChecks: unknown[];
    connectionCertification: { expectedDaemonId?: Uint8Array } | null;
    routes: Map<string, { route: RouteHandle; generation: number }>;
    connectionGeneration: number;
    generation: number;
    nextProbeMs: number;
    promptPauseUntil: number;
    unusedMs: number;
    assertOwnBuild: (client: HostClient, budget: Deadline) => Promise<Uint8Array>;
    awaitsFirstStart: () => boolean;
    sessionLanes: Map<string, unknown>;
    closes: () => Promise<unknown> | undefined;
    clientOptions(): HostClientOptions;
    canonicalRoot(root: string): string;
    letGo(how?: "release" | "disown" | "retire"): Promise<void>;
    waitWithin(
        shared: Promise<unknown>,
        deadline?: Deadline,
        signal?: AbortSignal,
    ): Promise<unknown>;
    ensureConnected(
        deadline: Deadline,
        signal?: AbortSignal,
        assertSessionOpen?: () => void,
    ): Promise<{ client: HostClient; generation: number; expectedDaemonId?: Uint8Array }>;
    ensureRoute(
        sessionId: string,
        projectRoot: string,
        deadline: Deadline,
        signal?: AbortSignal,
        assertSessionOpen?: () => void,
    ): Promise<unknown>;
    call: HostModuleTransport["call"];
    captureQueue: HostModuleTransport["captureQueue"];
    closeSession: HostModuleTransport["closeSession"];
    disconnect: HostModuleTransport["disconnect"];
    end: HostModuleTransport["end"];
    forgetRoute: HostModuleTransport["forgetRoute"];
};

function internals(transport: HostModuleTransport): TransportInternals {
    return transport as unknown as TransportInternals;
}

/** What `ensureConnected` answers over `client`, for a test that puts the client in place itself. */
const over = (transport: TransportInternals, client: HostClient) => ({
    client,
    generation: transport.connectionGeneration,
});

/** A client exposing only `closeRoute`; `forgetRoute` reads nothing else. */
function closeRouteOnlyClient(closeRoute: (handle: RouteHandle) => Promise<void>): HostClient {
    return { closeRoute } as unknown as HostClient;
}

/** The history of the session `ses`, whose one message is `values`. */
const sourceOf = (values: readonly unknown[]): TransformPassSource => ({
    serializerProfile: "pi",
    invocationProfile: "pi-heuristic",
    host: { length: 1, idAt: () => "m1" },
    preflight: async () => "/tmp",
    readWindow: (start, end) => values.slice(start, end),
    liveWindow: (start, end) => values.slice(start, end),
    idOf: () => "m1",
    contextLimit: () => undefined,
    prepare: async () => ({ fields: {} }),
    publicationRejection: () => null,
    publish: () => undefined,
});

describe("HostModuleTransport forgetRoute", () => {
    test("closes the cached route on the host as it evicts the handle, and waits no longer than a moment for the close", async () => {
        const transport = new HostModuleTransport("/tmp/unused-eidnara-host.json");
        const state = internals(transport);
        const closed: RouteHandle[] = [];
        state.client = closeRouteOnlyClient((handle) => {
            closed.push(handle);
            return new Promise<void>(() => {});
        });
        const route = new RouteHandle(7, 1);
        state.routes.set("session-a\0/repo/missing-project", { route, generation: 0 });

        const settled = transport.forgetRoute("session-a", "/repo/missing-project");

        expect(closed).toEqual([route]);
        expect(state.routes.size).toBe(0);
        await settled;
    });

    test("settles behind the close, and is open to the client that both harnesses are given", async () => {
        const forget = spyOn(HostModuleTransport.prototype, "forgetRoute");
        const { promise, resolve } = Promise.withResolvers<void>();
        try {
            const given = createHostModuleClient("/tmp/unused-eidnara-host.json");
            await given.forgetRoute("session-a", "/repo/missing-project");
            const state = internals(forget.mock.contexts[0] as HostModuleTransport);
            state.client = closeRouteOnlyClient(() => promise);
            const route = new RouteHandle(7, 1);
            state.routes.set("session-a\0/repo/missing-project", { route, generation: 0 });
            let isSettled = false;
            const settled = given.forgetRoute("session-a", "/repo/missing-project");
            void settled.then(() => {
                isSettled = true;
            });
            await Bun.sleep(0);
            expect(isSettled).toBe(false);
            resolve();
            await settled;
        } finally {
            forget.mockRestore();
        }
    });

    test("a route absent from the cache sends no close", () => {
        const transport = new HostModuleTransport("/tmp/unused-eidnara-host.json");
        const state = internals(transport);
        const closed: RouteHandle[] = [];
        state.client = closeRouteOnlyClient(async (handle) => {
            closed.push(handle);
        });

        transport.forgetRoute("session-a", "/repo/missing-project");

        expect(closed).toEqual([]);
    });
});

describe("the connection of one process", () => {
    interface OneFile {
        /** A transport of the process over the one file; with `demandStart` it is a managed one. */
        transport: (demandStart?: ManagedDemandStart) => TransportInternals;
        /** The handshake budget of each dial so far. */
        dials: () => (number | undefined)[];
        /** What the next dials bring, one after another. Each dial behind them waits for `answer` or `refuse`. */
        bring: (...clients: HostClient[]) => void;
        answer: (client: HostClient) => void;
        refuse: (error: Error) => void;
    }

    async function overOneFile(run: (args: OneFile) => Promise<void>): Promise<void> {
        const dialed = Promise.withResolvers<HostClient>();
        // A dial that is refused ahead of its caller is not an unhandled rejection.
        dialed.promise.catch(() => undefined);
        const brought: HostClient[] = [];
        const connect = spyOn(HostClient, "connect").mockImplementation(async () => {
            return brought.shift() ?? (await dialed.promise);
        });
        const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
        try {
            await run({
                transport: (demandStart) => {
                    if (!demandStart) return internals(new HostModuleTransport(connectionFile));
                    // A transport that is given a file starts no daemon, so a managed one takes this file afterwards.
                    const managed = internals(new HostModuleTransport({ demandStart }));
                    managed.connectionFile = connectionFile;
                    return managed;
                },
                dials: () => connect.mock.calls.map(([options]) => options.handshakeTimeoutMs),
                bring: (...clients) => brought.push(...clients),
                answer: dialed.resolve,
                refuse: dialed.reject,
            });
        } finally {
            // A dial that is out still would keep every later close of the process's clients waiting.
            dialed.reject(new Error("the test has ended"));
            connect.mockRestore();
            closeProcessHostClients();
        }
    }

    const daemonId = Uint8Array.from([1, 2, 3, 4]);
    const renewedId = Uint8Array.from([5, 6, 7, 8]);
    const soon = (): Deadline => Deadline.start(5_000);

    /** A client of the daemon `id` that counts its closes. */
    function clientOf(id: Uint8Array, parts: object = {}) {
        const client = {
            hostStatus: ownBuildStatus,
            isClosed: false,
            authenticated: { daemonId: id } as { daemonId: Uint8Array } | null,
            closeAsync: mock(async (): Promise<void> => {
                client.isClosed = true;
            }),
            closeRoute: async (_route: RouteHandle): Promise<void> => {},
            ...parts,
        };
        return client;
    }
    const asClient = (client: object): HostClient => client as unknown as HostClient;

    /**
     * A client of `daemonId` over which routes open and requests are answered. Where it has lost its daemon, its next
     * route finds the renewed one, and a route that is for another daemon is refused.
     */
    function servingClient(parts: object = {}) {
        let channel = 6;
        let refusals = 0;
        const client = clientOf(daemonId, {
            hostStatus: async () => {
                client.authenticated ??= { daemonId: renewedId };
                return ownBuildStatus();
            },
            routeOpen: async (_target: unknown, _identity: unknown, options: object) => {
                client.authenticated ??= { daemonId: renewedId };
                const { expectedDaemonId } = options as { expectedDaemonId?: Uint8Array };
                if (
                    expectedDaemonId &&
                    !sameDaemonId(client.authenticated.daemonId, expectedDaemonId)
                ) {
                    refusals += 1;
                    const code = "daemon_generation_changed";
                    throw new HostCallError("not_sent", "another daemon", code);
                }
                channel += 1;
                return new RouteHandle(channel, 1);
            },
            request: async () => ({ ok: true }),
            ...parts,
        });
        return { client, refusals: () => refusals };
    }

    /** A start check that passes with the daemon `id`, and how often it was asked for. */
    function startCheck(id = daemonId): { demandStart: ManagedDemandStart; asked: () => number } {
        let asked = 0;
        return {
            asked: () => asked,
            demandStart: async () => {
                asked += 1;
                return {
                    ok: true,
                    reason: "already_running",
                    storage: "ready",
                    authenticatedDaemonId: id,
                };
            },
        };
    }

    async function waitsForItsDial(transport: TransportInternals): Promise<void> {
        while (transport.connectionPromise === null) await Bun.sleep(1);
    }

    const status = (
        transport: TransportInternals,
        sessionId = "s",
        timeoutMs?: number,
    ): Promise<unknown> =>
        transport.call({
            sessionId,
            projectRoot: tmpdir(),
            method: "session.status",
            body: { method: "session.status" },
            ...(timeoutMs === undefined ? {} : { timeoutMs }),
        });

    /** A call whose time ends with `end`, by a clock of its own. */
    function hurriedStatus(transport: TransportInternals, sessionId: string) {
        let now = 0;
        const time = Deadline.start(50, () => now);
        const start = spyOn(Deadline, "start").mockReturnValueOnce(time);
        // The call takes its deadline before it first waits.
        const ended = status(transport, sessionId).catch((error: unknown) => error);
        start.mockRestore();
        const end = (): void => {
            now = 50;
        };
        return { ended, end };
    }

    // Rejects a pump that lays the limits into its call for work as it makes the call: the route opens behind that, and
    // OpenCode can say its providers meanwhile, so the daemon would be told a limit that stands no more.
    test("sends a call for capture work with the limits that stand once its route has opened", async () => {
        await overOneFile(async ({ transport, bring }) => {
            let limits: Record<string, number> | undefined = { openai: 100 };
            const sent: unknown[] = [];
            const { client } = servingClient({
                routeOpen: async () => {
                    limits = { openai: 30_000 };
                    return new RouteHandle(7, 1);
                },
                request: async (_route: RouteHandle, body: object) => {
                    sent.push(JSON.parse(JSON.stringify(body)));
                    // The second call finds none, and its body has no such member.
                    limits = undefined;
                    return { state: sent.length < 2 ? "pending" : "ready" };
                },
            });
            bring(asClient(client));
            const scope = { sessionId: "s", projectRoot: tmpdir(), requestTimeouts: () => limits };
            const noWork = async (): Promise<never> => {
                throw new Error("no work is issued");
            };
            const opened = transport();
            await flushMemoryCapture(opened, scope, noWork);
            await flushMemoryCapture(opened, scope, noWork);
            // The transport sends the root by its physical path.
            const project_root = realpathSync(tmpdir());
            const next = { method: "memory.capture.next", session_id: "s", project_root };
            expect(sent).toEqual([{ ...next, provider_timeouts_ms: { openai: 30_000 } }, next]);
        });
    });

    test("is one for all its transports, whatever time the call that dials has left", async () => {
        await overOneFile(async ({ transport, dials, answer }) => {
            const client = asClient(clientOf(daemonId));
            answer(client);
            // The transform's first call has a second at most, and a memory tool has ten.
            for (const leftMs of [1_000, 700, 10_000]) {
                const joined = await transport().ensureConnected(Deadline.start(leftMs));
                expect(joined.client).toBe(client);
            }
            expect(dials()).toEqual([2_000]);
        });
    });

    test("is dialed on for the next call where the one that dialed had no time left", async () => {
        await overOneFile(async ({ transport, dials, answer }) => {
            const client = asClient(clientOf(daemonId));
            const dialing = transport();
            const hurried = dialing.ensureConnected(Deadline.start(20));
            await expect(hurried).rejects.toBeInstanceOf(WaiterDetachedError);
            expect(dialing.nextProbeMs).toBe(0);
            const joining = transport();
            const patient = joining.ensureConnected(soon());
            await waitsForItsDial(joining);
            expect(dials()).toEqual([2_000]);
            answer(client);
            expect((await patient).client).toBe(client);
            expect((await dialing.ensureConnected(soon())).client).toBe(client);
            expect(dialing.connectionGeneration).toBe(0);
            expect(dialing.nextProbeMs).toBe(0);
            expect(dials()).toEqual([2_000]);
        });
    });

    test("is not taken by a caller whose time ended in the turn in which the dial settled", async () => {
        for (const settles of ["with a client", "with an error"]) {
            await overOneFile(async ({ transport, answer, refuse }) => {
                let now = 0;
                const client = asClient(clientOf(daemonId));
                const shared = transport();
                const late = shared.ensureConnected(Deadline.start(1_000, () => now));
                const patient = shared.ensureConnected(soon());
                late.catch(() => undefined);
                patient.catch(() => undefined);
                await waitsForItsDial(shared);
                now = 1_000;
                if (settles === "with a client") answer(client);
                else refuse(new Error("the daemon closed the setup"));
                await expect(late).rejects.toBeInstanceOf(WaiterDetachedError);
                if (settles === "with a client") expect((await patient).client).toBe(client);
                else await expect(patient).rejects.toThrow("the daemon closed the setup");
            });
        }
    });

    test("is neither dialed nor given a route by a caller whose time is over", async () => {
        await overOneFile(async ({ transport, dials, answer }) => {
            const routeOpen = mock(async () => new RouteHandle(7, 1));
            answer(asClient(clientOf(daemonId, { routeOpen })));
            const connected = transport();
            const late = (): Deadline => Deadline.start(0);
            await expect(connected.ensureConnected(late())).rejects.toBeInstanceOf(
                WaiterDetachedError,
            );
            expect(dials()).toEqual([]);
            await connected.ensureConnected(soon());
            const routeless = connected.ensureRoute("s", tmpdir(), late());
            await expect(routeless).rejects.toBeInstanceOf(WaiterDetachedError);
            await expect(routeless).rejects.toThrow("before its route was opened");
            expect(routeOpen).not.toHaveBeenCalled();
        });
    });

    test("passes one start check for all its transports, since a full daemon has no place for a second", async () => {
        await overOneFile(async ({ transport, dials, answer }) => {
            const { demandStart, asked } = startCheck();
            const connected = () => transport(demandStart).ensureConnected(soon());
            const client = asClient(clientOf(daemonId));
            const first = connected();
            while (dials().length === 0) await Bun.sleep(1);
            const joining = transport(demandStart);
            const duringItsDial = joining.ensureConnected(soon());
            await waitsForItsDial(joining);
            answer(client);
            for (const joined of [await first, await duringItsDial, await connected()]) {
                expect(joined.client).toBe(client);
                expect(joined.expectedDaemonId).toEqual(daemonId);
            }
            expect(asked()).toBe(1);
            expect(dials()).toHaveLength(1);
        });
    });

    test("is taken at once by a transport that waits to try again", async () => {
        await overOneFile(async ({ transport, answer }) => {
            const { demandStart, asked } = startCheck();
            const client = asClient(clientOf(daemonId));
            answer(client);
            const refused = transport(demandStart);
            refused.nextProbeMs = performance.now() + 30_000;
            await expect(refused.ensureConnected(soon())).rejects.toMatchObject({
                code: "EIDNARA_HOST_CONNECTION_BACKOFF",
            });
            await transport(demandStart).ensureConnected(soon());
            expect((await refused.ensureConnected(soon())).client).toBe(client);
            expect(asked()).toBe(1);
        });
    });

    test("stands for no other transport where its start check or its dial failed", async () => {
        await overOneFile(async ({ transport, dials, refuse }) => {
            const refused = transport(async () => ({
                ok: false,
                reason: "harness_unavailable",
                storage: null,
            }));
            await expect(refused.ensureConnected(soon())).rejects.toMatchObject({
                code: "harness_unavailable",
            });
            const { demandStart, asked } = startCheck();
            refuse(new Error("the daemon closed the setup"));
            for (const times of [1, 2]) {
                const failed = transport(demandStart).ensureConnected(soon());
                await expect(failed).rejects.toThrow("the daemon closed the setup");
                expect(asked()).toBe(times);
                expect(dials()).toHaveLength(times);
            }
        });
    });

    test.each([
        ["is closed", { isClosed: true }],
        ["has lost its daemon", { authenticated: null }],
        ["has another daemon behind it", { authenticated: { daemonId: renewedId } }],
    ])("stands for no start check once it %s", async (_state, now) => {
        await overOneFile(async ({ transport, bring }) => {
            const { demandStart, asked } = startCheck();
            const client = clientOf(daemonId);
            bring(asClient(client), asClient(clientOf(daemonId)));
            await transport(demandStart).ensureConnected(soon());
            Object.assign(client, now);
            await transport(demandStart).ensureConnected(soon());
            expect(asked()).toBe(2);
        });
    });

    test("is dialed once more where the process holds a client of another daemon", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const old = clientOf(daemonId);
            const renewed = clientOf(renewedId);
            bring(asClient(old), asClient(renewed));
            const holder = transport(startCheck().demandStart);
            await holder.ensureConnected(soon());
            // It has connected again since, to a daemon that was replaced in its turn.
            old.authenticated = { daemonId: Uint8Array.of(8) };
            const { demandStart } = startCheck(renewedId);
            // Both are handed the old client in one turn, and share the one dial that follows.
            const opened = [transport(demandStart), transport(demandStart)];
            for (const { client } of await Promise.all(
                opened.map((one) => one.ensureConnected(soon())),
            )) {
                expect(client).toBe(asClient(renewed));
            }
            expect(dials()).toHaveLength(2);
            expect(opened.map((one) => one.nextProbeMs)).toEqual([0, 0]);
            // No start check has named the daemon behind the old one, so it is closed for its holder as well.
            expect(old.closeAsync).toHaveBeenCalledTimes(1);
            expect(renewed.closeAsync).not.toHaveBeenCalled();
        });
    });

    test("is refused, and waited for, where the dial once more finds another daemon as well", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const old = clientOf(daemonId);
            const third = clientOf(Uint8Array.of(9));
            bring(asClient(old), asClient(third));
            await transport(startCheck().demandStart).ensureConnected(soon());
            old.authenticated = { daemonId: Uint8Array.of(8) };
            const opened = transport(startCheck(renewedId).demandStart);
            await expect(opened.ensureConnected(soon())).rejects.toMatchObject({
                code: "ECONNRESET",
            });
            expect(dials()).toHaveLength(2);
            expect(opened.nextProbeMs).toBeGreaterThan(performance.now());
            expect(third.closeAsync).toHaveBeenCalledTimes(1);
        });
    });

    test("names the configured principal in each route's identity, and none where none is configured", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const identities: unknown[] = [];
            // The name goes to the daemon byte for byte, its combining mark and its last blank with it.
            const jose = { ...ALICE, name: "Jos\u{e9} Jose\u{301} " };
            const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-person-")));
            const link = `${root}-link`;
            symlinkSync(root, link);
            const { client } = servingClient({
                routeOpen: async (_target: unknown, identity: { session: string }) => {
                    identities.push(identity);
                    if (identity.session === "named") {
                        // The name is taken out of the file, and another instance loads it while the route opens.
                        await Promise.resolve();
                        configurePrincipal(undefined);
                        expect(opened.personOf("named", root)).toBe(jose);
                    }
                    return new RouteHandle(6 + identities.length, 1);
                },
            });
            bring(asClient(client));
            const opened = transport(startCheck().demandStart);
            const call = (sessionId: string) =>
                opened.call({
                    sessionId,
                    projectRoot: root,
                    method: "session.status",
                    body: { method: "session.status", session_id: sessionId },
                });
            const persons = () => ["plain", "named"].map((id) => opened.personOf(id, link));
            try {
                await call("plain");
                configurePrincipal(jose);
                expect(persons()).toEqual([undefined, jose]);
                // A route that was opened under no name is used again once a name is configured.
                await call("plain");
                expect(persons()).toEqual([undefined, jose]);
                await call("named");
                expect(persons()).toEqual([undefined, jose]);
                await call("named");
                expect(persons()).toEqual([undefined, jose]);
                opened.closeSession("named");
                expect(persons()).toEqual([undefined, undefined]);
            } finally {
                configurePrincipal(undefined);
                rmSync(link);
                rmSync(root, { recursive: true });
            }
            const plain = { project_root: root, harness: "opencode", session: "plain" };
            expect(identities).toStrictEqual([
                plain,
                { ...plain, session: "named", principal: "Jos\u{e9} Jose\u{301} " },
            ]);
        });
    });

    test("the client that both harnesses are given asks its transport for the session's person", () => {
        const personOf = spyOn(HostModuleTransport.prototype, "personOf").mockReturnValue(ALICE);
        configurePrincipal({ ...ALICE, name: "mallory" });
        try {
            const given = createHostModuleClient(undefined);
            expect(given.personOf?.("named", "/repo/project")).toBe(ALICE);
            expect(personOf.mock.calls).toEqual([["named", "/repo/project"]]);
        } finally {
            configurePrincipal(undefined);
            personOf.mockRestore();
        }
    });

    test("names whom the user file named last once an open session's route is opened anew", async () => {
        const key = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[key];
        for (const anew of ["a changed key", "a restart of the daemon"]) {
            await overOneFile(async ({ transport, bring }) => {
                const names: unknown[] = [];
                const bob = { ...ALICE, name: "bob" };
                /** Runs behind the close of a route that a new one replaces, while the new one's opening waits for it. */
                let atClose = () => {};
                const serving = () =>
                    asClient(
                        servingClient({
                            routeOpen: async (
                                _target: unknown,
                                identity: { principal?: string },
                            ) => {
                                names.push(identity.principal);
                                return new RouteHandle(6 + names.length, 1);
                            },
                            closeRoute: async () => {
                                await Promise.resolve();
                                atClose();
                            },
                        }).client,
                    );
                bring(serving(), serving());
                const opened = transport(startCheck().demandStart);
                const said = async () => {
                    await status(opened);
                    return opened.personOf("s", tmpdir());
                };
                try {
                    configurePrincipal(ALICE);
                    expect(await said(), anew).toBe(ALICE);
                    configurePrincipal(undefined);
                    expect(await said(), anew).toBe(ALICE);
                    if (anew === "a changed key") process.env[key] = `${previous ?? ""}changed`;
                    else opened.disconnect();
                    expect(await said(), anew).toBeUndefined();
                    expect(names, anew).toEqual(["alice", undefined]);
                    if (anew === "a changed key") {
                        // A name that comes while the opening waits is the next route's: this one is bound under the
                        // name that its opening began with, and answers with that one.
                        configurePrincipal(bob);
                        const carol = { ...ALICE, name: "carol" };
                        atClose = () => configurePrincipal(carol);
                        process.env[key] = `${previous ?? ""}changed again`;
                        expect(await said(), anew).toBe(bob);
                        expect(names, anew).toEqual(["alice", undefined, "bob"]);
                        expect(opened.personOf("a session with no route", tmpdir())).toBe(carol);
                    }
                } finally {
                    configurePrincipal(undefined);
                    if (previous === undefined) delete process.env[key];
                    else process.env[key] = previous;
                }
            });
        }
    });

    /** One fake daemon over routes that note their names, and a kernel client of the session "s" on a transport to it. */
    function kernelOver({ transport, bring }: Pick<OneFile, "transport" | "bring">) {
        const kernel = new FakeKernel();
        const id = "mem_served";
        const root = realpathSync(tmpdir());
        kernel.seedDecision({
            object_id: id,
            decision_kind: "PROJECT_RULES",
            summary: "served",
            labeled: false,
        });
        const names = new Map<unknown, string | undefined>();
        /** The name of the route that each commit came over, a preview's aside. */
        const commits: (string | undefined)[] = [];
        const previews: (string | undefined)[] = [];
        const hooks = { atOpen: () => {}, atPreview: () => {} };
        const { client } = servingClient({
            routeOpen: async (_target: unknown, { principal }: { principal?: string }) => {
                const route = new RouteHandle(7 + names.size, 1);
                names.set(route, principal);
                await Promise.resolve();
                hooks.atOpen();
                return route;
            },
            request: async (route: RouteHandle, body: { method: string; preview?: boolean }) => {
                if (body.method === "session.status") return { ok: true };
                if (body.method === "kernel.commit")
                    (body.preview ? previews : commits).push(names.get(route));
                if (body.preview) hooks.atPreview();
                return kernel.reply({ ...body, sessionId: "s", projectRoot: root, body });
            },
        });
        bring(asClient(client));
        const opened = transport(startCheck().demandStart);
        const memory = new KernelClient({
            transport: createKernelTransport(opened as unknown as HostModuleTransport),
            enabled: true,
            sessionId: "s",
            projectRoot: root,
        });
        return { id, memory, commits, previews, hooks };
    }

    // Rejects the check ahead of the commit alone, a compare with the configured name in place of the opened route's, a
    // refusal at every replaced route, and a preview under no name that is taken for one without an expectation.
    test("a mark's commit goes out under the name of its preview alone, whatever route it finds or opens", async () => {
        const key = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[key];
        const bob = { ...ALICE, name: "bob" };
        const again = { ...ALICE };
        for (const { asked, later, isReplaced = true, whileOpening, sent } of [
            { asked: ALICE, later: bob, sent: [] },
            { asked: ALICE, later: undefined, sent: [] },
            { asked: undefined, later: ALICE, sent: [] },
            { asked: ALICE, later: again, sent: ["alice"] },
            { asked: undefined, later: undefined, sent: [undefined] },
            // The name of now is not that of the route, which the commit goes over.
            { asked: ALICE, later: bob, isReplaced: false, sent: ["alice"] },
            { asked: ALICE, later: bob, whileOpening: again, sent: [] },
        ]) {
            await overOneFile(async (file) => {
                const { id, memory, commits, hooks } = kernelOver(file);
                try {
                    configurePrincipal(asked);
                    const outcome = await runMemoryMarkCommand({
                        client: memory,
                        operationId: "mark",
                        actor: "user:test",
                        args: { event: "mark_stale", objectId: id, confirmed: false },
                        // The mark's own check comes behind the yes, and nothing opens a route between it and the commit.
                        confirm: async () => {
                            configurePrincipal(later);
                            if (isReplaced) process.env[key] = `${previous ?? ""}changed`;
                            if (whileOpening) hooks.atOpen = () => configurePrincipal(whileOpening);
                            return true;
                        },
                    });
                    const state = { kind: "unavailable", reason: "snapshot_diverged" };
                    const which = `${asked?.name} ${later?.name} ${isReplaced}`;
                    expect(commits, which).toEqual(sent);
                    if (sent.length > 0) expect(outcome.kind, which).toBe("applied");
                    else expect(outcome).toMatchObject({ kind: "refused", step: "commit", state });
                } finally {
                    configurePrincipal(undefined);
                    if (previous === undefined) delete process.env[key];
                    else process.env[key] = previous;
                }
            });
        }
    });

    // Rejects a compare with what the caller makes of the name while the call waits for its lane or its route.
    test("a call is held to the name that it began with", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const request = mock(async () => ({ ok: true }));
            bring(asClient(servingClient({ request }).client));
            const opened = transport(startCheck().demandStart);
            try {
                configurePrincipal(ALICE);
                for (const [begun, later] of [
                    ["bob", "alice"],
                    ["alice", "bob"],
                ] as const) {
                    const expectedPerson = { name: begun as string };
                    const answer = opened.call({
                        sessionId: "s",
                        projectRoot: tmpdir(),
                        method: "session.status",
                        body: { method: "session.status" },
                        expectedPerson,
                    });
                    expectedPerson.name = later;
                    const refused = { transport_status: "connection_generation_changed" };
                    expect(await answer).toMatchObject(begun === "alice" ? { ok: true } : refused);
                    expect(request).toHaveBeenCalledTimes(begun === "alice" ? 1 : 0);
                }
            } finally {
                configurePrincipal(undefined);
            }
        });
    });

    // The capture lane of a session opens the route anew, under the name that the user's file says by then, while a pass of
    // the session is under way and ends well over the old route. What that pass gave is alice's: bob's next pass, which the
    // daemon refuses, leaves the harness's own array as it is. Rejects a client that asks whose the output is behind the
    // answer. In the second case the route is opened anew ahead of the send, and nothing goes out under a name that the pass
    // did not begin with, and a pass of one page takes what the transport says of the route for no answer of the daemon.
    test.each([
        "while the pass is under way",
        "ahead of its send",
    ])("what a pass gave under one name goes to no other where the route is opened anew %s", async (when) => {
        const key = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[key];
        await overOneFile(async ({ transport, bring }) => {
            const names = new Map<unknown, string | undefined>();
            /** The name of the route that each pass came over. */
            const passes: (string | undefined)[] = [];
            const openAnew = async () => {
                configurePrincipal({ ...ALICE, name: "bob" });
                process.env[key] = `${previous ?? ""}changed`;
                const body = { method: "memory.capture.next", session_id: "ses" };
                await opened.call({
                    sessionId: "ses",
                    projectRoot: "/tmp",
                    method: "memory.capture.next",
                    body,
                });
                expect([...names.values()]).toEqual(["alice", "bob"]);
            };
            const { client } = servingClient({
                routeOpen: async (_target: unknown, { principal }: { principal?: string }) => {
                    const route = new RouteHandle(7 + names.size, 1);
                    names.set(route, principal);
                    return route;
                },
                request: async (route: RouteHandle, body: Record<string, unknown>) => {
                    if (body.method === "transform.boundary") return { anchors: [] };
                    if (body.method !== "transform") return { ok: true };
                    passes.push(names.get(route));
                    if (names.get(route) === "bob")
                        throw new HostCallError("terminal", "not open", "session_unresolved");
                    if (when === "while the pass is under way") await openAnew();
                    return {
                        status: "ok",
                        action: "HARD",
                        boundary: null,
                        base_revision: body.base_revision,
                        output_revision: "out-1",
                        history_summarizer: { fired: false, no_fire: "compaction_off" },
                        operations: [
                            { op: "insert", values: [{ id: "m0", text: "her summary" }] },
                            { op: "keep", source: "input", start: 0, count: 1 },
                        ],
                    };
                },
            });
            bring(asClient(client));
            const opened = transport(startCheck().demandStart);
            const session = createTransformSessionClient({
                moduleClient: opened as unknown as HostModuleTransport,
            });
            const published: unknown[] = [];
            const run = async (source: Partial<TransformPassSource> = {}) => {
                const admitted = new TransformCaptureAdmission().admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                const publish = (values: readonly unknown[]) => {
                    published.push(...values);
                    return undefined;
                };
                const values = [{ id: "m1", text: "a made-up line" }];
                return session.run("ses", admitted.lease, {
                    ...sourceOf(values),
                    publish,
                    ...source,
                });
            };
            try {
                configurePrincipal(ALICE);
                if (when === "ahead of its send") {
                    // Her first pass is answered, and its answer says that the user's file keeps the daemon from a summary.
                    expect((await run()).kind).toBe("applied");
                    published.splice(0);
                    expect(session.state("ses").isUnfoldedByFile).toBe(true);
                    const prepare = async () => {
                        await openAnew();
                        return { fields: {} };
                    };
                    const placed = spyOn(opened, "call");
                    expect((await run({ prepare })).kind).toBe("declined");
                    expect([passes, published]).toEqual([["alice"], []]);
                    // The route was opened anew, and the pass came as far as its send: it placed its request at the transport,
                    // and once more as it began again. The transport let neither out on a route of another name.
                    expect([...names.values()]).toEqual(["alice", "bob"]);
                    const sends = placed.mock.calls.filter(([call]) => call.method === "transform");
                    const held = sends.map(([call]) => call.expectedPerson);
                    expect(held).toEqual([{ name: "alice" }, { name: "alice" }]);
                    // No answer came: what the transport says of the route is none, and what the last answer said stands.
                    expect(session.state("ses").isUnfoldedByFile).toBe(true);
                    return;
                }
                expect((await run()).kind).toBe("applied");
                expect(JSON.stringify(published.splice(0))).toContain("her summary");
                const refused = await run();
                expect([passes, published]).toEqual([["alice", "bob"], []]);
                expect(refused).toEqual({
                    kind: "declined",
                    servedLastApplied: false,
                    sessionUnresolved: "not open",
                });
            } finally {
                configurePrincipal(undefined);
                if (previous === undefined) delete process.env[key];
                else process.env[key] = previous;
            }
        });
    });

    // Rejects a mark whose name is read behind the preview's answer: a call of the session that waited there has opened the
    // route anew by then, and the mark that was judged under one name is committed under the other. Rejects judgments without
    // an end, one behind a command that was cancelled, and one that goes by what the caller has made of its arguments since.
    test("a mark is judged anew, once, where a call behind its preview opens the route under another name", async () => {
        const key = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[key];
        const diverged = { kind: "unavailable", reason: "snapshot_diverged" };
        for (const { names, isCancelled = false, previews, end } of [
            { names: ["bob"], previews: ["alice", "bob"], end: { kind: "applied" } },
            {
                names: ["bob", "carol", "dave"],
                previews: ["alice", "bob"],
                end: { kind: "refused", step: "preview", state: diverged },
            },
            {
                names: ["bob"],
                isCancelled: true,
                previews: ["alice"],
                end: { kind: "refused", step: "preview", state: { kind: "cancelled" } },
            },
        ]) {
            await overOneFile(async (file) => {
                const { id, memory, hooks, ...sent } = kernelOver(file);
                const args = { event: "mark_stale" as const, objectId: id, confirmed: true };
                const waiting: Promise<unknown>[] = [];
                hooks.atPreview = () => {
                    const name = names[waiting.length];
                    if (name === undefined) return;
                    configurePrincipal({ ...ALICE, name });
                    process.env[key] = `${previous ?? ""}changed to ${name}`;
                    args.objectId = "mem_of_another_wish";
                    waiting.push(memory.read({ surface: "explicit_search" }));
                };
                try {
                    configurePrincipal(ALICE);
                    const outcome = await runMemoryMarkCommand({
                        client: memory,
                        operationId: "mark",
                        actor: "user:test",
                        args,
                        isCancelled: () => isCancelled && waiting.length > 0,
                    });
                    await Promise.all(waiting);
                    expect(outcome).toMatchObject(end);
                    if (outcome.kind === "applied") expect(outcome.result.object_id).toBe(id);
                    const commits = outcome.kind === "applied" ? ["bob"] : [];
                    expect(sent).toEqual({ previews, commits });
                } finally {
                    configurePrincipal(undefined);
                    if (previous === undefined) delete process.env[key];
                    else process.env[key] = previous;
                }
            });
        }
    });

    // Rejects a status that reads the route of its own instance alone, and one that calls the name of the route that stands the
    // name read last.
    test("the status of a session names both persons where the name configured has changed since its route was opened", async () => {
        await overOneFile(async (file) => {
            const { id, memory } = kernelOver(file);
            const own = file.transport(startCheck().demandStart) as unknown as HostModuleTransport;
            const handler = createEidnaraCommandHandler({
                moduleClient: own,
                kernelClient: () => memory,
                namedProjectRoot: async () => tmpdir(),
                resolveProjectRoot: () => tmpdir(),
                isSubagentSession: () => false,
                researcherOffText: "",
            });
            const run = (command: string, args = "") =>
                answerOf(
                    handler["command.execute.before"](
                        { command, sessionID: "s", arguments: args },
                        { parts: [] },
                        {},
                    ),
                );
            const key = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
            const previous = process.env[key];
            const line = memoryReadsAs("bob");
            const names = async () =>
                (await run("eidnara-status")).match(/^(Name|The memory commands).*/gm);
            try {
                configurePrincipal(ALICE);
                expect(await names()).toEqual([expect.stringMatching(/^Name: alice \(/)]);
                configurePrincipal({ ...ALICE, name: "bob" });
                // No route of the memory commands stands yet, and then the one that the list opens.
                const before = await names();
                const list = await run("eidnara-memory-mark");
                expect({
                    before,
                    reads: /reads as "(.*?)"/.exec(list)?.[1],
                    now: await names(),
                }).toEqual({
                    before: [expect.stringMatching(/^Name: alice \(/), line],
                    reads: "bob",
                    now: [expect.stringMatching(/^Name: alice \(/), line],
                });
                expect(list).toContain(id);
                // The status opens its own route anew behind a changed key, and the memory commands theirs at the next of them.
                configurePrincipal({ ...ALICE, name: "carol" });
                process.env[key] = `${previous ?? ""}changed`;
                const carol = expect.stringMatching(/^Name: carol \(/);
                expect(await names()).toEqual([carol, line]);
                await run("eidnara-memory-mark");
                expect(await names()).toEqual([carol]);
            } finally {
                if (previous === undefined) delete process.env[key];
                else process.env[key] = previous;
                configurePrincipal(undefined);
            }
        });
    });

    test("is dialed anew within the first call that finds its daemon gone", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const old = clientOf(daemonId, {
                routeOpen: async (): Promise<RouteHandle> => {
                    // The client sees the end of its connection with the call that fails by it.
                    old.authenticated = null;
                    throw Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
                },
            });
            const renewed = clientOf(renewedId, {
                routeOpen: async () => new RouteHandle(7, 1),
                request: async () => ({ ok: true }),
            });
            bring(asClient(old), asClient(renewed));
            await transport(startCheck().demandStart).ensureConnected(soon());
            // Nobody has used the old client since, so it still names its daemon.
            const { demandStart, asked } = startCheck(renewedId);
            const opened = transport(demandStart);
            await expect(status(opened)).resolves.toEqual({ ok: true });
            expect(asked()).toBe(1);
            expect(dials()).toHaveLength(2);
            expect(opened.nextProbeMs).toBe(0);
            expect(old.closeAsync).toHaveBeenCalledTimes(1);
        });
    });

    test("comes back for all its transports behind a restart of the daemon, as the one client", async () => {
        // The one whose certificate names the daemon that is gone calls first, or the one that has asked since.
        for (const caller of ["stale", "renewed"]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const { client, refusals } = servingClient();
                bring(asClient(client));
                const [before, behind] = [startCheck(), startCheck(renewedId)];
                const stale = transport(before.demandStart);
                await stale.ensureConnected(soon());
                client.authenticated = null;
                const renewed = transport(behind.demandStart);
                expect((await renewed.ensureConnected(soon())).client).toBe(asClient(client));
                // The certificate of the stale one names the daemon that is gone. Where it calls second, the client
                // names the new daemon already, and no route has to be refused first.
                for (const holder of caller === "stale" ? [stale, renewed] : [renewed, stale]) {
                    expect(await status(holder)).toEqual({ ok: true });
                }
                expect(refusals()).toBe(caller === "stale" ? 1 : 0);
                expect(stale.connectionGeneration).toBe(1);
                expect(dials()).toHaveLength(1);
                expect([before.asked(), behind.asked()]).toEqual([1, 1]);
                expect(client.closeAsync).not.toHaveBeenCalled();
                expect([stale.nextProbeMs, renewed.nextProbeMs]).toEqual([0, 0]);
            });
        }
    });

    test("is dialed anew by a call whose neighbour has closed it, and the call keeps its replay", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const refusing = (error: Error): HostClient => {
                const routeOpen = async (): Promise<RouteHandle> => {
                    throw error;
                };
                return asClient(servingClient({ routeOpen }).client);
            };
            const closed = refusing(new HostClientError("client closed", "client_closed"));
            const hangUp = Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
            bring(closed, refusing(hangUp), asClient(servingClient().client));
            const [neighbour, opened] = [transport(), transport()];
            for (const holder of [neighbour, opened]) await holder.ensureConnected(soon());
            void neighbour.letGo("retire");
            expect(await status(opened)).toEqual({ ok: true });
            expect(dials()).toHaveLength(3);
        });
    });

    test("is joined anew by a call that finds it lost, and the call keeps its replay", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            let opens = 0;
            const { client } = servingClient({
                routeOpen: async (): Promise<RouteHandle> => {
                    opens += 1;
                    if (opens === 1) return new RouteHandle(7, 1);
                    client.authenticated = null;
                    throw Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
                },
            });
            bring(asClient(client), asClient(servingClient().client));
            await transport().ensureConnected(soon());
            const holding = transport();
            await status(holding, "a");
            client.authenticated = null;
            // No start check's id fences the next daemon, so the attempt lets go of the client and joins it again.
            expect(await status(holding, "b")).toEqual({ ok: true });
            expect(opens).toBe(2);
            expect(dials()).toHaveLength(2);
        });
    });

    // Rejects a sign that takes the lost opening of a route for a call that the daemon had.
    test("that is lost says of a call that it got no answer, and not of one whose route was still to open", async () => {
        const lost = () =>
            new HostCallError("outcome_unknown", "the connection went", "generation_retired");
        for (const at of ["routeOpen", "request"]) {
            await overOneFile(async ({ transport, bring }) => {
                const fails = async () => {
                    throw lost();
                };
                const clients = [1, 2, 3].map(() =>
                    asClient(servingClient({ [at]: fails }).client),
                );
                bring(...clients);
                const error = await status(transport()).catch((caught: unknown) => caught);
                expect([at, error]).toMatchObject([at, { code: "generation_retired" }]);
                expect([at, gotNoAnswer(error)]).toEqual([at, at === "request"]);
            });
        }
    });

    test("is given up for all where it finds a daemon that no start check has named, so that a full one has a place", async () => {
        // The caller hears of it from its route, or sees it on the client, or is handed the client behind its own check.
        for (const hears of ["the route", "the client", "the dial"]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                let holdsPlace = true;
                let dialsAtItsEnd = 0;
                const { client } = servingClient({
                    // The daemon has the place back when the connection has ended, and not when its close begins.
                    closeAsync: mock(async (): Promise<void> => {
                        client.isClosed = true;
                        await Bun.sleep(5);
                        dialsAtItsEnd = dials().length;
                        holdsPlace = false;
                    }),
                });
                const renewed = servingClient().client;
                renewed.authenticated = { daemonId: renewedId };
                bring(asClient(client), asClient(renewed));
                let asked = 0;
                const demandStart: ManagedDemandStart = async () => {
                    asked += 1;
                    if (asked > 1 && holdsPlace && hears !== "the dial") {
                        return { ok: false, reason: "harness_unavailable", storage: null };
                    }
                    const authenticatedDaemonId = asked === 1 ? daemonId : renewedId;
                    return { ok: true, reason: "running", storage: "ready", authenticatedDaemonId };
                };
                const [idle, active] = [transport(demandStart), transport(demandStart)];
                await idle.ensureConnected(soon());
                if (hears !== "the dial") await active.ensureConnected(soon());
                client.authenticated = hears === "the route" ? null : { daemonId: renewedId };
                if (hears === "the dial") client.authenticated = { daemonId: Uint8Array.of(8) };

                expect(await status(active)).toEqual({ ok: true });
                expect(client.closeAsync).toHaveBeenCalledTimes(1);
                expect(dialsAtItsEnd).toBe(1);
                expect(asked).toBe(2);
                // The idle one had no part in it, and takes the new client with its next call.
                expect(await status(idle)).toEqual({ ok: true });
                expect(asked).toBe(2);
                expect(dials()).toHaveLength(2);
            });
        }
    });

    test("is found by the others whatever an older start check says late, and serves the one that asked it", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const { client } = servingClient();
            client.authenticated = { daemonId: renewedId };
            bring(asClient(client));
            const older = Promise.withResolvers<void>();
            const late = transport(async (request) => {
                await older.promise;
                return startCheck(daemonId).demandStart(request);
            });
            const waiting = status(late);
            waiting.catch(() => undefined);
            const holder = transport(startCheck(renewedId).demandStart);
            await holder.ensureConnected(soon());
            older.resolve();
            const answer = await waiting;
            expect(answer).toEqual({ ok: true });
            expect(late.nextProbeMs).toBe(0);

            const { demandStart, asked } = startCheck(renewedId);
            const third = await transport(demandStart).ensureConnected(soon());
            expect(third.client).toBe(asClient(client));
            expect(asked()).toBe(0);
            expect(dials()).toHaveLength(1);
            expect(client.closeAsync).not.toHaveBeenCalled();
        });
    });

    test("is taken by two sessions at once before it names its daemon again", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const { client } = servingClient();
            bring(asClient(client));
            await transport(startCheck().demandStart).ensureConnected(soon());
            client.authenticated = null;
            const { demandStart, asked } = startCheck(renewedId);
            const opened = transport(demandStart);
            const both = [opened.ensureConnected(soon()), opened.ensureConnected(soon())];
            for (const joined of await Promise.all(both)) {
                expect(joined.client).toBe(asClient(client));
                expect(joined.expectedDaemonId).toEqual(renewedId);
            }
            expect(asked()).toBe(2);
            expect(opened.connectionGeneration).toBe(0);
            expect(dials()).toHaveLength(1);
        });
    });

    test("stays with a transport that took it again where an older attempt of its own ends late", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const { client, refusals } = servingClient();
            bring(asClient(client));
            const first = transport(startCheck().demandStart);
            await first.ensureConnected(soon());
            client.authenticated = null;
            await transport(startCheck(renewedId).demandStart).ensureConnected(soon());

            const resumes = Promise.withResolvers<void>();
            const ensureConnected = first.ensureConnected.bind(first);
            let attempts = 0;
            first.ensureConnected = async (...args) => {
                attempts += 1;
                const holds = attempts === 1;
                const connection = await ensureConnected(...args);
                if (holds) await resumes.promise;
                return connection;
            };
            // One session has the old certificate in hand while the client names no daemon.
            const older = status(first, "a");
            older.catch(() => undefined);
            await Bun.sleep(1);
            client.authenticated = { daemonId: renewedId };
            expect(await status(first, "b")).toEqual({ ok: true });
            const { lease, connectionGeneration } = first;
            resumes.resolve();
            const answer = await older;
            expect(answer).toEqual({ ok: true });
            expect(first.lease).toBe(lease);
            expect(first.connectionGeneration).toBe(connectionGeneration);
            expect(refusals()).toBe(0);
        });
    });

    test("stays with a transport that took it again where a call that joined an older dial of its own hears of another daemon", async () => {
        await overOneFile(async ({ transport, dials, answer }) => {
            const { client } = servingClient();
            const joins = Promise.withResolvers<void>();
            const resumes = Promise.withResolvers<void>();
            let asked = 0;
            const opened = transport(async (request) => {
                asked += 1;
                return startCheck(asked === 2 ? renewedId : daemonId).demandStart(request);
            });
            const waitWithin = opened.waitWithin.bind(opened);
            let waits = 0;
            opened.waitWithin = async (...args) => {
                waits += 1;
                const joined = waits === 2;
                if (joined) joins.resolve();
                const settled = await waitWithin(...args);
                if (joined) await resumes.promise;
                return settled;
            };
            const [first, late] = [opened.ensureConnected(soon()), opened.ensureConnected(soon())];
            late.catch(() => undefined);
            await joins.promise;
            // Another transport keeps the client while this one lets go of it and takes it again.
            const other = transport(startCheck().demandStart);
            const kept = other.ensureConnected(soon());
            await waitsForItsDial(other);
            answer(asClient(client));
            await first;
            await kept;
            void opened.letGo();
            await opened.ensureConnected(soon());
            const { lease, connectionGeneration } = opened;
            resumes.resolve();
            const refused = await late.catch((error: unknown) => error);
            expect(refused).toMatchObject({ code: "ECONNRESET" });
            expect(opened.lease).toBe(lease);
            expect(opened.connectionGeneration).toBe(connectionGeneration);
            expect(client.closeAsync).not.toHaveBeenCalled();
            expect(dials()).toHaveLength(1);
        });
    });

    test("stays open for the others where two sessions of one transport meet the new daemon at once", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const client = clientOf(daemonId);
            const opening = Promise.withResolvers<void>();
            const opened = Promise.withResolvers<void>();
            let refusals = 0;
            Object.assign(client, {
                routeOpen: async (_target: unknown, _identity: unknown, options: object) => {
                    client.authenticated ??= { daemonId: renewedId };
                    const { expectedDaemonId } = options as { expectedDaemonId?: Uint8Array };
                    if (!sameDaemonId(client.authenticated.daemonId, expectedDaemonId)) {
                        refusals += 1;
                        // The second session hears of the new daemon while the first one's route to it opens.
                        if (refusals === 2) await opening.promise;
                        const code = "daemon_generation_changed";
                        throw new HostCallError("not_sent", "another daemon", code);
                    }
                    opening.resolve();
                    await opened.promise;
                    return new RouteHandle(7, 1);
                },
                request: async () => ({ ok: true }),
            });
            bring(asClient(client));
            const first = transport(startCheck().demandStart);
            await first.ensureConnected(soon());
            client.authenticated = null;
            await transport(startCheck(renewedId).demandStart).ensureConnected(soon());
            const generation = first.connectionGeneration;

            const calls = Promise.all([status(first, "a"), status(first, "b")]);
            calls.catch(() => undefined);
            await opening.promise;
            await Bun.sleep(5);
            opened.resolve();
            await expect(calls).resolves.toEqual([{ ok: true }, { ok: true }]);
            expect(refusals).toBe(2);
            // The transport let go of the old certificate once, for both.
            expect(first.connectionGeneration).toBe(generation + 1);
            expect(client.closeAsync).not.toHaveBeenCalled();
            expect(dials()).toHaveLength(1);
        });
    });

    test("stays open for the others where a transport disconnects while its route opens, and the call ends", async () => {
        // The route can open behind the end, or the daemon can take it back.
        for (const opens of [true, false]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const opening = Promise.withResolvers<void>();
                const opened = Promise.withResolvers<RouteHandle>();
                const { client } = servingClient({
                    routeOpen: () => {
                        opening.resolve();
                        return opened.promise;
                    },
                });
                bring(asClient(client));
                await transport().ensureConnected(soon());
                const leaving = transport();
                const call = status(leaving).catch((error: unknown) => error);
                await opening.promise;
                leaving.disconnect();
                if (opens) opened.resolve(new RouteHandle(7, 1));
                else opened.reject(new HostCallError("terminal", "the route went", "route_gone"));
                expect(await call).toMatchObject({ code: "session_closed" });
                expect(client.closeAsync).not.toHaveBeenCalled();
                expect(leaving.client).toBeNull();
                expect(dials()).toHaveLength(1);
            });
        }
    });

    test("stays open for the others where a transport closes a route of an earlier connection", async () => {
        for (const ends of ["the session", "the route"]) {
            await overOneFile(async ({ transport, bring }) => {
                const answer = Promise.withResolvers<unknown>();
                const { client } = servingClient({
                    closeRoute: async (route: RouteHandle) => {
                        throw new StaleRouteHandleError(route);
                    },
                    request: async (route: RouteHandle) =>
                        route.channel === 7 ? { ok: true } : await answer.promise,
                });
                bring(asClient(client));
                const [ending, other] = [transport(), transport()];
                expect(await status(ending)).toEqual({ ok: true });
                const waiting = status(other);
                while (other.routes.size === 0) await Bun.sleep(1);
                if (ends === "the session") ending.closeSession("s");
                else ending.forgetRoute("s", tmpdir());
                await Bun.sleep(1);
                answer.resolve({ ok: true });
                expect(await waiting).toEqual({ ok: true });
                expect(client.closeAsync).not.toHaveBeenCalled();
                // The transport keeps its own part as well: nothing failed but a route that was gone.
                expect(ending.client).toBe(asClient(client));
            });
        }
    });

    test("stays open for the others where an answer comes after the transport let go of it", async () => {
        for (const takenAgain of [false, true]) {
            await overOneFile(async ({ transport, bring }) => {
                const answer = Promise.withResolvers<unknown>();
                const request = mock((): Promise<unknown> => answer.promise);
                const { client } = servingClient({ request });
                bring(asClient(client));
                await transport().ensureConnected(soon());
                const leaving = transport();
                const call = status(leaving).catch((error: unknown) => error);
                while (request.mock.calls.length === 0) await Bun.sleep(1);
                void leaving.letGo();
                if (takenAgain) await leaving.ensureConnected(soon());
                const { lease, connectionGeneration } = leaving;
                answer.resolve({ ok: true });
                const code = "connection_changed";
                expect(await call).toMatchObject({ kind: "outcome_unknown", code });
                expect(request).toHaveBeenCalledTimes(1);
                expect(leaving.lease).toBe(lease);
                expect(leaving.connectionGeneration).toBe(connectionGeneration);
                expect(client.closeAsync).not.toHaveBeenCalled();
            });
        }
    });

    test("stays open for the others where a session closes ahead of its route", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const { client } = servingClient();
            bring(asClient(client));
            const [closing, other] = [transport(), transport()];
            for (const holder of [closing, other]) await holder.ensureConnected(soon());
            const reached = Promise.withResolvers<void>();
            const resumes = Promise.withResolvers<void>();
            closing.ensureRoute = async () => {
                reached.resolve();
                await resumes.promise;
                return {};
            };
            const call = status(closing).catch((error: unknown) => error);
            await reached.promise;
            closing.closeSession("s");
            expect(closing.client).toBeNull();
            resumes.resolve();
            expect(await call).toMatchObject({ code: "session_closed" });
            expect(client.closeAsync).not.toHaveBeenCalled();
            expect(other.client).toBe(asClient(client));
        });
    });

    test("stays open for the others where a late start check of one transport names another daemon", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const { client } = servingClient();
            bring(asClient(client));
            const second = Promise.withResolvers<void>();
            let asked = 0;
            const opened = transport(async (request) => {
                asked += 1;
                if (asked === 1) return startCheck().demandStart(request);
                await second.promise;
                return startCheck(renewedId).demandStart(request);
            });
            const [first, late] = [opened.ensureConnected(soon()), opened.ensureConnected(soon())];
            late.catch(() => undefined);
            await first;
            const other = transport(startCheck().demandStart);
            await other.ensureConnected(soon());
            second.resolve();
            const refused = await late.catch((error: unknown) => error);
            expect(refused).toMatchObject({ code: "ECONNRESET" });
            // The connection answers, so the transport keeps it for its other calls too.
            expect(opened.client).toBe(asClient(client));
            // The client has the renewed daemon next, which that late check alone has named.
            client.authenticated = { daemonId: renewedId };
            expect(await status(other)).toEqual({ ok: true });
            expect(client.closeAsync).not.toHaveBeenCalled();
        });
    });

    test("is not begun by a call whose session, or whose transport, ended during the start check", async () => {
        for (const ends of ["the session", "the transport"]) {
            await overOneFile(async ({ transport, dials }) => {
                const checked = Promise.withResolvers<void>();
                const asked = Promise.withResolvers<void>();
                const ending = transport(async (request) => {
                    asked.resolve();
                    await checked.promise;
                    return startCheck().demandStart(request);
                });
                const call = status(ending).catch((error: unknown) => error);
                await asked.promise;
                if (ends === "the session") ending.closeSession("s");
                else ending.disconnect();
                checked.resolve();
                expect(await call).toMatchObject({ code: "session_closed" });
                expect(dials()).toEqual([]);
                expect(ending.client).toBeNull();
                expect(ending.nextProbeMs).toBe(0);
            });
        }
    });

    test("is not begun by a call that waited in line when its session closed, and is by one behind the close", async () => {
        await overOneFile(async ({ transport, dials, answer, bring }) => {
            const { demandStart, asked } = startCheck();
            const closing = transport(demandStart);
            const calls = [status(closing), status(closing)].map((call) =>
                call.catch((error: unknown) => error),
            );
            await waitsForItsDial(closing);
            closing.closeSession("s");
            const first = clientOf(daemonId);
            answer(asClient(first));
            for (const call of calls) expect(await call).toMatchObject({ code: "session_closed" });
            expect(asked()).toBe(1);
            expect(dials()).toHaveLength(1);
            expect(first.closeAsync).toHaveBeenCalledTimes(1);
            expect(closing.client).toBeNull();

            bring(asClient(servingClient().client));
            expect(await status(closing)).toEqual({ ok: true });
            expect(dials()).toHaveLength(2);
        });
    });

    test("tells a call why its dial failed, and not of the pause that begins with it", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const { client } = servingClient();
            client.authenticated = { daemonId: Uint8Array.of(9) };
            bring(asClient(client));
            const opened = transport(startCheck().demandStart);
            const failed = await status(opened).catch((error: unknown) => error);
            expect(failed).toMatchObject({ code: "ECONNRESET" });
            expect(String(failed)).toContain("daemon changed");
            const paused = await status(opened).catch((error: unknown) => error);
            expect(paused).toMatchObject({ code: "EIDNARA_HOST_CONNECTION_BACKOFF" });
            expect(dials()).toHaveLength(1);
        });
    });

    test("is left with the routes of one transport closed, and is itself closed behind the last", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const closed: number[] = [];
            const { client } = servingClient({
                closeRoute: async (route: RouteHandle) => {
                    closed.push(route.channel);
                },
            });
            bring(asClient(client));
            const [leaving, last] = [transport(), transport()];
            for (const session of ["a", "b"]) await status(leaving, session);
            await status(last);
            expect([leaving.routes.size, last.routes.size]).toEqual([2, 1]);
            leaving.disconnect();
            expect(closed).toEqual([7, 8]);
            expect(client.closeAsync).not.toHaveBeenCalled();
            // The end of the connection ends its routes.
            last.disconnect();
            expect(closed).toEqual([7, 8]);
            expect(client.closeAsync).toHaveBeenCalledTimes(1);
        });
    });

    test("stays open for the others where a session closes under the call that dials", async () => {
        for (const others of [1, 0]) {
            await overOneFile(async ({ transport, dials, answer }) => {
                const client = clientOf(daemonId);
                const closing = transport();
                const call = status(closing);
                call.catch(() => undefined);
                await waitsForItsDial(closing);
                const joining = transport();
                const patient = others === 1 ? joining.ensureConnected(soon()) : undefined;
                if (patient) await waitsForItsDial(joining);
                closing.closeSession("s");
                answer(asClient(client));
                await expect(call).rejects.toMatchObject({ code: "session_closed" });
                if (patient) expect((await patient).client).toBe(asClient(client));
                expect(client.closeAsync).toHaveBeenCalledTimes(1 - others);
                expect(closing.nextProbeMs).toBe(0);
                expect(dials()).toHaveLength(1);
            });
        }
    });

    test("sends a body ahead of the call's own end or not at all, though the client waits longer for the answer", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const asked: RequestOptions[] = [];
            const { client } = servingClient({
                request: async (_route: unknown, _body: unknown, options: RequestOptions) => {
                    asked.push(options);
                    return { ok: true };
                },
            });
            bring(asClient(client));
            expect(await hurriedStatus(transport(), "s").ended).toEqual({ ok: true });
            expect(asked).toHaveLength(1);
            expect(asked[0]?.sendBy?.endMs).toBe(50);
            expect(asked[0]?.timeoutMs).toBeGreaterThan(50);
        });
    });

    test("is kept with all its routes by a call whose own time ends while its route opens", async () => {
        for (const others of [1, 0]) {
            await overOneFile(async ({ transport, bring }) => {
                const answer = Promise.withResolvers<unknown>();
                const bind = Promise.withResolvers<RouteHandle>();
                const closed: number[] = [];
                let opens = 0;
                const { client } = servingClient({
                    routeOpen: async () => {
                        opens += 1;
                        return opens === 1 ? new RouteHandle(7, 1) : await bind.promise;
                    },
                    closeRoute: async (route: RouteHandle) => {
                        closed.push(route.channel);
                    },
                    request: () => answer.promise,
                });
                bring(asClient(client));
                if (others === 1) await transport().ensureConnected(soon());
                const shared = transport();
                const patient = status(shared, "a");
                while (shared.routes.size === 0) await Bun.sleep(1);
                const { connectionGeneration } = shared;
                const hurried = hurriedStatus(shared, "b");
                while (opens < 2) await Bun.sleep(1);
                hurried.end();
                expect(await hurried.ended).toMatchObject({
                    code: "ETIMEDOUT",
                    message: expect.stringContaining("while its route opened"),
                });
                expect(shared.connectionGeneration).toBe(connectionGeneration);
                expect(closed).toEqual([]);
                // The bind that comes late is there for the session's next call.
                bind.resolve(new RouteHandle(8, 1));
                await Bun.sleep(1);
                expect(shared.routes.size).toBe(2);
                expect(closed).toEqual([]);
                answer.resolve({ ok: true });
                expect(await patient).toEqual({ ok: true });
                expect(client.closeAsync).not.toHaveBeenCalled();
            });
        }
    });

    test("is kept by a call whose own time ends before it opens a route again that the host took back", async () => {
        await overOneFile(async ({ transport, bring }) => {
            let opens = 0;
            const { client } = servingClient({
                routeOpen: async () => {
                    opens += 1;
                    throw new HostCallError("terminal", "the route went", "route_gone");
                },
            });
            bring(asClient(client));
            const shared = transport();
            const hurried = hurriedStatus(shared, "s");
            while (opens === 0) await Bun.sleep(1);
            // The opening waits now to ask again.
            hurried.end();
            expect(await hurried.ended).toMatchObject({
                code: "ETIMEDOUT",
                message: expect.stringContaining("while its route opened"),
            });
            expect(shared.client).toBe(asClient(client));
            expect(shared.connectionGeneration).toBe(0);
            expect(client.closeAsync).not.toHaveBeenCalled();
            // The opening goes on by its own budget, and ends with the connection.
            shared.disconnect();
        });
    });

    test("keeps the route of a session whose caller aborts ahead of the write with a reason that looks like a lost route", async () => {
        for (const reason of [
            Object.assign(new Error("the tool was stopped"), { code: "stale_route_handle" }),
            new HostCallError("terminal", "the tool was stopped", "unknown_channel"),
        ]) {
            await overOneFile(async ({ transport, bring }) => {
                let opens = 0;
                const { client } = servingClient({
                    routeOpen: async () => {
                        opens += 1;
                        return new RouteHandle(7, 1);
                    },
                });
                bring(asClient(client));
                const shared = transport();
                expect(await status(shared)).toEqual({ ok: true });
                const user = new AbortController();
                // The abort comes as the call takes its route, behind the last wait ahead of the write.
                const { routes } = shared;
                const taken = spyOn(routes, "get").mockImplementationOnce((key) => {
                    user.abort(reason);
                    return Map.prototype.get.call(routes, key);
                });
                const stopped = shared.call({
                    sessionId: "s",
                    projectRoot: tmpdir(),
                    method: "session.status",
                    body: { method: "session.status" },
                    signal: user.signal,
                });
                await expect(stopped).rejects.toBe(reason);
                taken.mockRestore();
                expect(await status(shared)).toEqual({ ok: true });
                expect(opens).toBe(1);
            });
        }
    });

    test("is kept by a call with time left that is told the last refusal when the opening's own time is over", async () => {
        const ends = [
            ["a wait", "module_reloading", "not now", "module_reloading"],
            ["a try without an answer", "module_reloading", "not now", "module_reloading"],
            ["a try that is not sent", "module_reloading", "not now", "module_reloading"],
            ["a wait", "route_gone", "not now", "route_refused"],
            ["a try without an answer", "route_gone", "not now", "route_refused"],
            // The words of these say what a lost route or connection says.
            ["a wait", "unknown_module", "module unknown channel is away", "route_refused"],
            ["a try without an answer", "target_unavailable", "connection closed", "route_refused"],
        ] as const;
        for (const [meets, code, words, told] of ends) {
            await overOneFile(async ({ transport, bring }) => {
                const late = Promise.withResolvers<RouteHandle>();
                const closed: number[] = [];
                let opens = 0;
                let refusals = 0;
                // The opening's time stands still until its second try ends it, so no try begins at the very end.
                let now = 0;
                const timeIsOver = async (): Promise<void> => {
                    await Bun.sleep(1);
                    now = 200;
                };
                const { client } = servingClient({
                    routeOpen: async () => {
                        opens += 1;
                        if (opens > 1 && meets === "a try that is not sent") {
                            // The wait for the answer has begun, and its timer does not hear of the end that the try finds.
                            await timeIsOver();
                            throw new HostCallError("not_sent", "too late", "deadline_expired");
                        }
                        if (opens > 1) void timeIsOver();
                        if (opens > 1 && meets === "a try without an answer")
                            return await late.promise;
                        refusals += 1;
                        throw new HostCallError("terminal", `${words}, try ${refusals}`, code);
                    },
                    closeRoute: async (route: RouteHandle) => {
                        closed.push(route.channel);
                    },
                });
                bring(asClient(client));
                const shared = transport();
                // The call takes its own thirty seconds before it first waits. Those of the opening are cut to 200 ms, and its first wait is half of them.
                const ended = status(shared).catch((error: unknown) => error);
                const { start } = Deadline;
                const cut = spyOn(Deadline, "start").mockImplementation((ms, clock) =>
                    ms === 30_000
                        ? start.call(Deadline, 200, () => now)
                        : start.call(Deadline, ms, clock),
                );
                try {
                    const error = await ended;
                    expect(error).toMatchObject({ kind: "terminal", code: told });
                    expect((error as Error).message).toEndWith(`${words}, try ${refusals}`);
                } finally {
                    cut.mockRestore();
                }
                expect([opens, refusals]).toEqual([2, meets === "a wait" ? 2 : 1]);
                expect(shared.client).toBe(asClient(client));
                expect(shared.connectionGeneration).toBe(0);
                expect(client.closeAsync).not.toHaveBeenCalled();
                // The answer to a try that was left behind brings a route that is nobody's.
                late.resolve(new RouteHandle(9, 1));
                await Bun.sleep(1);
                expect(closed).toEqual(meets === "a try without an answer" ? [9] : []);
                expect(shared.routes.size).toBe(0);
            });
        }
    }, 20_000);

    test("gets a route by a call with time left where the one that opened it ran out of its own", async () => {
        for (const meets of ["a bind that hangs", "a refusal that can pass"]) {
            await overOneFile(async ({ transport, bring }) => {
                const first = Promise.withResolvers<RouteHandle>();
                const closed: number[] = [];
                let opens = 0;
                const { client } = servingClient({
                    routeOpen: async () => {
                        opens += 1;
                        if (opens > 1) return new RouteHandle(8, 1);
                        if (meets === "a bind that hangs") return await first.promise;
                        throw new HostCallError("terminal", "no module yet", "target_unavailable");
                    },
                    closeRoute: async (route: RouteHandle) => {
                        closed.push(route.channel);
                    },
                });
                bring(asClient(client));
                const shared = transport();
                const leaves = new AbortController();
                let now = 0;
                const time = Deadline.start(50, () => now);
                const opener = shared.ensureRoute("s", tmpdir(), time, leaves.signal);
                opener.catch(() => undefined);
                while (opens === 0) await Bun.sleep(1);
                leaves.abort(new Error("the caller gave up"));
                await expect(opener).rejects.toThrow("the caller gave up");
                // Both join the opening, which goes on when the first caller's time is over.
                const joined = [1, 2].map(() => shared.ensureRoute("s", tmpdir(), soon()));
                now = 50;
                // A timer for that time would fire ahead of this one.
                await Bun.sleep(100);
                first.resolve(new RouteHandle(7, 1));
                const hangs = meets === "a bind that hangs";
                for (const { route } of (await Promise.all(joined)) as { route: RouteHandle }[]) {
                    expect(route.channel).toBe(hangs ? 7 : 8);
                }
                expect(opens).toBe(hangs ? 1 : 2);
                expect(shared.connectionGeneration).toBe(0);
                expect(closed).toEqual([]);
            });
        }
    });

    test("sends no page over the next connection behind the opening of a route that it waited for", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const request = mock(async () => ({ ok: true }));
            let opens = 0;
            const { client } = servingClient({
                routeOpen: async () => {
                    opens += 1;
                    if (opens > 1) return new RouteHandle(8, 1);
                    throw new HostCallError("terminal", "no module yet", "target_unavailable");
                },
                request,
            });
            bring(asClient(client));
            await transport().ensureConnected(soon());
            const shared = transport();
            const leaves = new AbortController();
            const opener = shared.ensureRoute("s", tmpdir(), soon(), leaves.signal);
            opener.catch(() => undefined);
            while (opens === 0) await Bun.sleep(1);
            leaves.abort(new Error("the caller gave up"));
            await expect(opener).rejects.toThrow("the caller gave up");
            const before = shared.connectionGeneration;
            const page = shared.call({
                sessionId: "s",
                projectRoot: tmpdir(),
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            });
            await Bun.sleep(1);
            // The page waits for the opening. The next daemon is noticed meanwhile, and the opening ends at its next look.
            expect(opens).toBe(1);
            client.authenticated = { daemonId: renewedId };
            expect(shared.generation).toBe(before + 1);
            expect(await page).toEqual({
                transport_status: "connection_generation_changed",
                previous_generation: before,
                current_generation: before + 1,
            });
            expect(opens).toBe(1);
            expect(request).not.toHaveBeenCalled();
            // A call that belongs to no connection goes out over the next one.
            expect(await status(shared)).toEqual({ ok: true });
        });
    });

    test("sends no page over the next connection where the page waited in line behind another call", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const answer = Promise.withResolvers<unknown>();
            const request = mock((): Promise<unknown> => answer.promise);
            const { client } = servingClient({ request });
            bring(asClient(client));
            await transport().ensureConnected(soon());
            const shared = transport();
            const first = status(shared).catch((error: unknown) => error);
            while (request.mock.calls.length === 0) await Bun.sleep(1);
            const before = shared.connectionGeneration;
            const page = shared.call({
                sessionId: "s",
                projectRoot: tmpdir(),
                method: "session.status",
                body: { method: "session.status" },
                generationSensitive: true,
            });
            client.authenticated = { daemonId: renewedId };
            expect(shared.generation).toBe(before + 1);
            answer.resolve({ ok: true });
            expect(await first).toMatchObject({ kind: "outcome_unknown" });
            expect(await page).toEqual({
                transport_status: "connection_generation_changed",
                previous_generation: before,
                current_generation: before + 1,
            });
            expect(request).toHaveBeenCalledTimes(1);
        });
    });

    test("is let go of where the daemon of a named file was replaced, and a body that belongs to it is not sent", async () => {
        for (const seen of [
            "as lost",
            "behind another holder's route",
            "behind the call's own route",
        ]) {
            for (const body of ["a body with tokens", "a page"]) {
                await overOneFile(async ({ transport, bring }) => {
                    const request = mock(async () => ({ ok: true }));
                    let opens = 0;
                    const { client } = servingClient({
                        routeOpen: async (): Promise<RouteHandle> => {
                            opens += 1;
                            if (opens > 1) client.authenticated = { daemonId: renewedId };
                            return new RouteHandle(6 + opens, 1);
                        },
                        request,
                    });
                    bring(asClient(client));
                    await transport().ensureConnected(soon());
                    const holding = transport();
                    await status(holding, "a");
                    const before = holding.connectionGeneration;
                    if (seen === "as lost") client.authenticated = null;
                    if (seen === "behind another holder's route")
                        await status(transport(), "other");
                    const sent = request.mock.calls.length;
                    // This session has no route that could turn out to be gone.
                    const answer = await holding.call({
                        sessionId: "b",
                        projectRoot: tmpdir(),
                        method: "session.status",
                        body: { method: "session.status" },
                        generationSensitive: true,
                        ...(body === "a page" ? {} : { expectedGeneration: before }),
                    });
                    expect(answer).toEqual({
                        transport_status: "connection_generation_changed",
                        previous_generation: before,
                        current_generation: before + 1,
                    });
                    expect(request).toHaveBeenCalledTimes(sent);
                    expect(client.closeAsync).not.toHaveBeenCalled();
                });
            }
        }
    });

    test("moves the generation where it is lost and no start check's id fences the next daemon", async () => {
        for (const fenced of [true, false]) {
            await overOneFile(async ({ transport, bring }) => {
                const { client } = servingClient();
                bring(asClient(client));
                const holding = transport(fenced ? startCheck().demandStart : undefined);
                await status(holding);
                const before = holding.generation;
                client.authenticated = null;
                expect(holding.generation).toBe(fenced ? before : before + 1);
            });
        }
    });

    test("is let go of once by two sessions that find it lost, and not again while it connects", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const connects = Promise.withResolvers<void>();
            let opens = 0;
            const { client } = servingClient({
                routeOpen: async (): Promise<RouteHandle> => {
                    opens += 1;
                    const channel = 6 + opens;
                    if (opens > 1) {
                        await connects.promise;
                        client.authenticated = { daemonId: renewedId };
                    }
                    return new RouteHandle(channel, 1);
                },
            });
            bring(asClient(client));
            await transport().ensureConnected(soon());
            const shared = transport();
            await status(shared, "a");
            const before = shared.connectionGeneration;
            client.authenticated = null;
            const calls = Promise.all([status(shared, "b"), status(shared, "c")]);
            calls.catch(() => undefined);
            for (let turn = 0; opens < 3 && turn < 1_000; turn += 1) await Bun.sleep(1);
            connects.resolve();
            expect(await calls).toEqual([{ ok: true }, { ok: true }]);
            expect(opens).toBe(3);
            expect(shared.connectionGeneration).toBe(before + 1);
            expect(client.closeAsync).not.toHaveBeenCalled();
            expect(dials()).toHaveLength(1);
            // It has met the next daemon by then, and notices the end of that one too.
            client.authenticated = null;
            expect(shared.generation).toBe(before + 2);
        });
    });

    test("is let go of where a route proves that it is lost, and no body of its time goes to the next daemon", async () => {
        for (const finds of ["the end of a session", "the end of a route", "a call"]) {
            await overOneFile(async ({ transport, bring }) => {
                const answered: number[] = [];
                const refused: RouteHandle[] = [];
                let lost = false;
                const { client } = servingClient({
                    closeRoute: async (route: RouteHandle) => {
                        throw new StaleRouteHandleError(route);
                    },
                    request: async (route: RouteHandle): Promise<{ ok: boolean }> => {
                        if (lost) {
                            // The client sees the end of its connection with the request that fails by it.
                            client.authenticated = null;
                            refused.push(route);
                            throw new StaleRouteHandleError(route);
                        }
                        answered.push(route.channel);
                        return { ok: true };
                    },
                });
                bring(asClient(client));
                await transport().ensureConnected(soon());
                const holding = transport();
                expect(await status(holding)).toEqual({ ok: true });
                const before = holding.connectionGeneration;
                const cached = [...holding.routes.values()].map(({ route }) => route);
                const call = (sessionId: string, more: object) =>
                    holding.call({
                        sessionId,
                        projectRoot: tmpdir(),
                        method: "session.status",
                        body: { method: "session.status" },
                        ...more,
                    });
                lost = true;
                if (finds !== "a call") client.authenticated = null;
                if (finds === "the end of a session") holding.closeSession("s");
                else if (finds === "the end of a route") holding.forgetRoute("s", tmpdir());
                else {
                    expect(await call("s", { generationSensitive: true })).toMatchObject({
                        previous_generation: before,
                        current_generation: before + 1,
                    });
                }
                await Bun.sleep(1);
                expect(holding.connectionGeneration).toBe(before + 1);
                // The request went out by the route that the first one had.
                expect(refused.map((route) => route === cached[0])).toEqual(
                    finds === "a call" ? [true] : [],
                );
                // A session without a route finds the renewed daemon with a body that holds tokens of the old one.
                expect(await call("another", { expectedGeneration: before })).toMatchObject({
                    transport_status: "connection_generation_changed",
                });
                expect(client.authenticated).toEqual({ daemonId: renewedId });
                expect(answered).toEqual([7]);
                expect(client.closeAsync).not.toHaveBeenCalled();
            });
        }
    });

    test("is given up for its unchecked daemon also where the call whose route met it has left", async () => {
        for (const checked of [false, true]) {
            await overOneFile(async ({ transport, bring }) => {
                const meets = Promise.withResolvers<void>();
                const routeOpen = mock(async (): Promise<RouteHandle> => {
                    await meets.promise;
                    client.authenticated = { daemonId: renewedId };
                    const code = "daemon_generation_changed";
                    throw new HostCallError("not_sent", "another daemon", code);
                });
                const { client } = servingClient({ routeOpen });
                const { client: next } = servingClient();
                next.authenticated = { daemonId: renewedId };
                bring(asClient(client), asClient(next));
                const { demandStart } = startCheck();
                const [idle, calling] = [transport(demandStart), transport(demandStart)];
                await idle.ensureConnected(soon());
                await calling.ensureConnected(soon());
                client.authenticated = null;
                if (checked) {
                    await transport(startCheck(renewedId).demandStart).ensureConnected(soon());
                }
                const leaves = new AbortController();
                const left = calling.call({
                    sessionId: "s",
                    projectRoot: tmpdir(),
                    method: "session.status",
                    body: { method: "session.status" },
                    signal: leaves.signal,
                });
                left.catch(() => undefined);
                while (routeOpen.mock.calls.length === 0) await Bun.sleep(1);
                leaves.abort(new Error("the caller gave up"));
                await expect(left).rejects.toThrow("the caller gave up");
                expect(client.closeAsync).not.toHaveBeenCalled();
                meets.resolve();
                await Bun.sleep(1);
                expect(client.closeAsync).toHaveBeenCalledTimes(checked ? 0 : 1);
                if (checked) return;
                // The daemon has one place, which the old client held.
                const full: ManagedDemandStart = async () =>
                    client.isClosed
                        ? await startCheck(renewedId).demandStart({} as never)
                        : { ok: false, reason: "harness_unavailable", storage: null };
                expect(await status(transport(full))).toEqual({ ok: true });
            });
        }
    });

    test("stays open for a holder without a start check where a managed transport meets a daemon that no check has named", async () => {
        for (const held of [true, false]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const meets = Promise.withResolvers<void>();
                const answer = Promise.withResolvers<unknown>();
                const request = mock((): Promise<unknown> => answer.promise);
                const routeOpen = mock(
                    async (
                        _target: unknown,
                        _identity: unknown,
                        options: { expectedDaemonId?: Uint8Array },
                    ): Promise<RouteHandle> => {
                        const isManaged = sameDaemonId(options.expectedDaemonId, daemonId);
                        if (isManaged) await meets.promise;
                        client.authenticated = { daemonId: renewedId };
                        if (!isManaged) return new RouteHandle(7, 1);
                        const code = "daemon_generation_changed";
                        throw new HostCallError("not_sent", "another daemon", code);
                    },
                );
                const { client } = servingClient({ routeOpen, request });
                bring(asClient(client));
                const { demandStart } = startCheck();
                const managed = transport(demandStart);
                await managed.ensureConnected(soon());
                client.authenticated = null;
                const leaves = new AbortController();
                const left = managed.call({
                    sessionId: "s",
                    projectRoot: tmpdir(),
                    method: "session.status",
                    body: { method: "session.status" },
                    signal: leaves.signal,
                });
                left.catch(() => undefined);
                while (routeOpen.mock.calls.length === 0) await Bun.sleep(1);
                const written = held ? status(transport()) : undefined;
                while (held && request.mock.calls.length === 0) await Bun.sleep(1);
                leaves.abort(new Error("the caller gave up"));
                await expect(left).rejects.toThrow("the caller gave up");
                meets.resolve();
                await Bun.sleep(1);
                expect(managed.client).toBeNull();
                expect(client.closeAsync).toHaveBeenCalledTimes(held ? 0 : 1);
                if (!held) return;

                // A dial for the old daemon is handed the same client again, and ends.
                await expect(managed.ensureConnected(soon())).rejects.toMatchObject({
                    code: "ECONNRESET",
                });
                expect(client.closeAsync).not.toHaveBeenCalled();
                answer.resolve({ ok: true });
                expect(await written).toEqual({ ok: true });
                expect(dials()).toHaveLength(1);
            });
        }
    });

    test("is kept where a session closes ahead of its route, for the route of another one that has no call under way", async () => {
        for (const other of ["is open", "opens on without its caller"]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const opens = Promise.withResolvers<void>();
                const routeOpen = mock(async (): Promise<RouteHandle> => {
                    await opens.promise;
                    return new RouteHandle(7, 1);
                });
                const { client } = servingClient({ routeOpen });
                bring(asClient(client));
                const check = Promise.withResolvers<void>();
                let asked = 0;
                const shared = transport(async (request) => {
                    asked += 1;
                    if (asked === 1) await check.promise;
                    return startCheck().demandStart(request);
                });
                const closing = status(shared, "a").catch((error: unknown) => error);
                while (asked === 0) await Bun.sleep(1);
                const leaves = new AbortController();
                const left = shared
                    .call({
                        sessionId: "b",
                        projectRoot: tmpdir(),
                        method: "session.status",
                        body: { method: "session.status" },
                        signal: leaves.signal,
                    })
                    .catch((error: unknown) => error);
                while (routeOpen.mock.calls.length === 0) await Bun.sleep(1);
                if (other === "is open") opens.resolve();
                else leaves.abort(new Error("the caller gave up"));
                await left;
                const { lease, connectionGeneration } = shared;
                shared.closeSession("a");
                expect(shared.lease).toBe(lease);
                check.resolve();
                expect(await closing).toMatchObject({ code: "session_closed" });
                opens.resolve();
                expect(await status(shared, "b")).toEqual({ ok: true });
                expect(routeOpen).toHaveBeenCalledTimes(1);
                expect(shared.connectionGeneration).toBe(connectionGeneration);
                expect(client.closeAsync).not.toHaveBeenCalled();
                expect(dials()).toHaveLength(1);
            });
        }
    });

    test("is not shared by a call whose start check named another daemon than its own did", async () => {
        for (const [incumbent, again, generationSensitive] of [
            ["answers", daemonId, false],
            ["answers", daemonId, true],
            ["answers", renewedId, false],
            ["is being dialed", daemonId, false],
            ["has lost its daemon", renewedId, false],
        ] as const) {
            await overOneFile(async ({ transport, dials, bring, answer }) => {
                const reply = Promise.withResolvers<unknown>();
                const fences: (Uint8Array | undefined)[] = [];
                const { client } = servingClient({
                    routeOpen: async (
                        _target: unknown,
                        _identity: unknown,
                        options: { expectedDaemonId?: Uint8Array },
                    ): Promise<RouteHandle> => {
                        client.authenticated ??= { daemonId: renewedId };
                        fences.push(options.expectedDaemonId);
                        return new RouteHandle(6 + fences.length, 1);
                    },
                    request: (
                        _route: unknown,
                        _body: unknown,
                        options: { expectedDaemonId?: Uint8Array },
                    ): Promise<unknown> => {
                        fences.push(options.expectedDaemonId);
                        return reply.promise;
                    },
                });
                if (incumbent !== "is being dialed") {
                    bring(asClient(client));
                    await transport(startCheck().demandStart).ensureConnected(soon());
                    // The process holds the client already, so only a lost one has these two ask for themselves.
                    client.authenticated = null;
                }
                const checks = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
                const named = [daemonId, renewedId, again];
                let asked = 0;
                const shared = transport(async () => {
                    const authenticatedDaemonId = named[asked] as Uint8Array;
                    asked += 1;
                    await checks[asked - 1]?.promise;
                    return { ok: true, reason: "running", storage: "ready", authenticatedDaemonId };
                });
                const lost = incumbent === "has lost its daemon";
                const first = lost ? shared.ensureConnected(soon()) : status(shared, "a");
                const second = shared.call({
                    sessionId: "b",
                    projectRoot: tmpdir(),
                    method: "session.status",
                    body: { method: "session.status" },
                    generationSensitive,
                });
                let ended = false;
                void second
                    .catch(() => undefined)
                    .finally(() => {
                        ended = true;
                    });
                while (asked < 2) await Bun.sleep(1);
                if (!lost) client.authenticated = { daemonId };
                checks[0]?.resolve();
                if (incumbent === "is being dialed") await waitsForItsDial(shared);
                else if (lost) await first;
                while (incumbent === "answers" && fences.length < 2) await Bun.sleep(1);
                const { connectionGeneration } = shared;
                checks[1]?.resolve();
                await Bun.sleep(1);
                answer(asClient(client));
                const runs = lost || again === daemonId;
                // The route and the request of each call that runs.
                const sentFor = lost ? [renewedId, renewedId] : Array(runs ? 4 : 2).fill(daemonId);
                while (!ended && fences.length < (lost ? 2 : 4)) await Bun.sleep(1);
                reply.resolve({ ok: true });
                if (runs) expect(await second).toEqual({ ok: true });
                else await expect(second).rejects.toMatchObject({ code: "ECONNRESET" });
                // A connection that answers keeps its request, and the second call runs on that connection only where the new check
                // names its daemon. A lost connection is let go of, and the call goes to the daemon that the new check names.
                if (!lost) expect(await first).toEqual({ ok: true });
                expect(fences).toEqual(sentFor);
                expect(asked).toBe(3);
                expect(shared.connectionGeneration - connectionGeneration).toBe(lost ? 1 : 0);
                expect(client.closeAsync).not.toHaveBeenCalled();
                expect(dials()).toHaveLength(1);
            });
        }
    });

    /** A transport on which the call of session "a" has begun a dial for the old daemon, and the one of "b", whose check named the renewed daemon, waits for that dial. */
    async function waitsForARenewedDaemon(
        { transport }: OneFile,
        second: (shared: TransportInternals) => Promise<unknown>,
    ) {
        const checks = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
        let asked = 0;
        const shared = transport(async () => {
            const authenticatedDaemonId = asked === 0 ? daemonId : renewedId;
            asked += 1;
            await checks[asked - 1]?.promise;
            return { ok: true, reason: "running", storage: "ready", authenticatedDaemonId };
        });
        const calls = [status(shared, "a"), second(shared)].map((call) =>
            call.catch((error: unknown) => error),
        );
        while (asked < 2) await Bun.sleep(1);
        checks[0]?.resolve();
        await waitsForItsDial(shared);
        checks[1]?.resolve();
        await Bun.sleep(1);
        return { shared, calls, asked: () => asked };
    }

    test("is given up where the only call that its daemon was named to is over, also in the turn in which the dial settles", async () => {
        for (const over of ["has left", "is aborted", "has no time left", "has no session"]) {
            await overOneFile(async (one) => {
                const { client } = servingClient();
                client.authenticated = { daemonId: renewedId };
                const leaves = new AbortController();
                let end = (): void => leaves.abort(new Error("the caller gave up"));
                const { shared, calls } = await waitsForARenewedDaemon(one, (transport) => {
                    if (over === "has no time left") {
                        const hurried = hurriedStatus(transport, "b");
                        end = hurried.end;
                        return hurried.ended;
                    }
                    return transport.call({
                        sessionId: "b",
                        projectRoot: tmpdir(),
                        method: "session.status",
                        body: { method: "session.status" },
                        signal: leaves.signal,
                    });
                });
                if (over === "has no session") shared.closeSession("b");
                else end();
                if (over === "has left") await calls[1];
                one.answer(asClient(client));
                expect(await calls[0]).toMatchObject({ code: "ECONNRESET" });
                expect(await calls[1]).toBeInstanceOf(Error);
                expect(client.closeAsync).toHaveBeenCalledTimes(1);
                expect(shared.nextProbeMs).toBeGreaterThan(performance.now());
                expect(shared.waitingChecks).toHaveLength(0);
                expect(one.dials()).toHaveLength(1);
            });
        }
    });

    test("opens no route for a call that is aborted in the turn in which it gets the connection", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const routeOpen = mock(async () => new RouteHandle(7, 1));
            const { client } = servingClient({ routeOpen });
            bring(asClient(client));
            const shared = transport();
            const leaves = new AbortController();
            const ensureConnected = shared.ensureConnected.bind(shared);
            shared.ensureConnected = async (...args) => {
                const connection = await ensureConnected(...args);
                leaves.abort(new Error("the instance of the call has ended"));
                return connection;
            };
            const left = shared.call({
                sessionId: "s",
                projectRoot: tmpdir(),
                method: "session.status",
                body: { method: "session.status" },
                signal: leaves.signal,
            });
            await expect(left).rejects.toThrow("the instance of the call has ended");
            await Bun.sleep(1);
            expect(routeOpen).not.toHaveBeenCalled();

            // Another caller of the same session takes the connection and opens it.
            shared.ensureConnected = ensureConnected;
            expect(await status(shared)).toEqual({ ok: true });
            expect(routeOpen).toHaveBeenCalledTimes(1);
            expect(dials()).toHaveLength(1);
        });
    });

    test("is kept where it has the daemon that the check of a waiting call named, and the call that began the dial asks anew", async () => {
        for (const dial of ["is its own", "is another holder's", "is that of one that has left"]) {
            await overOneFile(async (one) => {
                const { transport, dials, answer } = one;
                const sent: [session: string, fence: Uint8Array | undefined, asked: number][] = [];
                let asked = (): number => 0;
                const { client } = servingClient({
                    routeOpen: async (
                        _target: unknown,
                        identity: { session: string },
                        options: { expectedDaemonId?: Uint8Array },
                    ): Promise<RouteHandle> => {
                        sent.push([identity.session, options.expectedDaemonId, asked()]);
                        return new RouteHandle(6 + sent.length, 1);
                    },
                });
                client.authenticated = { daemonId: renewedId };
                const holder = transport();
                if (dial !== "is its own") {
                    holder.ensureConnected(soon()).catch(() => undefined);
                    await waitsForItsDial(holder);
                }
                const waiting = await waitsForARenewedDaemon(one, (own) => status(own, "b"));
                const { shared, calls } = waiting;
                asked = waiting.asked;
                // It has no start check, and lets go as the dial settles, ahead of the look at the daemon. So where that
                // look counts the first call's check alone, nobody keeps the client open.
                if (dial === "is that of one that has left") holder.disconnect();
                answer(asClient(client));
                expect(await Promise.all(calls)).toEqual([{ ok: true }, { ok: true }]);
                // The first one runs only behind a third check, its own second.
                expect(asked()).toBe(3);
                expect(sent.map(([session, fence]) => [session, fence])).toEqual(
                    expect.arrayContaining([
                        ["a", renewedId],
                        ["b", renewedId],
                    ]),
                );
                expect(sent).toHaveLength(2);
                expect(sent.find(([session]) => session === "a")?.[2]).toBe(3);
                expect(client.closeAsync).not.toHaveBeenCalled();
                expect(shared.connectionGeneration).toBe(0);
                expect(shared.nextProbeMs).toBe(0);
                // The process counts the daemon as checked, so another transport takes the connection without a check of its own.
                const next = startCheck(renewedId);
                await transport(next.demandStart).ensureConnected(soon());
                expect(next.asked()).toBe(0);
                expect(shared.waitingChecks).toHaveLength(0);
                expect(dials()).toHaveLength(1);
            });
        }
    });

    test("counts one failed connect once where a second dial of the transport waited for it too", async () => {
        const late = Object.assign(new Error("connection file snapshot deadline expired"), {
            name: "ConnectionFileError",
            code: "deadline_expired",
        });
        for (const failure of [late, new Error("the daemon closed the setup")]) {
            await overOneFile(async ({ transport, dials, refuse }) => {
                const shared = transport();
                const closed = status(shared, "a").catch((error: unknown) => error);
                await waitsForItsDial(shared);
                shared.closeSession("a");
                const next = shared.ensureConnected(soon());
                next.catch(() => undefined);
                await waitsForItsDial(shared);
                refuse(failure);
                await expect(next).rejects.toBe(failure);
                expect(await closed).toMatchObject({ code: "session_closed" });
                expect(dials()).toHaveLength(1);
                // One expiry begins no pause, and one other failure begins the first and shortest.
                const pause = shared.nextProbeMs - performance.now();
                if (failure === late) expect(shared.nextProbeMs).toBe(0);
                else expect(pause > 0 && pause <= 1_000).toBe(true);
            });
        }
    });

    test("asks a daemon of another build that the user's file names for no route, and reports it", async () => {
        for (const wireDigest of [undefined, "0".repeat(64)]) {
            await overOneFile(async ({ transport, bring }) => {
                const routeOpen = mock(async () => new RouteHandle(7, 1));
                const hostStatus = async () => ({ health: "ok", metrics: {}, wireDigest });
                const client = clientOf(daemonId, { routeOpen, hostStatus });
                bring(asClient(client));
                const onForeignDaemon = mock(() => {});
                const named = transport();
                named.demandStart = createLazyManagedDemandStart({
                    declaringModuleUrl: import.meta.url,
                    parentPackageName: "@eidnara/opencode",
                    onForeignDaemon,
                });
                await expect(status(named)).rejects.toMatchObject({
                    code: "incompatible_daemon",
                });
                expect(onForeignDaemon).toHaveBeenCalledTimes(1);
                expect(routeOpen).not.toHaveBeenCalled();
                expect(client.closeAsync).toHaveBeenCalledTimes(1);
                await expect(status(named)).rejects.toMatchObject({
                    code: "EIDNARA_HOST_CONNECTION_BACKOFF",
                });
            });
        }
    });

    test("reports the user's connection file that is not there, and no other file that fails", async () => {
        const directory = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-named-file-"));
        const file = (name: string, content?: string, mode = 0o600): string => {
            const path = join(directory, name);
            if (content === undefined) return path;
            writeFileSync(path, content);
            chmodSync(path, mode);
            return path;
        };
        const publication = JSON.stringify({
            setup_socket: join(directory, "gone.sock"),
            key: Array.from({ length: 32 }, () => 7),
            daemon_id: Array.from({ length: 16 }, () => 9),
            pid: 4_242,
            daemon_ver: "eidnara-host/0.1.0",
        });
        const cases: [string, string, boolean, string?][] = [
            ["absent", file("absent.json"), true, "not_found"],
            [
                "in a directory that is absent",
                join(directory, "none", "host.json"),
                true,
                "not_found",
            ],
            ["of a daemon that is gone", file("gone.json", publication), false],
            [
                "refused for its mode",
                file("open.json", publication, 0o644),
                false,
                "insecure_permissions",
            ],
            ["no publication", file("empty.json", "{}"), false],
        ];
        try {
            for (const [name, connectionFile, isAbsent, code] of cases) {
                const reported: string[] = [];
                const check = startCheck().demandStart;
                const demandStart = Object.assign(check, {
                    reportAbsentConnectionFile: (path: string) => reported.push(path),
                });
                const named = internals(new HostModuleTransport({ connectionFile, demandStart }));
                await expect(status(named)).rejects.toMatchObject(code ? { code } : {});
                expect([name, reported]).toEqual([name, isAbsent ? [connectionFile] : []]);

                const managed = internals(new HostModuleTransport({ demandStart }));
                managed.connectionFile = connectionFile;
                await expect(status(managed)).rejects.toThrow();
                expect([name, reported.length]).toEqual([name, isAbsent ? 1 : 0]);
            }
        } finally {
            closeProcessHostClients();
            rmSync(directory, { recursive: true, force: true });
        }
    });

    test("dials the user's connection file again half a minute behind any failed dial, as its notice says", async () => {
        const directory = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-named-pause-"));
        let now = 1_000;
        const clock = spyOn(performance, "now").mockImplementation(() => now);
        try {
            const named = internals(
                new HostModuleTransport({
                    connectionFile: join(directory, "absent.json"),
                    demandStart: startCheck().demandStart,
                }),
            );
            // The pause doubles from a second, so eight failed dials reach its longest.
            for (let failed = 0; failed < 8; failed++) {
                await expect(status(named)).rejects.toMatchObject({ code: "not_found" });
                await expect(status(named)).rejects.toMatchObject({
                    code: "EIDNARA_HOST_CONNECTION_BACKOFF",
                });
                now += 30_000;
            }
        } finally {
            clock.mockRestore();
            closeProcessHostClients();
            rmSync(directory, { recursive: true, force: true });
        }
    });

    test("asks for no route where the question for the build fails, and names no other build", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const routeOpen = mock(async () => new RouteHandle(7, 1));
            const hostStatus = async () => {
                throw new HostCallError("terminal", "refused", "server_busy");
            };
            bring(asClient(clientOf(daemonId, { routeOpen, hostStatus })));
            const named = transport();
            const reportForeignDaemon = mock(() => {});
            named.demandStart = Object.assign(startCheck().demandStart, { reportForeignDaemon });
            await expect(status(named)).rejects.toMatchObject({ code: "server_busy" });
            expect(routeOpen).not.toHaveBeenCalled();
            expect(reportForeignDaemon).not.toHaveBeenCalled();
        });
    });

    test("opens a route on the daemon alone that named this build", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const routeOpen = mock(async (..._args: unknown[]) => new RouteHandle(7, 1));
            const { client } = servingClient({ routeOpen });
            bring(asClient(client));
            await transport().ensureConnected(soon());
            client.authenticated = null;
            const questions: unknown[] = [];
            client.hostStatus = async (options?: unknown) => {
                questions.push(options);
                // Another daemon takes the place while the second answer is read.
                const daemonId = questions.length === 1 ? renewedId : Uint8Array.of(3);
                client.authenticated = { daemonId };
                return ownBuildStatus();
            };
            await status(transport());
            // The word is asked of the daemon that authenticated, and the route of the daemon that named the word.
            expect(questions[1]).toMatchObject({ expectedDaemonId: renewedId });
            expect(routeOpen.mock.calls[0]?.[2]).toMatchObject({ expectedDaemonId: renewedId });
        });
    });

    test("reads the capture queue over the connection that stands, and says nothing where that fails or is late", async () => {
        for (const isManaged of [true, false]) {
            await overOneFile(async ({ transport, bring, dials }) => {
                const { demandStart, asked } = startCheck();
                const shared = transport(isManaged ? demandStart : undefined);
                expect(await shared.captureQueue()).toBeUndefined();
                expect([dials().length, asked()]).toEqual([0, 0]);
                const { client } = servingClient();
                bring(asClient(client));
                await status(shared);
                const questions: unknown[] = [];
                const answer = async (memory_capture: unknown) => {
                    client.hostStatus = async (options?: unknown) => {
                        questions.push(options);
                        const context = { status: "ok", metrics: { memory_capture } };
                        return {
                            ...(await ownBuildStatus()),
                            metrics: { components: { context } },
                        };
                    };
                    return shared.captureQueue();
                };
                expect(await answer(CAPTURE_QUEUE)).toEqual(CAPTURE_QUEUE);
                expect(await answer(undefined)).toBeUndefined();
                expect(await answer({ ...CAPTURE_QUEUE, paused: -1 })).toBeUndefined();
                const question = { timeoutMs: 500, expectedDaemonId: daemonId };
                expect(questions).toEqual([question, question, question]);
                client.authenticated = null;
                expect(await answer(CAPTURE_QUEUE)).toBeUndefined();
                expect(questions).toHaveLength(3);
                client.authenticated = { daemonId };
                client.hostStatus = async () => {
                    throw new HostCallError("not_sent", "no answer in time", "deadline_expired");
                };
                expect(await shared.captureQueue()).toBeUndefined();
            });
        }
        const made = createHostModuleClient("/tmp/unused-eidnara-host.json");
        const read = spyOn(HostModuleTransport.prototype, "captureQueue");
        try {
            read.mockResolvedValue(CAPTURE_QUEUE);
            expect(await made.captureQueue?.()).toEqual(CAPTURE_QUEUE);
        } finally {
            read.mockRestore();
            made.end();
        }
    });

    test("opens no route for a session that closed while the daemon was asked for its build", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const routeOpen = mock(async () => new RouteHandle(7, 1));
            const asked = Promise.withResolvers<void>();
            const answers = Promise.withResolvers<void>();
            const hostStatus = async () => {
                asked.resolve();
                await answers.promise;
                return ownBuildStatus();
            };
            bring(asClient(clientOf(daemonId, { routeOpen, hostStatus })));
            const shared = transport();
            const closing = status(shared, "a").catch((error: unknown) => error);
            await asked.promise;
            shared.closeSession("a");
            answers.resolve();
            expect(await closing).toMatchObject({ code: "session_closed" });
            await Bun.sleep(1);
            expect(routeOpen).not.toHaveBeenCalled();
        });
    });

    // A process that stands still while the connection file is read lets the time of that dial run out.
    test("is dialed once more for the calls whose dial ran out over the connection file, and no third time", async () => {
        const late = Object.assign(new Error("connection file snapshot deadline expired"), {
            name: "ConnectionFileError",
            code: "deadline_expired",
        });
        const connect = spyOn(HostClient, "connect");
        try {
            for (const failing of [1, 2]) {
                let dials = 0;
                const sent: string[] = [];
                connect.mockImplementation(async () => {
                    dials += 1;
                    if (dials <= failing) throw late;
                    return {
                        ...ownBuild,
                        isClosed: false,
                        closeAsync: async () => {},
                        closeRoute: async () => {},
                        routeOpen: async () => ({ channel: 7, epoch: 1 }),
                        request: async (_route: RouteHandle, { method }: { method: string }) => {
                            sent.push(method);
                            return { method };
                        },
                    } as unknown as HostClient;
                });
                const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
                const transport = internals(new HostModuleTransport(connectionFile));
                const calls = (["memory.capture.next", "transform.boundary"] as const).map(
                    (method) =>
                        transport
                            .call({
                                sessionId: "s",
                                projectRoot: tmpdir(),
                                method,
                                body: { method },
                            })
                            .catch((error: unknown) => error),
                );
                const answers = await Promise.all(calls);
                expect(dials).toBe(2);
                if (failing === 1) {
                    expect(sent).toEqual(["memory.capture.next", "transform.boundary"]);
                    expect(answers).toEqual(sent.map((method) => ({ method })));
                } else expect(answers).toEqual([late, late]);
                transport.end();
            }
        } finally {
            connect.mockRestore();
        }
    });

    test("is dialed on for a session whose neighbour closed while both waited, and not where both closed", async () => {
        for (const waits of ["for the start check", "for the dial"]) {
            for (const closes of [["a"], ["a", "b"]]) {
                await overOneFile(async ({ transport, dials, answer }) => {
                    const checks = Promise.withResolvers<void>();
                    const { demandStart, asked } = startCheck();
                    const shared = transport(async (request) => {
                        const outcome = await demandStart(request);
                        await checks.promise;
                        return outcome;
                    });
                    const calls = ["a", "b"].map((sessionId) =>
                        status(shared, sessionId).catch((error: unknown) => error),
                    );
                    while (asked() < 2) await Bun.sleep(1);
                    if (waits === "for the dial") {
                        checks.resolve();
                        await waitsForItsDial(shared);
                    }
                    for (const sessionId of closes) shared.closeSession(sessionId);
                    checks.resolve();
                    const { client } = servingClient();
                    answer(asClient(client));
                    const [closed, other] = await Promise.all(calls);
                    expect(closed).toMatchObject({ code: "session_closed" });
                    if (closes.length === 1) expect(other).toEqual({ ok: true });
                    else expect(other).toMatchObject({ code: "session_closed" });
                    await Bun.sleep(1);
                    expect(asked()).toBe(2);
                    expect(shared.connectionGeneration > 0).toBe(closes.length === 2);
                    expect(shared.client).toBe(closes.length === 1 ? asClient(client) : null);
                    const dialed = closes.length === 1 || waits === "for the dial";
                    expect(dials()).toHaveLength(dialed ? 1 : 0);
                    expect(client.closeAsync).toHaveBeenCalledTimes(
                        closes.length === 2 && dialed ? 1 : 0,
                    );
                    expect(shared.nextProbeMs).toBe(0);
                });
            }
        }
    });

    test("begins behind the close of a client before it, for a while, and at once where the process holds one", async () => {
        for (const ends of [true, false]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const closes = Promise.withResolvers<void>();
                const first = clientOf(daemonId, { closeAsync: mock(() => closes.promise) });
                const second = clientOf(daemonId);
                bring(asClient(first), asClient(second));
                const leaving = transport();
                await leaving.ensureConnected(soon());
                leaving.disconnect();
                const asked = performance.now();
                const survivor = transport().ensureConnected(soon());
                await Bun.sleep(20);
                expect(dials()).toHaveLength(1);
                if (ends) closes.resolve();
                expect((await survivor).client).toBe(asClient(second));
                // A close that waits for a route of its own does not hold up a call for its seconds.
                if (!ends) expect(performance.now() - asked).toBeGreaterThan(200);
                expect(dials()).toHaveLength(2);
                // The process holds a client now, so nobody waits for the close of one with other options.
                bring(asClient(clientOf(daemonId, { closeAsync: () => closes.promise })));
                const { connectionFile } = leaving;
                const other = leaseProcessHostClient({ connectionFile, requestTimeoutMs: 1 });
                await other.client;
                void other.release();
                const joins = transport().ensureConnected(Deadline.start(100));
                expect((await joins).client).toBe(asClient(second));
                closes.resolve();
            });
        }
    });

    test("begins behind a close that began during the start check", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const closes = Promise.withResolvers<void>();
            const checks = Promise.withResolvers<void>();
            const { demandStart, asked } = startCheck();
            const first = clientOf(daemonId, { closeAsync: mock(() => closes.promise) });
            const second = clientOf(daemonId);
            bring(asClient(first), asClient(second));
            const leaving = transport(demandStart);
            await leaving.ensureConnected(soon());
            first.authenticated = null;
            const survivor = transport(async (request) => {
                const outcome = await demandStart(request);
                await checks.promise;
                return outcome;
            }).ensureConnected(soon());
            while (asked() < 2) await Bun.sleep(1);
            leaving.disconnect();
            checks.resolve();
            await Bun.sleep(20);
            expect(dials()).toHaveLength(1);
            closes.resolve();
            expect((await survivor).client).toBe(asClient(second));
            expect(dials()).toHaveLength(2);
        });
    });

    /** A transport whose dial waits for an old client to close, while another client begins to close. `ends[0]` ends the first close and `ends[1]` the second. */
    async function dialsBehindTwoCloses({ transport, bring }: OneFile, dial: "first" | "second") {
        const closes = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
        const [old, other] = closes.map(({ promise }) =>
            clientOf(daemonId, { closeAsync: mock(() => promise) }),
        ) as [ReturnType<typeof clientOf>, ReturnType<typeof clientOf>];
        const next = clientOf(renewedId);
        bring(asClient(old), asClient(other), asClient(next));
        const leaving = transport(startCheck().demandStart);
        await leaving.ensureConnected(soon());
        const { connectionFile } = leaving;
        const another = leaseProcessHostClient({ connectionFile, requestTimeoutMs: 1 });
        await another.client;
        // The first dial meets a client without a connection. The second dial follows where the client has a daemon that no
        // start check has named, so that the dial gives the client up.
        old.authenticated = dial === "first" ? null : { daemonId: Uint8Array.of(8) };
        const checks = Promise.withResolvers<void>();
        const { demandStart, asked } = startCheck(renewedId);
        const dialing = transport(async (request) => {
            const outcome = await demandStart(request);
            await checks.promise;
            return outcome;
        });
        const call = dialing.ensureConnected(Deadline.start(1_000));
        call.catch(() => undefined);
        while (asked() === 0) await Bun.sleep(1);
        // Both clients are disowned, so the dial waits until each close has ended.
        if (dial === "first") void leaving.letGo("disown");
        checks.resolve();
        await waitsForItsDial(dialing);
        while (old.closeAsync.mock.calls.length === 0) await Bun.sleep(1);
        void another.disown();
        const ends = closes.map(
            ({ resolve }) =>
                () =>
                    resolve(),
        ) as [() => void, () => void];
        return { dialing, call, ends, next: asClient(next) };
    }

    test("begins behind each close that comes while it waits for one, ahead of its first dial and of its second", async () => {
        for (const dial of ["first", "second"] as const) {
            await overOneFile(async (one) => {
                const { call, ends, next } = await dialsBehindTwoCloses(one, dial);
                ends[0]();
                await Bun.sleep(20);
                expect(one.dials()).toHaveLength(2);
                ends[1]();
                expect((await call).client).toBe(next);
                expect(one.dials()).toHaveLength(3);
            });
        }
    });

    test("is dialed for a new call where its transport disconnected in such a wait, and the old call ends at once", async () => {
        for (const dial of ["first", "second"] as const) {
            await overOneFile(async (one) => {
                const { dialing, call, ends, next } = await dialsBehindTwoCloses(one, dial);
                dialing.disconnect();
                const behind = dialing.ensureConnected(soon());
                behind.catch(() => undefined);
                ends[0]();
                await expect(call).rejects.toMatchObject({ code: "ECONNRESET" });
                expect(one.dials()).toHaveLength(2);
                ends[1]();
                expect((await behind).client).toBe(next);
                expect(one.dials()).toHaveLength(3);
            });
        }
    });

    test("waits for the close of a client that it gave up no longer than its caller or its connection stays", async () => {
        for (const [ends, told] of [
            ["the time", "while it waited for the daemon connection"],
            ["the caller", "the caller gave up"],
            ["the connection", "let go of its connection"],
        ] as const) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const closes = Promise.withResolvers<void>();
                const { client } = servingClient({ closeAsync: mock(() => closes.promise) });
                const { client: next } = servingClient();
                bring(asClient(client), asClient(next));
                const { demandStart, asked } = startCheck();
                await transport(demandStart).ensureConnected(soon());
                const holding = transport(demandStart);
                await holding.ensureConnected(soon());
                // No start check has named the daemon that the client has now.
                client.authenticated = { daemonId: renewedId };
                await expect(holding.ensureConnected(Deadline.start(0))).rejects.toThrow();
                expect(client.closeAsync).toHaveBeenCalledTimes(1);

                const waiting = transport(demandStart);
                const leaves = new AbortController();
                let now = 0;
                const time = Deadline.start(20, () => now);
                const call = waiting.ensureConnected(time, leaves.signal);
                call.catch(() => undefined);
                await Bun.sleep(1);
                if (ends === "the time") now = 20;
                else if (ends === "the caller") leaves.abort(new Error("the caller gave up"));
                else {
                    void waiting.letGo();
                    closes.resolve();
                }
                try {
                    // The wait has a bound of its own, so a call that never ends fails this test and holds up no other.
                    const refused = await Promise.race([
                        call.catch((error: unknown) => error),
                        Bun.sleep(1_000),
                    ]);
                    expect(String(refused)).toContain(told);
                    expect(asked()).toBe(1);
                    expect(dials()).toHaveLength(1);
                    expect(waiting.nextProbeMs).toBe(0);
                } finally {
                    // A close that stays open would hold up every later test that waits for the process's closes.
                    waiting.disconnect();
                    closes.resolve();
                }
                expect((await waiting.ensureConnected(soon())).client).toBe(asClient(next));
            });
        }
    });

    test("is not dialed again where its transport ends while the dial waits for the close of an old client", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const closes = Promise.withResolvers<void>();
            const old = clientOf(daemonId, { closeAsync: mock(() => closes.promise) });
            bring(asClient(old), asClient(clientOf(renewedId)));
            await transport(startCheck().demandStart).ensureConnected(soon());
            // A daemon that neither check has named.
            old.authenticated = { daemonId: Uint8Array.of(8) };
            const ending = transport(startCheck(renewedId).demandStart);
            const call = status(ending);
            call.catch(() => undefined);
            while (old.closeAsync.mock.calls.length === 0) await Bun.sleep(1);
            ending.disconnect();
            closes.resolve();
            await expect(call).rejects.toMatchObject({ code: "session_closed" });
            await Bun.sleep(1);
            expect(dials()).toHaveLength(1);
            expect(ending.lease).toBeNull();
            expect(ending.nextProbeMs).toBe(0);
        });
    });

    test("is taken no more by a transport that has ended, and again by one that only disconnected", async () => {
        for (const ends of [true, false]) {
            await overOneFile(async ({ transport, dials, bring }) => {
                const [first, second] = [servingClient().client, servingClient().client];
                bring(asClient(first), asClient(second));
                const leaving = transport();
                expect(await status(leaving)).toEqual({ ok: true });
                if (ends) leaving.end();
                else leaving.disconnect();
                expect(first.closeAsync).toHaveBeenCalledTimes(1);
                const late = status(leaving, "another");
                if (ends) await expect(late).rejects.toMatchObject({ code: "session_closed" });
                else expect(await late).toEqual({ ok: true });
                expect(dials()).toHaveLength(ends ? 1 : 2);
                expect(leaving.lease === null).toBe(ends);
                expect(leaving.nextProbeMs).toBe(0);
                // The process goes on.
                expect(await status(transport())).toEqual({ ok: true });
            });
        }
    });

    test("is not let go of by the late end of a route of an earlier part in it", async () => {
        await overOneFile(async ({ transport, bring }) => {
            const closing = Promise.withResolvers<void>();
            const { client } = servingClient({ closeRoute: () => closing.promise });
            bring(asClient(client));
            await transport().ensureConnected(soon());
            const holding = transport();
            expect(await status(holding)).toEqual({ ok: true });
            holding.closeSession("s");
            void holding.letGo();
            await holding.ensureConnected(soon());
            const { lease, connectionGeneration } = holding;
            client.authenticated = null;
            closing.reject(new StaleRouteHandleError(new RouteHandle(7, 1)));
            await Bun.sleep(1);
            expect(holding.lease).toBe(lease);
            expect(holding.connectionGeneration).toBe(connectionGeneration);
        });
    });

    test("tells a call that was sent that its outcome is unknown where its transport or its session ends", async () => {
        for (const [ends, others] of [
            ["the transport", 1],
            ["the transport", 0],
            ["the session", 1],
        ] as const) {
            await overOneFile(async ({ transport, bring }) => {
                const answer = Promise.withResolvers<unknown>();
                const request = mock((): Promise<unknown> => answer.promise);
                const { client } = servingClient({ request });
                bring(asClient(client));
                if (others === 1) await transport().ensureConnected(soon());
                const ending = transport();
                const call = status(ending).catch((error: unknown) => error);
                while (request.mock.calls.length === 0) await Bun.sleep(1);
                if (ends === "the transport") {
                    ending.disconnect();
                    answer.resolve({ ok: true });
                } else {
                    ending.closeSession("s");
                    const code = "connection_dropped";
                    answer.reject(new HostCallError("outcome_unknown", "no answer", code));
                }
                expect(await call).toMatchObject({ kind: "outcome_unknown" });
                expect(request).toHaveBeenCalledTimes(1);
                expect(client.closeAsync).toHaveBeenCalledTimes(1 - others);
            });
        }
    });

    describe("a request of a session behind a daemon that gave no answer", () => {
        type Pass = "transform" | "transform.boundary" | "session.status";
        const PAUSED = "EIDNARA_HOST_CONNECTION_BACKOFF";
        const unanswered = { ok: false, reason: "startup_timeout", storage: null } as const;
        const running = {
            ok: true,
            reason: "already_running",
            storage: "ready",
            authenticatedDaemonId: daemonId,
        } as const;

        interface StoodStill {
            one: OneFile;
            shared: TransportInternals;
            /** The start checks so far. Each is held until the test answers it. */
            checks: ReturnType<typeof Promise.withResolvers<ManagedDemandResult>>[];
            /** Gives each call a start check of its own, as calls of two environments have. */
            apart: () => void;
            advance: (ms: number) => void;
            /** Moves the clock and lets everything that was due then run. */
            pass: (ms?: number) => Promise<void>;
            /** Makes a call. `outcome` is "waits" until it has ended, and then its answer or the code of its error. */
            ask: (
                method?: Pass,
                sessionId?: string,
                limits?: {
                    signal?: AbortSignal;
                    timeoutMs?: number;
                    expectedGeneration?: number;
                    isWaitedFor?: boolean;
                    expectedPerson?: { name: string | undefined };
                    mayGo?: () => boolean;
                    over?: TransportInternals;
                },
            ) => { outcome: unknown; error?: unknown };
        }

        /** Runs `body` on a stopped clock over a managed transport, so that no wait ends but by the test's own `pass`. */
        const stoodStill = (body: (still: StoodStill) => Promise<void>): Promise<void> =>
            onStoppedClock({ jest, spyOn }, (advance) =>
                overOneFile(async (one) => {
                    const checks: StoodStill["checks"] = [];
                    // As the start policy, which has one start under way for all who ask.
                    let underWay: Promise<unknown> | undefined;
                    let isApart = false;
                    const shared = one.transport(() => {
                        const last = checks.at(-1);
                        if (last && underWay === last.promise && !isApart) return last.promise;
                        const check = Promise.withResolvers<ManagedDemandResult>();
                        checks.push(check);
                        underWay = check.promise;
                        check.promise.finally(() => {
                            if (underWay === check.promise) underWay = undefined;
                        });
                        return check.promise;
                    });
                    const settle = async (): Promise<void> => {
                        for (let turn = 0; turn < 200; turn += 1) await Promise.resolve();
                    };
                    const pass = async (ms = 0): Promise<void> => {
                        await settle();
                        advance(ms);
                        await settle();
                    };
                    const ask: StoodStill["ask"] = (
                        method = "transform",
                        sessionId = "s",
                        { over = shared, ...limits } = {},
                    ) => {
                        const call: ReturnType<StoodStill["ask"]> = { outcome: "waits" };
                        over.call({
                            sessionId,
                            projectRoot: tmpdir(),
                            method,
                            body: { method },
                            ...limits,
                        }).then(
                            (answer) => {
                                call.outcome = answer;
                            },
                            (error: { code?: string }) => {
                                call.outcome = error.code;
                                call.error = error;
                            },
                        );
                        return call;
                    };
                    shared.awaitsFirstStart = () => false;
                    const apart = (): void => {
                        isApart = true;
                    };
                    await body({ one, shared, checks, apart, advance, pass, ask });
                }),
            );

        /** The ticket's quarter and fortieth of a second, by this clock and not by the transport's own constants. */
        const [REQUEST_WAIT_MS, PAUSED_REQUEST_WAIT_MS] = [250, 25];
        /** Longer than any pause. */
        const PAUSE_OVER_MS = 60_000;

        /** A client of the daemon that the start checks name. Where it does not answer at once, a call has the answer of `late` or none. */
        function daemon(answers = true) {
            const it = {
                answers,
                sent: 0,
                cancel: Promise.withResolvers<void>(),
                late: Promise.withResolvers<string>(),
            };
            const { client } = servingClient({
                request: (_route: unknown, _body: unknown, { signal }: RequestOptions) => {
                    // As the real one, whose routes end with their connection.
                    if (client.authenticated === null)
                        return Promise.reject(new StaleRouteHandleError(new RouteHandle(7, 1)));
                    it.sent += 1;
                    if (it.answers) return Promise.resolve("served");
                    return new Promise((resolve, reject) => {
                        it.late.promise.then(resolve, reject);
                        signal?.addEventListener("abort", () => {
                            const error = new HostCallError("outcome_unknown", "gone", "aborted");
                            error.cleanup = it.cancel.promise;
                            reject(error);
                        });
                    });
                },
            });
            const { routeOpen } = client as unknown as {
                routeOpen: (...args: unknown[]) => unknown;
            };
            Object.assign(client, {
                routeOpen: (...args: unknown[]) =>
                    it.answers ? routeOpen(...args) : new Promise(() => {}),
            });
            return { it, client };
        }

        /** Goes on behind an attempt whose start check got no answer, and behind the pause that it began. */
        async function behindAnAttempt({ checks, pass, ask }: StoodStill): Promise<void> {
            const first = ask();
            await pass(REQUEST_WAIT_MS * 8);
            expect(first.outcome).toBe("waits");
            checks[0]?.resolve(unanswered);
            await pass();
            expect(first.outcome).toBe("startup_timeout");
            await pass(PAUSE_OVER_MS);
        }

        /** Goes on over a connection whose daemon has opened a route for each of four sessions and then stands still, behind a call of "s" that ran out. */
        async function behindACall(still: StoodStill, method: Pass = "transform") {
            const { one, checks, pass, ask } = still;
            const { it, client } = daemon();
            one.bring(asClient(client));
            const served = ["s", "t", "u", "v"].map((session) => ask("transform", session));
            await pass();
            for (const check of checks) check.resolve(running);
            await pass();
            for (const { outcome } of served) expect(outcome).toBe("served");
            it.answers = false;
            it.sent = 0;
            const unheard = ask(method);
            await pass(PAUSE_OVER_MS);
            expect(unheard.outcome).toBe("request_deadline");
            return { it, client, failure: unheard.error };
        }

        /** With no connection the next request makes an attempt and waits for it, as a first one does. */
        async function asksAnew({ shared, checks, pass, ask }: StoodStill): Promise<void> {
            await shared.letGo();
            const before = checks.length;
            const request = ask("transform", "anew");
            await pass(REQUEST_WAIT_MS * 8);
            expect([request.outcome, checks.length]).toEqual(["waits", before + 1]);
        }

        // Rejects a request that waits out each attempt behind the pause, and an attempt that ends with the request that began it.
        test("goes out ahead of the end of a held start check, whose connection serves the next one", async () => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const second = ask();
                await pass(REQUEST_WAIT_MS - 1);
                expect(second.outcome).toBe("waits");
                await pass(1);
                expect(second.outcome).toBe(PAUSED);

                // The attempt can take longer than the request that began it had in all.
                await pass(__moduleTransportTest.TRANSFORM_SEND_TIMEOUT_MS);
                checks[1]?.resolve(running);
                const { it, client } = daemon();
                one.answer(asClient(client));
                await pass();
                expect(it.sent).toBe(0);
                const third = ask();
                await pass();
                expect(third.outcome).toBe("served");
                expect(checks).toHaveLength(2);
                expect(one.dials()).toHaveLength(1);
                await asksAnew(still);
            });
        });

        // Rejects an attempt that ends with the stop of the turn that began it.
        test("leaves its attempt to the next one where the user stops the turn", async () => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const turn = new AbortController();
                const stopped = ask("transform", "s", { signal: turn.signal });
                await pass();
                turn.abort(Object.assign(new Error("stopped"), { code: "stopped" }));
                await pass();
                expect(stopped.outcome).toBe("stopped");
                one.bring(asClient(daemon().client));
                checks[1]?.resolve(running);
                await pass();
                const next = ask();
                await pass();
                expect([next.outcome, checks.length]).toEqual(["served", 2]);
                // Nothing of the two stays but the route.
                expect(still.shared.sessionLanes.size).toBe(0);
            });
        });

        // Rejects an attempt moved off the request's path alone, behind which this request waits its call's whole limit for the lane.
        test.each([
            "transform",
            "session.status",
        ] as const)("does not wait for the lane that a %s without an answer holds", async (method) => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { it } = await behindACall(still, method);
                const noRequest = ask("session.status");
                const next = ask("transform.boundary");
                const turn = new AbortController();
                const stopped = ask("transform", "s", { signal: turn.signal });
                await pass();
                turn.abort(Object.assign(new Error("stopped"), { code: "stopped" }));
                await pass();
                expect(stopped.outcome).toBe("stopped");
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe(PAUSED);
                const pause = shared.promptPauseUntil;
                const inside = ask();
                await pass(PAUSED_REQUEST_WAIT_MS);
                expect(inside.outcome).toBe(PAUSED);
                expect(noRequest.outcome).toBe("waits");
                expect(it.sent).toBe(1);
                // The requests of a turn that come close behind one another do not put the next attempt off.
                expect(shared.promptPauseUntil).toBe(pause);
            });
        });

        // Rejects a wait for the lane and another one for the route.
        test("waits once for its lane and its route", async () => {
            await stoodStill(async (still) => {
                const { shared, checks, pass, ask } = still;
                const { it } = await behindACall(still);
                const before = checks.length;
                const next = ask();
                await pass(REQUEST_WAIT_MS - 50);
                await shared.letGo();
                it.cancel.resolve();
                await pass();
                expect([next.outcome, checks.length]).toEqual(["waits", before + 1]);
                await pass(50);
                expect(next.outcome).toBe(PAUSED);
            });
        });

        // Rejects a request that waits its whole limit where its own lane is free, and one that is sent inside the pause.
        test("asks a connection that gave another session no answer once a pause, for the short wait", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it } = await behindACall(still);
                for (const asked of [2, 3]) {
                    const next = ask("transform", asked === 2 ? "t" : "u");
                    await pass();
                    await pass(REQUEST_WAIT_MS - 1);
                    expect([next.outcome, it.sent]).toEqual(["waits", asked]);
                    await pass(1);
                    expect(next.outcome).toBe("request_deadline");
                    const inside = ask("transform", "v");
                    await pass();
                    expect([inside.outcome, it.sent]).toEqual([PAUSED, asked]);
                    await pass(PAUSE_OVER_MS);
                }
            });
        });

        // Rejects a pause that begins with a request which the client refuses ahead of its send.
        test("says why its body cannot be sent, and begins no pause with that", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { client } = await behindACall(still);
                const request = async () => {
                    throw new HostCallError("not_sent", "too large", "frame_body_too_large");
                };
                Object.assign(client, { request });
                const refused = ask("transform", "t");
                await pass();
                expect(refused.outcome).toBe("frame_body_too_large");
                expect(shared.promptPauseUntil).toBeLessThanOrEqual(performance.now());
            });
        });

        // Rejects a second wait where the ring to a daemon that stands still has no room for the request.
        test("waits once where its body stays unwritten", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { client } = await behindACall(still);
                const request = (_route: unknown, _body: unknown, { signal }: RequestOptions) =>
                    new Promise((_resolve, reject) => {
                        signal?.addEventListener("abort", () => {
                            const unwritten = new HostCallError("not_sent", "unwritten", "aborted");
                            unwritten.cleanup = Promise.resolve();
                            reject(unwritten);
                        });
                    });
                Object.assign(client, { request });
                const next = ask("transform", "t");
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe(PAUSED);
            });
        });

        // Rejects a look at sent calls alone, behind which each request of a new session waits its whole limit, and one that
        // takes a slow opening for a daemon that stands still.
        test.each([
            ["got no answer", "w", PAUSED],
            ["is refused so far", "w", "waits"],
            ["is between two tries", "w", "waits"],
            ["had next to no time", "w", "waits"],
            ["is slow while others are answered", "s", "waits"],
        ] as const)("behind a route whose opening %s", async (opening, session, outcome) => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                const { it, client } = daemon();
                one.bring(asClient(client));
                const served = ask();
                await pass();
                checks[0]?.resolve(running);
                await pass();
                expect(served.outcome).toBe("served");
                const isBetween = opening === "is between two tries";
                const isRefused = isBetween || opening === "is refused so far";
                const routeOpen = async () => {
                    if (!isRefused) await new Promise(() => {});
                    throw new HostCallError("terminal", "not yet", "unknown_module");
                };
                Object.assign(client, { routeOpen });
                await pass(PAUSE_OVER_MS);
                const isHurried = opening === "had next to no time";
                const first = ask("transform", "w", isHurried ? { timeoutMs: 100 } : {});
                for (let waited = 0; first.outcome === "waits"; waited += 100) {
                    expect(waited).toBeLessThanOrEqual(
                        __moduleTransportTest.TRANSFORM_SEND_TIMEOUT_MS,
                    );
                    if (opening === "is slow while others are answered") ask("session.status", "s");
                    await pass(100);
                }
                expect(first.outcome).toBe("ETIMEDOUT");
                if (isBetween) {
                    // By now two seconds lie between two tries, and the last one was a moment ago.
                    await pass(100);
                    await pass(100);
                    const inside = ask("transform", "w", { timeoutMs: 1_000 });
                    await pass(1_000);
                    expect(inside.outcome).toBe("ETIMEDOUT");
                }
                it.answers = false;
                const next = ask("transform", session);
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe(outcome);
            });
        });

        // Rejects a stop of the user, or a daemon that has gone, that counts as a daemon without an answer.
        test.each([
            "aborted",
            "connection_dropped",
        ] as const)("has its whole time behind a request that ended as %s", async (end) => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                const { it, client } = daemon();
                one.bring(asClient(client));
                const served = [ask(), ask("transform", "t")];
                await pass();
                for (const check of checks) check.resolve(running);
                await pass();
                for (const { outcome } of served) expect(outcome).toBe("served");
                it.answers = false;
                const turn = new AbortController();
                const ended = ask("transform", "s", { signal: turn.signal });
                await pass();
                await pass(REQUEST_WAIT_MS * 2);
                if (end === "aborted") turn.abort();
                else it.late.reject(new HostCallError("outcome_unknown", "gone", end));
                await pass();
                expect(ended.outcome).toBe(end);
                const other = ask("transform", "t");
                await pass(REQUEST_WAIT_MS * 8);
                expect(other.outcome).toBe("waits");
            });
        });

        // Rejects a start check that lengthens the pause once for each request that waits for it, and a pause that never grows.
        test("counts the failure of one start check once", async () => {
            const pauses: number[] = [];
            for (const sessions of [["s"], ["s", "t", "u"]])
                await stoodStill(async (still) => {
                    const { shared, checks, pass, ask } = still;
                    for (const _ of [1, 2]) {
                        checks.length = 0;
                        for (const session of sessions) ask("session.status", session);
                        await pass();
                        for (const check of checks) check.resolve(unanswered);
                        await pass();
                        pauses.push(shared.nextProbeMs - performance.now());
                        await pass(PAUSE_OVER_MS);
                    }
                });
            expect(pauses).toEqual([1_000, 2_000, 1_000, 2_000]);
        });

        // Rejects a short wait at every request, at every call, and behind a daemon that said it is on its way up.
        test.each([
            ["a first request", "transform", undefined],
            ["a call that is no request", "session.status", unanswered],
            ["a request behind a start", "transform", { ...unanswered, reason: "starting" }],
        ] as const)("%s waits for its attempt", async (_what, method, before) => {
            await stoodStill(async ({ one, checks, pass, ask }) => {
                one.bring(asClient(daemon().client));
                if (before) {
                    const failed = ask();
                    await pass();
                    checks[0]?.resolve(before);
                    await pass(PAUSE_OVER_MS);
                    expect(failed.outcome).toBe(before.reason);
                }
                const call = ask(method);
                await pass(REQUEST_WAIT_MS * 8);
                expect(call.outcome).toBe("waits");
                checks.at(-1)?.resolve(running);
                await pass();
                expect(call.outcome).toBe("served");
            });
        });

        // Rejects a pause, or a short wait, that runs on behind the daemon's return.
        test.each([
            "its answer to a call",
            "its refusal of a call",
            "its answer to the cancel",
            "a route that it opens",
            "a route that it refuses",
        ] as const)("is served without the short wait behind %s", async (heard) => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it, client } = await behindACall(still);
                const { request } = client as unknown as { request: unknown };
                const left = ask();
                await pass(REQUEST_WAIT_MS);
                expect(left.outcome).toBe(PAUSED);

                const refuse = async () => {
                    throw new HostCallError("terminal", "no", "not_allowed");
                };
                it.answers = true;
                if (heard === "its answer to the cancel") it.cancel.resolve();
                if (heard === "its answer to a call") ask("session.status", "t");
                if (heard === "its refusal of a call") {
                    Object.assign(client, { request: refuse });
                    ask("session.status", "t");
                }
                // A session without a route, whose call then gets no answer.
                if (heard === "a route that it opens") {
                    Object.assign(client, { request: () => new Promise(() => {}) });
                    ask("session.status", "w");
                }
                if (heard === "a route that it refuses") {
                    Object.assign(client, { routeOpen: refuse });
                    ask("session.status", "w");
                }
                await pass();
                // The daemon answers now, and takes longer than the short wait for it.
                Object.assign(client, { request });
                it.answers = false;
                const next = ask("transform", "u");
                await pass(REQUEST_WAIT_MS * 8);
                expect(next.outcome).toBe("waits");
                it.late.resolve("served late");
                await pass();
                expect(next.outcome).toBe("served late");
                expect(still.shared.promptPauseUntil).toBe(0);
                await asksAnew(still);
            });
        });

        // Rejects a short wait over a connection that answers, for what another call met on its own way.
        test.each([
            "a start check that failed",
            "a call over an earlier connection",
            "a route over an earlier connection",
        ] as const)("has its whole time over a connection that stands beside %s", async (beside) => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                const { it, client } = daemon();
                if (beside === "a start check that failed") {
                    still.apart();
                    const [first, conflicting] = [ask(), ask("transform", "t")];
                    await pass();
                    checks[0]?.resolve(running);
                    await pass();
                    checks[1]?.resolve({ ...running, authenticatedDaemonId: renewedId });
                    await pass();
                    one.answer(asClient(client));
                    await pass();
                    checks[2]?.resolve(unanswered);
                    await pass();
                    expect([first.outcome, conflicting.outcome]).toEqual([
                        "served",
                        "startup_timeout",
                    ]);
                } else {
                    const earlier = daemon(false);
                    const hasRoute = beside === "a call over an earlier connection";
                    if (hasRoute)
                        Object.assign(earlier.client, {
                            routeOpen: async () => new RouteHandle(5, 1),
                        });
                    one.bring(asClient(earlier.client), asClient(client));
                    const lost = ask("session.status");
                    await pass();
                    checks[0]?.resolve(running);
                    await pass();
                    expect(earlier.it.sent).toBe(hasRoute ? 1 : 0);
                    await shared.letGo();
                    const first = ask("transform", "t");
                    await pass();
                    checks[1]?.resolve(running);
                    await pass(PAUSE_OVER_MS);
                    expect([lost.outcome, first.outcome]).toEqual([
                        hasRoute ? "request_deadline" : "ETIMEDOUT",
                        "served",
                    ]);
                }
                it.answers = false;
                const request = ask(
                    "transform",
                    beside === "a start check that failed" ? "s" : "t",
                );
                await pass(REQUEST_WAIT_MS * 8);
                expect(request.outcome).toBe("waits");
                it.late.resolve("served late");
                await pass();
                expect(request.outcome).toBe("served late");
                await asksAnew(still);
            });
        });

        // Rejects a bound on the first request alone, and one that a call of another kind takes away by its place in the lane.
        test("goes out behind the short wait at most at each request of a turn, through several attempts", async () => {
            await stoodStill(async (still) => {
                const { checks, pass, ask } = still;
                await behindAnAttempt(still);
                for (const attempt of [2, 3, 4]) {
                    const holder = attempt === 4 ? ask("session.status") : undefined;
                    for (const method of [
                        "transform.boundary",
                        "transform",
                        "transform",
                    ] as const) {
                        const request = ask(method);
                        await pass(REQUEST_WAIT_MS);
                        expect(request.outcome).toBe(PAUSED);
                    }
                    expect(checks).toHaveLength(attempt);
                    expect(holder?.outcome).toBe(holder && "waits");
                    checks[attempt - 1]?.resolve(unanswered);
                    await pass(PAUSE_OVER_MS);
                }
            });
        });

        // Rejects a change that leaves two: one that ends the pause at the next answer to a request alone, and one whose
        // first request begins a pause and no attempt.
        test.each([
            ["an attempt", "w"],
            ["a lost connection, with a route to open", "w"],
            ["a lost connection, with a route of before", "s"],
        ] as const)("serves the request behind the first answer of a daemon that is back, with one unserved ahead of it, over %s", async (over, session) => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                const opened = Promise.withResolvers<RouteHandle>();
                if (over === "an attempt") {
                    await behindAnAttempt(still);
                    const { client } = daemon();
                    one.bring(asClient(Object.assign(client, { routeOpen: () => opened.promise })));
                } else {
                    const { it, client } = await behindACall(still);
                    // The client gives the connection up and dials again inside the next route's opening.
                    client.authenticated = null;
                    it.cancel.resolve();
                    it.answers = true;
                    const routeOpen = async () => {
                        const route = await opened.promise;
                        client.authenticated = { daemonId };
                        return route;
                    };
                    Object.assign(client, { routeOpen });
                    one.bring(asClient(daemon().client));
                    await pass();
                }
                const first = ask("transform", session);
                await pass();
                await pass(REQUEST_WAIT_MS);
                expect(first.outcome).toBe(PAUSED);
                checks.at(-1)?.resolve(running);
                opened.resolve(new RouteHandle(90, 1));
                await pass();
                const second = ask("transform", session);
                await pass();
                expect(second.outcome).toBe("served");
                await asksAnew(still);
            });
        });

        // Says what becomes of the requests that come inside the attempt: each waits its time and goes out, and none ends it.
        test("goes out inside an attempt on a daemon that is back, and is served behind it", async () => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const { it, client } = daemon();
                one.bring(asClient(client));
                const inside = [ask()];
                await pass(REQUEST_WAIT_MS);
                inside.push(ask());
                await pass(PAUSED_REQUEST_WAIT_MS);
                for (const { outcome } of inside) expect(outcome).toBe(PAUSED);
                checks[1]?.resolve(running);
                await pass();
                const next = ask();
                await pass();
                expect([next.outcome, it.sent, checks.length]).toEqual(["served", 1, 2]);
            });
        });

        // Rejects a wait that ends by its own clock though the daemon has answered meanwhile: for the route, and for the lane.
        test.each([
            REQUEST_WAIT_MS,
            PAUSED_REQUEST_WAIT_MS,
        ])("waits on where the daemon answers inside its %d ms", async (waitMs) => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const { client } = daemon();
                const opened = Promise.withResolvers<void>();
                const { routeOpen } = client as unknown as {
                    routeOpen: (...of: unknown[]) => unknown;
                };
                Object.assign(client, {
                    routeOpen: (...of: unknown[]) => opened.promise.then(() => routeOpen(...of)),
                });
                if (waitMs === PAUSED_REQUEST_WAIT_MS) {
                    const left = ask("transform", "v");
                    await pass(REQUEST_WAIT_MS);
                    expect(left.outcome).toBe(PAUSED);
                }
                const waiting = [ask(), ask(), ask("transform", "t")];
                await pass(waitMs - 1);
                for (const check of checks) check.resolve(running);
                one.answer(asClient(client));
                await pass(REQUEST_WAIT_MS * 2);
                for (const { outcome } of waiting) expect(outcome).toBe("waits");
                opened.resolve();
                await pass();
                for (const { outcome } of waiting) expect(outcome).toBe("served");
            });
        });

        // Rejects a request that keeps the short time behind a route that it got.
        test("has its whole time for the answer where its attempt reaches the daemon", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const { it, client } = daemon();
                one.bring(asClient(client));
                const request = ask();
                await pass(REQUEST_WAIT_MS - 1);
                const { routeOpen } = client as unknown as {
                    routeOpen: (...of: unknown[]) => unknown;
                };
                Object.assign(client, {
                    routeOpen: async (...of: unknown[]) => {
                        const route = await routeOpen(...of);
                        it.answers = false;
                        return route;
                    },
                });
                checks[1]?.resolve(running);
                await pass(REQUEST_WAIT_MS * 8);
                expect([request.outcome, it.sent]).toEqual(["waits", 1]);
                it.late.resolve("served late");
                await pass();
                expect([request.outcome, it.sent, checks.length]).toEqual(["served late", 1, 2]);
                expect([shared.nextProbeMs, shared.promptPauseUntil]).toEqual([0, 0]);
            });
        });

        // Rejects an attempt with no more time than the request that began it has left.
        test("leaves its attempt to the next one where its own time is the shorter", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const hurried = ask("transform.boundary", "s", { timeoutMs: 100 });
                await pass(100);
                expect(hurried.outcome).toBe(PAUSED);
                expect(shared.promptPauseUntil).toBeLessThanOrEqual(performance.now());
                const { it, client } = daemon();
                one.bring(asClient(client));
                checks[1]?.resolve(running);
                await pass(REQUEST_WAIT_MS);
                expect(it.sent).toBe(0);
                const next = ask();
                await pass();
                expect([next.outcome, checks.length]).toEqual(["served", 2]);
            });
        });

        // Rejects a pause of the requests that refuses the attempt which goes on behind them, or a call that could join it.
        test.each([
            "the close of an earlier client",
            "its start check",
        ] as const)("leaves an attempt that is at %s to go on, and to take in a call that is no request", async (at) => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const closed = Promise.withResolvers<void>();
                const { closes } = shared;
                if (at === "the close of an earlier client") shared.closes = () => closed.promise;
                const left = ask();
                await pass(REQUEST_WAIT_MS);
                expect(left.outcome).toBe(PAUSED);
                const status = ask("session.status", "t");
                await pass();
                expect(status.outcome).toBe("waits");
                shared.closes = closes;
                closed.resolve();
                await pass();
                one.bring(asClient(daemon().client));
                for (const check of checks) check.resolve(running);
                await pass();
                expect(status.outcome).toBe("served");
                const next = ask();
                await pass();
                expect(next.outcome).toBe("served");
                if (at === "its start check") expect(checks).toHaveLength(2);
            });
        });

        // Rejects a start check that begins a pause beside the connection which another call made meanwhile.
        test("begins no pause by a start check that fails behind a connection", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                still.apart();
                one.bring(asClient(daemon().client));
                const calls = [ask(), ask("session.status", "t")];
                await pass();
                checks[0]?.resolve(running);
                await pass();
                checks[1]?.resolve(unanswered);
                await pass();
                expect(calls.map(({ outcome }) => outcome)).toEqual(["served", "startup_timeout"]);
                expect(shared.nextProbeMs).toBe(0);
                await asksAnew(still);
            });
        });

        // Rejects a pause behind a request that was not sent since its body belongs to an earlier connection.
        test("begins no pause by a request whose connection is another one", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { it } = await behindACall(still);
                const old = ask("transform", "t", { expectedGeneration: 99 });
                await pass();
                expect(old.outcome).toMatchObject({
                    transport_status: "connection_generation_changed",
                });
                expect([shared.promptPauseUntil, it.sent]).toEqual([0, 1]);
            });
        });

        // Rejects a wait of inside the pause that, over its end, counts as the longer one.
        test("does not lengthen a pause that it was inside of", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                await behindACall(still);
                ask();
                await pass(REQUEST_WAIT_MS);
                const pause = shared.promptPauseUntil;
                await pass(pause - performance.now() - 10);
                const inside = ask();
                await pass(PAUSED_REQUEST_WAIT_MS);
                expect([inside.outcome, shared.promptPauseUntil]).toEqual([PAUSED, pause]);
            });
        });

        // Rejects a longer wait for the lane inside the pause that a failed attempt began, and a shorter one where a caller ended the pause.
        test("waits for its lane by the pause that stands, whatever began it", async () => {
            await stoodStill(async (still) => {
                const { shared, checks, pass, ask } = still;
                await behindACall(still);
                await shared.letGo();
                ask("session.status", "t");
                await pass();
                checks.at(-1)?.resolve(unanswered);
                await pass();
                const inside = ask();
                await pass(PAUSED_REQUEST_WAIT_MS);
                expect(inside.outcome).toBe(PAUSED);
                (shared as unknown as HostModuleTransport).endBackoff();
                ask();
                await pass(REQUEST_WAIT_MS);
                (shared as unknown as HostModuleTransport).endBackoff();
                const next = ask();
                await pass(REQUEST_WAIT_MS - 1);
                expect(next.outcome).toBe("waits");
            });
        });

        // Rejects an attempt that reaches the daemon and ends no silence, behind a call that an earlier connection gave no
        // answer. Over the process's client the start check alone says so; the word of a dial has a test of its own.
        test.each([
            "a client of its own",
            "the process's client, behind a start check",
        ] as const)("waits on where its attempt reaches the daemon over %s", async (over) => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                const { it, client } = await behindACall(still);
                const isOwn = over === "a client of its own";
                if (!isOwn) await one.transport(async () => running).ensureConnected(soon());
                await shared.letGo();
                client.authenticated = null;
                it.cancel.resolve();
                const reached = isOwn ? daemon(false).client : client;
                if (isOwn) one.bring(asClient(reached));
                const request = ask();
                await pass();
                checks.at(-1)?.resolve(running);
                await pass(REQUEST_WAIT_MS * 2);
                expect([request.outcome, shared.client]).toEqual(["waits", asClient(reached)]);
            });
        });

        // Rejects an opening that neither asks nor hears by the question for the build, which a named connection file has.
        test.each([
            ["got no answer", PAUSED],
            ["is answered", "waits"],
            ["is answered as far as the daemon's name", "waits"],
        ] as const)("goes by the question for the daemon's build, which %s", async (build, outcome) => {
            await stoodStill(async ({ one, pass, ask }) => {
                const over = one.transport();
                const { it, client } = daemon();
                one.bring(asClient(client));
                const isAnswered = build !== "got no answer";
                if (isAnswered) {
                    ask("transform", "s", { over });
                    await pass();
                    it.answers = false;
                    ask("transform", "s", { over });
                    await pass(PAUSE_OVER_MS);
                    if (build !== "is answered") {
                        const { authenticated, hostStatus } = client;
                        client.authenticated = null;
                        client.hostStatus = (...args) => {
                            if (client.authenticated) return new Promise(() => {});
                            client.authenticated = authenticated;
                            return hostStatus(...args);
                        };
                        // The client lost its peer between its connection and this question, which brings it back.
                        void over.assertOwnBuild(asClient(client), soon());
                        await pass();
                    }
                } else {
                    client.hostStatus = () => new Promise(() => {});
                    ask("transform", "s", { over, timeoutMs: 1_000 });
                    await pass();
                    await pass(1_000);
                }
                const next = ask("transform", "w", { over });
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe(outcome);
            });
        });

        // Rejects a pause of the requests that outlives its attempt and refuses the next one.
        test("makes a new attempt inside the pause where the last one ended with no verdict", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                await behindAnAttempt(still);
                ask();
                await pass(REQUEST_WAIT_MS);
                shared.closeSession("s");
                checks[1]?.resolve(running);
                await pass();
                expect(shared.client).toBeNull();
                ask("transform", "t");
                await pass();
                expect(checks).toHaveLength(3);
                one.bring(asClient(daemon().client));
                checks[2]?.resolve(running);
                await pass();
                const next = ask("transform", "t");
                await pass();
                expect(next.outcome).toBe("served");
            });
        });

        // Rejects a daemon that is asked for the route of each new session inside one pause.
        test("asks a connection without an answer for one route a pause", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { client } = await behindACall(still);
                const routeOpen = mock(() => new Promise(() => {}));
                Object.assign(client, { routeOpen });
                const first = ask("transform", "w");
                const second = ask("transform", "x");
                await pass();
                expect(second.outcome).toBe(PAUSED);
                await pass(REQUEST_WAIT_MS);
                expect(first.outcome).toBe(PAUSED);
                const third = ask("transform", "y");
                await pass();
                expect([third.outcome, routeOpen.mock.calls.length]).toEqual([PAUSED, 1]);
                // One that joins the opening has its moment.
                const joins = ask("transform", "w");
                await pass();
                expect(joins.outcome).toBe("waits");
                await pass(PAUSED_REQUEST_WAIT_MS);
                expect([joins.outcome, routeOpen.mock.calls.length]).toEqual([PAUSED, 1]);
            });
        });

        // Rejects a status read whose answer says nothing of the daemon: the queue's, and that of Pi's address for Bedrock.
        test.each([
            "pi",
            "opencode",
        ] as const)("has its whole time behind the daemon's answer to a status read of %s", async (harness) => {
            const ignores = process.env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS;
            if (harness === "pi") {
                setHarness("pi");
                process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME = "https://made-up.example";
                delete process.env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS;
            }
            try {
                await stoodStill(async (still) => {
                    const { shared, pass, ask } = still;
                    await behindACall(still);
                    if (harness === "opencode") await shared.captureQueue();
                    const next = ask("transform", "t");
                    await pass(REQUEST_WAIT_MS * 8);
                    expect(next.outcome).toBe("waits");
                });
            } finally {
                delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
                if (ignores !== undefined)
                    process.env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS = ignores;
                _resetHarnessForTesting();
            }
        });

        // Rejects a full lane that hides the call without an answer behind which it filled.
        test("says what the daemon did where the lane behind an unanswered call is full", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { failure } = await behindACall(still);
                for (let waiter = 0; waiter < 8; waiter += 1) ask("session.status");
                const [request, call] = [ask(), ask("session.status")];
                await pass();
                expect([request.outcome, call.outcome]).toEqual([PAUSED, "EBUSY"]);
                expect((request.error as { behind?: unknown }).behind).toBe(failure);
                expect(shared.promptPauseUntil).toBe(0);
            });
        });

        // Rejects a lane that tells the end of its short wait by a code that the caller's own reason can have.
        test("ends with the user's own reason in the lane, whatever its code", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                await behindACall(still);
                const turn = new AbortController();
                const reason = Object.assign(new Error("stopped"), { code: "ETIMEDOUT" });
                const stopped = ask("transform", "s", { signal: turn.signal });
                await pass();
                turn.abort(reason);
                await pass();
                expect(stopped.error).toBe(reason);
                expect(shared.promptPauseUntil).toBe(0);
            });
        });

        // Rejects a daemon that is taken for an answering one since the process holds its client.
        test("is behind a call still where it takes the process's client again", async () => {
            await stoodStill(async ({ one, pass, ask }) => {
                const { it, client } = daemon();
                one.bring(asClient(client));
                const [holder, over] = [one.transport(), one.transport()];
                await holder.ensureConnected(soon());
                const served = ask("transform", "s", { over });
                await pass();
                expect(served.outcome).toBe("served");
                it.answers = false;
                const unheard = ask("transform", "s", { over });
                await pass(PAUSE_OVER_MS);
                expect(unheard.outcome).toBe("request_deadline");
                client.authenticated = null;
                client.hostStatus = () => new Promise(() => {});
                it.cancel.resolve();
                for (const _ of [1, 2]) {
                    const request = ask("transform", "s", { over });
                    await pass(REQUEST_WAIT_MS);
                    expect(request.outcome).toBe(PAUSED);
                    await pass(PAUSE_OVER_MS);
                }
                expect(one.dials()).toHaveLength(1);
            });
        });

        // Rejects an old connection whose late words end the pause behind a newer attempt, or change what began it.
        test.each([
            "refusal",
            "deadline",
            "answer to a cancel",
        ] as const)("is told of the newer attempt, whatever the late %s of an earlier connection says", async (late) => {
            await stoodStill(async (still) => {
                const { shared, checks, pass, ask } = still;
                const { it } = await behindACall(still);
                if (late !== "answer to a cancel") {
                    it.cancel.resolve();
                    await pass();
                }
                const old = ask("session.status", "t");
                await pass();
                await shared.letGo();
                const failing = ask("session.status", "v");
                await pass();
                checks
                    .at(-1)
                    ?.resolve({ ok: false, reason: "insufficient_storage", storage: null });
                await pass();
                expect(failing.outcome).toBe("insufficient_storage");
                const pause = shared.nextProbeMs;
                if (late === "refusal")
                    it.late.reject(new HostCallError("terminal", "no", "not_allowed"));
                if (late === "answer to a cancel") it.cancel.resolve();
                // The pause is moved with the clock.
                if (late === "deadline") {
                    shared.nextProbeMs = pause + PAUSE_OVER_MS;
                    await pass(PAUSE_OVER_MS - 1);
                }
                await pass();
                expect(old.outcome).toBe(
                    {
                        refusal: "not_allowed",
                        deadline: "request_deadline",
                        "answer to a cancel": "waits",
                    }[late],
                );
                const inside = ask();
                await pass();
                expect(inside.outcome).toBe(PAUSED);
                expect((inside.error as { behind?: unknown }).behind).toBe(failing.error);
            });
        });

        // Rejects a later verdict that is lost since an earlier one began the pause.
        test("is told of the refusal that stays where two start checks end one behind the other", async () => {
            await stoodStill(async ({ checks, apart, pass, ask }) => {
                apart();
                const calls = [ask(), ask("transform", "t")];
                await pass();
                checks[0]?.resolve(unanswered);
                await pass();
                checks[1]?.resolve({ ok: false, reason: "insufficient_storage", storage: null });
                await pass();
                expect(calls.map(({ outcome }) => outcome)).toEqual([
                    "startup_timeout",
                    "insufficient_storage",
                ]);
                const inside = ask();
                await pass();
                expect(answersLater(inside.error)).toBe("failed");
            });
        });

        // Rejects a short wait behind a refusal, whose notice tells the user to send the next message.
        test.each([
            "connections_full",
            "incompatible_daemon",
            "a connection file that is not there",
        ] as const)("is served by its own attempt behind %s, also where the daemon was silent ahead of it", async (refusal) => {
            await stoodStill(async ({ one, shared, checks, pass, ask }) => {
                // The silence comes of a first attempt, which each of these follows.
                const isNamed = refusal === "a connection file that is not there";
                const over = isNamed ? one.transport() : shared;
                const dial = Promise.withResolvers<HostClient>();
                if (isNamed) {
                    (
                        HostClient.connect as unknown as ReturnType<typeof mock>
                    ).mockImplementationOnce(() => dial.promise);
                    ask("transform", "s", { over, timeoutMs: 350 });
                    await pass(350);
                } else {
                    ask();
                    await pass();
                    checks.shift()?.resolve(unanswered);
                    await pass(PAUSE_OVER_MS);
                }
                const refused = ask("transform", "s", { over });
                await pass();
                // As the reader of the file throws it, whose cause alone reads as a daemon that is gone.
                const cause = Object.assign(new Error("no file"), { code: "ENOENT" });
                const absent = { name: "ConnectionFileError", code: "not_found" };
                if (isNamed) dial.reject(Object.assign(new Error("absent", { cause }), absent));
                checks[0]?.resolve({ ok: false, reason: refusal, storage: null });
                await pass();
                expect(refused.outcome).toBe(isNamed ? "not_found" : refusal);
                await pass(30_000);
                const next = ask("transform", "s", { over });
                await pass(REQUEST_WAIT_MS * 8);
                expect(next.outcome).toBe("waits");
                checks[1]?.resolve(running);
                one.answer(asClient(daemon().client));
                await pass();
                expect(next.outcome).toBe("served");
            });
        });

        // Rejects a start check alone as what a request can be behind.
        test("goes out ahead of the end of a second dial behind a first one that failed", async () => {
            await stoodStill(async ({ one, pass, ask }) => {
                const over = one.transport();
                (HostClient.connect as unknown as ReturnType<typeof mock>).mockImplementationOnce(
                    async () => {
                        throw new Error("shared-memory setup failed");
                    },
                );
                const first = ask("transform", "s", { over });
                await pass(PAUSE_OVER_MS);
                expect(answersLater(first.error)).toBe("absent");
                const second = ask("transform", "s", { over });
                await pass(REQUEST_WAIT_MS - 1);
                expect([second.outcome, one.dials().length]).toEqual(["waits", 2]);
                await pass(1);
                expect(second.outcome).toBe(PAUSED);
                // Inside the pause one has its moment, in which the dial can end.
                const third = ask("transform", "s", { over });
                await pass(PAUSED_REQUEST_WAIT_MS - 1);
                expect(third.outcome).toBe("waits");
                one.answer(asClient(daemon().client));
                await pass();
                expect([third.outcome, one.dials().length]).toEqual(["served", 2]);
            });
        });

        // Rejects a daemon that is silent still though it has passed the start check inside the quarter.
        test("has its whole time once its start check has reached the daemon, whose dial takes longer", async () => {
            await stoodStill(async (still) => {
                const { one, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const request = ask();
                await pass(100);
                checks[1]?.resolve(running);
                await pass(REQUEST_WAIT_MS);
                expect(request.outcome).toBe("waits");
                one.answer(asClient(daemon().client));
                await pass();
                expect(request.outcome).toBe("served");
            });
        });

        // Rejects a silence that only a failed attempt or a sent call begins: the time of the first caller can be the shorter.
        test.each([
            ["a start check", 3_000],
            ["a dial", 350],
        ] as const)("is behind %s that outlasts the time of the first caller", async (held, timeoutMs) => {
            await stoodStill(async ({ one, shared, pass, ask }) => {
                const over = held === "a dial" ? one.transport() : shared;
                const first = ask("transform.boundary", "s", { over, timeoutMs });
                await pass(timeoutMs - 1);
                expect(first.outcome).toBe("waits");
                await pass(1);
                expect(first.outcome).toBe("ETIMEDOUT");
                const next = ask("transform", "s", { over });
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe(PAUSED);
            });
        });

        // Rejects a prompt that has left and begins the pause again at each later silence.
        test("begins its pause once, however long its attempt goes on", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { it, client } = await behindACall(still);
                const left = ask("transform", "w");
                await pass(REQUEST_WAIT_MS);
                expect(left.outcome).toBe(PAUSED);
                const pause = shared.promptPauseUntil;
                // A status read finds the daemon silent once more.
                const status = Promise.withResolvers<never>();
                client.hostStatus = () => status.promise;
                const read = shared.captureQueue();
                await pass(500);
                status.reject(new HostCallError("outcome_unknown", "late", "deadline_expired"));
                await read;
                await pass(1);
                expect([shared.promptPauseUntil, it.sent]).toEqual([pause, 1]);
            });
        });

        // Rejects a caller of a connection that was let go of, whose end speaks for a newer start that was refused.
        test("is told of a refused start though a caller of an earlier connection runs out behind it", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                const { it, client } = daemon();
                one.bring(asClient(client));
                const served = ask();
                await pass();
                checks[0]?.resolve(running);
                await pass();
                expect(served.outcome).toBe("served");
                it.answers = false;
                // One has its body sent, and one opens its route.
                const old = ["s", "w"].map((session) =>
                    ask("session.status", session, { timeoutMs: 1_000 }),
                );
                await pass(100);
                await shared.letGo();
                ask("session.status", "t");
                await pass();
                checks
                    .at(-1)
                    ?.resolve({ ok: false, reason: "insufficient_storage", storage: null });
                await pass(900);
                expect(old.map(({ outcome }) => outcome)).not.toContain("waits");
                const inside = ask("transform", "x");
                await pass();
                expect(answersLater(inside.error)).toBe("failed");
                // Nor is the next daemon one that gave no answer.
                await pass(PAUSE_OVER_MS);
                const next = ask("transform", "x");
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe("waits");
            });
        });

        // Rejects a first start, which copies the daemon's files, that counts as a daemon without an answer.
        test("waits for a first start as long as the one ahead of it did", async () => {
            await stoodStill(async ({ shared, pass, ask }) => {
                shared.awaitsFirstStart = () => true;
                ask("transform", "s", { timeoutMs: 3_000 });
                await pass(3_000);
                const next = ask();
                await pass(REQUEST_WAIT_MS * 8);
                expect(next.outcome).toBe("waits");
            });
        });

        // Rejects a dial that is no question once the start check has passed, and one whose answer is no word.
        test.each([
            ["is out still", PAUSED],
            ["has answered", "waits"],
        ] as const)("goes by a dial that %s", async (dial, outcome) => {
            await stoodStill(async ({ one, shared, checks, pass, ask }) => {
                const { client } = daemon();
                if (dial === "is out still") {
                    const first = ask("transform", "s", { timeoutMs: 1_000 });
                    await pass();
                    checks[0]?.resolve(running);
                    await pass(1_000);
                    expect([first.outcome, shared.client]).toEqual(["ETIMEDOUT", null]);
                    const next = ask();
                    await pass(REQUEST_WAIT_MS);
                    expect(next.outcome).toBe(outcome);
                    return;
                }
                const over = one.transport();
                ask("transform", "s", { over, timeoutMs: 350 });
                await pass(350);
                const next = ask("transform", "s", { over });
                await pass(100);
                client.hostStatus = () => new Promise(() => {});
                one.answer(asClient(client));
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe(outcome);
            });
        });

        // Rejects a daemon that counts as heard since another transport of the process holds its checked client.
        test("is behind a call still beside a neighbour that holds the connection", async () => {
            await stoodStill(async (still) => {
                const { one, shared, pass, ask } = still;
                const { client } = await behindACall(still);
                await one.transport(async () => running).ensureConnected(soon());
                await shared.letGo();
                Object.assign(client, { routeOpen: () => new Promise(() => {}) });
                const next = ask("transform", "t");
                await pass(REQUEST_WAIT_MS);
                expect([next.outcome, shared.client]).toEqual([PAUSED, asClient(client)]);
            });
        });

        // Rejects a time that is set as a stage begins: one that waits as the silence begins keeps its whole limit then.
        test("is shortened in its lane by a silence that begins behind it", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                const { it, client } = daemon();
                one.bring(asClient(client));
                const served = ask();
                await pass();
                checks[0]?.resolve(running);
                await pass();
                expect(served.outcome).toBe("served");
                it.answers = false;
                const unheard = ask();
                await pass(4_900);
                const queued = ask();
                await pass(100);
                expect([unheard.outcome, queued.outcome]).toEqual(["request_deadline", "waits"]);
                await pass(REQUEST_WAIT_MS - 100);
                expect(queued.outcome).toBe(PAUSED);
                // A quit right behind it has what it did not use, until the daemon is heard.
                expect(shared.unusedMs).toBe(4_750);
                it.cancel.resolve();
                await pass();
                expect(shared.unusedMs).toBe(0);
            });
        });

        // Rejects a second quarter for the answer behind one that went for the lane.
        test("has one quarter of a second for its lane and its answer", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it, client } = await behindACall(still);
                const { request } = client as unknown as { request: (...of: unknown[]) => unknown };
                // The holder's body is not sent, and not at its replay.
                const unsent = Promise.withResolvers<never>();
                let held = 2;
                Object.assign(client, {
                    request: (...of: unknown[]) => (held-- > 0 ? unsent.promise : request(...of)),
                });
                const holder = ask("session.status", "t");
                await pass();
                const next = ask("transform", "t");
                await pass(200);
                unsent.reject(new HostCallError("not_sent", "too large", "frame_body_too_large"));
                await pass();
                expect(holder.outcome).toBe("frame_body_too_large");
                expect(next.outcome).toBe("waits");
                await pass(50);
                expect([next.outcome, it.sent]).toEqual(["request_deadline", 2]);
            });
        });

        // Rejects an answer's end that is fixed as the request is sent.
        test("has its whole time for the answer where the daemon speaks meanwhile", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it } = await behindACall(still);
                const next = ask("transform", "t");
                await pass(100);
                it.cancel.resolve();
                await pass(REQUEST_WAIT_MS * 2);
                expect([next.outcome, it.sent]).toEqual(["waits", 2]);
                it.late.resolve("served late");
                await pass();
                expect(next.outcome).toBe("served late");
            });
        });

        // Rejects a place that a request keeps though it asked nothing.
        test("leaves the silent connection to another session where it is not sent", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it } = await behindACall(still);
                const withdrawn = ask("transform", "t", { mayGo: () => false });
                await pass();
                expect([withdrawn.outcome, it.sent]).toEqual([undefined, 1]);
                const next = ask("transform", "u");
                await pass();
                expect([next.outcome, it.sent]).toEqual(["waits", 2]);
                // The one behind it is told how long the place is taken.
                const refused = ask("transform", "v");
                await pass();
                expect(String(refused.error)).toContain("another 250 ms");
            });
        });

        // Rejects a status read that says nothing of the daemon where it gets no answer, or a refusal.
        test("goes by a status read that got no answer, and by one that was refused", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                const { it, client } = daemon();
                one.bring(asClient(client));
                const served = ask();
                await pass();
                checks[0]?.resolve(running);
                await pass();
                expect(served.outcome).toBe("served");
                it.answers = false;
                const status = Promise.withResolvers<never>();
                client.hostStatus = () => status.promise;
                const read = shared.captureQueue();
                await pass(500);
                status.reject(new HostCallError("outcome_unknown", "late", "deadline_expired"));
                expect(await read).toBeUndefined();
                const behind = ask();
                await pass(REQUEST_WAIT_MS);
                expect(behind.outcome).toBe("request_deadline");
                client.hostStatus = async () => {
                    throw new HostCallError("terminal", "busy", "server_busy");
                };
                await shared.captureQueue();
                const heard = ask("session.status", "s");
                const next = ask("transform", "s");
                await pass(REQUEST_WAIT_MS * 2);
                expect([heard.outcome, next.outcome]).toEqual(["waits", "waits"]);
            });
        });

        // Rejects a local refusal that counts as the daemon's word, for a request whose own start check stands still.
        test.each([
            "a caller's time that ended",
            "a start check that said so",
        ])("goes out behind the short wait where another call's start is refused meanwhile, in the silence of %s", async (silence) => {
            await stoodStill(async (still) => {
                const { checks, apart, pass, ask } = still;
                const isSaid = silence === "a start check that said so";
                if (isSaid) await behindAnAttempt(still);
                apart();
                const other = ask("session.status", "t");
                if (!isSaid) {
                    ask("transform", "u", { timeoutMs: 300 });
                    await pass(300);
                }
                const request = ask();
                await pass(100);
                checks[isSaid ? 1 : 0]?.resolve({
                    ok: false,
                    reason: "insufficient_storage",
                    storage: null,
                });
                await pass(REQUEST_WAIT_MS - 100);
                expect([request.outcome, other.outcome]).toEqual([PAUSED, "insufficient_storage"]);
            });
        });

        // Rejects a caller whose time ends inside the pause of a refusal that stays, and who takes its place.
        test("is told of a refusal that stays though another caller's time ends behind it", async () => {
            await stoodStill(async ({ checks, apart, pass, ask }) => {
                apart();
                ask("session.status", "t");
                const late = ask("transform", "u", { timeoutMs: 400 });
                await pass(100);
                checks[0]?.resolve({ ok: false, reason: "insufficient_storage", storage: null });
                await pass(300);
                expect(late.outcome).toBe("ETIMEDOUT");
                const inside = ask();
                await pass(PAUSED_REQUEST_WAIT_MS);
                expect(answersLater(inside.error)).toBe("failed");
            });
        });

        // Rejects an end behind the write that counts as a stop of the user, who has used nothing up.
        test("leaves a quit what it had left also where its body was sent", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { it } = await behindACall(still);
                const sent = ask("transform", "t", { timeoutMs: 1_000 });
                await pass(REQUEST_WAIT_MS);
                expect([sent.outcome, it.sent]).toEqual(["request_deadline", 2]);
                expect(shared.unusedMs).toBe(750);
                // The most that one left stands, whichever came last.
                for (const [session, timeoutMs] of [
                    ["u", 5_000],
                    ["v", 1_000],
                ] as const) {
                    await pass(PAUSE_OVER_MS);
                    ask("transform", session, { timeoutMs });
                    await pass(REQUEST_WAIT_MS);
                    expect(shared.unusedMs).toBe(4_750);
                }
            });
        });

        // Rejects a pause behind a request whose own time was too short to say anything of the daemon.
        test("asks again right behind a request with little time of its own", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it } = await behindACall(still);
                const hurried = ask("transform", "t", { timeoutMs: 100 });
                await pass(100);
                expect([hurried.outcome, it.sent]).toEqual(["request_deadline", 2]);
                const next = ask("transform", "u");
                await pass(REQUEST_WAIT_MS - 1);
                expect([next.outcome, it.sent]).toEqual(["waits", 3]);
                // Nor was it a word of the daemon.
                await pass(1);
                expect(next.outcome).toBe("request_deadline");
            });
        });

        // Rejects a place that is free again though the daemon was asked and has not answered.
        test("asks once a pause also where the user stops the request that asked", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { it } = await behindACall(still);
                ask("transform", "t", { timeoutMs: 1_000 });
                await pass(REQUEST_WAIT_MS);
                await pass(PAUSE_OVER_MS);
                const turn = new AbortController();
                ask("transform", "u", { signal: turn.signal });
                await pass(100);
                turn.abort();
                await pass();
                // What an earlier request left for a quit stays, and the one that is turned away has its whole time left.
                expect([shared.unusedMs, it.sent]).toEqual([750, 3]);
                const next = ask("transform", "v");
                await pass();
                expect([next.outcome, it.sent]).toEqual([PAUSED, 3]);
                expect(shared.unusedMs).toBe(5_000);
            });
        });

        // Rejects a word over a connection that was let go of, and a question that it left without an answer, which count for
        // the newer one: the read of Pi's address for Bedrock goes on over the client that it began with.
        test.each([
            ["an answer", true, PAUSED],
            ["no answer", false, "waits"],
        ] as const)("goes by its own connection beside %s to a status read over an earlier one", async (_case, isAnswered, outcome) => {
            setHarness("pi");
            process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME = "https://made-up.example";
            const ignores = process.env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS;
            delete process.env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS;
            try {
                await stoodStill(async ({ one, shared, checks, pass, ask }) => {
                    const { client } = daemon();
                    one.bring(asClient(client));
                    Object.assign(client, {
                        routeOpen: () =>
                            Promise.reject(
                                new HostCallError("terminal", "not yet", "unknown_module"),
                            ),
                    });
                    ask("transform", "s");
                    await pass();
                    checks[0]?.resolve(running);
                    await pass();
                    // Behind a few tries of its route it sleeps for longer, and asks for the address once more behind that.
                    for (const slept of [100, 200, 400]) await pass(slept);
                    const read = Promise.withResolvers<never>();
                    read.promise.catch(() => {});
                    const { hostStatus } = client;
                    let asked = 0;
                    client.hostStatus = (...args) => {
                        asked += 1;
                        return isAnswered ? hostStatus(...args) : read.promise;
                    };
                    await shared.letGo();
                    // The newer attempt's start check has no answer.
                    if (isAnswered) ask("transform", "t", { timeoutMs: 300 });
                    await pass(300);
                    expect(asked).toBe(0);
                    await pass(500);
                    expect(asked).toBe(1);
                    await pass(300);
                    read.reject(new HostCallError("outcome_unknown", "late", "deadline_expired"));
                    await pass();
                    const next = ask("transform", "u");
                    await pass(REQUEST_WAIT_MS);
                    expect(next.outcome).toBe(outcome);
                });
            } finally {
                delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
                if (ignores !== undefined)
                    process.env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS = ignores;
                _resetHarnessForTesting();
            }
        });

        // Rejects an old attempt's end that says what the newer one found, and begins its pause anew.
        test.each([
            "a start check",
            "a start that is refused late",
        ] as const)("is told what the newer attempt found behind the end of %s of an earlier one", async (old) => {
            await stoodStill(async ({ one, pass, ask }) => {
                const starts: {
                    check: ReturnType<typeof Promise.withResolvers<ManagedDemandResult>>;
                    refuse: (refused: { reason: string }) => void;
                }[] = [];
                const over = one.transport(({ onLateRefusal }) => {
                    const check = Promise.withResolvers<ManagedDemandResult>();
                    starts.push({ check, refuse: onLateRefusal as (typeof starts)[0]["refuse"] });
                    return check.promise;
                });
                over.awaitsFirstStart = () => old !== "a start check";
                ask("transform", "s", { over });
                await pass();
                await over.letGo();
                ask("transform", "t", { over });
                await pass();
                starts[1]?.check.resolve({
                    ok: false,
                    reason: "insufficient_storage",
                    storage: null,
                } as never);
                await pass();
                const pause = over.nextProbeMs;
                await pass(PAUSE_OVER_MS);
                if (old === "a start check") starts[0]?.check.resolve(unanswered);
                else starts[0]?.refuse({ reason: "startup_timeout" });
                await pass();
                expect([starts.length, over.nextProbeMs]).toEqual([2, pause]);
            });
        });

        // Rejects a client that has no word of what a request left, or that of the moment in which it was made.
        test("leaves a quit what it had left by the client that the hook holds", async () => {
            const made: TransportInternals[] = [];
            const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
                async function (this: HostModuleTransport) {
                    made.push(internals(this));
                },
            );
            try {
                const held = createHostModuleClient(join(tmpdir(), "no-daemon.json"));
                await held.call({} as never);
                expect(held.unusedMs).toBe(0);
                for (const transport of made) transport.unusedMs = 750;
                expect(held.unusedMs).toBe(750);
            } finally {
                call.mockRestore();
            }
        });

        // Rejects a silence with no failure on record, which no word of the daemon ends.
        test("waits its time again behind a silence that began in a pause of no failure", async () => {
            await stoodStill(async (still) => {
                const { shared, pass, ask } = still;
                const { it } = await behindACall(still);
                it.cancel.resolve();
                await pass();
                shared.promptPauseUntil = Number.POSITIVE_INFINITY;
                ask("session.status", "t", { timeoutMs: 300 });
                await pass(300);
                it.answers = true;
                ask("session.status", "u");
                await pass();
                it.answers = false;
                const next = ask("transform", "v");
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe("waits");
            });
        });

        // Rejects a silence that no word of the daemon ends, since it was noted in a pause that a stop began behind an answer.
        test("waits its time again behind a stop that came after the daemon's answer", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it } = await behindACall(still);
                const turn = new AbortController();
                ask("transform", "t", { signal: turn.signal });
                await pass(100);
                it.answers = true;
                const word = ask("session.status", "u");
                await pass();
                expect(word.outcome).toBe("served");
                turn.abort();
                await pass();
                it.answers = false;
                ask("session.status", "u", { timeoutMs: 300 });
                await pass(300);
                it.answers = true;
                ask("session.status", "v");
                await pass();
                it.answers = false;
                const next = ask("transform", "w");
                await pass(REQUEST_WAIT_MS);
                expect(next.outcome).toBe("waits");
            });
        });

        // Rejects the word of a start check for another daemon than the one that is silent, and one that is lost for the same.
        test.each([
            ["still though a start check finds another daemon", renewedId, PAUSED],
            ["no more once a start check finds its daemon", Uint8Array.from(daemonId), "waits"],
        ] as const)("is behind a silent connection %s", async (_case, authenticatedDaemonId, outcome) => {
            await stoodStill(async (still) => {
                const { one, checks, apart, pass, ask } = still;
                apart();
                const { it, client } = daemon();
                one.bring(asClient(client));
                const served = [ask(), ask("transform", "u")];
                ask("session.status", "t");
                await pass();
                checks[0]?.resolve(running);
                await pass();
                expect(served[0]?.outcome).toBe("served");
                it.answers = false;
                ask("transform", "s", { timeoutMs: 1_000 });
                await pass(1_000);
                checks[2]?.resolve({ ...running, authenticatedDaemonId });
                await pass();
                // One has a lane of its own, and one waits behind the call that ran out.
                const next = [ask("transform", "w"), ask()];
                await pass(REQUEST_WAIT_MS);
                expect(next.map((call) => call.outcome)).toEqual([outcome, outcome]);
            });
        });

        // Rejects an end that comes as the wait in the lane begins, and that throws in place of it.
        test("goes out also where its time is over as it takes its place in the lane", async () => {
            await stoodStill(async (still) => {
                const { advance, pass, ask } = still;
                const { it } = await behindACall(still);
                const first = ask();
                await pass(REQUEST_WAIT_MS);
                expect(first.outcome).toBe(PAUSED);
                const expectedPerson = {
                    // Read between the start of the call's time and the lane, on a host that stands still meanwhile.
                    get name() {
                        advance(PAUSED_REQUEST_WAIT_MS);
                        return undefined;
                    },
                };
                // More than the lane has places for, and none of them keeps one.
                const late = Array.from({ length: 10 }, () =>
                    ask("transform", "s", { expectedPerson }),
                );
                await pass();
                for (const { outcome } of late) expect(outcome).toBe(PAUSED);
                const read = ask("session.status", "s");
                await pass();
                expect(read.outcome).toBe("waits");
                it.answers = true;
                it.cancel.resolve();
                await pass();
                expect(read.outcome).toBe("served");
            });
        });

        // Rejects a lane that stays for a session whose queued request had no time left.
        test("leaves no lane behind a request that ran out as its turn came", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                const { it, client } = daemon();
                one.bring(asClient(client));
                ask();
                await pass();
                checks[0]?.resolve(running);
                await pass();
                it.answers = false;
                ask();
                const queued = ask("session.status", "s", { timeoutMs: 200 });
                await pass(190);
                it.late.resolve("served");
                await pass();
                expect(queued.outcome).toBe("ETIMEDOUT");
                expect(shared.sessionLanes.size).toBe(0);
            });
        });

        // Rejects a late refusal that is lost inside a pause, or that lengthens it.
        test("is told of a start's late refusal inside the pause, which stays as long", async () => {
            await stoodStill(async ({ one, pass, ask }) => {
                let refuse: ((refused: { reason: string }) => void) | undefined;
                const over = one.transport(async ({ onLateRefusal }) => {
                    refuse = onLateRefusal;
                    return unanswered;
                });
                over.awaitsFirstStart = () => true;
                ask("transform", "s", { over });
                await pass();
                const pause = over.nextProbeMs;
                refuse?.({ reason: "insufficient_storage" });
                const inside = ask("transform", "s", { over });
                await pass();
                expect([answersLater(inside.error), over.nextProbeMs]).toEqual(["failed", pause]);
                // Beside a connection that was made meanwhile it says nothing.
                await pass(PAUSE_OVER_MS);
                over.client = asClient(daemon().client);
                refuse?.({ reason: "startup_timeout" });
                expect(over.nextProbeMs).toBe(pause);
            });
        });

        // Rejects a boundary look that is cut short for the request that waits for the daemon.
        test("gives the look of a request that waits for the daemon its five seconds", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { it } = await behindACall(still);
                const look = ask("transform.boundary", "t", { isWaitedFor: true });
                await pass(4_900);
                expect(look.outcome).toBe("waits");
                it.late.resolve("served late");
                await pass();
                expect(look.outcome).toBe("served late");
            });
        });

        // Rejects a count of the wrong pause.
        test("says how long the pause that refused it lasts", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                await behindACall(still);
                ask("transform", "t");
                await pass(REQUEST_WAIT_MS);
                const refused = ask("transform", "u");
                await pass();
                expect(String(refused.error)).toContain("another 1000 ms");
            });
        });

        // Rejects a silence that is counted from the caller's coming, or that the answer to an earlier question hides.
        test.each([
            ["first try of a route", PAUSED],
            ["second try of a route", PAUSED],
            ["close of a route that is replaced", "waits"],
        ] as const)("goes by the question that is open: the %s", async (open, outcome) => {
            const name = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
            const previous = process.env[name];
            try {
                await stoodStill(async ({ one, checks, pass, ask }) => {
                    const { client } = daemon();
                    one.bring(asClient(client));
                    const isReplaced = open === "close of a route that is replaced";
                    let tries = 0;
                    const refusals = open === "second try of a route" ? 1 : 0;
                    if (isReplaced) {
                        const served = ask();
                        await pass();
                        checks[0]?.resolve(running);
                        await pass();
                        expect(served.outcome).toBe("served");
                        process.env[name] = `made-up-${crypto.randomUUID()}`;
                        Object.assign(client, { closeRoute: () => new Promise(() => {}) });
                    }
                    Object.assign(client, {
                        routeOpen: async () => {
                            tries += 1;
                            if (tries > refusals) await new Promise(() => {});
                            throw new HostCallError("terminal", "not yet", "unknown_module");
                        },
                    });
                    const first = ask("transform", "s", { timeoutMs: isReplaced ? 300 : 1_000 });
                    await pass();
                    checks[0]?.resolve(running);
                    await pass(100);
                    await pass(isReplaced ? 200 : 900);
                    expect([first.outcome, tries]).toEqual([
                        "ETIMEDOUT",
                        isReplaced ? 0 : refusals + 1,
                    ]);
                    const next = ask();
                    await pass(REQUEST_WAIT_MS);
                    expect(next.outcome).toBe(outcome);
                });
            } finally {
                if (previous === undefined) delete process.env[name];
                else process.env[name] = previous;
            }
        });

        // Rejects a pause that forgets what began it.
        test("says inside the pause that a call began what the daemon did", async () => {
            await stoodStill(async (still) => {
                const { pass, ask } = still;
                const { failure } = await behindACall(still);
                // The one that is asked for the pause runs out inside it.
                const asked = ask("transform", "t");
                await pass(REQUEST_WAIT_MS);
                expect(asked.outcome).toBe("request_deadline");
                for (const waitMs of [REQUEST_WAIT_MS, PAUSED_REQUEST_WAIT_MS]) {
                    const request = ask();
                    await pass(waitMs);
                    expect(request.outcome).toBe(PAUSED);
                    expect((request.error as { behind?: unknown }).behind).toBe(failure);
                    expect(answersLater(request.error)).toBe("absent");
                }
            });
        });

        // Rejects a close that takes another session's attempt with it.
        test("keeps its attempt where another session closes", async () => {
            await stoodStill(async (still) => {
                const { one, shared, checks, pass, ask } = still;
                await behindAnAttempt(still);
                const left = [ask(), ask("transform", "t")];
                await pass(REQUEST_WAIT_MS);
                for (const { outcome } of left) expect(outcome).toBe(PAUSED);
                shared.closeSession("t");
                one.bring(asClient(daemon().client));
                for (const check of checks) check.resolve(running);
                await pass();
                const next = ask();
                await pass();
                expect(next.outcome).toBe("served");
            });
        });

        // Rejects an attempt that nobody ends: its session has closed, or its connection is lost.
        test("leaves no attempt that outlives its session or keeps a lost connection", async () => {
            for (const held of ["start check", "dial"])
                await stoodStill(async (still) => {
                    const { one, shared, checks, pass, ask } = still;
                    await behindAnAttempt(still);
                    // An attempt behind another session's request has ended, and keeps nothing.
                    ask("transform", "t");
                    await pass(REQUEST_WAIT_MS);
                    checks[1]?.resolve(unanswered);
                    await pass(PAUSE_OVER_MS);
                    const routeOpen = mock(async () => new RouteHandle(7, 1));
                    const client = Object.assign(daemon().client, { routeOpen });
                    ask();
                    await pass();
                    if (held === "dial") checks[2]?.resolve(running);
                    await pass(REQUEST_WAIT_MS);
                    shared.closeSession("s");
                    checks[2]?.resolve(running);
                    one.answer(asClient(client));
                    await pass();
                    expect(routeOpen).not.toHaveBeenCalled();
                    expect(shared.client).toBeNull();
                    expect(client.isClosed).toBe(held === "dial");
                });
            await stoodStill(async (still) => {
                const { shared, checks, pass, ask } = still;
                const { it, client } = await behindACall(still);
                const opens = Promise.withResolvers<RouteHandle>();
                client.authenticated = null;
                it.cancel.resolve();
                Object.assign(client, { routeOpen: () => opens.promise });
                await pass();
                const request = ask("transform", "w");
                await pass(REQUEST_WAIT_MS);
                expect(request.outcome).toBe(PAUSED);
                opens.reject(new HostCallError("not_sent", "no daemon", "connection_dropped"));
                await pass(PAUSE_OVER_MS);
                expect(shared.client).toBeNull();
                const before = checks.length;
                ask("transform", "w");
                await pass();
                expect(checks).toHaveLength(before + 1);
            });
        });
    });
});

describe("HostModuleTransport shared connection wait", () => {
    test("each caller stops waiting at its own deadline without cancelling the shared flight", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

    // Plugin bundles can hold another copy of the client, so the refusal is known by its shape.
    test("a refused route does not classify as a connection failure, whatever the daemon's words", () => {
        const refused = Object.assign(new Error("connection closed"), {
            name: "HostCallError",
            kind: "terminal",
            code: "route_refused",
        });
        expect(__moduleTransportTest.isConnectionFailure(refused)).toBe(false);
    });
});

describe("a first start under a data root", () => {
    const GENERATIONS = "eidnara/lifecycle/generations";
    const UNFINISHED = `${GENERATIONS}/tmp-0123456789abcdef`;
    const FINISHED = `${GENERATIONS}/${"9f".repeat(32)}`;

    /** Runs `body` with a data root of its own that holds `directories`, and a start whose end no caller sees. */
    async function underRoot(
        directories: readonly string[],
        body: (root: string, demandStart: ManagedDemandStart, asked: unknown[]) => Promise<void>,
    ): Promise<void> {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-first-start-")));
        const saved = process.env.XDG_DATA_HOME;
        process.env.XDG_DATA_HOME = root;
        const configured = __moduleTransportTest.currentManagedDemandStart();
        configureManagedDemandStart(undefined);
        const asked: unknown[] = [];
        try {
            for (const directory of directories)
                mkdirSync(join(root, directory), { recursive: true });
            await body(
                root,
                async ({ deadlineMs }) => {
                    asked.push(deadlineMs);
                    throw new WaiterDetachedError("deadline");
                },
                asked,
            );
        } finally {
            configureManagedDemandStart(configured);
            if (saved === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = saved;
            rmSync(root, { recursive: true, force: true });
        }
    }

    /** A session's first pass in a process, over `transport`. */
    const firstPass = (transport: HostModuleTransport, source?: Partial<TransformPassSource>) =>
        passesOver(transport)(source);

    /** The passes of one session, one behind the other, over `transport`. */
    function passesOver(transport: HostModuleTransport) {
        const client = createTransformSessionClient({ moduleClient: transport });
        const values = [{ id: "m1", text: "a made-up line" }];
        return async (source?: Partial<TransformPassSource>) => {
            const admitted = new TransformCaptureAdmission().admit("ses");
            if (!("lease" in admitted)) throw new Error("admission declined");
            return client.run("ses", admitted.lease, { ...sourceOf(values), ...source });
        };
    }

    // Rejects the three seconds of a first pass, a pass that goes without asking, as one whose tenth of a second runs from
    // its beginning does behind a slow step, and an answer that is read from another directory of the root.
    test.each([
        ["nothing of the daemon's", ["eidnara/context/rpc"], 0],
        ["an unfinished copy", [UNFINISHED], 0],
        ["nothing of the daemon's, behind a slow step", [], 150],
    ])("is asked for once by a pass that does not wait for it, over %s", async (_root, holds, stepMs) => {
        await onStoppedClock({ jest, spyOn }, (advance) =>
            underRoot(holds, async (root, demandStart, asked) => {
                const transport = new HostModuleTransport({ demandStart });
                const outcome = await firstPass(transport, {
                    preflight: async () => {
                        advance(stepMs);
                        return "/tmp";
                    },
                });
                expect(asked).toEqual([expect.any(Number)]);
                expect(asked[0]).toBeGreaterThan(0);
                expect(asked[0]).toBeLessThanOrEqual(100);
                expect(outcome).toMatchObject({ kind: "declined", isNotUp: true });
                expect(transport.awaitsFirstStart()).toBe(true);
                mkdirSync(join(root, FINISHED), { recursive: true });
                expect(transport.awaitsFirstStart()).toBe(false);
            }),
        );
    });

    // Rejects a short budget at every first pass, which would cost each restart of the daemon its first window.
    test.each([
        ["a finished copy lies there", [FINISHED], "managed"],
        ["a finished copy lies beside an unfinished one", [UNFINISHED, FINISHED], "managed"],
        ["a file stands in the place of the copies", ["eidnara/lifecycle"], "a file"],
        ["a client is connected", [], "connected"],
        ["the connection file is named", [], "named"],
        ["the transport has no start to ask for", [], "no start"],
        ["the data root is refused", [], "refused"],
    ])("is not what a pass waits for where %s", async (_case, holds, kind) => {
        await onStoppedClock({ jest, spyOn }, () =>
            underRoot(holds, async (root, demandStart) => {
                if (kind === "a file") writeFileSync(join(root, GENERATIONS), "");
                if (kind === "refused") process.env.XDG_DATA_HOME = `${root}/data/..`;
                const transport = new HostModuleTransport({
                    ...(kind === "no start" ? {} : { demandStart }),
                    ...(kind === "named" ? { connectionFile: join(root, "connection.json") } : {}),
                });
                if (kind === "connected")
                    internals(transport).client = closeRouteOnlyClient(async () => undefined);
                const call = spyOn(transport, "call").mockRejectedValue(
                    new WaiterDetachedError("deadline"),
                );
                await firstPass(transport);
                expect(call).toHaveBeenCalledTimes(1);
                expect(call.mock.calls[0]?.[0].timeoutMs).toBe(3_000);
                expect(transport.awaitsFirstStart()).toBe(false);
            }),
        );
    });

    /**
     * Runs `body` over a new data root with the real start policy and a launcher that gives `answer`. `pass` runs a pass
     * of the session, whose start answers at once or, until `answers`, not at all.
     */
    async function withLauncher(
        answer: object,
        body: (launched: {
            pass: (
                answersAtOnce: boolean,
                hasMs?: number,
            ) => ReturnType<ReturnType<typeof passesOver>>;
            answers: () => Promise<void>;
            starts: () => number;
            told: string[];
            advance: (ms: number) => void;
            root: string;
        }) => Promise<void>,
    ): Promise<void> {
        await onStoppedClock({ jest, spyOn }, (advance) =>
            underRoot([], async (root) => {
                const calls = join(root, "calls");
                const go = (start: number) => writeFileSync(join(root, `go-${start}`), "");
                const binary = join(root, "launcher.sh");
                writeFileSync(calls, "");
                writeFileSync(join(root, "answer.json"), JSON.stringify(answer));
                writeFileSync(
                    binary,
                    `#!/bin/sh
cd "$XDG_DATA_HOME" || exit 1
echo "$1" >> calls
go="go-$(grep -c . calls)"
until [ -e "$go" ] || ! kill -0 "$PPID" 2>/dev/null; do sleep 0.01; done
cat answer.json
grep -q '"ok":true' answer.json`,
                );
                chmodSync(binary, 0o700);
                const policy = new HostLifecyclePolicy({
                    launchTarget: { kind: "test-binary", path: binary },
                    platformReaders: {
                        platform: "linux",
                        arch: "x64",
                        kernelRelease: () => "6.1.0",
                        glibcVersion: () => "2.34",
                        procSelfFdUsable: () => true,
                    },
                    compatibilityProbe: async () => ({
                        authenticatedPeer: {
                            daemonVer: hostRelease.versions.daemon,
                            daemonId: Uint8Array.of(1),
                            proof: "current",
                        },
                        wireDigest: WIRE_DIGEST,
                        catalog: ["context", "local_embeddings", "model_execution"].map((id) => ({
                            module_id: id,
                            module_version: "0.1.0",
                            roles: [],
                            control_ops: [],
                        })),
                        epochs: { ...hostRelease.epochs },
                    }),
                    storageProbe: async () => "ready",
                });
                const made = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(
                    policy,
                );
                const asked = spyOn(policy, "demandStart");
                const told: string[] = [];
                const announcer = createStartRefusalAnnouncer(() => ({}), "opencode");
                announcer.listen((notice) => void told.push(notice));
                const starts = () => readFileSync(calls, "utf8").split("\n").length - 1;
                const until = async (holds: () => boolean) => {
                    // Fake timers stop every clock of the process, so the bound is one of turns, some seconds long.
                    for (let turn = 0; !holds(); turn += 1) {
                        if (turn > 4_000_000) throw new Error(`never: ${holds}`);
                        await new Promise((resolve) => setImmediate(resolve));
                    }
                };
                try {
                    const transport = new HostModuleTransport({
                        demandStart: createLazyManagedDemandStart({
                            declaringModuleUrl: import.meta.url,
                            parentPackageName: "@eidnara/opencode",
                            startedEnvironment: () => ({}),
                            onRefusal: announcer.refused,
                        }),
                    });
                    const passes = passesOver(transport);
                    await body({
                        told,
                        advance,
                        root,
                        starts,
                        pass: async (answersAtOnce, hasMs = 100) => {
                            const before = starts();
                            const asks = asked.mock.calls.length;
                            const joins = policy.inflightStartCount > 0;
                            const isHeld = () =>
                                asked.mock.calls.length > asks && (joins || starts() > before);
                            if (answersAtOnce) go(before + 1);
                            let hasEnded = false;
                            const pass = passes().finally(() => {
                                hasEnded = true;
                            });
                            await until(() => hasEnded || (!answersAtOnce && isHeld()));
                            if (!hasEnded) advance(hasMs);
                            await until(() => hasEnded);
                            return pass;
                        },
                        answers: async () => {
                            go(starts());
                            await until(() => policy.inflightStartCount === 0);
                        },
                    });
                } finally {
                    made.mockRestore();
                    for (let start = 0; start <= starts() + 1; start += 1) go(start);
                    await until(() => policy.inflightStartCount === 0);
                }
            }),
        );
    }

    const VERSIONS = {
        release: "0.38.0",
        proof: null,
        daemon: null,
        context: null,
        local_embeddings: null,
        model_execution: null,
    };
    const REFUSED = {
        schema: "eidnara.daemon/v1",
        command: "start",
        ok: false,
        state: "stopped",
        reason: "insufficient_storage",
        remediation: remediationForReason("insufficient_storage"),
        effects: null,
        checks: [],
        versions: VERSIONS,
    };

    // Rejects a pass that leaves the start to nobody: its refusal is never told then, and each request starts it again.
    test.each([
        ["behind the pass", false, [true, false, true, false, false, false]],
        ["inside the pass", true, [false, false, false, false, false, false]],
    ])("that is refused %s is told once and begins the pause", async (_when, atOnce, isNotUp) => {
        await withLauncher(REFUSED, async ({ pass, answers, starts, told, advance }) => {
            const said: boolean[] = [];
            for (let request = 0; request < 6; request += 1) {
                const before = starts();
                const outcome = await pass(atOnce);
                expect(outcome?.kind).toBe("declined");
                said.push(outcome?.kind === "declined" && outcome.isNotUp === true);
                if (!atOnce && starts() > before) {
                    await pass(false);
                    advance(200);
                    await answers();
                }
                advance(600);
            }
            expect(told).toHaveLength(1);
            expect(told[0]).toContain(
                "Eidnara is off in this process: its daemon did not start (insufficient_storage).",
            );
            expect(told[0]).toContain("doctor --harness opencode");
            expect(starts()).toBe(2);
            expect(said).toEqual(isNotUp);
        });
    });

    // As the launcher answers each. Rejects a sign read without the check, which the second start passes, without the state,
    // as of the third, or without the reason, as of the fourth, and one that the pause or a refusal behind the pass loses.
    test.each([
        [
            "to which a running daemon gave no answer",
            "running",
            "startup_timeout",
            "startup_timeout",
            { noAnswer: true },
        ],
        [
            "that was cut ahead of any look at the running daemon",
            "running",
            "startup_timeout",
            "healthy",
            { isNotUp: true },
        ],
        [
            "that was cut and left no state to read",
            "wedged",
            "startup_timeout",
            "wedged",
            { isNotUp: true },
        ],
        [
            "that a running daemon refused",
            "running",
            "authentication_failed",
            "authentication_failed",
            {},
        ],
    ] as const)("%s is told as what it is by the pass that waits for it and in the pause", async (_start, state, reason, published, member) => {
        const check = (id: string, said: typeof reason | typeof published) =>
            said === "healthy"
                ? { id, status: "pass", reason: said, remediation: null }
                : { id, status: "fail", reason: said, remediation: remediationForReason(said) };
        const answer = {
            ...REFUSED,
            state,
            reason,
            remediation: remediationForReason(reason),
            checks: [
                check("lifecycle.fences", state === "wedged" ? state : "healthy"),
                check("lifecycle.publication", published),
            ],
        };
        const said = { kind: "declined", servedLastApplied: false, ...member };
        await withLauncher(answer, async ({ pass, starts }) => {
            expect(await pass(true)).toEqual(said);
            expect(await pass(false)).toEqual(said);
            expect(starts()).toBe(1);
        });
        await withLauncher(answer, async ({ pass, answers, starts }) => {
            expect(await pass(false)).toEqual({
                kind: "declined",
                servedLastApplied: false,
                isNotUp: true,
            });
            await answers();
            expect(await pass(false)).toEqual(said);
            expect(starts()).toBe(1);
        });
    });

    test("that runs out of its time behind three passes counts once, and is told at the third", async () => {
        const reason = "startup_timeout";
        const late = { ...REFUSED, reason, remediation: remediationForReason(reason) };
        await withLauncher(late, async ({ pass, answers, starts, told, advance }) => {
            for (const start of [1, 2, 3]) {
                expect(told).toEqual([]);
                for (const _ of [1, 2, 3]) await pass(false);
                expect(starts()).toBe(start);
                await answers();
                advance(10_000);
            }
            expect(told).toEqual([expect.stringContaining("in 3 attempts (startup_timeout)")]);
        });
    });

    test.each([
        [
            "is refused, where the notice fails",
            { ok: false, reason: "insufficient_storage" },
            false,
        ],
        [
            "is refused, where the notice fails later",
            { ok: false, reason: "insufficient_storage" },
            true,
        ],
        ["ends with an error", new Error("a start that threw"), false],
    ])("begins the pause behind the pass where it %s", async (_case, end, failsLater) => {
        await onStoppedClock({ jest, spyOn }, (advance) =>
            underRoot([], async () => {
                const start = Promise.withResolvers<never>();
                const demand = mock(async () => {
                    throw Object.assign(new WaiterDetachedError("deadline"), {
                        start: start.promise,
                    });
                });
                const made = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
                    hasLaunchTarget: true,
                    demandStart: demand,
                    obstacle: () => undefined,
                } as never);
                try {
                    const onRefusal = mock(() => {
                        if (failsLater) return Promise.reject(new Error("no terminal"));
                        throw new Error("no terminal");
                    });
                    const transport = new HostModuleTransport({
                        demandStart: createLazyManagedDemandStart({
                            declaringModuleUrl: import.meta.url,
                            parentPackageName: "@eidnara/opencode",
                            startedEnvironment: () => ({}),
                            onRefusal,
                        }),
                    });
                    const pass = passesOver(transport);
                    await pass();
                    if (end instanceof Error) start.reject(end);
                    else start.resolve(end as never);
                    await new Promise((resolve) => setImmediate(resolve));
                    expect(onRefusal).toHaveBeenCalledTimes(end instanceof Error ? 0 : 1);
                    advance(999);
                    await pass();
                    expect(demand).toHaveBeenCalledTimes(1);
                    advance(1);
                    await pass();
                    expect(demand).toHaveBeenCalledTimes(2);
                } finally {
                    made.mockRestore();
                }
            }),
        );
    });

    test("alone is heard behind the first pass: a later one under the root is asked for again, and told once the attempt goes on", async () => {
        await withLauncher(REFUSED, async ({ pass, answers, starts, told, root }) => {
            mkdirSync(join(root, FINISHED), { recursive: true });
            for (const start of [1, 2]) {
                await pass(false, 3_000);
                await answers();
                expect(starts()).toBe(start);
                expect(told).toHaveLength(start - 1);
            }
        });
    });

    // Rejects a word on a start that a pass has left and that then succeeds.
    test("that ends well behind the pass tells nothing, and the next request is served", async () => {
        const served: unknown[] = [];
        const connect = spyOn(HostClient, "connect").mockResolvedValue({
            isClosed: false,
            ...ownBuild,
            closeAsync: async () => undefined,
            closeRoute: async () => undefined,
            routeOpen: async () => new RouteHandle(7, 1),
            request: async (_route: RouteHandle, body: Record<string, unknown>) => {
                served.push(body.method);
                if (body.method === "transform.boundary") return { anchors: [] };
                return {
                    base_revision: body.base_revision,
                    output_revision: "out-1",
                    boundary: null,
                    operations: [{ op: "keep", source: "input", start: 0, count: 1 }],
                };
            },
        } as unknown as HostClient);
        const started = {
            ...REFUSED,
            ok: true,
            state: "running",
            reason: "started",
            remediation: null,
            readiness: { transport: { state: "ready", reason: "healthy" } },
            versions: { ...VERSIONS, proof: "current", daemon: "eidnara-host/0.1.0" },
        };
        try {
            await withLauncher(started, async ({ pass, answers, starts, told, advance, root }) => {
                expect(await pass(false)).toMatchObject({ kind: "declined", isNotUp: true });
                advance(3_000);
                mkdirSync(join(root, FINISHED), { recursive: true });
                await answers();
                expect(await pass(true)).toMatchObject({ kind: "applied" });
                expect(served).toEqual(["transform.boundary", "transform"]);
                expect(told).toEqual([]);
                expect(starts()).toBe(2);
            });
        } finally {
            connect.mockRestore();
            closeProcessHostClients();
        }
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
            const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

describe("a body names the root its route was opened with", () => {
    test("a root the call was not routed by, and one with no UTF-8 name, reach the daemon as the caller wrote them", async () => {
        const base = mkdtempSync(join(tmpdir(), "eidnara-transport-bytes-root-"));
        try {
            const named = Buffer.concat([Buffer.from(join(base, "p-")), Buffer.from([0xff])]);
            mkdirSync(named);
            const link = join(base, "link");
            symlinkSync(named, link);
            // Two links to one directory: the call is routed by the first and its body names the second.
            mkdirSync(join(base, "plain"));
            const [routedBy, alsoNames] = [join(base, "one"), join(base, "other")];
            symlinkSync(join(base, "plain"), routedBy);
            symlinkSync(join(base, "plain"), alsoNames);
            const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
            const sent: unknown[] = [];
            const client = {
                ...ownBuild,
                routeOpen: async () => ({ channel: 9, epoch: 1 }) as unknown as RouteHandle,
                request: async (_route: RouteHandle, body: unknown) => sent.push(body),
            } as unknown as HostClient;
            transport.client = client;
            transport.ensureConnected = async () => over(transport, client);
            const calls: Array<[string, unknown]> = [
                ["/tmp", "/another/project"],
                ["/tmp", null],
                [routedBy, alsoNames],
                [link, link],
            ];
            const bodies = calls.map(([, project_root]) => ({
                method: "memory.capture.status",
                session_id: "s",
                project_root,
            }));
            for (const [index, [projectRoot]] of calls.entries()) {
                await transport.call({
                    sessionId: "s",
                    projectRoot,
                    method: "memory.capture.status",
                    body: bodies[index],
                });
            }
            expect(sent.map((body) => (body as { project_root: unknown }).project_root)).toEqual(
                calls.map(([, project_root]) => project_root),
            );
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });

    test("the capture and classifier calls of a session whose directory is a link carry the opened root", async () => {
        const base = mkdtempSync(join(tmpdir(), "eidnara-transport-body-root-"));
        try {
            const link = join(base, "link");
            mkdirSync(join(base, "project"));
            symlinkSync(join(base, "project"), link);
            const lease = "a".repeat(32);
            const classifier = "test/classifier";
            const replies: Record<string, unknown[]> = {
                "memory.capture": [{ state: "accepted" }],
                "memory.capture.next": [
                    {
                        state: "work",
                        lease,
                        model: "test/model",
                        system: "Extract facts.",
                        prompt: "A fact.",
                        max_output_tokens: 8192,
                        max_output_bytes: 131072,
                        max_duration_ms: 90000,
                    },
                    { state: "ready" },
                ],
                "memory.capture.submit": [{ state: "processed" }],
                "memory.review.classify.next": [
                    {
                        state: "work",
                        lease,
                        classifier,
                        request: JSON.stringify({ state: {}, questions: {} }),
                        max_duration_ms: 10_000,
                    },
                    { state: "disabled" },
                ],
                "memory.review.classify.submit": [{ state: "processed" }],
                "session.status": [{}],
            };
            const opened: string[] = [];
            const sent: Array<Record<string, unknown>> = [];
            const client = {
                ...ownBuild,
                routeOpen: async (_target: unknown, identity: { project_root: string }) => {
                    opened.push(identity.project_root);
                    return { channel: 9, epoch: 1 } as unknown as RouteHandle;
                },
                request: async (_route: RouteHandle, body: Record<string, unknown>) => {
                    sent.push(body);
                    return replies[String(body.method)]?.shift();
                },
            } as unknown as HostClient;
            const host = new HostModuleTransport("/tmp/unused-eidnara-host.json");
            const transport = internals(host);
            transport.client = client;
            transport.ensureConnected = async () => over(transport, client);
            const scope = { sessionId: "s", projectRoot: link };

            await createMemoryCaptureCheckpoint(host)({
                ...scope,
                messages: [{ id: "u1", role: "user", text: "Use port 4321 for staging." }],
            });
            await flushMemoryCapture(host, scope, async (work) => ({
                model: work.model,
                text: '{"version":1}',
            }));
            const pump = createReviewClassifierPump(host, async () => ({ changes: true }), {
                pollIntervalMs: 1,
            });
            pump.start({ ...scope, classifier });
            await pump.idle();
            const status = { method: "session.status", session_id: "s" };
            await host.call({ ...scope, method: "session.status", body: status });

            const root = realpathSync.native(link);
            expect(opened).toEqual([root]);
            expect(sent.map((body) => [body.method, body.project_root])).toEqual([
                ["memory.capture", root],
                ["memory.capture.next", root],
                ["memory.capture.submit", root],
                ["memory.capture.next", root],
                ["memory.review.classify.next", root],
                ["memory.review.classify.submit", root],
                ["memory.review.classify.next", root],
                ["session.status", undefined],
            ]);
            expect(sent.at(-1)).toEqual(status);
            // The rest of a body goes out as its caller wrote it.
            expect(sent[0]?.messages).toEqual([
                { id: "u1", role: "user", text: "Use port 4321 for staging." },
            ]);
            expect(sent[2]).toMatchObject({ lease, model: "test/model", output: '{"version":1}' });
            expect(sent[5]).toMatchObject({ lease, classifier, answers: { changes: true } });
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });

    test("a link that moves while its route opens leaves the body on the opened root", async () => {
        const base = mkdtempSync(join(tmpdir(), "eidnara-transport-moved-root-"));
        try {
            const link = join(base, "link");
            mkdirSync(join(base, "first"));
            mkdirSync(join(base, "second"));
            symlinkSync(join(base, "first"), link);
            const first = realpathSync.native(link);
            const sent: unknown[] = [];
            const client = {
                ...ownBuild,
                routeOpen: async (_target: unknown, identity: { project_root: string }) => {
                    expect(identity.project_root).toBe(first);
                    unlinkSync(link);
                    symlinkSync(join(base, "second"), link);
                    return { channel: 9, epoch: 1 } as unknown as RouteHandle;
                },
                request: async (_route: RouteHandle, body: unknown) => sent.push(body),
            } as unknown as HostClient;
            const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
            transport.client = client;
            transport.ensureConnected = async () => over(transport, client);
            const body = { method: "memory.capture.status", session_id: "s", project_root: link };
            await transport.call({
                sessionId: "s",
                projectRoot: link,
                method: "memory.capture.status",
                body,
            });
            expect(sent).toEqual([{ ...body, project_root: first }]);
        } finally {
            rmSync(base, { recursive: true, force: true });
        }
    });
});

describe("transient route-open rejections retry inside the deadline", () => {
    test("an allowlisted terminal code is retried and a later success is returned", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const route = { channel: 4, epoch: 1 } as unknown as RouteHandle;
        let attempts = 0;
        const client = {
            ...ownBuild,
            routeOpen: async () => {
                attempts += 1;
                if (attempts < 3) {
                    throw new HostCallError("terminal", "module is reloading", "module_reloading");
                }
                return route;
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        const ensured = await transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
        expect(ensured).toMatchObject({ route });
        expect(attempts).toBe(3);
    });

    test("a non-allowlisted terminal code is not retried", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let attempts = 0;
        const client = {
            ...ownBuild,
            routeOpen: async () => {
                attempts += 1;
                throw new HostCallError("terminal", "no such target", "unknown_target");
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        await expect(
            transport.ensureRoute("s", "/tmp", Deadline.start(5_000)),
        ).rejects.toMatchObject({ code: "unknown_target" });
        expect(attempts).toBe(1);
    });
});

describe("what the host answers about a route", () => {
    test("reaches the listener once for each route, and a listener that throws costs no route", async () => {
        const heard: unknown[] = [];
        const daemonId = Uint8Array.of(7);
        const transport = internals(
            new HostModuleTransport({
                connectionFile: join(tmpdir(), "unused-eidnara-host.json"),
                onRouteAnswer: ({ credentialDifferences, harnessUnavailable }, daemon) => {
                    heard.push([credentialDifferences, harnessUnavailable, daemon]);
                    throw new Error("a broken listener");
                },
            }),
        );
        const answers = [
            { credentialDifferences: { anthropic: "differs" as const } },
            { harnessUnavailable: "descriptor_absent" },
            {},
        ];
        let channel = 0;
        const client = {
            ...ownBuild,
            authenticated: { daemonVer: "test", daemonId },
            routeOpen: async () => new RouteHandle(++channel, 1, answers[channel - 1]),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        for (const session of ["a", "a", "b", "c"]) {
            await transport.ensureRoute(session, "/tmp", Deadline.start(5_000));
        }
        expect(channel).toBe(3);
        expect(heard).toEqual([
            [{ anthropic: "differs" }, undefined, daemonId],
            [undefined, "descriptor_absent", daemonId],
            [undefined, undefined, daemonId],
        ]);
    });
});

describe("a local close wins over recovery", () => {
    test("a body is not replayed after closeSession fenced the in-flight opening", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let opens = 0;
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const client = {
            ...ownBuild,
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    opens += 1;
                    finishOpen = resolve;
                }),
            closeRoute: async () => {},
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let opens = 0;
        const client = {
            ...ownBuild,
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
            return over(transport, client);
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const instance = new HostModuleTransport("/tmp/unused-eidnara-host.json");
        const transport = internals(instance);
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        transport.routes.set("s\0/tmp", {
            route,
            generation: 0,
        });

        expect(instance.hasSessionRoute("s")).toBe(true);
        expect(instance.hasSessionRoute("other")).toBe(false);
    });

    test("reports a route from its opening on, also behind a call that left it, until the session closes", async () => {
        const instance = new HostModuleTransport("/tmp/unused-eidnara-host.json");
        const transport = internals(instance);
        const opened = Promise.withResolvers<RouteHandle>();
        const client = {
            routeOpen: () => opened.promise,
            closeRoute: async () => undefined,
        } as unknown as HostClient;
        const expectedDaemonId = Uint8Array.from([1]);
        transport.ensureConnected = async () =>
            ({ client, generation: 0, expectedDaemonId }) as never;
        const has = () => ["s", "other"].map((session) => instance.hasSessionRoute(session));
        expect(has()).toEqual([false, false]);
        const hurried = transport.ensureRoute("s", tmpdir(), Deadline.start(20));
        await Bun.sleep(0);
        expect(has()).toEqual([true, false]);
        await expect(hurried).rejects.toBeInstanceOf(WaiterDetachedError);
        expect(has()).toEqual([true, false]);
        opened.resolve(new RouteHandle(7, 1));
        await Bun.sleep(5);
        expect(has()).toEqual([true, false]);
        instance.closeSession("s");
        expect(has()).toEqual([false, false]);
    });

    test("a deletion whose start check is out as its instance closes goes to the daemon that the check finds", async () => {
        const checked = Promise.withResolvers<void>();
        const daemonId = Uint8Array.from([1, 2, 3, 4]);
        const sent: unknown[] = [];
        const connect = spyOn(HostClient, "connect").mockResolvedValue({
            isClosed: false,
            authenticated: { daemonId },
            hostStatus: ownBuildStatus,
            routeOpen: async () => new RouteHandle(7, 1),
            request: async (_route: unknown, body: unknown) => {
                sent.push(body);
                return { ok: true, deleted_rows: 5 };
            },
            closeRoute: async () => {},
            closeAsync: async () => {},
        } as unknown as HostClient);
        try {
            const instance = new HostModuleTransport({
                demandStart: async () => {
                    await checked.promise;
                    const reason = "already_running";
                    return { ok: true, reason, storage: "ready", authenticatedDaemonId: daemonId };
                },
            });
            const deletion = instance.deleteSession("s", tmpdir());
            await Bun.sleep(0);
            instance.endStarts();
            checked.resolve();
            await deletion;
            expect(sent).toEqual([{ method: "session.delete", session_id: "s" }]);
        } finally {
            connect.mockRestore();
            await closeProcessHostClients();
        }
    });

    test("asks for no start any more behind a connection that is lost, once its instance closes", async () => {
        for (const isClosing of [false, true]) {
            let asked = 0;
            const instance = new HostModuleTransport({
                demandStart: async () => {
                    asked += 1;
                    return { ok: false, reason: "lifecycle_busy" } as never;
                },
            });
            // The connection stands as the call begins and is lost as it is sent, which the call tries once more.
            const client = {
                isClosed: false,
                close: async () => {},
                closeRoute: async () => {},
                request: async () => {
                    client.isClosed = true;
                    throw new HostCallError(
                        "not_sent",
                        "the connection closed",
                        "connection_dropped",
                    );
                },
            };
            const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
            const transport = internals(instance);
            Object.assign(transport, { client });
            const { ensureRoute } = transport;
            let isFirst = true;
            transport.ensureRoute = async function (this: unknown, ...args: never[]) {
                if (!isFirst)
                    return await (ensureRoute as (...all: never[]) => never).apply(this, args);
                isFirst = false;
                const routeKey = "s\0/tmp";
                return { client, route, routeKey, projectRoot: "/tmp", generation: 0 } as never;
            } as never;
            if (isClosing) instance.endStarts();
            const method = "memory.capture";
            const call = { sessionId: "s", projectRoot: "/tmp", method, body: { method } } as const;
            await expect(instance.call(call)).rejects.toThrow();
            expect([isClosing, asked]).toEqual([isClosing, isClosing ? 0 : 1]);
        }
    });

    test("a call queued behind the lane when the session closes does not send", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

        // `closeSession` lets go of the connection under the call that was sent, so its late response is discarded, and its outcome is unknown.
        expect(await first).toMatchObject({ kind: "outcome_unknown", code: "connection_changed" });
        expect(await queued).toMatchObject({ code: "session_closed" });
        expect(requests).toBe(1);
    });

    test("/eidnara-flush gives its status two seconds behind a wrapup and flushes without it", async () => {
        const instance = new HostModuleTransport(join(tmpdir(), "unused-eidnara-host.json"));
        const transport = internals(instance);
        const sent: unknown[] = [];
        let finishWrapup: ((value: unknown) => void) | undefined;
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: (_route: unknown, { method }: { method: string }) => {
                sent.push(method);
                if (method !== "session.wrapup") return Promise.resolve({ armed: true });
                return new Promise<unknown>((resolve) => {
                    finishWrapup = resolve;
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
        const handler = createEidnaraCommandHandler({
            moduleClient: instance,
            isSubagentSession: () => false,
            researcherOffText: "",
        });

        const wrapup = transport.call({
            sessionId: "s",
            projectRoot: "/tmp",
            method: "session.wrapup",
            body: { method: "session.wrapup" },
        });
        await Bun.sleep(0);
        const answer = answerOf(
            handler["command.execute.before"](
                { command: "eidnara-flush", sessionID: "s", arguments: "" },
                { parts: [] },
                {},
            ),
        );
        await Bun.sleep(FLUSH_STATUS_TIMEOUT_MS + 200);
        finishWrapup?.({ wrapped: true });

        expect(await wrapup).toEqual({ wrapped: true });
        expect(await answer).toContain("It could not be counted.");
        expect(sent).toEqual(["session.wrapup", "session.flush"]);
    });

    test("a call started after closeSession can use the lane after active work settles", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        transport.routes.set("s\0/tmp", { route, generation: 0 });
        transport.ensureRoute = async (sessionId) => ({
            client,
            route,
            routeKey: `${sessionId}\0/tmp`,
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

// Rejects a look ahead of the waits for the lane and the route, one at the first try alone, and a replay behind a no.
test("a deletion asks its caller in the moment ahead of each send, and a no sends nothing more", async () => {
    const dead = new HostCallError("terminal", "no such route", "unknown_channel");
    const cases = [
        { answers: [true, true], tries: [undefined], did: ["route", "asked", "sent"] },
        { answers: [false, true], tries: [undefined], did: ["route", "asked"] },
        {
            answers: [true, true],
            tries: [dead, undefined],
            did: ["route", "asked", "sent", "route", "asked", "sent"],
        },
        {
            answers: [true, false],
            tries: [dead, undefined],
            did: ["route", "asked", "sent", "route", "asked"],
        },
    ];
    for (const { answers, tries, did } of cases) {
        const instance = new HostModuleTransport("/tmp/unused-eidnara-host.json");
        const transport = internals(instance);
        const seen: string[] = [];
        const left = [...tries];
        const client = {
            closeRoute: async () => {},
            request: async () => {
                seen.push("sent");
                const failure = left.shift();
                if (failure) throw failure;
                return { ok: true };
            },
        } as unknown as HostClient;
        transport.client = client;
        const route = { channel: 9, epoch: 1 } as unknown as RouteHandle;
        transport.ensureRoute = async (sessionId) => {
            await Bun.sleep(1);
            seen.push("route");
            return { client, route, routeKey: `${sessionId}\0/tmp`, generation: 0 };
        };
        const asked = answers.values();
        const deletion = instance.deleteSession("s", "/tmp", () => {
            seen.push("asked");
            return asked.next().value === true;
        });
        const ended = await deletion.then(
            () => "deleted",
            () => "not deleted",
        );
        expect(seen).toEqual(did);
        expect(ended).toBe(did.at(-1) === "sent" ? "deleted" : "not deleted");
    }
});

// Rejects a deletion that is taken for done by any answer that is no error.
test("a deletion is over with the daemon's own yes alone", async () => {
    const instance = new HostModuleTransport("/tmp/unused-eidnara-host.json");
    const answered = spyOn(instance, "call");
    for (const answer of [
        undefined,
        null,
        "ok",
        {},
        { ok: false },
        { ok: "true" },
        { deleted_rows: 3 },
    ]) {
        answered.mockResolvedValue(answer);
        await expect(instance.deleteSession("s", "/tmp")).rejects.toThrow("did not say");
    }
    answered.mockResolvedValue({ ok: true, deleted_rows: 0 });
    await expect(instance.deleteSession("s", "/tmp")).resolves.toBeUndefined();
});

describe("credential rotation during a route bind", () => {
    test("the route binds and is cached under one credential snapshot even if the environment moves mid-bind", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const credentialName = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[credentialName];
        const sources: Array<Record<string, string | undefined> | undefined> = [];
        const opened: RouteHandle[] = [];
        const client = {
            ...ownBuild,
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
        transport.ensureConnected = async () => over(transport, client);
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

    test("never uses a route that claimed a credential which changed while it opened", async () => {
        const name = MODEL_EXECUTION_CREDENTIAL_NAMES[0] as string;
        const previous = process.env[name];
        const claimed: unknown[] = [];
        const closed: number[] = [];
        const client = {
            ...ownBuild,
            routeOpen: async (
                _target: unknown,
                _identity: unknown,
                options: { credentialSource: Record<string, string | undefined> },
            ) => {
                claimed.push(options.credentialSource[name]);
                process.env[name] = "made-up-second";
                return new RouteHandle(claimed.length, 1);
            },
            closeRoute: async ({ channel }: RouteHandle) => {
                closed.push(channel);
            },
        } as unknown as HostClient;
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);
        try {
            process.env[name] = "made-up-first";
            const ensured = await transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
            expect(claimed).toEqual(["made-up-first", "made-up-second"]);
            expect(closed).toEqual([1]);
            expect(ensured).toMatchObject({ route: { channel: 2 } });
        } finally {
            if (previous === undefined) delete process.env[name];
            else process.env[name] = previous;
        }
    });
});

describe("a provider whose address the harness moved", () => {
    /** A transport with its own source, and a daemon that has a credential for Anthropic alone. */
    function claiming(source: AddressSource) {
        const told: unknown[] = [];
        const moved: string[] = [];
        const stated: unknown[] = [];
        const words: unknown[] = [];
        const closed: RouteHandle[] = [];
        let onOpen = () => {};
        const credentialDifferences = { anthropic: "differs" };
        const addressDifferences = { openai: "absent_on_route" };
        const client = {
            ...ownBuild,
            routeOpen: async (
                _target: unknown,
                _identity: unknown,
                options: { moved: readonly string[]; addresses?: ProviderAddresses },
            ) => {
                moved.push(options.moved.join());
                stated.push(options.addresses);
                onOpen();
                return {
                    channel: moved.length,
                    epoch: 1,
                    credentialDifferences,
                    addressDifferences,
                } as unknown as RouteHandle;
            },
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
            },
        } as unknown as HostClient;
        const transport = internals(
            new HostModuleTransport({
                connectionFile: "/tmp/unused-eidnara-host.json",
                addresses: source,
                onRouteAnswer: (answer, _daemon, addresses) => {
                    words.push(answer.addressDifferences);
                    told.push([Object.keys(answer.credentialDifferences ?? {}).join(), addresses]);
                },
            }),
        );
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);
        return {
            told,
            moved,
            stated,
            words,
            closed,
            client,
            transport,
            meanwhile: (then: () => void) => {
                onOpen = then;
            },
            open: () => transport.ensureRoute("s", tmpdir(), Deadline.start(5_000)),
        };
    }
    const GATEWAY = "https://gateway.example";
    const EVERY = "anthropic,google,openai,amazon-bedrock";

    test("claims what the instance calls elsewhere, and opens anew once that is another provider", async () => {
        let addresses: Record<string, string> | undefined;
        const answered = Promise.withResolvers<void>();
        const { told, moved, closed, open } = claiming({
            current: () => addresses,
            known: answered.promise,
        });
        // The first call waits for the harness.
        const first = open();
        await Bun.sleep(20);
        expect(moved).toEqual([]);
        addresses = { anthropic: GATEWAY };
        answered.resolve();
        await first;
        await open();
        expect(moved).toEqual(["anthropic"]);
        addresses = {};
        const third = await open();
        expect(moved).toEqual(["anthropic", ""]);
        expect(closed).toHaveLength(1);
        expect(third.route).not.toBe(closed[0] as RouteHandle);
        expect(told).toEqual([
            ["anthropic", { anthropic: GATEWAY }],
            ["anthropic", {}],
        ]);
        // While nothing is known every provider can be elsewhere, and the user is told of no other credentials.
        addresses = undefined;
        const fourth = await open();
        expect((await open()).route).toBe(fourth.route);
        expect(moved.slice(2)).toEqual([EVERY]);
        expect(told.at(-1)).toEqual(["", undefined]);
        // A gateway for all of them claims the same, and is told all the same.
        addresses = Object.fromEntries(EVERY.split(",").map((provider) => [provider, GATEWAY]));
        await open();
        expect(moved.slice(3)).toEqual([EVERY]);
        expect(told.at(-1)).toEqual(["anthropic", addresses]);
    });

    test("states what the instance knows at each bind, and opens anew once that is another thing", async () => {
        const NOT_MOVED = "not_moved";
        let listed: ("anthropic" | "google" | "openai")[] = [];
        let addresses: Record<string, string> | undefined = {};
        const { moved, stated, words, closed, open, meanwhile } = claiming({
            current: () => addresses,
            listed: () => listed,
        });
        await open();
        listed = ["anthropic", "openai"];
        await open();
        await open();
        expect(stated).toEqual([{}, { anthropic: NOT_MOVED, openai: NOT_MOVED }]);
        // The claims are the same, and the route that stated less is closed.
        expect(moved).toEqual(["", ""]);
        expect(closed.map(({ channel }) => channel)).toEqual([1]);
        expect(words).toEqual([{ openai: "absent_on_route" }, { openai: "absent_on_route" }]);
        addresses = { openai: GATEWAY };
        await open();
        expect(stated.slice(2)).toEqual([{ anthropic: NOT_MOVED }]);
        // While nothing is known every provider can be elsewhere, so the route states none.
        addresses = undefined;
        await open();
        expect(stated.slice(3)).toEqual([{}]);
        expect(words.at(-1)).toEqual({ openai: "absent_on_route" });
        // A list that grows while the route opens has it opened again.
        addresses = {};
        meanwhile(() => {
            listed = ["anthropic", "google", "openai"];
        });
        await open();
        expect(stated.slice(4)).toEqual([
            { anthropic: NOT_MOVED, openai: NOT_MOVED },
            { anthropic: NOT_MOVED, google: NOT_MOVED, openai: NOT_MOVED },
        ]);
    });

    // The daemon reviews nothing by a model that the configuration of the route's bind did not name beside another one of its
    // provider: `a_model_named_behind_the_bind_reviews_nothing_that_the_host_would_refuse` in the Rust tests.
    test("opens anew once the user's file names other models, though what it states stays the same", async () => {
        for (const isShared of [false, true]) {
            let names = "openai/one";
            const source: AddressSource = {
                current: () => ({}),
                listed: () => ["openai"],
                names: () => names,
            };
            const stop = watchAddresses(tmpdir(), source);
            const own = isShared ? (undefined as unknown as AddressSource) : source;
            const { stated, closed, open } = claiming(own);
            await open();
            await open();
            expect(stated).toHaveLength(1);
            names = "openai/one openai/two";
            await open();
            await open();
            stop();
            expect(stated).toEqual(Array(2).fill({ openai: "not_moved" }));
            expect(closed.map(({ channel }) => channel)).toEqual([1]);
        }
    });

    // The daemon takes a changed fold authority at the first pass of a route that is the session's only one:
    // `a_quiescent_bind_changes_authority_in_both_directions_through_the_reset` and
    // `a_sibling_binding_keeps_the_change_pending_until_a_quiescent_bind` in the Rust tests. With both routes bound it
    // tells the user of another instance.
    test("opens the next route behind the close of the one that it replaces, where the requests on that one end soon", async () => {
        const listed: ("anthropic" | "google" | "openai")[] = ["openai"];
        const { client, transport, closed } = claiming({
            current: () => ({}),
            listed: () => listed,
        });
        const events: string[] = [];
        const written = Promise.withResolvers<void>();
        const { routeOpen, closeRoute } = client;
        const next = Promise.withResolvers<unknown>();
        Object.assign(client, {
            routeOpen: async (...args: Parameters<typeof routeOpen>) => {
                events.push("open");
                return await routeOpen.apply(client, args);
            },
            closeRoute: async (route: RouteHandle) => {
                events.push(`close ${route.channel}`);
                await closeRoute.call(client, route);
                await written.promise;
            },
            request: async (route: RouteHandle, { method }: { method: string }) => {
                events.push(`${method} on ${route.channel}`);
                return method === "memory.capture.next" ? await next.promise : { ok: true };
            },
        });
        const call = (method: "transform" | "memory.capture" | "memory.capture.next") =>
            transport.call({
                sessionId: "s",
                projectRoot: tmpdir(),
                method,
                body: { method },
            });
        const waits = call("memory.capture.next");
        await waitUntil(() => events.length === 2);
        listed.push("google");
        const first = call("transform").catch((error: unknown) => error);
        await Bun.sleep(20);
        // The list grows once more meanwhile, and another lane asks. Its route waits for the same one.
        listed.push("anthropic");
        const second = call("memory.capture");
        await Bun.sleep(20);
        expect(closed).toEqual([]);
        expect(events).toHaveLength(2);
        next.resolve({ ok: true });
        // The close can stand behind others in the client's list, and the next route waits until it is written.
        await waitUntil(() => events.length === 3);
        await Bun.sleep(20);
        expect(events).toHaveLength(3);
        written.resolve();
        expect(await Promise.all([waits, first, second])).toEqual(Array(3).fill({ ok: true }));
        expect(events.slice(0, 4)).toEqual(["open", "memory.capture.next on 1", "close 1", "open"]);
        expect(events.slice(4).sort()).toEqual(["memory.capture on 2", "transform on 2"]);
    });

    test("waits no longer than half a second for one route, however often the next opening is replaced meanwhile", async () => {
        const listed: ("anthropic" | "google" | "openai")[] = ["openai"];
        const { client, transport, stated } = claiming({
            current: () => ({}),
            listed: () => listed,
        });
        const next = Promise.withResolvers<unknown>();
        Object.assign(client, {
            request: async (_route: RouteHandle, { method }: { method: string }) =>
                method === "memory.capture.next" ? await next.promise : { ok: true },
        });
        const call = (method: "transform" | "memory.capture" | "memory.capture.next") =>
            transport.call({
                sessionId: "s",
                projectRoot: tmpdir(),
                method,
                body: { method },
            });
        const waits = call("memory.capture.next");
        await waitUntil(() => stated.length === 1);
        await Bun.sleep(5);
        const asked = performance.now();
        listed.push("google");
        const first = call("transform");
        await Bun.sleep(450);
        listed.push("anthropic");
        const second = call("memory.capture");
        expect(await Promise.all([first, second])).toEqual(Array(2).fill({ ok: true }));
        expect(performance.now() - asked).toBeLessThan(900);
        expect(stated).toHaveLength(2);
        next.resolve({ ok: true });
        await waits;
    });

    test("closes a route that stated less behind the requests that are under way on it, and with its session at once", async () => {
        for (const isSessionClosed of [false, true]) {
            const listed: ("google" | "openai")[] = ["openai"];
            const { client, transport, closed, stated } = claiming({
                current: () => ({}),
                listed: () => listed,
            });
            const answers: ((value: unknown) => void)[] = [];
            const channels: number[] = [];
            Object.assign(client, {
                request: (route: RouteHandle) => {
                    channels.push(route.channel);
                    return new Promise((resolve) => answers.push(resolve));
                },
            });
            const call = (method: "transform" | "memory.capture" | "memory.capture.next") =>
                transport.call({
                    sessionId: "s",
                    projectRoot: tmpdir(),
                    method,
                    body: { method },
                });
            const first = call("transform").catch((error: unknown) => error);
            await waitUntil(() => channels.length === 1);
            const beside = call("memory.capture.next").catch((error: unknown) => error);
            await waitUntil(() => channels.length === 2);
            listed.push("google");
            // Another lane of the session shares the route, and opens it anew.
            const second = call("memory.capture").catch((error: unknown) => error);
            await waitUntil(() => channels.length === 3);
            expect([channels, stated.length, closed]).toEqual([[1, 1, 2], 2, []]);
            if (isSessionClosed) {
                transport.closeSession("s");
                expect(closed.map(({ channel }) => channel).sort()).toEqual([1, 2]);
                for (const answer of answers) answer({ ok: true });
                await Promise.all([first, beside, second]);
                expect(closed).toHaveLength(2);
                continue;
            }
            answers[0]?.({ ok: 1 });
            expect(await first).toEqual({ ok: 1 });
            await Bun.sleep(5);
            expect(closed).toEqual([]);
            answers[1]?.({ ok: 2 });
            expect(await beside).toEqual({ ok: 2 });
            await waitUntil(() => closed.length === 1);
            expect(closed.map(({ channel }) => channel)).toEqual([1]);
            answers[2]?.({ ok: 3 });
            expect(await second).toEqual({ ok: 3 });
        }
    });

    test("keeps a replaced route until the cleanup of a request that was given up on it has ended", async () => {
        const listed: ("google" | "openai")[] = ["openai"];
        const { client, transport, closed } = claiming({
            current: () => ({}),
            listed: () => listed,
        });
        const cleaned = Promise.withResolvers<void>();
        const channels: number[] = [];
        const givenUp = Promise.withResolvers<unknown>();
        Object.assign(client, {
            request: async (route: RouteHandle) => {
                channels.push(route.channel);
                return route.channel === 1 ? await givenUp.promise : { ok: true };
            },
        });
        const call = (method: "transform" | "memory.capture") =>
            transport.call({ sessionId: "s", projectRoot: tmpdir(), method, body: { method } });
        const first = call("transform").catch((error: unknown) => error);
        await waitUntil(() => channels.length === 1);
        listed.push("google");
        await call("memory.capture");
        expect(channels).toEqual([1, 2]);
        const error = new HostCallError("outcome_unknown", "given up", "aborted");
        error.cleanup = cleaned.promise;
        givenUp.reject(error);
        expect(await first).toBe(error);
        await Bun.sleep(5);
        expect(closed).toEqual([]);
        cleaned.resolve();
        await waitUntil(() => closed.length === 1);
        expect(closed.map(({ channel }) => channel)).toEqual([1]);
    });

    test("are for a shared transport those of the instance that took the session while the route opened", async () => {
        const root = realpathSync(tmpdir());
        const plain: AddressSource = { current: () => ({}), listed: () => ["openai"] };
        const behind: AddressSource = {
            current: () => ({ anthropic: GATEWAY }),
            listed: () => ["google"],
        };
        const stops = [watchAddresses(root, plain), watchAddresses(join(root, "service"), behind)];
        try {
            await claiming(plain).open();
            const shared = claiming(undefined as unknown as AddressSource);
            let isTaken = false;
            shared.meanwhile(() => {
                if (!isTaken) sourceFor("s", behind);
                isTaken = true;
            });
            await shared.open();
            expect(shared.moved).toEqual(["", "anthropic"]);
            expect(shared.stated).toEqual([{ openai: "not_moved" }, { google: "not_moved" }]);
            expect(shared.closed.map(({ channel }) => channel)).toEqual([1]);
            // So are they where the session changes hands ahead of that, while the connection comes.
            sourceFor("s", plain);
            const late = claiming(undefined as unknown as AddressSource);
            const connected = late.transport.ensureConnected;
            late.transport.ensureConnected = async (...args: Parameters<typeof connected>) => {
                sourceFor("s", behind);
                return await connected(...args);
            };
            await late.open();
            expect([late.moved, late.stated]).toEqual([["anthropic"], [{ google: "not_moved" }]]);
        } finally {
            for (const stop of stops) stop();
        }
    });

    test("are read behind the connection, and anew at each try of the bind", async () => {
        let addresses: Record<string, string> = {};
        const { moved, transport, open, meanwhile } = claiming({ current: () => addresses });
        const connected = transport.ensureConnected;
        transport.ensureConnected = async (...args: Parameters<typeof connected>) => {
            await Bun.sleep(1);
            addresses = { anthropic: GATEWAY };
            return await connected(...args);
        };
        let tries = 0;
        meanwhile(() => {
            tries += 1;
            if (tries > 1) return;
            addresses = { google: GATEWAY };
            throw new HostCallError("terminal", "not yet", "module_reloading");
        });
        await open();
        expect(moved).toEqual(["anthropic", "google"]);
    });

    test("never uses a route whose address changed while it opened", async () => {
        let addresses: Record<string, string> | undefined;
        const { told, moved, closed, open, meanwhile } = claiming({ current: () => addresses });
        meanwhile(() => {
            addresses = { openai: GATEWAY };
        });
        const { route } = await open();
        expect(moved).toEqual([EVERY, "openai"]);
        expect(closed).toHaveLength(1);
        expect(closed[0]).not.toBe(route);
        expect(told).toEqual([["anthropic", { openai: GATEWAY }]]);
    });

    test("have Bedrock's in a Pi whose variable names a host that the daemon does not call", async () => {
        setHarness("pi");
        const environment = { AWS_ENDPOINT_URL: "https://u:secret@gw.corp/v1" };
        const status = (bedrock_endpoint?: string) => ({
            components: {
                model_execution: { metrics: bedrock_endpoint ? { bedrock_endpoint } : {} },
            },
        });
        const bedrock = { "amazon-bedrock": environment.AWS_ENDPOINT_URL };
        let id = 100;
        const at = (metrics: () => Record<string, unknown>, source: AddressSource) => {
            const claims = claiming(source);
            const asked: unknown[] = [];
            id += 1;
            Object.assign(claims.client, {
                authenticated: { daemonVer: "test", daemonId: Uint8Array.of(id) },
                hostStatus: async () => {
                    asked.push(id);
                    return { ...(await ownBuildStatus()), metrics: metrics() };
                },
            });
            claims.transport.ensureConnected = async () => ({
                ...over(claims.transport, claims.client),
                expectedDaemonId: Uint8Array.of(id),
            });
            return { ...claims, asked };
        };
        const pi: AddressSource = {
            current: () => ({}),
            listed: () => ["openai", "amazon-bedrock"],
            environment,
        };
        // What a route states: nothing of Bedrock while the daemon's address for it is another one, or is not read.
        const [openai, both] = [
            { openai: "not_moved" },
            { openai: "not_moved", "amazon-bedrock": "not_moved" },
        ];
        try {
            const without = at(() => status(), pi);
            await without.open();
            await without.open();
            expect(without.moved).toEqual(["amazon-bedrock"]);
            expect(without.stated).toEqual([openai]);
            expect(without.told).toEqual([["anthropic", bedrock]]);
            // What a daemon has told holds for as long as it runs.
            expect(without.asked).toHaveLength(1);

            const same = at(() => status("https://gw.corp"), pi);
            await same.open();
            expect(same.moved).toEqual([""]);
            expect(same.stated).toEqual([both]);

            // One that has not measured its model calls yet is asked again.
            let metrics: Record<string, unknown> = {};
            const young = at(() => metrics, pi);
            await young.open();
            metrics = status("https://gw.corp");
            await young.open();
            expect(young.moved).toEqual(["amazon-bedrock", ""]);
            expect(young.stated).toEqual([openai, both]);
            // The first answer says that nobody knows yet, and not that the two differ.
            expect(young.told).toEqual([
                ["anthropic", { "amazon-bedrock": NOT_TOLD }],
                ["anthropic", {}],
            ]);

            // The claim is the same where it calls another host in the end, and the user is told all the same.
            metrics = {};
            const elsewhere = at(() => metrics, pi);
            await elsewhere.open();
            metrics = status("https://other.corp");
            await elsewhere.open();
            expect(elsewhere.moved).toEqual(["amazon-bedrock", "amazon-bedrock"]);
            expect(elsewhere.stated).toEqual([openai, openai]);
            expect(elsewhere.told.at(-1)).toEqual(["anthropic", bedrock]);

            // A bind that is tried again while the daemon starts asks again as well.
            metrics = {};
            const starting = at(() => metrics, pi);
            starting.meanwhile(() => {
                if (starting.moved.length > 1) return;
                metrics = status("https://gw.corp");
                throw new HostCallError("terminal", "not yet", "module_reloading");
            });
            await starting.open();
            expect(starting.moved).toEqual(["amazon-bedrock", ""]);
            expect(starting.stated).toEqual([openai, both]);
            expect(starting.told).toEqual([["anthropic", {}]]);

            // The memory tools' transport serves every session of the process.
            const stop = watchAddresses(tmpdir(), pi);
            const shared = at(() => status(), undefined as unknown as AddressSource);
            await shared.open();
            stop();
            expect(shared.moved).toEqual(["amazon-bedrock"]);

            // Models.json goes first, the public address of the region is none, and without a variable nobody is asked.
            const inModels = at(() => status(), {
                ...pi,
                current: () => ({ "amazon-bedrock": GATEWAY }),
            });
            await inModels.open();
            expect(inModels.told).toEqual([["anthropic", { "amazon-bedrock": GATEWAY }]]);
            const own = "https://bedrock-runtime.eu-central-1.amazonaws.com";
            for (const [AWS_REGION, moved] of [
                ["eu-central-1", ""],
                ["us-east-1", "amazon-bedrock"],
            ] as const) {
                const environment = { AWS_ENDPOINT_URL: own, AWS_REGION };
                const written = at(() => status(), { ...pi, environment });
                await written.open();
                expect([AWS_REGION, written.moved]).toEqual([AWS_REGION, [moved]]);
            }
            // The AWS SDK of a Pi takes the FIPS host by a setting that the daemon is not started with.
            const fips = at(() => status(), {
                ...pi,
                environment: { AWS_USE_FIPS_ENDPOINT: "true", AWS_REGION: "us-east-1" },
            });
            await fips.open();
            expect(fips.moved).toEqual(["amazon-bedrock"]);
            const atFips = at(
                () => status("https://bedrock-runtime-fips.us-east-1.amazonaws.com"),
                {
                    ...pi,
                    environment: { AWS_USE_FIPS_ENDPOINT: "true", AWS_REGION: "us-east-1" },
                },
            );
            await atFips.open();
            expect(atFips.moved).toEqual([""]);
            const plain = at(() => status(), { ...pi, environment: {} });
            await plain.open();
            expect([plain.moved, plain.asked]).toEqual([[""], []]);
            expect(plain.stated).toEqual([both]);
            // An extension of Pi's sets the variable behind the start, and Pi's client reads it at its next call.
            process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME = "https://late.corp";
            await plain.open();
            expect(plain.moved).toEqual(["", "amazon-bedrock"]);
            expect(plain.told.at(-1)).toEqual([
                "anthropic",
                { "amazon-bedrock": "https://late.corp" },
            ]);
            const atLate = at(() => status("https://late.corp"), { ...pi, environment: {} });
            await atLate.open();
            expect(atLate.moved).toEqual([""]);
            // Either of the two counts: the daemon calls the late address and not that of the start.
            const twice = at(() => status("https://late.corp"), pi);
            await twice.open();
            expect(twice.moved).toEqual(["amazon-bedrock"]);
            delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
            // OpenCode asks none of these variables.
            _resetHarnessForTesting();
            const other = at(() => status(), pi);
            await other.open();
            expect([other.moved, other.asked]).toEqual([[""], []]);
        } finally {
            delete process.env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME;
            _resetHarnessForTesting();
        }
    });

    test("are those of the instance that a transport serves, and by the directory where it serves several", async () => {
        const stop = watchAddresses(tmpdir(), { current: () => ({ google: GATEWAY }) });
        try {
            const own = claiming({ current: () => ({}) });
            await own.open();
            expect(own.moved).toEqual([""]);
            const shared = claiming(undefined as unknown as AddressSource);
            await shared.open();
            expect(shared.moved).toEqual(["google"]);
        } finally {
            stop();
        }
    });

    test("are for a session those of its own instance, also over the transport that serves several", async () => {
        const root = realpathSync(tmpdir());
        const plain: AddressSource = { current: () => ({}) };
        const behind: AddressSource = { current: () => ({ anthropic: GATEWAY }) };
        const stop = watchAddresses(root, plain);
        const stopNested = watchAddresses(join(root, "service"), behind);
        try {
            const shared = claiming(undefined as unknown as AddressSource);
            // The sidebar can ask ahead of the session's first message. Nobody knows then whose session it is.
            await shared.open();
            expect(shared.moved).toEqual(["anthropic"]);
            // The daemon takes the newest route of a session for its keys, so this one must not say another thing than
            // the session's own.
            await claiming(plain).open();
            await shared.open();
            expect(shared.moved).toEqual(["anthropic", ""]);
            await claiming(behind).open();
            await shared.open();
            expect(shared.moved).toEqual(["anthropic", "", "anthropic"]);
            // Its instance has ended, so the session goes by those that are left.
            stopNested();
            await shared.open();
            expect(shared.moved).toEqual(["anthropic", "", "anthropic", ""]);
        } finally {
            stop();
            stopNested();
        }
    });
});

describe("route opening observes the caller's abort", () => {
    test("a route that binds after its caller's deadline is kept for the session's next call", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const closed: RouteHandle[] = [];
        const client = {
            ...ownBuild,
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    finishOpen = resolve;
                }),
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        const hurried = transport.ensureRoute("s", "/tmp", Deadline.start(10));
        await expect(hurried).rejects.toBeInstanceOf(WaiterDetachedError);

        const late = { channel: 5, epoch: 1 } as unknown as RouteHandle;
        finishOpen?.(late);
        await Bun.sleep(0);
        const next = await transport.ensureRoute("s", "/tmp", Deadline.start(1_000));
        expect(next).toMatchObject({ route: late });
        expect(closed).toEqual([]);
    });

    test("the tries of one opening are written ahead of one end", async () => {
        const file = join(tmpdir(), "unused-eidnara-host.json");
        const transport = internals(new HostModuleTransport(file));
        const ends: Deadline[] = [];
        const client = {
            ...ownBuild,
            routeOpen: async (_target: unknown, _identity: unknown, options: object) => {
                ends.push((options as { sendBy: Deadline }).sendBy);
                if (ends.length === 3) return { channel: 4, epoch: 1 };
                throw new HostCallError("terminal", "module is reloading", "module_reloading");
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        await transport.ensureRoute("s", "/tmp", Deadline.start(5_000));
        const [end] = ends as [Deadline];
        expect(ends).toHaveLength(3);
        expect(ends.every((one) => one === end)).toBe(true);
        // Two waits lie behind it, a tenth and two tenths of a second.
        expect(end.remainingMs()).toBeLessThan(30_000 - 200);
    });

    test("an abort while routeOpen is pending settles the caller and lets the open finish into the cache", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let finishOpen: ((route: RouteHandle) => void) | undefined;
        const route = { channel: 3, epoch: 1 } as unknown as RouteHandle;
        const client = {
            ...ownBuild,
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    finishOpen = resolve;
                }),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        const controller = new AbortController();
        const reason = new Error("caller gave up");
        const waiting = transport.ensureRoute(
            "s",
            "/tmp",
            Deadline.start(10_000),
            controller.signal,
        );
        while (!finishOpen) await Bun.sleep(1);
        controller.abort(reason);
        await expect(waiting).rejects.toBe(reason);

        finishOpen?.(route);
        await Bun.sleep(0);
        const cached = await transport.ensureRoute("s", "/tmp", Deadline.start(10_000));
        expect(cached).toMatchObject({ route });
    });

    test("a joiner of a shared opening times out on its own deadline", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let opens = 0;
        const client = {
            ...ownBuild,
            routeOpen: () => {
                opens += 1;
                return new Promise<RouteHandle>(() => {});
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        const controller = new AbortController();
        const first = transport.ensureRoute("s", "/tmp", Deadline.start(30_000), controller.signal);
        while (opens === 0) await Bun.sleep(1);
        controller.abort(new Error("first gave up"));
        await first.catch(() => undefined);

        const joined = await Promise.race([
            transport.ensureRoute("s", "/tmp", Deadline.start(20)).catch((error: unknown) => error),
            Bun.sleep(500).then(() => "still_waiting"),
        ]);
        expect(joined).toMatchObject({ code: "ETIMEDOUT" });
        expect(opens).toBe(1);
        // The joiner's expiry is its own; it must not read as a connection failure.
        expect(joined).toBeInstanceOf(WaiterDetachedError);
        expect(__moduleTransportTest.isConnectionFailure(joined)).toBe(false);
    });

    test("a close during route-open backoff stops the next bind attempt", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let attempts = 0;
        const client = {
            ...ownBuild,
            routeOpen: async () => {
                attempts += 1;
                throw new HostCallError("terminal", "module is reloading", "module_reloading");
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);

        const opening = transport
            .ensureRoute("s", "/tmp", Deadline.start(5_000))
            .catch((error: unknown) => error);
        await Bun.sleep(0);
        expect(attempts).toBe(1);
        transport.closeSession("s");
        const outcome = await opening;
        expect(outcome).toMatchObject({
            code: "ECONNRESET",
            message: "module route was closed while it opened",
        });
        expect(attempts).toBe(1);
    });

    test("an opening bound under older credentials is fenced, not joined", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const opens: Array<(route: RouteHandle) => void> = [];
        const closed: RouteHandle[] = [];
        const written = Promise.withResolvers<void>();
        const client = {
            ...ownBuild,
            routeOpen: () =>
                new Promise<RouteHandle>((resolve) => {
                    opens.push(resolve);
                }),
            closeRoute: async (route: RouteHandle) => {
                closed.push(route);
                await written.promise;
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);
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
            while (opens.length === 0) await Bun.sleep(1);
            controller.abort(new Error("first gave up"));
            await first.catch(() => undefined);
            expect(opens).toHaveLength(1);

            process.env[credentialName] = `${previous ?? ""}rotated`;
            const second = transport.ensureRoute("s", "/tmp", Deadline.start(10_000));
            // The daemon can have bound the first one, so the second is written once that one is closed.
            await Bun.sleep(20);
            expect(opens).toHaveLength(1);
            const staleRoute = { channel: 1, epoch: 1 } as unknown as RouteHandle;
            const freshRoute = { channel: 2, epoch: 1 } as unknown as RouteHandle;
            opens[0]?.(staleRoute);
            await waitUntil(() => closed.length === 1);
            await Bun.sleep(20);
            expect(opens).toHaveLength(1);
            written.resolve();
            await waitUntil(() => opens.length === 2);
            opens[1]?.(freshRoute);
            expect(await second).toMatchObject({ route: freshRoute });
            expect(closed).toEqual([staleRoute]);
            // One that is never answered holds the next one up for half a second, and not for good.
            process.env[credentialName] = `${previous ?? ""}again`;
            void transport.ensureRoute("t", "/tmp", Deadline.start(10_000)).catch(() => undefined);
            await waitUntil(() => opens.length === 3);
            process.env[credentialName] = `${previous ?? ""}once more`;
            const third = transport.ensureRoute("t", "/tmp", Deadline.start(10_000));
            await waitUntil(() => opens.length === 4);
            opens[3]?.(freshRoute);
            expect(await third).toMatchObject({ route: freshRoute });
            opens[2]?.(staleRoute);
        } finally {
            if (previous === undefined) delete process.env[credentialName];
            else process.env[credentialName] = previous;
        }
    });
});

describe("possibly sent bodies fence the session lane", () => {
    test("an expired budget is refused before the body reaches the facade", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        let releaseTeardown: (() => void) | undefined;
        const teardown = new Promise<void>((resolve) => {
            releaseTeardown = resolve;
        });
        transport.letGo = () => teardown;
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        const client = {
            request: () =>
                Promise.reject(
                    new HostCallError("outcome_unknown", "lost after send", "connection_dropped"),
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
                    new HostCallError("outcome_unknown", "lost after send", "connection_dropped"),
                );
            },
        };
        const shared = client as unknown as HostClient;
        transport.client = shared;
        const letGo = (): Promise<void> => shared.closeAsync();
        const lease: ProcessClientLease = {
            client: Promise.resolve(shared),
            dialed: true,
            release: letGo,
            disown: letGo,
            retire: letGo,
            alsoChecked: () => {},
        };
        transport.lease = lease;
        const replacement = {
            isClosed: false,
            request: async () => ({ ok: true }),
        } as unknown as HostClient;
        let routeOpenings = 0;
        transport.ensureRoute = async () => {
            routeOpenings += 1;
            if (routeOpenings === 1) {
                return { client: shared, lease, route, routeKey: "s\0/tmp", generation: 0 };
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

describe("capture work has a lane of its own", () => {
    /** A transport over a client that opens a route when told to and holds the answer to each call of `held` until it is told. */
    function capturing(held = "memory.capture.") {
        const transport = internals(
            new HostModuleTransport(join(tmpdir(), "unused-eidnara-host.json")),
        );
        const opening = Promise.withResolvers<RouteHandle>();
        const answers: ((value: unknown) => void)[] = [];
        const sent: string[] = [];
        let opens = 0;
        const client = {
            ...ownBuild,
            routeOpen: () => {
                opens += 1;
                return opening.promise;
            },
            closeRoute: async () => {},
            request: async (_route: RouteHandle, { method }: { method: string }) => {
                sent.push(method);
                if (!method.startsWith(held)) return { method };
                const answer = Promise.withResolvers<unknown>();
                answers.push(answer.resolve);
                return await answer.promise;
            },
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => over(transport, client);
        const call = (method: ModuleMethod, fields = {}) => {
            const calling = transport.call({
                sessionId: "s",
                projectRoot: tmpdir(),
                method,
                body: { method, ...fields },
            });
            // A call that fails ahead of its assertion is not an unhandled rejection.
            calling.catch(() => undefined);
            return calling;
        };
        return {
            transport,
            call,
            sent,
            opens: () => opens,
            open: () => opening.resolve({ channel: 7, epoch: 1 } as unknown as RouteHandle),
            answer: (value: unknown) => answers.shift()?.(value),
        };
    }

    test.each([
        "memory.capture.next",
        "memory.capture.submit",
    ] as const)("%s holds no other call of its session back, and later capture work keeps its order", async (held) => {
        const { call, sent, opens, open, answer } = capturing();
        const first = call(held);
        const boundary = call("transform.boundary");
        await Bun.sleep(0);
        // The two calls wait for one opening of the session's route.
        expect(opens()).toBe(1);
        open();
        await expect(boundary).resolves.toEqual({ method: "transform.boundary" });

        const second = call("memory.capture.next");
        await expect(call("memory.capture")).resolves.toEqual({ method: "memory.capture" });
        expect(sent).toEqual([held, "transform.boundary", "memory.capture"]);
        answer("first");
        await expect(first).resolves.toBe("first");
        await Bun.sleep(0);
        expect(sent.slice(3)).toEqual(["memory.capture.next"]);
        answer("second");
        await expect(second).resolves.toBe("second");
        expect(opens()).toBe(1);
    });

    test("an offer of messages holds neither the prompt nor capture work back, and the next offer waits for it", async () => {
        const { call, sent, open, answer } = capturing("memory.capture");
        const first = call("memory.capture");
        open();
        await Bun.sleep(0);
        const work = call("memory.capture.next");
        const second = call("memory.capture");
        for (const method of ["transform.boundary", "transform"] as const)
            await expect(call(method)).resolves.toEqual({ method });
        expect(sent).toEqual([
            "memory.capture",
            "memory.capture.next",
            "transform.boundary",
            "transform",
        ]);
        answer("first");
        await expect(first).resolves.toBe("first");
        await Bun.sleep(0);
        expect(sent.slice(4)).toEqual(["memory.capture"]);
        answer("work");
        answer("second");
        await expect(work).resolves.toBe("work");
        await expect(second).resolves.toBe("second");
    });

    test.each([
        ["session.status", { looks: true }],
        ["memory.capture.drop", { all: false, preview: true }],
    ] as const)("no prompt waits for a %s that the user asked for, and a drop waits for its count", async (held, fields) => {
        const { call, sent, open, answer } = capturing(held);
        const first = call(held, fields);
        open();
        await Bun.sleep(0);
        const second = call("memory.capture.drop", { all: false, preview: false });
        for (const method of ["transform.boundary", "transform"] as const)
            await expect(call(method)).resolves.toEqual({ method });
        expect(sent).toEqual([held, "transform.boundary", "transform"]);
        answer("first");
        await expect(first).resolves.toBe("first");
        await Bun.sleep(0);
        expect(sent.slice(3)).toEqual(["memory.capture.drop"]);
        answer("second");
        await second;
        // A status that nobody asked for looks at no file, and keeps its order among the other calls.
        const polled = capturing("session.status");
        const status = polled.call("session.status");
        polled.open();
        await Bun.sleep(0);
        const prompt = polled.call("transform");
        await Bun.sleep(0);
        expect(polled.sent).toEqual(["session.status"]);
        polled.answer("status");
        await status;
        await expect(prompt).resolves.toEqual({ method: "transform" });
    });

    test.each([
        ["memory.capture.drop", "memory.capture.drop"],
        ["memory.capture.submit", "memory.capture.next"],
        ["memory.capture", "memory.capture"],
    ] as const)("a close of the session ends the %s behind which a %s waits, and none is sent behind it", async (held, waiting) => {
        const { transport, call, sent, open, answer } = capturing("memory.capture");
        const first = call(held);
        open();
        await Bun.sleep(0);
        const queued = call(waiting);
        transport.closeSession("s");
        answer("stored");
        await expect(first).resolves.toBe("stored");
        await expect(queued).rejects.toMatchObject({ code: "session_closed" });
        expect(sent).toEqual([held]);
    });

    test("a close of the session lets go of a dial that only its capture work waits for", async () => {
        const { transport, call } = capturing();
        const letGo = mock(async () => {});
        transport.letGo = letGo;
        transport.ensureConnected = () => new Promise(() => {});
        void call("memory.capture.next");
        await Bun.sleep(0);
        transport.closeSession("s");
        expect(letGo).toHaveBeenCalledTimes(1);
    });
});

describe("call policy is keyed off the body it forwards", () => {
    test.each([
        "eidnara_note",
        "eidnara_search",
    ] as const)("accepts the %s facade body and normal method-discriminated bodies", async (facade) => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const facadeBody = { name: facade, arguments: { action: "read" } };
        const normalBody = { method: "session.status" };

        await expect(
            transport.call({
                sessionId: "s",
                projectRoot: "/tmp",
                method: facade,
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

describe("a failed call that can be made again", () => {
    const status = { sessionId: "s", projectRoot: "/tmp", method: "session.status" } as const;
    const failed = async (transport: TransportInternals): Promise<unknown> =>
        await transport
            .call({ ...status, body: { method: "session.status" } })
            .catch((error: unknown) => error);
    const refusing = (outcome: object) => {
        let asked = 0;
        const demandStart: ManagedDemandStart = async () => {
            asked += 1;
            return outcome as never;
        };
        const transport = internals(new HostModuleTransport({ demandStart }));
        return { transport, asked: () => asked };
    };

    test("tells a daemon on its way up from one that no waiting mends", async () => {
        for (const [outcome, later] of [
            [{ ok: false, reason: "starting" }, "starting"],
            [{ ok: false, reason: "lifecycle_busy" }, "starting"],
            [{ ok: true, storage: "starting" }, "starting"],
            [{ ok: false, reason: "startup_timeout" }, "absent"],
            [{ ok: false, reason: "native_probe_unavailable" }, "absent"],
            [{ ok: true, storage: "unavailable", storageReported: false }, "absent"],
            [{ ok: true, storage: "unavailable", storageReported: true }, "failed"],
            [{ ok: true, storage: "ready" }, "failed"],
            [{ ok: false, reason: "native_payload_missing" }, "failed"],
            [{ ok: false, reason: "data_dir_insecure" }, "failed"],
            [{ ok: false, reason: "connections_full" }, "full"],
            [{ ok: false, reason: "insufficient_storage" }, "failed"],
        ] as const) {
            const { transport } = refusing(outcome);
            expect([outcome, answersLater(await failed(transport))]).toEqual([outcome, later]);
        }
    });

    test("tells a lost connection, a busy daemon and a time that ran out from a refusal", () => {
        for (const [error, later] of [
            [Object.assign(new Error("connect"), { code: "ECONNREFUSED" }), "absent"],
            [new HostCallError("outcome_unknown", "late", "request_deadline"), "absent"],
            [new HostCallError("not_sent", "late", "deadline_expired"), "absent"],
            [new HostCallError("terminal", "full", "server_busy"), "absent"],
            [new WaiterDetachedError("deadline"), "starting"],
            [new WaiterDetachedError("deadline", "while it waited"), "absent"],
            [new HostCallError("not_sent", "large", "frame_body_too_large"), undefined],
            // A place that comes free: in the ring, and behind the pages of another pass.
            [new HostCallError("not_sent", "full", "ring_full"), "absent"],
            [
                new HostCallError("terminal", "pages", "authority_transform_page_in_progress"),
                "absent",
            ],
            [Object.assign(new Error("a mount in use"), { code: "EBUSY" }), undefined],
            // A daemon that has just come back: its store is not open yet, or its module is not there yet.
            [new HostCallError("terminal", "store", "store_unavailable"), "absent"],
            [new HostCallError("terminal", "module", "unknown_module"), "absent"],
            [new HostCallError("terminal", "store", "store_load_failed"), undefined],
            // A word that a refused start has as well.
            [new HostCallError("terminal", "a unit failed", "internal_error"), undefined],
            [new TypeError("no function"), undefined],
        ] as const)
            expect([error.message, answersLater(error)]).toEqual([error.message, later]);
    });

    test("a request waits over each look that saw nothing, up to the first answer that stays", async () => {
        const started = { ok: true, reason: "started", checks: [] };
        const stays = [
            [{ result: started, storage: "unavailable", storageReported: true }, "failed"],
            [{ result: { ok: false, reason: "incompatible_daemon" }, storage: null }, "failed"],
            [{ result: { ok: false, reason: "connections_full" }, storage: null }, "full"],
        ] as const;
        for (const [last, end] of stays) {
            const outcomes: object[] = [
                { result: started, storage: "starting", storageReported: true },
                { result: started, storage: "unavailable", storageReported: false },
                { result: { ok: false, reason: "native_probe_unavailable" }, storage: null },
                { result: { ok: false, reason: "startup_timeout" }, storage: null },
                last,
            ];
            const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
                hasLaunchTarget: true,
                demandStart: async () => outcomes.shift(),
                obstacle: () => undefined,
            } as never);
            const told: string[] = [];
            const values = [{ id: "m1", text: "word ".repeat(2_000) }];
            try {
                const transport = new HostModuleTransport({
                    demandStart: createLazyManagedDemandStart({
                        declaringModuleUrl: import.meta.url,
                        parentPackageName: "@eidnara/opencode",
                    }),
                });
                const client = createTransformSessionClient({
                    moduleClient: transport,
                    summaryWait: { forMs: 60_000, everyMs: 0, lastMs: 0 },
                });
                const admitted = new TransformCaptureAdmission().admit("ses");
                if (!("lease" in admitted)) throw new Error("admission declined");
                await client.run("ses", admitted.lease, {
                    ...sourceOf(values),
                    measure: () => () => ({ bytes: 1, blocks: 1 }),
                    longestInput: () => 1_000,
                    waits: (wait) => told.push(wait),
                });
                expect([end, told, outcomes]).toEqual([end, ["starting", end], []]);
            } finally {
                policy.mockRestore();
            }
        }
    });

    test("tells a full lane of the session's own calls from every other failure, and keeps the connection", async () => {
        const transport = internals(new HostModuleTransport("/unused-eidnara-host.json"));
        transport.ensureRoute = () => new Promise(() => {});
        const before = transport.connectionGeneration;
        const calls = Array.from({ length: 200 }, () => failed(transport));
        const refused = await Promise.race(calls);
        expect(refused).toMatchObject({ code: "EBUSY" });
        expect(answersLater(refused)).toBe("absent");
        expect(transport.connectionGeneration).toBe(before);
    });

    test("reads the native addon's own words", () => {
        const source = readFileSync(
            join(import.meta.dir, "../../../../shm-native/src/lib.rs"),
            "utf8",
        );
        const words = [
            ...source.matchAll(/error\("(shared-memory (?:setup failed|identity)[^"]*)"\)/g),
        ];
        const texts = new Set(words.map(([, text = ""]) => text));
        const said = [...texts].map((text) => [text, answersLater(new Error(text))]);
        expect(said).toEqual([
            ["shared-memory identity mismatch", "absent"],
            ["shared-memory setup failed: the daemon serves as many connections as it can", "full"],
            ["shared-memory setup failed", "absent"],
        ]);
    });

    test("asks for the daemon again at once where a caller ends the time between two tries", async () => {
        for (const [reason, later] of [
            ["starting", "starting"],
            ["incompatible_daemon", "failed"],
        ] as const) {
            const { transport, asked } = refusing({ ok: false, reason });
            await failed(transport);
            const paused = await failed(transport);
            expect(paused).toMatchObject({ code: "EIDNARA_HOST_CONNECTION_BACKOFF" });
            expect(answersLater(paused)).toBe(later);
            expect(asked()).toBe(1);
            transport.endBackoff();
            expect(answersLater(await failed(transport))).toBe(later);
            expect(asked()).toBe(2);
        }
    });

    test("pauses no longer behind many tries that a caller paces itself than behind one", async () => {
        const { transport } = refusing({ ok: false, reason: "starting" });
        for (let tries = 0; tries < 20; tries += 1) {
            transport.endBackoff();
            await failed(transport);
        }
        const [, pause] = /another (\d+) ms/.exec(String(await failed(transport))) ?? [];
        expect(Number(pause)).toBeLessThanOrEqual(1_000);
    });
});

describe("connection backoff is not a connection failure", () => {
    test("one expired connection-file snapshot deadline leaves the next dial unthrottled, two in a row back off", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const refusal = new HostCallError(
            "not_sent",
            "frame body length 67108865 exceeds max 67108864",
            "frame_body_too_large",
        );
        fakeRoute(transport, () => Promise.reject(refusal));
        let invalidations = 0;
        transport.letGo = async () => {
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const rotated = {} as unknown as HostClient;
        const dialed = {
            ...ownBuild,
            routeOpen: () =>
                Promise.reject(Object.assign(new Error("socket hang up"), { code: "ECONNRESET" })),
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = rotated;
        const before = transport.connectionGeneration;
        transport.ensureConnected = async () => {
            // The attempt finds the cached client's daemon replaced, retires it, and dials.
            if (transport.client === rotated) {
                void transport.letGo();
                transport.client = dialed;
            }
            if (transport.client !== dialed) throw new Error("no daemon to dial");
            return over(transport, dialed);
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const replacement = {} as unknown as HostClient;
        const retired = {
            ...ownBuild,
            routeOpen: async () => {
                // While the route opens, another holder retires this client and a second call dials its replacement.
                void transport.letGo();
                transport.client = replacement;
                throw Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
            },
            closeRoute: async () => {},
        } as unknown as HostClient;
        transport.client = retired;
        const before = transport.connectionGeneration;
        transport.ensureConnected = async () => over(transport, retired);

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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const route = { channel: 7, epoch: 1 } as unknown as RouteHandle;
        let opens = 0;
        const client = {
            ...ownBuild,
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
        transport.ensureConnected = async () => over(transport, client);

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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        fakeRoute(transport, async () => {
            // Another caller retires the connection while the daemon is answering.
            await transport.letGo();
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

    test("@eidnara/opencode offers the program it runs in by its path, whatever an install calls it and whichever release it is", () => {
        // The daemon looks for its copy of the pinned release by the digest, ahead of the offered program. An OpenCode
        // that is not offered would leave a fresh daemon without the copy that it has.
        for (const program of [
            ".opencode/bin/opencode",
            "opencode-ai/bin/opencode.exe",
            "another-release/opencode",
        ]) {
            const reasons: string[] = [];
            const envelope = buildManagedStartupEnvelope(
                "@eidnara/opencode",
                { OPENAI_API_KEY: "secret", PATH: "/poisoned" },
                `/proc/self/${program}`,
                undefined,
                resolveWithin("/home/u"),
                undefined,
                (harness, reason) => reasons.push(`${harness}: ${reason}`),
            );
            expect(envelope, program).toEqual({
                schema: 2,
                opencode: {
                    manifest_sha256: productionInputs.harnesses.opencode.closure.sha256,
                    source_roots: { runtime: `/home/u/${program}` },
                },
                credentials: { OPENAI_API_KEY: "secret" },
            });
            expect(reasons, program).toEqual([]);
        }
    });

    test("offers the closure that fits, whatever keeps an earlier one from fitting", () => {
        const [closure] = __moduleTransportTest.lockedHarnessClosures("opencode");
        if (!closure) throw new Error("the lock names no closure for opencode");
        const elsewhere = {
            ...closure,
            manifest_sha256: "0".repeat(64),
            platforms: ["another-platform"],
        };
        const offer = (closures: (typeof closure)[]) => {
            const reasons: string[] = [];
            const { opencode } = buildManagedStartupEnvelope(
                "@eidnara/opencode",
                {},
                "/opt/opencode/opencode",
                undefined,
                (path) => path,
                undefined,
                (_harness, reason) => reasons.push(reason),
                () => closures,
            );
            return { digest: opencode?.manifest_sha256, roots: opencode?.source_roots, reasons };
        };
        expect(offer([elsewhere, closure])).toEqual({
            digest: closure.manifest_sha256,
            roots: { runtime: "/opt/opencode/opencode" },
            reasons: [],
        });
        expect(offer([elsewhere])).toEqual({
            digest: elsewhere.manifest_sha256,
            roots: {},
            reasons: ["the closure is qualified for another-platform only"],
        });
    });

    test("a parent without a harness yields a bare envelope, and an anchor that does not resolve the digest alone", () => {
        const path = "/opt/anything/bin/program";
        const gone = () => {
            throw new Error("no such file");
        };
        const bare = buildManagedStartupEnvelope("@eidnara/cli", {}, path, undefined, (at) => at);
        expect(bare).toEqual({ schema: 2 });
        const named = buildManagedStartupEnvelope("@eidnara/opencode", {}, path, undefined, gone);
        expect(named).toEqual({
            schema: 2,
            opencode: {
                manifest_sha256: productionInputs.harnesses.opencode.closure.sha256,
                source_roots: {},
            },
        });
    });

    test("a session is told the reason that a start logs, where this process has no runner to offer", () => {
        for (const harness of ["opencode", "pi"] as const) {
            const logged: string[] = [];
            buildManagedStartupEnvelope(
                `@eidnara/${harness}`,
                {},
                undefined,
                undefined,
                undefined,
                undefined,
                (_harness, reason) => logged.push(reason),
            );
            const told = withheldRunner(harness);
            expect(told === undefined ? [] : [told.reason]).toEqual(logged);
        }
    });

    const piClosures = __moduleTransportTest.lockedHarnessClosures("pi");
    test.each(
        piClosures,
    )("@eidnara/pi offers the files of an install of Pi $version whose pinned packages sit at their paths, and of another the digest alone", (closure) => {
        const install = closure.anchors["pi-install"];
        const runtime = closure.anchors.runtime;
        if (install?.packages === undefined || runtime === undefined) {
            throw new Error("the Pi closure names its pi-install packages and runtime anchor");
        }
        const packages = install.packages;
        const piPackage = `node_modules/${productionInputs.harnesses.pi.package}`;
        const jiti = `${piPackage}/node_modules/jiti`;
        const jitiVersion = packages[jiti];
        if (jitiVersion === undefined)
            throw new Error("the Pi closure pins jiti under Pi's own node_modules");
        const fitting = () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-fit-")));
            const writePackage = (directory: string, version: string) => {
                mkdirSync(join(root, directory), { recursive: true });
                const name = directory.slice(
                    directory.lastIndexOf("node_modules/") + "node_modules/".length,
                );
                writeFileSync(
                    join(root, directory, "package.json"),
                    JSON.stringify({ name, version }),
                );
            };
            for (const [directory, version] of Object.entries(packages))
                writePackage(directory, version);
            return { root, writePackage };
        };
        const envelope = (
            root: string,
            interpreterVersion = productionInputs.harness_runtimes.node,
            closuresOf?: () => typeof piClosures,
        ) => {
            const reasons: string[] = [];
            const built = buildManagedStartupEnvelope(
                "@eidnara/pi",
                {},
                `/opt/node/bin/${runtime.source_path}`,
                `${root}/${install.source_path}`,
                (path) => path,
                interpreterVersion,
                (harness, reason) => reasons.push(`${harness}: ${reason}`),
                closuresOf,
            );
            return { built, reasons };
        };
        // Whichever release is installed, the newest pinned one is named, wherever it stands in the list.
        const newest = piClosures.reduce((a, b) =>
            Bun.semver.order(a.version, b.version) > 0 ? a : b,
        );
        const withheld = (root: string, reason: string, interpreterVersion?: string) => {
            const result = envelope(root, interpreterVersion);
            const pi = { manifest_sha256: newest.manifest_sha256, source_roots: {} };
            expect(result.built, reason).toEqual({ schema: 2, pi });
            expect(result.reasons).toEqual([`pi: ${reason}`]);
            const offer = __moduleTransportTest.runnerOffer(
                piClosures,
                `/opt/node/bin/${runtime.source_path}`,
                `${root}/${install.source_path}`,
                (path) => path,
                interpreterVersion ?? productionInputs.harness_runtimes.node,
            );
            expect(offer.withheld).toEqual({ reason });
        };
        const roots: string[] = [];
        try {
            const fit = fitting();
            roots.push(fit.root);
            expect(envelope(fit.root)).toEqual({
                built: {
                    schema: 2,
                    pi: {
                        manifest_sha256: closure.manifest_sha256,
                        source_roots: { "pi-install": fit.root, runtime: "/opt/node/bin" },
                    },
                },
                reasons: [],
            });
            withheld(
                fit.root,
                `Node 24.20.0 is not the pinned Node ${productionInputs.harness_runtimes.node}`,
                "24.20.0",
            );
            const defaults: string[] = [];
            buildManagedStartupEnvelope(
                "@eidnara/pi",
                {},
                `/opt/node/bin/${runtime.source_path}`,
                `${fit.root}/${install.source_path}`,
                (path) => path,
                undefined,
                (harness, reason) => defaults.push(`${harness}: ${reason}`),
            );
            const pinned = productionInputs.harness_runtimes.node;
            expect(defaults).toEqual(
                process.versions.node === pinned
                    ? []
                    : [`pi: Node ${process.versions.node} is not the pinned Node ${pinned}`],
            );
            fit.writePackage(piPackage, "1.0.0");
            const releases = anyRelease(piClosures.map(({ version }) => version));
            withheld(fit.root, `the installed release is not ${releases}`);
            const three = ["1.9.0", "1.11.0", "1.10.2"].map((version, index) => ({
                ...closure,
                version,
                manifest_sha256: String(index).repeat(64),
            }));
            expect(envelope(fit.root, undefined, () => three).built.pi).toEqual({
                manifest_sha256: "1".repeat(64),
                source_roots: {},
            });

            const hoisted = fitting();
            roots.push(hoisted.root);
            rmSync(join(hoisted.root, jiti), { recursive: true });
            withheld(hoisted.root, `${jiti} is missing or linked`);
            hoisted.writePackage("node_modules/jiti", "2.6.0");
            withheld(hoisted.root, "node_modules/jiti holds another version");
            // Pi's own installer runs `npm ci` in a project, which lays Pi's packages beside Pi.
            for (const [directory, version] of Object.entries(packages)) {
                if (directory === piPackage) continue;
                rmSync(join(hoisted.root, directory), { recursive: true, force: true });
                const name = directory.slice(`${piPackage}/`.length);
                hoisted.writePackage(name, version);
            }
            expect(envelope(hoisted.root)).toEqual({
                built: {
                    schema: 2,
                    pi: {
                        manifest_sha256: closure.manifest_sha256,
                        source_roots: { "pi-install": hoisted.root, runtime: "/opt/node/bin" },
                    },
                },
                reasons: [],
            });
            // Node.js takes the one under Pi first, whatever lies beside it.
            hoisted.writePackage(jiti, "2.6.0");
            withheld(hoisted.root, `${jiti} holds another version`);

            const otherExternal = fitting();
            roots.push(otherExternal.root);
            otherExternal.writePackage(jiti, "2.6.0");
            withheld(otherExternal.root, `${jiti} holds another version`);

            const renamed = fitting();
            roots.push(renamed.root);
            writeFileSync(
                join(renamed.root, jiti, "package.json"),
                JSON.stringify({ name: "jiti-fork", version: jitiVersion }),
            );
            withheld(renamed.root, `${jiti} holds another package`);

            const linkedDirectory = fitting();
            roots.push(linkedDirectory.root);
            const elsewhere = join(linkedDirectory.root, "jiti-real");
            renameSync(join(linkedDirectory.root, jiti), elsewhere);
            symlinkSync(elsewhere, join(linkedDirectory.root, jiti));
            withheld(linkedDirectory.root, `${jiti} is missing or linked`);
            linkedDirectory.writePackage("node_modules/jiti", jitiVersion);
            withheld(linkedDirectory.root, `${jiti} is missing or linked`);

            const linkedParent = fitting();
            roots.push(linkedParent.root);
            const scope = join(linkedParent.root, `${piPackage}/node_modules`);
            renameSync(scope, join(linkedParent.root, "node_modules-real"));
            symlinkSync(join(linkedParent.root, "node_modules-real"), scope);
            const underTheLink = `${piPackage}/node_modules/@silvia-odwyer/photon-node is missing or linked`;
            withheld(linkedParent.root, underTheLink);
            // The daemon follows no link on the way, so it takes nothing from beside Pi there either.
            for (const [pinnedAt, version] of Object.entries(packages)) {
                if (pinnedAt === piPackage) continue;
                linkedParent.writePackage(pinnedAt.slice(`${piPackage}/`.length), version);
            }
            withheld(linkedParent.root, underTheLink);
            rmSync(join(linkedParent.root, "node_modules-real"), { recursive: true });
            withheld(linkedParent.root, underTheLink);

            const linkedManifest = fitting();
            roots.push(linkedManifest.root);
            const manifestCopy = join(linkedManifest.root, "jiti-package.json");
            renameSync(join(linkedManifest.root, jiti, "package.json"), manifestCopy);
            symlinkSync(manifestCopy, join(linkedManifest.root, jiti, "package.json"));
            withheld(linkedManifest.root, `${jiti} has no readable package.json`);
        } finally {
            for (const root of roots) rmSync(root, { recursive: true, force: true });
        }
    });

    describe("what setup fetched", () => {
        const [closure, newer] = [piClosures[0], piClosures.at(-1)];
        const install = closure?.anchors["pi-install"];
        if (!closure || !newer || !install?.packages) throw new Error("the lock pins two of Pi");
        const before = process.env.XDG_DATA_HOME;
        let data = "";
        beforeEach(() => {
            data = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-fetched-")));
            process.env.XDG_DATA_HOME = data;
        });
        afterEach(() => {
            if (before === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = before;
            rmSync(data, { recursive: true, force: true });
        });
        const lay = (path: string, text = "") => {
            const file = join(fetchedPiPath(data), path);
            mkdirSync(dirname(file), { recursive: true });
            writeFileSync(file, text);
        };
        const layPi = () => {
            for (const [at, version] of Object.entries(install.packages ?? {})) {
                const name = at.slice(at.lastIndexOf("node_modules/") + "node_modules/".length);
                lay(`${at}/package.json`, JSON.stringify({ name, version }));
            }
            lay(install.source_path);
        };
        const candidate = () => ({
            manifest_sha256: closure.manifest_sha256,
            source_roots: fetchedPiRoots(fetchedPiPath(data)),
        });
        const pinned = productionInputs.harness_runtimes.node;

        test("is offered behind the Pi that runs, but for one that setup found to be another by its files", () => {
            const offered = (version = pinned, closures = piClosures) =>
                __moduleTransportTest.runnerOffer(
                    closures,
                    "/opt/node/bin/node",
                    `${data}/own/${install.source_path}`,
                    (path) => path,
                    version,
                );
            layPi();
            // By its releases this Pi is a pinned one too.
            cpSync(fetchedPiPath(data), join(data, "own"), { recursive: true });
            const own = { "pi-install": join(data, "own"), runtime: "/opt/node/bin" };
            // Without its Node.js nothing is there to offer.
            expect(offered("22.19.0").withheld).toBeDefined();
            lay("node_modules/node-linux-x64/bin/node");
            expect(offered("22.19.0")).toEqual({
                candidate: candidate(),
                passedOver: `Node 22.19.0 is not the pinned Node ${pinned}`,
            });
            expect(offered().candidate?.source_roots).toEqual(own);

            const script = `${data}/own/${install.source_path}`;
            const whole = "the file that the release has";
            const note = (entrypoint: string, node: string) =>
                lay(
                    "in-place-of.json",
                    JSON.stringify({
                        entrypoint,
                        node,
                        file: script,
                        size_bytes: whole.length,
                        sha256: new Bun.CryptoHasher("sha256").update(whole).digest("hex"),
                    }),
                );
            // Setup looked at another Pi, or at this one under another Node.js.
            for (const [entrypoint, node] of [
                ["/opt/pi/cli.js", "/opt/node/bin/node"],
                [script, "/usr/bin/node"],
            ] as const) {
                note(entrypoint, node);
                expect(offered().candidate?.source_roots).toEqual(own);
            }
            note(script, "/opt/node/bin/node");
            const passedOver = "setup found a file in it that is another one than its release has";
            expect(offered()).toEqual({ candidate: candidate(), passedOver });
            // Once the user has mended that file, his own Pi goes first again.
            writeFileSync(script, whole);
            expect(offered()).toEqual({
                candidate: { manifest_sha256: closure.manifest_sha256, source_roots: own },
            });
            writeFileSync(script, whole.toUpperCase());
            expect(offered().passedOver).toBe(passedOver);
            // What is gone or of a release that the lock names no more takes nothing from this Pi.
            expect(offered(pinned, [newer]).candidate?.source_roots).toEqual({});
            rmSync(join(fetchedPiPath(data), "node_modules/node-linux-x64"), { recursive: true });
            expect(offered().candidate?.source_roots).toEqual(own);
        });

        test("is looked for below the data root, for Pi alone", () => {
            layPi();
            lay("node_modules/node-linux-x64/bin/node");
            expect(withheldRunner("pi")).toBeUndefined();
            const pi = buildManagedStartupEnvelope("@eidnara/pi", {}, "/opt/node", "/opt/pi");
            expect(pi.pi).toEqual(candidate());
            const opencode = buildManagedStartupEnvelope("@eidnara/opencode", {}, "/opt/opencode");
            expect(JSON.stringify(opencode)).not.toContain(data);
        });
    });

    test("the log says once per process what a harness offers, and why its own files are passed over", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-withhold-log-")));
        const install = piClosures[0]?.anchors["pi-install"];
        for (const at of ["own", "eidnara/pi-runner"]) {
            const files = { [`${install?.source_path}`]: "" };
            for (const [place, version] of Object.entries(install?.packages ?? {})) {
                const name = place.slice(place.lastIndexOf("node_modules/") + 13);
                files[`${place}/package.json`] = JSON.stringify({ name, version });
            }
            files["node_modules/node-linux-x64/bin/node"] = "";
            for (const [path, text] of Object.entries(files)) {
                mkdirSync(dirname(join(root, at, path)), { recursive: true });
                writeFileSync(join(root, at, path), text);
            }
        }
        const pinned = productionInputs.harness_runtimes.node;
        try {
            const logPath = join(root, "eidnara.log");
            const script = [
                `const transport = await import(${JSON.stringify(new URL("./module-transport.ts", import.meta.url).href)});`,
                `const logger = await import(${JSON.stringify(new URL("../../shared/logger.ts", import.meta.url).href)});`,
                `const own = ${JSON.stringify(join(root, "own", install?.source_path ?? ""))};`,
                `const offer = (script, node) => transport.buildManagedStartupEnvelope("@eidnara/pi", {}, "/opt/node/bin/node", script, (path) => path, node);`,
                `for (let call = 0; call < 2; call++) {`,
                `    process.env.XDG_DATA_HOME = ${JSON.stringify(join(root, "none"))};`,
                `    transport.buildManagedStartupEnvelope("@eidnara/pi", {}, "/opt/node/bin/node", "relative/cli.js");`,
                `    process.env.XDG_DATA_HOME = ${JSON.stringify(root)};`,
                `    offer(own, ${JSON.stringify(pinned)});`,
                `    offer(own, "22.19.0");`,
                `}`,
                `logger.flushLogger();`,
            ].join("\n");
            const child = Bun.spawn({
                cmd: [process.execPath, "--eval", script],
                cwd: import.meta.dir,
                env: {
                    ...process.env,
                    NODE_ENV: "production",
                    TMPDIR: root,
                    EIDNARA_LOG_PATH: logPath,
                    EIDNARA_LOG_LEVEL: "info",
                },
                stdout: "pipe",
                stderr: "pipe",
            });
            const [code, stderr] = await Promise.all([
                child.exited,
                new Response(child.stderr).text(),
            ]);
            expect(code, stderr).toBe(0);
            const lines = readFileSync(logPath, "utf8")
                .split("\n")
                .filter((line) => line.includes("[managed-start]"));
            const said = lines.map((line) => line.slice(line.indexOf("[managed-start]")));
            expect(said).toEqual([
                "[managed-start] pi offers no files of the pinned release: the entrypoint path is not absolute",
                "[managed-start] pi offers its own files",
                `[managed-start] pi offers what setup fetched, and not its own: Node 22.19.0 is not the pinned Node ${pinned}`,
            ]);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("the lock's pi-install anchor and packages are the bin and exact dependencies of the pinned Pi", () => {
        const entry = Bun.resolveSync(
            productionInputs.harnesses.pi.package,
            join(REPO_ROOT, "packages/pi-plugin"),
        );
        const pi = JSON.parse(readFileSync(join(dirname(entry), "..", "package.json"), "utf8")) as {
            name: string;
            version: string;
            bin: { pi: string };
            dependencies: Record<string, string>;
        };
        expect(pi.name).toBe(productionInputs.harnesses.pi.package);
        expect(pi.version).toBe(productionInputs.harnesses.pi.version);
        const install = productionInputs.harnesses.pi.closure.anchors["pi-install"];
        const piPackage = `node_modules/${pi.name}`;
        expect(install.source_path).toBe(`${piPackage}/${posix.normalize(pi.bin.pi)}`);
        const expected: Record<string, string> = { [piPackage]: pi.version };
        for (const name of ["@silvia-odwyer/photon-node", "jiti", "typebox"]) {
            const version = pi.dependencies[name];
            if (version === undefined) throw new Error(`the pinned Pi depends on ${name}`);
            expected[`${piPackage}/node_modules/${name}`] = version;
        }
        expect(install.packages).toEqual(expected);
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
            { HOME: "/home/u", AWS_PROFILE: "corp", AWS_REGION: "" },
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

    test("a managed start carries the settings of its environment, and hears where the daemon's are others", async () => {
        let daemon: DaemonWay = {};
        let outcome: Record<string, unknown> = { storage: "ready" };
        let ok = true;
        const demand = spyOn(HostLifecyclePolicy.prototype, "demandStart").mockImplementation(
            async () =>
                ({ result: { ok, reason: "healthy", checks: [], ...daemon }, ...outcome }) as never,
        );
        const proxied = { HTTPS_PROXY: "http://proxy.corp", OTHER: "a" };
        let own: Record<string, string> = { ...proxied, AWS_ENDPOINT_URL: "https://gw.corp" };
        const told: string[] = [];
        const [openCode, pi] = ["@eidnara/opencode", "@eidnara/pi"].map((parentPackageName) => {
            const start = createLazyManagedDemandStart({
                declaringModuleUrl: import.meta.url,
                parentPackageName,
                startedEnvironment: () => own,
                onNetworkNotice: (notice) => told.push(notice),
            });
            return () => start({ origin: "plugin" as never, capability: "context" });
        });
        try {
            await openCode?.();
            expect(demand.mock.calls[0]?.[0].startupEnvelope).toMatchObject({
                bedrock: { endpoint: "https://gw.corp" },
                network: { variables: { HTTPS_PROXY: "http://proxy.corp" } },
            });
            daemon = {
                network: { taken: ["HTTPS_PROXY"], left_out: {} },
                bedrock_endpoint: "https://gw.corp",
            };
            await openCode?.();
            await pi?.();
            expect(told).toEqual([]);
            daemon = { network: { taken: [], left_out: {} }, bedrock_endpoint: "https://gw.corp" };
            own = proxied;
            // Eidnara is off then, and the notice that says so stands alone.
            outcome = { storage: "unavailable", storageReported: true };
            await pi?.();
            [outcome, ok] = [{ storage: null }, false];
            await pi?.();
            expect(told).toEqual([]);
            [outcome, ok] = [{ storage: "ready" }, true];
            await openCode?.();
            await pi?.();
            expect(told).toEqual([
                networkNotice(daemon, own, "opencode") ?? "a notice",
                networkNotice(daemon, own, "pi") ?? "a notice",
            ]);
            expect(told[1]).not.toBe(told[0]);
        } finally {
            demand.mockRestore();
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
            const locked = [spec, ...("also_qualified" in spec ? spec.also_qualified : [])];
            const closures = __moduleTransportTest.lockedHarnessClosures(
                harness as "opencode" | "pi",
            );
            expect(closures.map(({ version }) => version)).toEqual(
                locked.map(({ version }) => version),
            );
            for (const [index, closure] of closures.entries()) {
                const pinned = locked[index]?.closure;
                if (pinned === undefined) throw new Error(`the lock holds closure ${index}`);
                expect(closure.manifest_sha256).toBe(pinned.sha256);
                const manifest = JSON.parse(
                    readFileSync(join(REPO_ROOT, pinned.manifest_path), "utf8"),
                ) as {
                    executable: string | null;
                    interpreter: string | null;
                    entrypoint: string | null;
                    source_roots: string[];
                    nodes: Array<{ path: string; source_root: string; source_path: string }>;
                };
                const roots = Object.keys(closure.anchors).sort();
                expect(roots).toEqual([...manifest.source_roots].sort());
                for (const [root, anchor] of Object.entries(closure.anchors)) {
                    const expectedPath = manifest[anchor.from];
                    const node = manifest.nodes.find(
                        (candidate) =>
                            candidate.path === expectedPath && candidate.source_root === root,
                    );
                    expect(node?.source_path, `${harness} ${closure.version}/${root}`).toBe(
                        anchor.source_path,
                    );
                }
            }
        }
    });
});
