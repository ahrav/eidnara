import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ConnectionTurnoverHarness } from "./hooks/context/__tests__/connection-turnover-harness";
import { __closeWaitForTest, __linesOnTheirWayForTest } from "./hooks/context/hook";
import * as kernelTransport from "./hooks/context/kernel-transport";
import * as nativeCapture from "./hooks/context/memory-capture-native";
import * as moduleTransport from "./hooks/context/module-transport";
import { HostModuleTransport } from "./hooks/context/module-transport";
import { getEidnaraStorageDir } from "./shared/data-path";
import type { HostClient } from "./shared/host-client";
import * as owner from "./shared/host-client/owner";
import { FrameType } from "./shared/host-client/protocol";
import * as logger from "./shared/logger";
import * as rpcServer from "./shared/rpc-server";
import * as deletions from "./shared/session-deletions";
import { withTimeout } from "./shared/with-timeout";
import {
    disposeInstance,
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
} from "./testing/plugin-server";

function fakeClient() {
    return {
        config: {
            // An empty list counts as not said yet, and the first call of an instance waits two seconds for another.
            providers: async () => ({ data: { providers: [{ id: "made", models: {} }] } }),
        },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
        },
    };
}

describe("daemon transport teardown on instance disposal", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let endSpy: ReturnType<typeof spyOn>;
    let directory: string;
    let otherDirectory: string;
    let configHome: string;
    let dataHome: string;
    let restoreEnv: () => void;

    beforeEach(() => {
        // Each test begins a quit of its own: the files of a run share this state, and closes within five seconds are one.
        __closeWaitForTest.began = Number.NEGATIVE_INFINITY;
        __linesOnTheirWayForTest.clear();
        directory = mkdtempSync(join(tmpdir(), "eidnara-dispose-project-"));
        otherDirectory = mkdtempSync(join(tmpdir(), "eidnara-dispose-other-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-dispose-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-dispose-data-"));
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        // The plugin's client wraps a `HostModuleTransport`, so its `end` reaches the prototype method.
        endSpy = spyOn(HostModuleTransport.prototype, "end");
    });

    afterEach(() => {
        endSpy.mockRestore();
        rpcStartSpy.mockRestore();
        restoreEnv();
        for (const dir of [directory, otherDirectory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("disposing the instance's own directory disconnects its transport, another directory does not", async () => {
        {
            const server = await freshPluginServer();
            const hooks = await server({ directory, client: fakeClient() });
            expect(rpcStartSpy).toHaveBeenCalledTimes(1);

            await disposeInstance(hooks, otherDirectory);
            expect(endSpy).not.toHaveBeenCalled();

            await disposeInstance(hooks, directory);
            expect(endSpy).toHaveBeenCalledTimes(1);
        }
    });

    test("disposing the instance lets its transport ask for no start of the daemon, behind the start of the wait for its deletions and ahead of the transport's end", async () => {
        const startsSpy = spyOn(HostModuleTransport.prototype, "endStarts");
        const waitSpy = spyOn(deletions, "settleDeletions");
        try {
            const server = await freshPluginServer();
            const hooks = await server({ directory, client: fakeClient() });
            await disposeInstance(hooks, otherDirectory);
            expect(startsSpy).not.toHaveBeenCalled();
            await disposeInstance(hooks, directory);
            expect(startsSpy).toHaveBeenCalledTimes(1);
            expect(endSpy).toHaveBeenCalledTimes(1);
            const [ended = Number.NaN] = endSpy.mock.invocationCallOrder;
            // The capture's close ends the starts. Begun behind that close, the wait would add its time to the close's.
            const [waited = Number.NaN] = waitSpy.mock.invocationCallOrder;
            expect(waited).toBeLessThan(startsSpy.mock.invocationCallOrder[0] ?? Number.NaN);
            expect(startsSpy.mock.invocationCallOrder[0]).toBeLessThan(ended);
        } finally {
            waitSpy.mockRestore();
            startsSpy.mockRestore();
        }
    });

    test.each([
        "a connection does not close",
        "a private project does not end",
    ])("`opencode run` ends three seconds behind the start of its end though %s, and a server waits for that", async (what) => {
        const closed = Promise.withResolvers<void>();
        const isProject = what.includes("project");
        const closeSpy = spyOn(owner, "closeProcessHostClients").mockReturnValue(
            isProject ? Promise.resolve() : closed.promise,
        );
        const projectSpy = spyOn(nativeCapture, "disposeNativeCaptureProjects").mockReturnValue(
            isProject ? closed.promise : Promise.resolve(),
        );
        const { argv } = process;
        try {
            let isServerOver = false;
            const disposeOf = async (word: string) => {
                const server = await freshPluginServer();
                const hooks = await server({ directory, client: fakeClient() });
                process.argv = ["bun", "/$bunfs/root/opencode", word];
                const began = performance.now();
                await disposeInstance(hooks, directory);
                return performance.now() - began;
            };
            const served = (async () => disposeOf("serve"))().then(() => {
                isServerOver = true;
            });
            for (let turn = 0; turn < 100 && closeSpy.mock.calls.length === 0; turn++)
                await Bun.sleep(5);
            // An end that waits for what does not settle fails by the time of the test.
            expect(await disposeOf("run")).toBeGreaterThan(2_900);
            expect(closeSpy).toHaveBeenCalledTimes(2);
            expect(isServerOver).toBe(false);
            closed.resolve();
            await served;
        } finally {
            closed.resolve();
            process.argv = argv;
            projectSpy.mockRestore();
            closeSpy.mockRestore();
        }
    }, 10_000);

    test("an answered route brings what a checkpoint could not hand to a late daemon", async () => {
        const offered: unknown[] = [];
        let isUp = false;
        const callSpy = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async ({ method, body }) => {
                if (!isUp) throw Object.assign(new Error("no daemon"), { code: "lifecycle_busy" });
                if (method === "memory.capture") offered.push(body);
                return { state: method === "memory.capture" ? "accepted" : "ready" };
            },
        );
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const sessionID = "ses_late_daemon";
        const created = Date.now();
        const session = {
            ...fakeClient().session,
            get: async () => ({
                data: {
                    id: sessionID,
                    projectID: "project",
                    directory,
                    title: "A session",
                    time: { created, updated: created },
                },
            }),
            messages: async () => ({
                data: [
                    {
                        info: { id: "msg_rule", role: "user", sessionID, time: { created } },
                        parts: [{ type: "text", text: "Always run clippy." }],
                    },
                ],
            }),
        };
        let hooks: Record<string, unknown> | undefined;
        try {
            const server = await freshPluginServer();
            hooks = await server({ directory, client: { ...fakeClient(), session } });
            const event = { type: "session.idle", properties: { sessionID } };
            await (hooks.event as (input: unknown) => Promise<void>)({ event });
            isUp = true;
            await Bun.sleep(5);
            expect(offered).toEqual([]);
            clientSpy.mock.calls.at(-1)?.[1]?.({ credentialDifferences: {} }, Uint8Array.of(1), {});
            for (let turn = 0; turn < 100 && offered.length === 0; turn++) await Bun.sleep(5);
            expect(offered).toMatchObject([
                {
                    session_id: sessionID,
                    messages: [{ id: "msg_rule", text: "Always run clippy." }],
                },
            ]);
        } finally {
            clientSpy.mockRestore();
            callSpy.mockRestore();
            if (hooks) await disposeInstance(hooks, directory);
        }
    });

    test("the dispose hook names the lines on their way at once and the one it loses ahead of its last wait, and cleans up once", async () => {
        const wait = { ...__closeWaitForTest };
        __closeWaitForTest.forMs = 20;
        const first = Promise.withResolvers<unknown>();
        let offers = 0;
        const callSpy = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async ({ method }) => {
                if (method !== "memory.capture") return { state: "ready" };
                offers += 1;
                return first.promise;
            },
        );
        const logSpy = spyOn(logger, "log");
        const flushSpy = spyOn(logger, "flushLogger");
        try {
            const server = await freshPluginServer();
            const client = fakeClient();
            const hooks = await server({
                directory,
                client: {
                    ...client,
                    session: { ...client.session, get: async () => ({ data: { directory } }) },
                },
            });
            const submit = hooks["command.execute.before"] as (
                input: unknown,
                output: unknown,
            ) => Promise<void>;
            const dispose = hooks.dispose as () => Promise<void>;
            const typed = { command: "review", sessionID: "ses", arguments: "always run clippy" };
            await submit(typed, { parts: [{ type: "subtask", command: "review" }] });
            for (let turn = 0; turn < 5; turn++) await Bun.sleep(0);
            expect(offers).toBe(1);
            await submit(typed, { parts: [{ type: "subtask", command: "review" }] });

            const about = () =>
                logSpy.mock.calls
                    .map(([message]) => String(message))
                    .filter((message) => message.includes("a command's line"));
            const disposing = dispose();
            expect(about()).toEqual([
                expect.stringContaining("on its way to the daemon (2 in all)"),
            ]);
            expect(flushSpy).toHaveBeenCalledTimes(1);
            // The first offer has no answer yet, so the close is not over.
            for (const end = Date.now() + 5_000; about().length < 2 && Date.now() < end; )
                await Bun.sleep(1);
            await Bun.sleep(5);
            expect(about().slice(1)).toEqual([
                "memory capture lost a command's line: capture closed before it was sent",
            ]);
            expect(flushSpy).toHaveBeenCalledTimes(2);
            expect(endSpy).not.toHaveBeenCalled();

            first.resolve({ state: "accepted" });
            await disposing;
            await disposeInstance(hooks, directory);
            await dispose();
            expect(offers).toBe(1);
            expect(endSpy).toHaveBeenCalledTimes(1);
        } finally {
            Object.assign(__closeWaitForTest, wait);
            first.resolve({ state: "accepted" });
            callSpy.mockRestore();
            logSpy.mockRestore();
            flushSpy.mockRestore();
        }
    });

    describe("beside another directory's instance", () => {
        let harness: ConnectionTurnoverHarness;
        let projectsSpy: ReturnType<typeof spyOn>;
        let logSpy: ReturnType<typeof spyOn>;

        beforeEach(async () => {
            harness = await ConnectionTurnoverHarness.start();
            mkdirSync(join(configHome, "eidnara"));
            writeFileSync(
                join(configHome, "eidnara", "eidnara.jsonc"),
                JSON.stringify({ host: { connection_file: harness.connectionFile } }),
            );
            projectsSpy = spyOn(nativeCapture, "disposeNativeCaptureProjects");
            logSpy = spyOn(logger, "log");
        });

        afterEach(async () => {
            logSpy.mockRestore();
            projectsSpy.mockRestore();
            await harness.stop();
        });

        /** Both directories' instances of one server; `offer` makes one daemon request. */
        async function twoInstances(
            providers: () => Promise<unknown> = fakeClient().config.providers,
        ) {
            const server = await freshPluginServer();
            const start = async (root: string) => {
                const client = { ...fakeClient(), config: { providers } };
                const hooks = await server({
                    directory: root,
                    client: {
                        ...client,
                        session: {
                            ...client.session,
                            get: async () => ({ data: { directory: root } }),
                        },
                    },
                });
                const submit = hooks["command.execute.before"] as (
                    input: unknown,
                    output: unknown,
                ) => Promise<void>;
                return {
                    dispose: hooks.dispose as () => Promise<void>,
                    deleteSession: (id: string) =>
                        (hooks.event as (input: unknown) => Promise<void>)({
                            event: {
                                type: "session.deleted",
                                properties: { info: { id, directory: root } },
                            },
                        }),
                    offer: () =>
                        submit(
                            { command: "review", sessionID: root, arguments: "always run clippy" },
                            { parts: [{ type: "subtask", command: "review" }] },
                        ),
                };
            };
            return { ending: await start(directory), staying: await start(otherDirectory) };
        }

        /** Opens the route of the next offer and returns its request, unanswered. */
        async function offered() {
            await harness.acceptRoute();
            const request = await harness.nextRequest();
            expect(request.json.method).toBe("memory.capture");
            return request;
        }
        /** Answers the offer, and returns once its instance has taken the answer. */
        const accept = async (request: Awaited<ReturnType<typeof offered>>) => {
            const open = __linesOnTheirWayForTest.size;
            harness.daemon.respond(request.header, { state: "accepted", jobs: [] });
            for (const end = Date.now() + 5_000; __linesOnTheirWayForTest.size === open; ) {
                if (Date.now() > end) throw new Error("the answer was not taken");
                await Bun.sleep(1);
            }
        };
        const closed = () => harness.clients.map((client) => client.isClosed);

        test("the end of one waits for the answer to its session's deletion, and its client ends behind that", async () => {
            // As at a shell, OpenCode has not said its providers yet, for which the first call of an instance waits.
            const { ending, staying } = await twoInstances(() => new Promise(() => undefined));
            const notes = () => readdirSync(join(getEidnaraStorageDir(), "deletions"));
            const off = async () => {
                throw new Error("the daemon is off");
            };
            const earlier = deletions.deleteDaemonSession(
                { deleteSession: off },
                "ses_old",
                directory,
            );
            await expect(earlier).rejects.toThrow("off");
            const [old = ""] = notes();
            await ending.deleteSession("ses_gone");
            expect(notes()).toHaveLength(2);

            const end = ending.dispose();
            await harness.acceptRoute();
            const request = await harness.nextRequest();
            expect(request.json).toEqual({ method: "session.delete", session_id: "ses_gone" });
            expect(endSpy).not.toHaveBeenCalled();

            harness.daemon.respond(request.header, { ok: true, deleted_rows: 5 });
            await end;
            // What an earlier process noted waits for the next opening, and the end sends nothing of it.
            expect(notes()).toEqual([old]);
            expect(harness.takeRequest()).toBeNull();
            expect(endSpy).toHaveBeenCalledTimes(1);
            await staying.dispose();
        });

        test("the end of the last one waits for no close of the connection behind a deletion that has no answer", async () => {
            const { settleDeletions } = deletions;
            const waitSpy = spyOn(deletions, "settleDeletions").mockImplementation((client) =>
                settleDeletions(client, 20),
            );
            const held = Promise.withResolvers<void>();
            const sweep = spyOn(owner, "closeProcessHostClients").mockReturnValue(held.promise);
            try {
                const { ending, staying } = await twoInstances();
                await ending.deleteSession("ses_gone");
                // The daemon has the opening of the route, whose answer the close waits for.
                const open = await harness.nextRequest();
                await ending.dispose();
                // The last one has no deletion of its own.
                await withTimeout(staying.dispose(), 2_000, "the end waits for the close");
                expect(sweep).toHaveBeenCalledTimes(1);
                harness.openRoute(open);
            } finally {
                held.resolve();
                sweep.mockRestore();
                waitSpy.mockRestore();
            }
        });

        test("the end of one leaves the request that the other has open its answer", async () => {
            const { ending, staying } = await twoInstances();
            await ending.offer();
            await accept(await offered());
            await staying.offer();
            const open = await offered();

            // Its user can have signed in anew, and a private project keeps the sign-in of its start. So they end ahead of the
            // wait for its own capture, in which the other directory could take one.
            const end = ending.dispose();
            expect(projectsSpy).toHaveBeenCalledTimes(1);
            await end;
            await Bun.sleep(10);
            expect(closed()).toEqual([false]);
            expect(projectsSpy).toHaveBeenCalledTimes(1);

            await accept(open);
            await staying.dispose();
            await Bun.sleep(10);
            // The first close names what is on its way, of the other instance too. A request that was cut would be called
            // lost or not confirmed behind that.
            const about = logSpy.mock.calls
                .map(([message]) => String(message))
                .filter((message) => message.includes("command's line"));
            expect(about).toEqual([
                expect.stringContaining("on its way to the daemon (1 in all)"),
                "memory capture took a command's line that was on its way at a close",
            ]);
            expect(closed()).toEqual([true]);
            expect(projectsSpy).toHaveBeenCalledTimes(3);
        });

        test("one that ends closes the routes that it opened, and the connection where nobody else holds it", async () => {
            const { ending, staying } = await twoInstances();
            await ending.offer();
            await accept(await offered());
            await staying.offer();
            await accept(await offered());
            const goodbyes = () => {
                const channels: number[] = [];
                for (let frame = harness.daemon.drain(); frame; frame = harness.daemon.drain()) {
                    if (frame.header.ty === FrameType.Goodbye) channels.push(frame.header.channel);
                }
                return channels;
            };
            goodbyes();

            await ending.dispose();
            await Bun.sleep(10);
            // The first route of the harness is the one of the instance that ends.
            expect(goodbyes()).toEqual([7]);
            expect(closed()).toEqual([false]);

            await staying.dispose();
            await Bun.sleep(10);
            // The end of the connection ends its routes.
            expect(goodbyes()).toEqual([0]);
            expect(closed()).toEqual([true]);
        });

        test("one that ends leaves no connection behind that it alone dialed", async () => {
            const { ending, staying } = await twoInstances();
            await ending.offer();
            await accept(await offered());

            await ending.dispose();
            await Bun.sleep(10);
            expect(closed()).toEqual([true]);
            expect(projectsSpy).toHaveBeenCalledTimes(1);

            await staying.dispose();
            await Bun.sleep(10);
            expect(closed()).toEqual([true]);
            expect(projectsSpy).toHaveBeenCalledTimes(3);
        });

        test("one that ends takes its kernel clients with it, and leaves the other's", async () => {
            const resolvers = spyOn(kernelTransport, "kernelClientResolver");
            try {
                const { ending, staying } = await twoInstances();
                const ended = () => resolvers.mock.calls.map(([, lifetime]) => lifetime?.aborted);
                // The commands, the tools and the sidebar of each instance have a resolver, and the sidebar has a
                // second one, for a session that no instance here runs.
                const four = (end: boolean) => [end, end, end, end];
                expect(ended()).toEqual([...four(false), ...four(false)]);
                await ending.dispose();
                expect(ended()).toEqual([...four(true), ...four(false)]);
                await staying.dispose();
                expect(ended()).toEqual([...four(true), ...four(true)]);
            } finally {
                resolvers.mockRestore();
            }
        });

        test("the last one that ends ends the memory tools' calls ahead of the connections, and no later call begins", async () => {
            const order: string[] = [];
            const tools = spyOn(kernelTransport, "disconnectKernelTransports").mockImplementation(
                () => {
                    order.push("tools");
                },
            );
            const sweep = spyOn(owner, "closeProcessHostClients").mockImplementation(async () => {
                order.push("connections");
            });
            const resolvers = spyOn(kernelTransport, "kernelClientResolver");
            try {
                const { ending, staying } = await twoInstances();
                const lifetime = resolvers.mock.calls.at(-1)?.[1];
                lifetime?.addEventListener("abort", () => order.push("lifetime"));
                await ending.dispose();
                expect(order).toEqual([]);
                expect(endSpy).toHaveBeenCalledTimes(1);
                await staying.dispose();
                expect(order).toEqual(["lifetime", "tools", "connections"]);
                expect(endSpy).toHaveBeenCalledTimes(2);
            } finally {
                resolvers.mockRestore();
                sweep.mockRestore();
                tools.mockRestore();
            }
        });

        test.each([
            ["the connection to close", false],
            ["a close that fails, behind a clean-up that failed", true],
        ])("the end of the last one waits for %s", async (_name, fails) => {
            const { ending, staying } = await twoInstances();
            await staying.offer();
            await accept(await offered());
            await ending.dispose();
            const held = Promise.withResolvers<void>();
            const client = harness.clients[0] as HostClient;
            const closeSpy = spyOn(client, "closeAsync").mockImplementation(() => held.promise);
            if (fails) projectsSpy.mockRejectedValue(new Error("no private project"));
            const flushSpy = spyOn(logger, "flushLogger");
            try {
                let ended = false;
                const end = staying.dispose().then(() => {
                    ended = true;
                });
                await Bun.sleep(10);
                expect(closeSpy).toHaveBeenCalledTimes(1);
                expect(projectsSpy).toHaveBeenCalledTimes(3);
                expect(ended).toBe(false);
                flushSpy.mockClear();
                if (fails) held.reject(new Error("the daemon went first"));
                else held.resolve();
                await end;
                // The log is written behind everything else.
                expect(flushSpy).toHaveBeenCalled();
            } finally {
                flushSpy.mockRestore();
                closeSpy.mockRestore();
            }
        });
    });
});
