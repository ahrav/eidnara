import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport } from "./hooks/context/module-transport";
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
});
