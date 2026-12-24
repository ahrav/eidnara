import { afterEach, describe, expect, mock, spyOn, test } from "bun:test";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostClient, type HostClientOptions } from "./client";
import { checkedProcessDaemon, closeProcessHostClients, leaseProcessHostClient } from "./owner";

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

    test("a disowned client is given to nobody, and stays open until its last holder or the process ends", async () => {
        for (const ends of ["its last holder", "the process"]) {
            const { first, second, closes, lease } = counted();
            const connect = spyOn(HostClient, "connect")
                .mockResolvedValueOnce(first)
                .mockResolvedValueOnce(second);
            const [one, holder] = [lease(), lease()];
            await one.client;

            await one.disown();
            expect(await lease().client).toBe(second);
            expect(closes[0]).not.toHaveBeenCalled();
            if (ends === "the process") closeProcessHostClients();
            else await holder.release();
            expect(closes[0]).toHaveBeenCalledTimes(1);
            connect.mockRestore();
        }
    });
});
