import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import * as config from "./config";
import * as configPaths from "./config/config-paths";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "./features/context/project-identity";
import * as moduleTransport from "./hooks/context/module-transport";
import * as sessionNotification from "./hooks/context/send-session-notification";
import * as conflictWarning from "./plugin/conflict-warning-hook";
import { DCP_CONFLICT_REASON, noFoldAuthorityReason } from "./shared/conflict-detector";
import * as foldAuthorityStatus from "./shared/fold-authority-status";
import * as logger from "./shared/logger";
import * as memoryCapture from "./shared/memory-capture";
import * as rpcServer from "./shared/rpc-server";
import {
    disposeInstance,
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
} from "./testing/plugin-server";

function fakeClient() {
    const prompt = mock(async (_input: unknown) => ({}));
    const promptAsync = mock(async (_input: unknown) => ({}));
    const accessed: string[] = [];
    const target = {
        config: {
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

describe("plugin factory with a config file that holds an unknown key", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let logErrorSpy: ReturnType<typeof spyOn>;
    let demandStartSpy: ReturnType<typeof spyOn>;
    let directory: string;
    let configHome: string;
    let dataHome: string;
    let restoreEnv: () => void;

    beforeEach(() => {
        directory = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-refusal-project-")));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-refusal-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-refusal-data-"));
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        // A home directory away from the project gives the project a bindable identity.
        __setProjectIdentityTestHooks({ homeDirectory: () => join(tmpdir(), "not-the-project") });
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        logErrorSpy = spyOn(logger.log, "error").mockImplementation(() => {});
        demandStartSpy = spyOn(moduleTransport, "configureManagedDemandStart");
    });

    afterEach(() => {
        rpcStartSpy.mockRestore();
        logErrorSpy.mockRestore();
        demandStartSpy.mockRestore();
        __setProjectIdentityTestHooks({});
        __resetProjectIdentityForTests();
        restoreEnv();
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    function refusalLogLines(): string[] {
        return logErrorSpy.mock.calls
            .map(([message]) => String(message))
            .filter((message) => message.includes("Eidnara is off"));
    }

    test("the user's principal, and no project's, is the one the instance's routes name", async () => {
        const principalSpy = spyOn(moduleTransport, "configurePrincipal");
        const unreadListSpy = spyOn(moduleTransport, "configureUnreadList");
        let load = 0;
        spyOn(configPaths, "userFileChangedBy").mockImplementation(() => ++load);
        const changeSpy = spyOn(memoryCapture, "configureOwnFileChange");
        try {
            writeConfig(join(directory, ".eidnara", "eidnara.jsonc"), { principal: "mallory" });
            const server = await freshPluginServer();
            const file = join(configHome, "eidnara", "eidnara.jsonc");
            const from = Date.now();
            for (const user of [{ principal: "Jos\u{e9} Jose\u{301} " }, {}]) {
                writeConfig(file, user);
                const hooks = await server({ directory, client: fakeClient().client });
                await disposeInstance(hooks, directory);
            }
            const readAtMs = principalSpy.mock.calls[0]?.[0]?.readAtMs;
            expect(principalSpy.mock.calls).toEqual([
                [{ name: "Jos\u{e9} Jose\u{301} ", file, readAtMs: expect.any(Number) }],
                [undefined],
            ]);
            expect(readAtMs).toBeGreaterThanOrEqual(from);
            expect(readAtMs).toBeLessThanOrEqual(Date.now());

            // An instance leaves the name of those that run as it is over a user file that is there and cannot be read.
            const userFile = join(configHome, "eidnara", "eidnara.jsonc");
            rmSync(userFile);
            mkdirSync(userFile);
            const hooks = await server({ directory, client: fakeClient().client });
            await disposeInstance(hooks, directory);
            rmSync(userFile, { recursive: true });
            writeFileSync(userFile, "{");
            const beside = await server({ directory, client: fakeClient().client });
            await disposeInstance(beside, directory);
            expect(principalSpy).toHaveBeenCalledTimes(2);
            // Each of those two gives the transport the line on the list, which cannot be read either. One that reads the file
            // repaired takes it from no instance that runs.
            writeConfig(userFile, {});
            const repaired = await server({ directory, client: fakeClient().client });
            await disposeInstance(repaired, directory);
            const line = expect.stringContaining(`${userFile}: `);
            const given = () =>
                unreadListSpy.mock.calls.splice(0).flatMap(([told]) => (told ? [told] : []));
            expect(given()).toEqual([line, line]);
            // Each load tells capture when the user's own file was changed last.
            expect(changeSpy.mock.calls).toEqual([[1], [2], [3], [4], [5]]);
            expect(refusalLogLines()).toEqual([]);
            // An instance whose configuration is refused holds the process to the line as well.
            writeFileSync(userFile, '{ "no_such_key": 1, "retention": [] }');
            expect(await server({ directory, client: fakeClient().client })).toEqual({});
            expect(given()).toEqual([line]);
            logErrorSpy.mock.calls.splice(0);
            principalSpy.mock.calls.pop();

            // So does a refused instance.
            const configPath = writeConfig(join(configHome, "eidnara", "eidnara.jsonc"), {
                principal: 7,
            });
            expect(await server({ directory, client: fakeClient().client })).toEqual({});
            expect(principalSpy).toHaveBeenCalledTimes(2);
            expect(refusalLogLines()).toEqual([
                `[eidnara] Eidnara is off: The "principal" in ${configPath} cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. ` +
                    "Without the name, your statements would be stored as the project's. " +
                    "Correct the file, or take the name out. Restart OpenCode after fixing the file.",
            ]);
        } finally {
            principalSpy.mockRestore();
            changeSpy.mockRestore();
            unreadListSpy.mockRestore();
            moduleTransport.configurePrincipal(undefined);
        }
    });

    // Rejects a notice that names this cause for any lost token of the name, for the file of another member or for any read
    // that failed, and a refusal that starts the client or a daemon all the same.
    test("a name file that is not UTF-8 is named as the cause of the refusal, and no other cause is", async () => {
        const server = await freshPluginServer();
        const file = join(configHome, "eidnara", "eidnara.jsonc");
        const today =
            "cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse.";
        for (const [user, cause] of [
            [
                { principal: "{file:./name}" },
                "names a file that is not UTF-8, so its name cannot be read.",
            ],
            // A directory, which is no file to read either, beside another member whose file is not UTF-8.
            [{ principal: "{file:.}", language: "{file:./name}" }, today],
        ] as const) {
            logErrorSpy.mockClear();
            const configPath = writeConfig(file, user);
            const name = Buffer.from("Jos\u{e9}", "latin1");
            writeFileSync(join(configHome, "eidnara", "name"), name);
            expect(await server({ directory, client: fakeClient().client })).toEqual({});
            expect(refusalLogLines()).toEqual([
                `[eidnara] Eidnara is off: The "principal" in ${configPath} ${cause} ` +
                    "Without the name, your statements would be stored as the project's. " +
                    "Correct the file, or take the name out. Restart OpenCode after fixing the file.",
            ]);
        }
        expect(rpcStartSpy).not.toHaveBeenCalled();
        expect(demandStartSpy).not.toHaveBeenCalled();
    });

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
            expect(refusalLogLines()).toHaveLength(1);
        } finally {
            await disposeInstance(enabled, directory);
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

    test("an instance in a subdirectory goes by the file at the checkout's root, at its start and at each later read", async () => {
        const sub = join(directory, "sub");
        mkdirSync(join(directory, ".git"));
        const atRoot = join(directory, ".eidnara", "eidnara.jsonc");
        writeConfig(atRoot, { future_feature_flag: true });
        writeConfig(join(sub, ".eidnara", "eidnara.jsonc"), {});
        const server = await freshPluginServer();

        expect(await server({ directory: sub, client: fakeClient().client })).toEqual({});
        expect(refusalLogLines()).toEqual([expect.stringContaining(` in ${atRoot}. `)]);

        writeConfig(atRoot, {});
        const left = writeConfig(join(sub, ".eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });
        const warned = spyOn(logger.log, "warn").mockImplementation(() => {});
        const authority = spyOn(foldAuthorityStatus, "pluginFoldAuthority");
        const started = await server({ directory: sub, client: fakeClient().client });
        try {
            expect(rpcStartSpy).toHaveBeenCalledTimes(1);
            const { readDisk } = authority.mock.results[0]?.value ?? {};
            // The daemon refuses the file of the session's own directory, and folds nothing new there.
            expect(readDisk().reason).toContain(` in ${left}. `);
            writeConfig(left, {});
            expect(readDisk().kind).toBe("native");
            writeConfig(atRoot, { future_feature_flag: true });
            expect(readDisk().reason).toContain(` in ${atRoot}. `);
            // Under another user's root the later reads keep the session's own directory, as the start does.
            const user = spyOn(process, "getuid").mockReturnValue(statSync(directory).uid + 1);
            try {
                expect(readDisk().kind).toBe("native");
            } finally {
                user.mockRestore();
            }
            expect(warned.mock.calls.map(([message]) => String(message))).toContainEqual(
                expect.stringContaining(`${left} is not the project's file`),
            );
        } finally {
            warned.mockRestore();
            authority.mockRestore();
            await disposeInstance(started, sub);
        }
    });

    test.each([
        ["stops an open session where the line stood as the server opened the project", true],
        ["stops none where it was out by then, though it stood as the server started", false],
    ])("a capture line that is written again %s", async (_, atOpening) => {
        const line = join(directory, ".eidnara", "eidnara.jsonc");
        writeConfig(line, { memory: { auto_capture: false } });
        const other = join(directory, "other");
        mkdirSync(join(other, ".git"), { recursive: true });
        const offered: string[] = [];
        const callSpy = spyOn(
            moduleTransport.HostModuleTransport.prototype,
            "call",
        ).mockImplementation(async ({ method, body }) => {
            if (method !== "memory.capture") return { state: "ready" };
            for (const { id } of (body as { messages: { id: string }[] }).messages)
                offered.push(id);
            return { state: "accepted" };
        });
        const sessionID = "ses_switch";
        const time = { created: 1, updated: 1 };
        const info = { id: sessionID, projectID: "project", directory, title: "A session", time };
        // The server runs, and has opened another project, while the line stands.
        const server = await freshPluginServer();
        const elsewhere = await server({ directory: other, client: fakeClient().client });
        if (!atOpening) rmSync(line);
        const hooks = await server({ directory, client: fakeClient().client });
        const say = async (id: string) => {
            const parts = [{ type: "text", text: "Always indent with tabs." }];
            await (hooks["chat.message"] as (input: unknown, output: unknown) => Promise<void>)(
                { sessionID },
                { message: { id, role: "user", sessionID }, parts },
            );
            for (let turn = 0; turn < 20; turn++) await Bun.sleep(0);
        };
        try {
            rmSync(line, { force: true });
            const event = { type: "session.created", properties: { sessionID, info } };
            await (hooks.event as (input: unknown) => Promise<void>)({ event });
            await say("msg_one");
            writeConfig(line, { memory: { auto_capture: false } });
            await say("msg_two");
            expect(offered).toEqual(atOpening ? ["msg_one"] : ["msg_one", "msg_two"]);
        } finally {
            await disposeInstance(hooks, directory);
            await disposeInstance(elsewhere, other);
            callSpy.mockRestore();
        }
    });

    test("the timer recorder sees a timer that is set while it runs", async () => {
        const [, delays] = await withRecordedTimers(async () => void setTimeout(() => {}, 7));
        expect(delays).toEqual([7]);
    });

    test("a daemon refusal after a refused instance still requests one warning toast", async () => {
        const toastSpy = spyOn(sessionNotification, "showTuiToast").mockImplementation(() => true);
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

                const shown = toastSpy.mock.calls
                    .map(([toast]) => toast as sessionNotification.TuiToast)
                    .filter((toast) => toast.message.includes("fresh_persistent_refusal"));
                expect(shown.map(({ title, variant }) => ({ title, variant }))).toEqual([
                    { title: "⚠️ Eidnara is off", variant: "warning" },
                ]);
                expect(refusedClient.accessed).toEqual([]);
            } finally {
                await disposeInstance(healthy, directory);
            }
        } finally {
            toastSpy.mockRestore();
            lazySpy.mockRestore();
            rmSync(other, { recursive: true, force: true });
        }
    });

    const REFUSED = "configuration unresolved. While it is refused, Eidnara folds no new session";
    test.each([
        ["a refused file, and nobody compacts", "{", false, [], [REFUSED]],
        ["a refused file, and OpenCode compacts", "{", true, [], undefined],
        [
            "a refused file beside DCP",
            "{",
            false,
            ["@tarquinen/opencode-dcp"],
            [DCP_CONFLICT_REASON],
        ],
        [
            "an admitted file, and nobody compacts",
            "{}",
            false,
            [],
            [noFoldAuthorityReason("no summarizer model is configured")],
        ],
        [
            "a summarizer that is turned off, and nobody compacts",
            '{"history_summarizer":{"model":"openai/gpt-6","disable":true}}',
            false,
            [],
            [noFoldAuthorityReason("history_summarizer.disable is true")],
        ],
        [
            "a summarizer that is turned off, and OpenCode compacts",
            '{"history_summarizer":{"model":"openai/gpt-6","disable":true}}',
            true,
            [],
            [],
        ],
        ["an admitted file, and OpenCode compacts", "{}", true, [], []],
    ])("Desktop is told what stands: %s", async (_name, written, auto, plugin, told) => {
        const file = writeConfig(join(configHome, "eidnara", "eidnara.jsonc"), {});
        writeFileSync(file, written);
        writeConfig(join(directory, "opencode.json"), {
            plugin,
            compaction: { auto, prune: false },
        });
        const sent = spyOn(conflictWarning, "sendConflictWarning").mockImplementation(
            async () => {},
        );
        const cleaned = spyOn(conflictWarning, "cleanupConflictWarnings").mockImplementation(
            async () => {},
        );
        const levels = { ...logger.log };
        const logged = Object.assign(spyOn(logger, "log"), levels);
        try {
            const server = await freshPluginServer();
            const hooks = await server({ directory, client: fakeClient().client });
            const reasons = sent.mock.calls.flatMap(([, , warning]) => warning.reasons);
            expect(reasons).toEqual((told ?? []).map((reason) => expect.stringContaining(reason)));
            // Both say that Eidnara runs as it should.
            const allIsWell = told?.length === 0 ? 1 : 0;
            expect(cleaned).toHaveBeenCalledTimes(allIsWell);
            const lines = logged.mock.calls.map(([line]) => String(line));
            expect(lines.filter((line) => line.includes("no conflicts detected"))).toHaveLength(
                allIsWell,
            );
            await disposeInstance(hooks, directory);
        } finally {
            for (const spy of [sent, cleaned, logged]) spy.mockRestore();
        }
    });

    test("any other config load error still rejects the factory", async () => {
        const loadSpy = spyOn(config, "loadSessionConfigDetailed").mockImplementation(() => {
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
