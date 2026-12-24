import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ConnectionTurnoverHarness } from "./hooks/context/__tests__/connection-turnover-harness";
import * as nativeCapture from "./hooks/context/memory-capture-native";
import { HostModuleTransport } from "./hooks/context/module-transport";
import type { HostClient } from "./shared/host-client";
import { FrameType } from "./shared/host-client/protocol";
import * as logger from "./shared/logger";
import * as rpcServer from "./shared/rpc-server";
import { disposeInstance, freshPluginServer } from "./testing/plugin-server";

function fakeClient() {
    return {
        config: {
            get: async () => ({ data: { compaction: { auto: false, prune: false } } }),
            providers: async () => ({ data: { providers: [] } }),
        },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
        },
    };
}

describe("daemon transport teardown on instance disposal", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let disconnectSpy: ReturnType<typeof spyOn>;
    let directory: string;
    let otherDirectory: string;
    let configHome: string;
    let dataHome: string;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-dispose-project-"));
        otherDirectory = mkdtempSync(join(tmpdir(), "eidnara-dispose-other-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-dispose-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-dispose-data-"));
        for (const key of ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "EIDNARA_MODEL_EXECUTION_CHILD"]) {
            savedEnv[key] = process.env[key];
        }
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        delete process.env.EIDNARA_MODEL_EXECUTION_CHILD;
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        // The plugin's client wraps a `HostModuleTransport`, so its `disconnect` reaches the prototype method.
        disconnectSpy = spyOn(HostModuleTransport.prototype, "disconnect");
    });

    afterEach(() => {
        disconnectSpy.mockRestore();
        rpcStartSpy.mockRestore();
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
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
            expect(disconnectSpy).not.toHaveBeenCalled();

            await disposeInstance(hooks, directory);
            expect(disconnectSpy).toHaveBeenCalledTimes(1);
        }
    });

    test("the dispose hook says which command's line it loses before it waits, and cleans up once", async () => {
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

            const disposing = dispose();
            // The close writes the log one timer behind its start, while the first offer still waits.
            await Bun.sleep(5);
            expect(logSpy.mock.calls.map(([message]) => message)).toContain(
                "memory capture lost a command's line: capture closed before it was sent",
            );
            expect(flushSpy).toHaveBeenCalled();
            expect(disconnectSpy).not.toHaveBeenCalled();

            first.resolve({ state: "accepted" });
            await disposing;
            await disposeInstance(hooks, directory);
            await dispose();
            expect(offers).toBe(1);
            expect(disconnectSpy).toHaveBeenCalledTimes(1);
        } finally {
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
        async function twoInstances() {
            const server = await freshPluginServer();
            const start = async (root: string) => {
                const client = fakeClient();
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
        const accept = async (request: Awaited<ReturnType<typeof offered>>) => {
            harness.daemon.respond(request.header, { state: "accepted", jobs: [] });
            await Bun.sleep(10);
        };
        const closed = () => harness.clients.map((client) => client.isClosed);

        test("the end of one leaves the request that the other has open its answer", async () => {
            const { ending, staying } = await twoInstances();
            await ending.offer();
            await accept(await offered());
            await staying.offer();
            const open = await offered();

            await ending.dispose();
            await Bun.sleep(10);
            expect(closed()).toEqual([false]);
            expect(projectsSpy).not.toHaveBeenCalled();

            await accept(open);
            await staying.dispose();
            await Bun.sleep(10);
            // A request that was cut, or still open at the second disposal, logs its line.
            expect(
                logSpy.mock.calls.filter(([message]) => String(message).includes("command's line")),
            ).toEqual([]);
            expect(closed()).toEqual([true]);
            expect(projectsSpy).toHaveBeenCalledTimes(1);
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
            expect(projectsSpy).not.toHaveBeenCalled();

            await staying.dispose();
            await Bun.sleep(10);
            expect(closed()).toEqual([true]);
            expect(projectsSpy).toHaveBeenCalledTimes(1);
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
                expect(projectsSpy).toHaveBeenCalledTimes(1);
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
