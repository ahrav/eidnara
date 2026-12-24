import { describe, expect, mock, spyOn, test } from "bun:test";
import {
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
import {
    _resetProcessAwsSourceForTesting,
    Deadline,
    HostCallError,
    HostClient,
    HostClientError,
    type HostClientOptions,
    MODEL_EXECUTION_CREDENTIAL_NAMES,
    MODEL_EXECUTION_CREDENTIAL_VALUE_CAP_BYTES,
    processAwsSource,
    RouteHandle,
    StaleRouteHandleError,
    sameDaemonId,
    sourceClaimVersion,
} from "../../shared/host-client";
import { closeProcessHostClients, type ProcessClientLease } from "../../shared/host-client/owner";
import { WaiterDetachedError } from "../../shared/host-lifecycle/policy";
import { createMemoryCaptureCheckpoint, flushMemoryCapture } from "../../shared/memory-capture";
import { createReviewClassifierPump } from "../../shared/memory-review-classifier";
import {
    __moduleTransportTest,
    buildManagedStartupEnvelope,
    createLazyManagedDemandStart,
    HostModuleTransport,
    harnessForParentPackage,
    isModuleCallBodyValid,
    type ManagedDemandStart,
    managedCredentialSourceVersion,
} from "./module-transport";

const REPO_ROOT = join(import.meta.dir, "../../../../..");

type TransportInternals = {
    client: HostClient | null;
    lease: ProcessClientLease | null;
    connectionFile: string;
    connectionPromise: Promise<unknown> | null;
    connectionCertification: { expectedDaemonId?: Uint8Array } | null;
    routes: Map<string, { route: RouteHandle; generation: number }>;
    connectionGeneration: number;
    nextProbeMs: number;
    clientOptions(): HostClientOptions;
    canonicalRoot(root: string): string;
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
    closeSession: HostModuleTransport["closeSession"];
    disconnect: HostModuleTransport["disconnect"];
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
        const transport = new HostModuleTransport("/tmp/unused-eidnara-host.json");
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
            connect.mockRestore();
            closeProcessHostClients();
        }
    }

    const daemonId = Uint8Array.from([1, 2, 3, 4]);
    const renewedId = Uint8Array.from([5, 6, 7, 8]);
    const soon = (): Deadline => Deadline.start(5_000);

    /** A client of the daemon `id` that counts its closes. */
    function clientOf(id: Uint8Array, parts: object = {}) {
        return {
            isClosed: false,
            authenticated: { daemonId: id } as { daemonId: Uint8Array } | null,
            closeAsync: mock(async () => {}),
            closeRoute: async () => {},
            ...parts,
        };
    }
    const asClient = (client: object): HostClient => client as unknown as HostClient;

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

    const status = (transport: TransportInternals, sessionId = "s"): Promise<unknown> =>
        transport.call({
            sessionId,
            projectRoot: tmpdir(),
            method: "session.status",
            body: { method: "session.status" },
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
            const over = (): Deadline => Deadline.start(0);
            await expect(connected.ensureConnected(over())).rejects.toBeInstanceOf(
                WaiterDetachedError,
            );
            expect(dials()).toEqual([]);
            await connected.ensureConnected(soon());
            await expect(connected.ensureRoute("s", tmpdir(), over())).rejects.toBeInstanceOf(
                WaiterDetachedError,
            );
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
            // The transport that still holds the old client closes it when it lets go.
            expect(old.closeAsync).not.toHaveBeenCalled();
            holder.disconnect();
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

    test("is dialed anew within the first call that finds its daemon gone", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const routeOpen = async (): Promise<RouteHandle> => {
                throw Object.assign(new Error("socket hang up"), { code: "ECONNRESET" });
            };
            const old = clientOf(daemonId, { routeOpen });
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
        await overOneFile(async ({ transport, dials, bring }) => {
            const client = clientOf(daemonId);
            Object.assign(client, {
                // A route connects a client that has lost its daemon again, and names the daemon it is for.
                routeOpen: async (_target: unknown, _identity: unknown, options: object) => {
                    client.authenticated ??= { daemonId: renewedId };
                    const { expectedDaemonId } = options as { expectedDaemonId?: Uint8Array };
                    if (!sameDaemonId(client.authenticated.daemonId, expectedDaemonId)) {
                        const code = "daemon_generation_changed";
                        throw new HostCallError("not_sent", "another daemon", code);
                    }
                    return new RouteHandle(7, 1);
                },
                request: async () => ({ ok: true }),
            });
            bring(asClient(client));
            const [before, behind] = [startCheck(), startCheck(renewedId)];
            const first = transport(before.demandStart);
            await first.ensureConnected(soon());
            client.authenticated = null;
            const second = transport(behind.demandStart);
            expect((await second.ensureConnected(soon())).client).toBe(asClient(client));
            // The certificate of the first names the daemon that is gone.
            await expect(status(first)).resolves.toEqual({ ok: true });
            await expect(status(second)).resolves.toEqual({ ok: true });
            expect(dials()).toHaveLength(1);
            expect([before.asked(), behind.asked()]).toEqual([1, 1]);
            expect(client.closeAsync).not.toHaveBeenCalled();
            expect([first.nextProbeMs, second.nextProbeMs]).toEqual([0, 0]);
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

    test("stays open for the others where a transport disconnects while its route opens", async () => {
        await overOneFile(async ({ transport, dials, bring }) => {
            const opening = Promise.withResolvers<void>();
            const opened = Promise.withResolvers<void>();
            const client = clientOf(daemonId, {
                routeOpen: async () => {
                    opening.resolve();
                    await opened.promise;
                    return new RouteHandle(7, 1);
                },
                request: async () => ({ ok: true }),
            });
            bring(asClient(client));
            await transport().ensureConnected(soon());
            const leaving = transport();
            const call = status(leaving);
            call.catch(() => undefined);
            await opening.promise;
            leaving.disconnect();
            opened.resolve();
            // The call goes once more, over the connection that the other transport kept open.
            await expect(call).resolves.toEqual({ ok: true });
            expect(client.closeAsync).not.toHaveBeenCalled();
            expect(dials()).toHaveLength(1);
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
                routeOpen: async () => ({ channel: 9, epoch: 1 }) as unknown as RouteHandle,
                request: async (_route: RouteHandle, body: unknown) => sent.push(body),
            } as unknown as HostClient;
            transport.client = client;
            transport.ensureConnected = async () => ({ client });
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
            transport.ensureConnected = async () => ({ client });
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
            transport.ensureConnected = async () => ({ client });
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

        // `closeSession` invalidates the connection under the in-flight call, so its late response is discarded too.
        expect(await first).toMatchObject({ code: "session_closed" });
        expect(await queued).toMatchObject({ code: "session_closed" });
        expect(requests).toBe(1);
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

describe("credential rotation during a route bind", () => {
    test("the route binds and is cached under one credential snapshot even if the environment moves mid-bind", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        controller.abort(reason);
        await expect(waiting).rejects.toBe(reason);

        expect(finishOpen).toBeDefined();
        finishOpen?.(route);
        await Bun.sleep(0);
        const cached = await transport.ensureRoute("s", "/tmp", Deadline.start(10_000));
        expect(cached).toMatchObject({ route });
    });

    test("a joiner of a shared opening times out on its own deadline", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
        const client = {
            routeOpen: () => new Promise<RouteHandle>(() => {}),
        } as unknown as HostClient;
        transport.client = client;
        transport.ensureConnected = async () => ({ client });

        const controller = new AbortController();
        const first = transport.ensureRoute("s", "/tmp", Deadline.start(30_000), controller.signal);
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        expect(outcome).toMatchObject({ code: "ECONNRESET" });
        expect(attempts).toBe(1);
    });

    test("an opening bound under older credentials is fenced, not joined", async () => {
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
            controller.abort(new Error("first gave up"));
            await first.catch(() => undefined);
            expect(opens).toHaveLength(1);

            process.env[credentialName] = `${previous ?? ""}rotated`;
            const second = transport.ensureRoute("s", "/tmp", Deadline.start(10_000));
            await Bun.sleep(0);
            expect(opens).toHaveLength(2);

            const staleRoute = { channel: 1, epoch: 1 } as unknown as RouteHandle;
            const freshRoute = { channel: 2, epoch: 1 } as unknown as RouteHandle;
            opens[0]?.(staleRoute);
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
                    new HostCallError("outcome_unknown", "deadline after send", "request_deadline"),
                );
            },
        };
        const shared = client as unknown as HostClient;
        transport.client = shared;
        const letGo = (): Promise<void> => shared.closeAsync();
        transport.lease = {
            client: Promise.resolve(shared),
            dialed: true,
            release: letGo,
            disown: letGo,
            retire: letGo,
        };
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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
        const transport = internals(new HostModuleTransport("/tmp/unused-eidnara-host.json"));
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

    test("@eidnara/pi carries the Pi closure only for an install whose pinned packages sit at their paths", () => {
        const closure = __moduleTransportTest.lockedHarnessClosure("pi");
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
            );
            return { built, reasons };
        };
        const withheld = (root: string, reason: string, interpreterVersion?: string) => {
            const result = envelope(root, interpreterVersion);
            expect(result.built, reason).toEqual({ schema: 2 });
            expect(result.reasons).toEqual([`pi: ${reason}`]);
        };
        const roots: string[] = [];
        try {
            const fit = fitting();
            roots.push(fit.root);
            expect(envelope(fit.root)).toEqual({
                built: {
                    schema: 2,
                    pi: {
                        manifest_sha256: productionInputs.harnesses.pi.closure.sha256,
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
            fit.writePackage(piPackage, "1.11.0");
            withheld(fit.root, `${piPackage} holds another version`);

            const hoisted = fitting();
            roots.push(hoisted.root);
            rmSync(join(hoisted.root, jiti), { recursive: true });
            hoisted.writePackage("node_modules/jiti", jitiVersion);
            withheld(hoisted.root, `${jiti} is missing or linked`);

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

            const linkedParent = fitting();
            roots.push(linkedParent.root);
            const scope = join(linkedParent.root, `${piPackage}/node_modules`);
            renameSync(scope, join(linkedParent.root, "node_modules-real"));
            symlinkSync(join(linkedParent.root, "node_modules-real"), scope);
            withheld(
                linkedParent.root,
                `${piPackage}/node_modules/@silvia-odwyer/photon-node is missing or linked`,
            );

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

    test("the default withhold reporter logs a harness and reason once per process", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-withhold-log-")));
        try {
            const logPath = join(root, "eidnara.log");
            const script = [
                `const transport = await import(${JSON.stringify(new URL("./module-transport.ts", import.meta.url).href)});`,
                `const logger = await import(${JSON.stringify(new URL("../../shared/logger.ts", import.meta.url).href)});`,
                `for (let call = 0; call < 2; call++) {`,
                `    transport.buildManagedStartupEnvelope("@eidnara/pi", {}, "/opt/node/bin/node", "relative/cli.js");`,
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
            expect(lines.length).toBe(1);
            expect(lines[0]).toContain(
                "[managed-start] pi sends the daemon no closure candidate: the entrypoint path is not absolute",
            );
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
