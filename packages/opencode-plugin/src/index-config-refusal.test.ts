import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import * as config from "./config";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "./features/context/project-identity";
import * as moduleTransport from "./hooks/context/module-transport";
import * as startNoticeDelivery from "./plugin/start-notice-delivery";
import * as logger from "./shared/logger";
import * as rpcServer from "./shared/rpc-server";

let importCounter = 0;

async function freshPluginServer() {
    const module = (await import(`./index.ts?config-refusal=${importCounter++}`)) as {
        default: { server: (ctx: unknown) => Promise<Record<string, unknown>> };
    };
    return module.default.server;
}

function fakeClient() {
    const prompt = mock(async (_input: unknown) => ({}));
    const promptAsync = mock(async (_input: unknown) => ({}));
    const accessed: string[] = [];
    const target = {
        config: {
            get: async () => ({ data: { compaction: { auto: false, prune: false } } }),
            providers: async () => ({ data: { providers: [] } }),
        },
        session: {
            list: async () => ({
                data: [{ id: "ses_old", title: "Investigating the flaky cache" }],
            }),
            get: async () => ({ data: { title: "Investigating the flaky cache" } }),
            messages: async () => ({ data: [] }),
            prompt,
            promptAsync,
        },
    };
    const client = new Proxy(target, {
        get(object, property, receiver) {
            accessed.push(String(property));
            return Reflect.get(object, property, receiver);
        },
    });
    return { client, accessed, prompt, promptAsync };
}

function writeConfig(path: string, value: unknown): string {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(value));
    return path;
}

async function dispose(hooks: Record<string, unknown>, directory: string): Promise<void> {
    const event = hooks.event as (input: { event: unknown }) => Promise<void>;
    await event({ event: { type: "server.instance.disposed", properties: { directory } } });
}

/** The setTimeout spy isolates client-call assertions from work scheduled through it during factory execution. */
async function withRecordedTimers<T>(factory: () => Promise<T>): Promise<[T, number[]]> {
    const delays: number[] = [];
    const timerSpy = spyOn(globalThis, "setTimeout").mockImplementation(((
        _callback: () => void,
        delay?: number,
    ) => {
        delays.push(delay ?? 0);
        return 0;
    }) as unknown as typeof setTimeout);
    try {
        const result = await factory();
        return [result, [...delays]];
    } finally {
        timerSpy.mockRestore();
    }
}

const HOST_CONFIG_ENV = [
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "EIDNARA_MODEL_EXECUTION_CHILD",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;

describe("plugin factory with a config file that holds an unknown key", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let logErrorSpy: ReturnType<typeof spyOn>;
    let demandStartSpy: ReturnType<typeof spyOn>;
    let startNoticeSpy: ReturnType<typeof spyOn>;
    let directory: string;
    let configHome: string;
    let dataHome: string;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-refusal-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-refusal-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-refusal-data-"));
        for (const key of HOST_CONFIG_ENV) savedEnv[key] = process.env[key];
        for (const key of HOST_CONFIG_ENV) delete process.env[key];
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        // A home directory away from the project gives the project a bindable identity.
        __setProjectIdentityTestHooks({ homeDirectory: () => join(tmpdir(), "not-the-project") });
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        logErrorSpy = spyOn(logger.log, "error").mockImplementation(() => {});
        demandStartSpy = spyOn(moduleTransport, "configureManagedDemandStart");
        startNoticeSpy = spyOn(startNoticeDelivery, "createStartNoticeDelivery");
    });

    afterEach(() => {
        rpcStartSpy.mockRestore();
        logErrorSpy.mockRestore();
        demandStartSpy.mockRestore();
        startNoticeSpy.mockRestore();
        __setProjectIdentityTestHooks({});
        __resetProjectIdentityForTests();
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    function refusalLogLines(): string[] {
        return logErrorSpy.mock.calls
            .map(([message]) => String(message))
            .filter((message) => message.includes("Eidnara is off"));
    }

    test("a user config key gives empty hooks and an error log line, and the same server activates after repair", async () => {
        const configPath = writeConfig(join(configHome, "eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });
        const server = await freshPluginServer();
        const refusedClient = fakeClient();
        const [refused, delays] = await withRecordedTimers(() =>
            server({ directory, client: refusedClient.client }),
        );

        expect(refused).toEqual({});
        expect(delays).toEqual([]);
        expect(refusedClient.accessed).toEqual([]);
        expect(refusedClient.prompt).not.toHaveBeenCalled();
        expect(refusedClient.promptAsync).not.toHaveBeenCalled();
        expect(rpcStartSpy).not.toHaveBeenCalled();
        expect(demandStartSpy).not.toHaveBeenCalled();
        expect(startNoticeSpy).not.toHaveBeenCalled();
        expect(refusalLogLines()).toEqual([
            "[eidnara] Eidnara is off: " +
                `Unknown Eidnara configuration key "future_feature_flag" in ${configPath}. ` +
                "Remove or rename the key, or update Eidnara to a version that recognizes it. " +
                "Restart OpenCode after fixing the file.",
        ]);

        writeConfig(configPath, {});
        const enabledClient = fakeClient();
        const enabled = await server({ directory, client: enabledClient.client });
        try {
            expect(rpcStartSpy).toHaveBeenCalledTimes(1);
            expect(
                Object.keys((enabled.tool ?? {}) as Record<string, unknown>).length,
            ).toBeGreaterThan(0);
            expect(enabledClient.accessed.length).toBeGreaterThan(0);
            expect(demandStartSpy).toHaveBeenCalledTimes(1);
            expect(startNoticeSpy).toHaveBeenCalledTimes(1);
            expect(refusalLogLines()).toHaveLength(1);
        } finally {
            await dispose(enabled, directory);
        }
    });

    test("a project config key logs the project file and nested key and schedules nothing", async () => {
        const configPath = writeConfig(join(directory, ".eidnara", "eidnara.jsonc"), {
            memory: { future_memory_option: 1 },
        });
        const fake = fakeClient();
        const server = await freshPluginServer();

        const [hooks, delays] = await withRecordedTimers(() =>
            server({ directory, client: fake.client }),
        );

        expect(hooks).toEqual({});
        expect(delays).toEqual([]);
        expect(fake.accessed).toEqual([]);
        expect(rpcStartSpy).not.toHaveBeenCalled();
        const lines = refusalLogLines();
        expect(lines).toHaveLength(1);
        expect(lines[0]).toContain(`"memory.future_memory_option" in ${configPath}.`);
        expect(lines[0]).toEndWith(" Restart OpenCode after fixing the file.");
    });

    test("the timer recorder sees the 3000 ms delivery timer of an admitted factory with a config warning", async () => {
        writeConfig(join(configHome, "eidnara", "eidnara.jsonc"), { transform_mode: "ts" });
        const server = await freshPluginServer();
        const fake = fakeClient();
        const [enabled, delays] = await withRecordedTimers(() =>
            server({ directory, client: fake.client }),
        );
        try {
            expect(delays).toContain(3000);
        } finally {
            await dispose(enabled, directory);
        }
    });

    test("a refused instance leaves a healthy instance's daemon refusal listener in place", async () => {
        const announced: Array<[unknown, string]> = [];
        startNoticeSpy.mockImplementation((client: unknown) => ({
            announce: async (notice: string) => {
                announced.push([client, notice]);
            },
            deliverTo: async () => {},
        }));
        const createLazy = moduleTransport.createLazyManagedDemandStart;
        let onRefusal: ((reason: string, remediation: string | null) => void) | undefined;
        const lazySpy = spyOn(moduleTransport, "createLazyManagedDemandStart").mockImplementation(
            (options) => {
                onRefusal = options.onRefusal;
                return createLazy(options);
            },
        );
        const other = mkdtempSync(join(tmpdir(), "eidnara-refusal-other-"));
        try {
            const server = await freshPluginServer();
            const healthyClient = fakeClient();
            const healthy = await server({ directory, client: healthyClient.client });
            try {
                writeConfig(join(other, ".eidnara", "eidnara.jsonc"), {
                    future_feature_flag: true,
                });
                const refusedClient = fakeClient();
                expect(await server({ directory: other, client: refusedClient.client })).toEqual(
                    {},
                );
                expect(onRefusal).toBeDefined();
                onRefusal?.("fresh_persistent_refusal", null);

                expect(announced).toHaveLength(1);
                expect(announced[0]?.[0]).toBe(healthyClient.client);
                expect(announced[0]?.[1]).toContain("fresh_persistent_refusal");
                expect(refusedClient.accessed).toEqual([]);
            } finally {
                await dispose(healthy, directory);
            }
        } finally {
            lazySpy.mockRestore();
            rmSync(other, { recursive: true, force: true });
        }
    });

    test("any other config load error still rejects the factory", async () => {
        const loadSpy = spyOn(config, "loadPluginConfigDetailed").mockImplementation(() => {
            throw new Error("config read exploded");
        });
        try {
            const server = await freshPluginServer();
            await expect(server({ directory, client: fakeClient().client })).rejects.toThrow(
                "config read exploded",
            );
            expect(rpcStartSpy).not.toHaveBeenCalled();
        } finally {
            loadSpy.mockRestore();
        }
    });
});
