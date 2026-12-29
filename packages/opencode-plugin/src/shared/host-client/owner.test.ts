import { afterEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { FakeDaemon, writeConnectionFile } from "./__tests__/fake-daemon";
import { HostClient, type HostClientOptions } from "./client";
import {
    checkedProcessDaemon,
    closeProcessHostClients,
    closingProcessClients,
    leaseProcessHostClient,
} from "./owner";

/** The client that one more holder is given. */
const processHostClient = (options: HostClientOptions): Promise<HostClient> =>
    leaseProcessHostClient(options).client;

afterEach(() => {
    closeProcessHostClients();
});

describe("leaseProcessHostClient", () => {
    test("an identical option set shares one connection attempt per publication path", async () => {
        const bare = `/tmp/missing-eidnara-host-${crypto.randomUUID()}.json`;
        const firstBare = processHostClient({ connectionFile: bare });
        expect(processHostClient({ connectionFile: bare })).toBe(firstBare);
        await expect(firstBare).rejects.toThrow();

        const connectionFile = `/tmp/missing-eidnara-host-${crypto.randomUUID()}.json`;
        const credentialSource = { EXAMPLE_API_KEY: "value" };
        const first = processHostClient({
            connectionFile,
            credentialSource,
            requestTimeoutMs: 2_000,
        });
        const second = processHostClient({
            connectionFile,
            credentialSource,
            requestTimeoutMs: 2_000,
        });

        expect(first).toBe(second);
        await expect(first).rejects.toThrow();
    });

    test("callers with different construction options do not share a client", async () => {
        const connectionFile = `/tmp/missing-eidnara-host-${crypto.randomUUID()}.json`;
        // A probe that presents no credentials must not hand its client to a
        // caller that depends on credential fingerprints reaching route.open.
        const probe = processHostClient({ connectionFile, requestTimeoutMs: 2_000 });
        const withCredentials = processHostClient({
            connectionFile,
            credentialSource: { EXAMPLE_API_KEY: "value" },
        });
        const differentTimeout = processHostClient({
            connectionFile,
            requestTimeoutMs: 30_000,
        });
        // Clients with different handshake budgets must not share an owner:
        // whichever dialed first would fix the budget for the other.
        const generousHandshake = processHostClient({ connectionFile, handshakeTimeoutMs: 10_000 });
        const tightHandshake = processHostClient({ connectionFile, handshakeTimeoutMs: 2_000 });

        expect(withCredentials).not.toBe(probe);
        expect(differentTimeout).not.toBe(probe);
        expect(generousHandshake).not.toBe(tightHandshake);
        expect(generousHandshake).not.toBe(probe);
        await expect(probe).rejects.toThrow();
        await expect(withCredentials).rejects.toThrow();
        await expect(differentTimeout).rejects.toThrow();
        await expect(generousHandshake).rejects.toThrow();
        await expect(tightHandshake).rejects.toThrow();
    });

    test("a holder that names a principal shares a client with holders of that principal alone", async () => {
        const connectionFile = `/tmp/missing-eidnara-host-${crypto.randomUUID()}.json`;
        const of = (principal?: string): Promise<HostClient> =>
            processHostClient({
                connectionFile,
                identity: {
                    project_root: "/p",
                    harness: "opencode",
                    session: "s",
                    ...(principal === undefined ? {} : { principal }),
                },
            });
        // A null at run time is a value that the daemon refuses, and no holder that names nobody.
        const refused = of(null as unknown as string);
        const [none, alice, bob] = [of(), of("alice"), of("bob")];
        expect(new Set([refused, none, alice, bob]).size).toBe(4);
        expect(of()).toBe(none);
        expect(of("alice")).toBe(alice);
        for (const dial of [refused, none, alice, bob]) await expect(dial).rejects.toThrow();
    });

    test("a managed call that names no identity opens the route of its own lease's principal", async () => {
        const directory = await mkdtemp(join(tmpdir(), "eidnara-host-"));
        try {
            const connectionFile = await writeConnectionFile(join(directory, "connection.json"));
            for (const principal of [undefined, "alice", "bob"]) {
                const daemon = new FakeDaemon();
                const { channelFactory } = daemon;
                const bare = { project_root: "/p", harness: "opencode", session: "s" };
                const identity = principal === undefined ? bare : { ...bare, principal };
                const options = { connectionFile, channelFactory, identity };
                const client = await processHostClient(options);
                const call = client.call("mod", "ping");
                const opened = await daemon.acceptRouteOpen();
                expect(opened.identity).toEqual(identity);
                await daemon.answerRouted({ ok: true });
                await call;
            }
        } finally {
            await rm(directory, { recursive: true, force: true });
        }
    });

    test("keeps owners for distinct publication paths separate", async () => {
        const firstClient = { isClosed: false, closeAsync: async () => {} } as HostClient;
        const secondClient = { isClosed: false, closeAsync: async () => {} } as HostClient;
        const connect = spyOn(HostClient, "connect")
            .mockResolvedValueOnce(firstClient)
            .mockResolvedValueOnce(secondClient);
        const firstPath = `/tmp/eidnara-host-${crypto.randomUUID()}.json`;
        const secondPath = `/tmp/eidnara-host-${crypto.randomUUID()}.json`;

        const first = processHostClient({ connectionFile: firstPath });
        const second = processHostClient({ connectionFile: secondPath });

        expect(first).not.toBe(second);
        expect(await first).toBe(firstClient);
        expect(await second).toBe(secondClient);
        expect(connect).toHaveBeenNthCalledWith(
            1,
            expect.objectContaining({ connectionFile: firstPath }),
        );
        expect(connect).toHaveBeenNthCalledWith(
            2,
            expect.objectContaining({ connectionFile: secondPath }),
        );
        connect.mockRestore();
    });

    test("forgets a connection attempt that fails before publication", async () => {
        const connectionFile = `/tmp/missing-eidnara-host-${crypto.randomUUID()}.json`;
        const first = processHostClient({ connectionFile });
        await expect(first).rejects.toThrow();

        const second = processHostClient({ connectionFile });
        expect(second).not.toBe(first);
        await expect(second).rejects.toThrow();
    });

    test("evicts an irreversibly closed owner without splitting live owners", async () => {
        const firstClient = { isClosed: false, closeAsync: async () => {} } as HostClient;
        const secondClient = { isClosed: false, closeAsync: async () => {} } as HostClient;
        const connect = spyOn(HostClient, "connect")
            .mockResolvedValueOnce(firstClient)
            .mockResolvedValueOnce(secondClient);
        const connectionFile = `/tmp/eidnara-host-${crypto.randomUUID()}.json`;

        const first = processHostClient({ connectionFile });
        expect(processHostClient({ connectionFile })).toBe(first);
        await first;
        Object.defineProperty(firstClient, "isClosed", { value: true });

        expect(await processHostClient({ connectionFile })).toBe(secondClient);
        expect(connect).toHaveBeenCalledTimes(2);
        connect.mockRestore();
    });

    /** Clients that count their closes, and one lease after another on them. */
    function counted() {
        const closes = [mock(async () => {}), mock(async () => {})];
        const [first, second] = closes.map(
            (closeAsync) => ({ isClosed: false, closeAsync }) as unknown as HostClient,
        ) as [HostClient, HostClient];
        const options = { connectionFile: `/tmp/eidnara-host-${crypto.randomUUID()}.json` };
        return { first, second, closes, lease: () => leaseProcessHostClient(options) };
    }

    test("a checked daemon is named to callers of the same options alone", async () => {
        const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
        const daemonId = Uint8Array.of(1, 2, 3, 4);
        const dialed = Promise.withResolvers<HostClient>();
        const connect = spyOn(HostClient, "connect").mockReturnValue(dialed.promise);
        const checked = { connectionFile, handshakeTimeoutMs: 2_000 };
        const other = { connectionFile, handshakeTimeoutMs: 10_000 };
        const unasked = mock(() => checked);
        expect(checkedProcessDaemon(connectionFile, unasked)).toBeUndefined();
        expect(unasked).not.toHaveBeenCalled();

        leaseProcessHostClient(other);
        leaseProcessHostClient(checked, daemonId);
        expect(checkedProcessDaemon(connectionFile, () => checked)).toEqual(daemonId);
        expect(checkedProcessDaemon(connectionFile, () => other)).toBeUndefined();
        connect.mockRestore();
        dialed.resolve({ isClosed: false, closeAsync: async () => {} } as unknown as HostClient);
    });

    test("a client is closed by the last holder that lets go, and each counts once", async () => {
        const { first, second, closes, lease } = counted();
        const connect = spyOn(HostClient, "connect")
            .mockResolvedValueOnce(first)
            .mockResolvedValueOnce(second);
        const [one, other] = [lease(), lease()];
        expect(await one.client).toBe(first);
        expect([one.dialed, other.dialed]).toEqual([true, false]);

        await one.release();
        await one.release();
        expect(closes[0]).not.toHaveBeenCalled();
        const third = lease();
        expect(await third.client).toBe(first);

        await other.release();
        await third.release();
        expect(closes[0]).toHaveBeenCalledTimes(1);
        expect(await lease().client).toBe(second);
        connect.mockRestore();
    });

    test("a holder that lets go during the dial closes the client only where nobody else waits", async () => {
        for (const others of [1, 0]) {
            const { first, closes, lease } = counted();
            const dialed = Promise.withResolvers<HostClient>();
            const connect = spyOn(HostClient, "connect").mockReturnValue(dialed.promise);
            const leaving = lease();
            const waiting = others === 1 ? lease() : undefined;
            const left = leaving.release();
            dialed.resolve(first);
            await left;
            if (waiting) expect(await waiting.client).toBe(first);
            expect(closes[0]).toHaveBeenCalledTimes(1 - others);
            connect.mockRestore();
        }
    });

    test("a retired client is closed for every holder and given to nobody", async () => {
        const { first, second, closes, lease } = counted();
        const connect = spyOn(HostClient, "connect")
            .mockResolvedValueOnce(first)
            .mockResolvedValueOnce(second);
        const [one, other] = [lease(), lease()];
        await one.client;

        const retiring = one.retire();
        expect(await lease().client).toBe(second);
        await retiring;
        await other.release();
        expect(closes[0]).toHaveBeenCalledTimes(1);
        expect(closes[1]).not.toHaveBeenCalled();
        connect.mockRestore();
    });

    test("a disowned client stays for the others where a start check named its daemon, and closes for all otherwise", async () => {
        const [named, behind] = [Uint8Array.of(1, 2), Uint8Array.of(3, 4)];
        for (const checked of [true, false]) {
            const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
            const closeAsync = mock(async () => {});
            const client = { isClosed: false, authenticated: { daemonId: behind }, closeAsync };
            const connect = spyOn(HostClient, "connect").mockResolvedValue(
                client as unknown as HostClient,
            );
            const lease = (daemonId: Uint8Array) =>
                leaseProcessHostClient({ connectionFile }, daemonId);
            const holder = lease(checked ? behind : named);
            const late = lease(named);
            await holder.client;

            await late.disown();
            const found = checkedProcessDaemon(connectionFile, () => ({ connectionFile }));
            if (checked) expect(found).toEqual(behind);
            else expect(found).toBeUndefined();
            expect(closeAsync).toHaveBeenCalledTimes(checked ? 0 : 1);
            await holder.release();
            expect(closeAsync).toHaveBeenCalledTimes(1);
            connect.mockRestore();
        }
    });

    test("a disowned client stays also where another check named its daemon beside the lease's own", async () => {
        const [named, behind] = [Uint8Array.of(1, 2), Uint8Array.of(3, 4)];
        const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
        const closeAsync = mock(async () => {});
        const client = { isClosed: false, authenticated: { daemonId: behind }, closeAsync };
        const connect = spyOn(HostClient, "connect").mockResolvedValue(
            client as unknown as HostClient,
        );
        const [holder, late] = [1, 2].map(() => leaseProcessHostClient({ connectionFile }, named));
        await holder?.client;
        late?.alsoChecked(behind);
        await late?.disown();
        expect(closeAsync).not.toHaveBeenCalled();
        await holder?.release();
        expect(closeAsync).toHaveBeenCalledTimes(1);
        connect.mockRestore();
    });

    test("a disowned client stays for a holder without a start check, and closes for all as the last such holder lets go", async () => {
        const [named, behind] = [Uint8Array.of(1, 2), Uint8Array.of(3, 4)];
        for (const daemon of ["that no check named", "that a check named since", "not known now"]) {
            const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
            const options = { connectionFile };
            const closed = Promise.withResolvers<void>();
            const closeAsync = mock(() => closed.promise);
            const client = {
                isClosed: false,
                authenticated: { daemonId: behind } as { daemonId: Uint8Array } | null,
                closeAsync,
            };
            const connect = spyOn(HostClient, "connect").mockResolvedValue(
                client as unknown as HostClient,
            );
            const [free, other] = [1, 2].map(() => leaseProcessHostClient(options));
            const [first, second, idle] = [1, 2, 3].map(() =>
                leaseProcessHostClient(options, named),
            );
            await free?.client;
            await first?.disown();
            await first?.disown();
            await free?.release();
            // A second release of one lease does not count for the other.
            await free?.release();
            await second?.disown();
            expect(checkedProcessDaemon(connectionFile, () => options)).toBeUndefined();
            expect(closeAsync).not.toHaveBeenCalled();

            if (daemon === "that a check named since") idle?.alsoChecked(behind);
            if (daemon === "not known now") client.authenticated = null;
            const left = other?.release();
            await Bun.sleep(1);
            const closes = daemon === "that no check named";
            expect(closeAsync).toHaveBeenCalledTimes(closes ? 1 : 0);
            if (closes) {
                // The next start check waits for this close to its end, also where it could join another client.
                const next = leaseProcessHostClient(options);
                expect(closingProcessClients(connectionFile, () => options)).toBeDefined();
                closed.resolve();
                await left;
                expect(closeAsync).toHaveBeenCalledTimes(1);
                await next.release();
            } else {
                closed.resolve();
                await left;
                await idle?.release();
                expect(closeAsync).toHaveBeenCalledTimes(1);
            }
            connect.mockRestore();
        }
    });

    test("a checked daemon is kept by its own bytes, whatever its holder writes into the buffer", async () => {
        const connectionFile = join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`);
        const daemonId = Buffer.from([1, 2, 3, 4]);
        const dialed = Promise.withResolvers<HostClient>();
        const connect = spyOn(HostClient, "connect").mockReturnValue(dialed.promise);
        const found = () => checkedProcessDaemon(connectionFile, () => ({ connectionFile }));
        leaseProcessHostClient({ connectionFile }, daemonId);
        daemonId.fill(9);
        found()?.fill(8);
        expect(found()).toEqual(Uint8Array.of(1, 2, 3, 4));
        connect.mockRestore();
        dialed.resolve({ isClosed: false, closeAsync: async () => {} } as unknown as HostClient);
    });

    test("the end of the process's connections waits for each close, also for one of a dial under way", async () => {
        const { first, second, lease } = counted();
        const closing = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
        const closes = [first, second].map((client, index) => {
            const close = mock(() => closing[index]?.promise ?? Promise.resolve());
            return Object.assign(client, { closeAsync: close }).closeAsync;
        });
        const dialed = Promise.withResolvers<HostClient>();
        const connect = spyOn(HostClient, "connect")
            .mockResolvedValueOnce(first)
            .mockReturnValueOnce(dialed.promise);
        await lease().client;
        const other = leaseProcessHostClient({
            connectionFile: join(tmpdir(), `eidnara-host-${crypto.randomUUID()}.json`),
        });
        let ended = false;
        const end = closeProcessHostClients().then(() => {
            ended = true;
        });
        expect(closes[0]).toHaveBeenCalledTimes(1);
        dialed.resolve(second);
        await other.client;
        closing[0]?.resolve();
        await Bun.sleep(1);
        expect(closes[1]).toHaveBeenCalledTimes(1);
        expect(ended).toBe(false);
        // A close that fails is an end as well.
        closing[1]?.reject(new Error("the daemon went first"));
        await end;
        expect(ended).toBe(true);
        connect.mockRestore();
    });

    test("the end of the process's connections waits for a dial no longer than its setup may take, where the connection file does not answer", async () => {
        const held = Promise.withResolvers<void>();
        const daemon = new FakeDaemon();
        const directory = await mkdtemp(join(tmpdir(), "eidnara-host-"));
        try {
            const dial = processHostClient({
                connectionFile: await writeConnectionFile(join(directory, "connection.json")),
                handshakeTimeoutMs: 50,
                channelFactory: daemon.channelFactory,
                connectionFileAfterOpen: () => held.promise,
            }).catch((error: unknown) => error);
            const end = closeProcessHostClients().then(() => "ended");
            expect(await Promise.race([end, Bun.sleep(2_000)])).toBe("ended");
            expect(await dial).toMatchObject({
                name: "ConnectionFileError",
                code: "deadline_expired",
            });
            // A file that answers later begins no connection.
            held.resolve();
            await Bun.sleep(10);
            expect(daemon.links).toHaveLength(0);
        } finally {
            held.resolve();
            await rm(directory, { recursive: true, force: true });
        }
    });
});
