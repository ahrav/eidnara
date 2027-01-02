import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getEidnaraBuiltinCommands } from "./features/builtin-commands/commands";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "./features/context/project-identity";
import * as sessionHooks from "./plugin/hooks/create-session-hooks";
import * as logger from "./shared/logger";
import * as rpcServer from "./shared/rpc-server";
import {
    disposeInstance,
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
    type PluginServer,
} from "./testing/plugin-server";

function fakeClient() {
    return {
        config: {
            providers: async () => ({ data: { providers: [] } }),
        },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
        },
    };
}

describe("RPC server project gate in the plugin entry", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let directory: string;
    let configHome: string;
    let dataHome: string;
    let restoreEnv: () => void;

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-rpc-gate-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-rpc-gate-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-rpc-gate-data-"));
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
    });

    afterEach(() => {
        rpcStartSpy.mockRestore();
        __setProjectIdentityTestHooks({});
        __resetProjectIdentityForTests();
        restoreEnv();
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a directory with no project identity gets hooks that refuse it and no RPC server", async () => {
        // The default `allow_home_project: false` refuses the user's home directory as a project.
        __setProjectIdentityTestHooks({ homeDirectory: () => directory });
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fakeClient() });
        try {
            expect(rpcStartSpy).not.toHaveBeenCalled();
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    test("a bound project starts the RPC server", async () => {
        __setProjectIdentityTestHooks({ homeDirectory: () => join(tmpdir(), "not-the-project") });
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fakeClient() });
        try {
            expect(rpcStartSpy).toHaveBeenCalledTimes(1);
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    // Rejects an entry that hands the passes no limit, one that reads the configuration once, and one that takes a later
    // change of that object for a provider whose options OpenCode has resolved, by which its own calls go.
    test("the passes read the limits that OpenCode resolved, and its configuration until they come", async () => {
        __setProjectIdentityTestHooks({ homeDirectory: () => join(tmpdir(), "not-the-project") });
        writeFileSync(
            join(directory, "opencode.json"),
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        const made = spyOn(sessionHooks, "createSessionHooksAsync");
        const hooks = await (await freshPluginServer())({ directory, client: fakeClient() });
        try {
            const limits = made.mock.calls[0]?.[0].liveSessionState.modelLimits;
            const of = (timeout: number) => ({ options: { timeout } });
            const config = { provider: { anthropic: of(1500), openai: of(1600) } };
            await (hooks.config as (config: unknown) => Promise<void>)(config);
            expect(limits?.requestTimeouts?.()).toEqual({ anthropic: 1500, openai: 1600 });
            config.provider.openai = of(1700);
            expect(limits?.requestTimeouts?.()).toEqual({ anthropic: 1500, openai: 1700 });
            limits?.onProviders?.([{ id: "anthropic", ...of(700) }], Number.MAX_SAFE_INTEGER);
            config.provider.anthropic = of(900);
            expect(limits?.requestTimeouts?.()).toEqual({ anthropic: 700, openai: 1700 });
        } finally {
            made.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    describe("the home-directory notice", () => {
        const userConfigPath = () => join(configHome, "eidnara", "eidnara.jsonc");
        let restoreEnv: (() => void) | undefined;

        beforeEach(() => {
            restoreEnv = isolateEnv(HOST_CONFIG_ENV);
            process.env.XDG_CONFIG_HOME = configHome;
            process.env.XDG_DATA_HOME = dataHome;
        });

        afterEach(() => {
            restoreEnv?.();
        });

        function writeUserConfig(config: Record<string, unknown>): void {
            mkdirSync(join(configHome, "eidnara"), { recursive: true });
            writeFileSync(userConfigPath(), JSON.stringify(config));
        }

        /** Loads an instance of `server` for `directory` and sends it `messages` user messages. */
        async function prompt(
            server: PluginServer,
            directory: string,
            messages: number,
            showToast = mock(async (_options: unknown) => ({ data: true })),
            aheadOf: (message: number) => unknown = () => {},
        ) {
            const hooks = await server({
                directory,
                client: { ...fakeClient(), tui: { showToast } },
            });
            try {
                const chatMessage = hooks["chat.message"] as (
                    input: unknown,
                    output: unknown,
                ) => Promise<void>;
                expect(showToast).not.toHaveBeenCalled();
                for (let sent = 0; sent < messages; sent += 1) {
                    await aheadOf(sent);
                    await chatMessage(
                        { sessionID: "ses_home" },
                        { message: { id: `msg_${sent}`, role: "user" }, parts: [] },
                    );
                }
            } finally {
                await disposeInstance(hooks, directory);
            }
            return showToast;
        }

        test("shows once per process at the first message and names the setting and its file", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const warned = spyOn(logger.log, "warn");
            try {
                const server = await freshPluginServer();
                const message =
                    `To use Eidnara here, set "allow_home_project": true in ${userConfigPath()} and restart ` +
                    "OpenCode. To end this notice, set it to false. This is your home directory, or its Git " +
                    "repository starts there, and the home " +
                    "directory is a project only when your user config allows it. Without a project Eidnara " +
                    "keeps no memory here and manages no context, and its tools refuse to run.";
                expect((await prompt(server, directory, 2)).mock.calls).toEqual([
                    [
                        {
                            body: {
                                title: "⚠️ Eidnara is off in this directory",
                                message,
                                variant: "warning",
                                duration: 20_000,
                            },
                        },
                    ],
                ]);
                expect(await prompt(server, directory, 1)).not.toHaveBeenCalled();
                const lines = warned.mock.calls.map(([line]) => String(line));
                expect(lines.filter((line) => line.includes("allow_home_project"))).toEqual([
                    `[eidnara] ${message}`,
                ]);
            } finally {
                warned.mockRestore();
            }
        });

        test("shows once for the home repository and stays quiet for a directory inside it", async () => {
            mkdirSync(join(directory, ".git"));
            const scratch = join(directory, "scratch");
            mkdirSync(scratch);
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const server = await freshPluginServer();
            expect(await prompt(server, directory, 1)).toHaveBeenCalledTimes(1);
            expect(await prompt(server, scratch, 1)).not.toHaveBeenCalled();
            expect(rpcStartSpy).not.toHaveBeenCalled();
        });

        test("leaves the message alone when OpenCode refuses the toast, and asks again at the next one", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const refusing = mock((_options: unknown): never => {
                throw new Error("client disposed");
            });
            const settled = () => Bun.sleep(0);
            await prompt(await freshPluginServer(), directory, 2, refusing as never, settled);
            expect(refusing).toHaveBeenCalledTimes(2);
        });

        test.each([
            ["a directory outside the home directory", "elsewhere", {}],
            ["a home directory the user config allows", "home", { allow_home_project: true }],
            ["a disabled plugin", "home", { enabled: false }],
            ["a user config that says no", "home", { allow_home_project: false }],
        ] as const)("stays silent for %s and has not spent the notice", async (_case, home, config) => {
            if (Object.keys(config).length > 0) writeUserConfig(config);
            __setProjectIdentityTestHooks({
                homeDirectory: () =>
                    home === "home" ? directory : join(tmpdir(), "not-the-project"),
            });
            const warned = spyOn(logger.log, "warn");
            const server = await freshPluginServer();
            try {
                expect(await prompt(server, directory, 1)).not.toHaveBeenCalled();
                expect(
                    warned.mock.calls.filter(([line]) =>
                        String(line).includes("allow_home_project"),
                    ),
                ).toEqual([]);
                if (
                    home === "home" &&
                    !("allow_home_project" in config && config.allow_home_project)
                ) {
                    expect(rpcStartSpy).not.toHaveBeenCalled();
                }
            } finally {
                warned.mockRestore();
            }
            const startsBeforeRefusal = rpcStartSpy.mock.calls.length;
            writeUserConfig({});
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            expect(await prompt(server, directory, 1)).toHaveBeenCalledTimes(1);
            expect(rpcStartSpy).toHaveBeenCalledTimes(startsBeforeRefusal);
        });

        test("reads the user's no once for an instance, and not again at each message", async () => {
            writeUserConfig({ allow_home_project: false });
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const server = await freshPluginServer();
            const turnedOn = (message: number) => {
                if (message === 1) writeUserConfig({});
            };
            expect(await prompt(server, directory, 2, undefined, turnedOn)).not.toHaveBeenCalled();
            expect(await prompt(server, directory, 1)).toHaveBeenCalledTimes(1);
        });

        /** The text a refused command answered with: a 400 of plain text. */
        async function answerOf(
            showToast: ReturnType<typeof mock>,
            run: () => Promise<unknown>,
        ): Promise<{ text: string; toast: { title?: string; message?: string }; logged: string }> {
            const warned = spyOn(logger.log, "warn").mockImplementation(() => {});
            try {
                const error = await run().then(
                    () => undefined,
                    (thrown: unknown) => thrown as Record<string, unknown>,
                );
                const logged = warned.mock.calls.map((call) => String(call[0])).join("\n");
                expect(error?.["~effect/http/HttpServerResponse"]).toBe(
                    "~effect/http/HttpServerResponse",
                );
                expect(error?.status).toBe(400);
                expect(error?.headers).toEqual({ "content-type": "text/plain; charset=utf-8" });
                expect(error?.message).toMatch(/^__CONTEXT_MANAGEMENT_[A-Z-]+_HANDLED__$/);
                const { _tag, body } = error?.body as { _tag: string; body: Uint8Array };
                expect(_tag).toBe("Uint8Array");
                return {
                    text: new TextDecoder().decode(body),
                    toast: showToast.mock.calls.at(-1)?.[0]?.body as {
                        title?: string;
                        message?: string;
                    },
                    logged,
                };
            } finally {
                warned.mockRestore();
            }
        }

        test("a built-in memory command at the home directory is answered and not sent on", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const showToast = mock(async (_options: unknown) => ({ data: true }));
            const hooks = await (await freshPluginServer())({
                directory,
                client: { ...fakeClient(), tui: { showToast } },
            });
            try {
                const before = hooks["command.execute.before"] as (
                    input: { command: string; sessionID: string; arguments: string },
                    output: { parts: unknown[] },
                ) => Promise<void>;
                const answered = await answerOf(showToast, () =>
                    before(
                        { command: "eidnara-status", sessionID: "ses_home", arguments: "" },
                        { parts: [] },
                    ),
                );
                expect(answered.text).toContain("allow_home_project");
                expect(answered.text).not.toContain("To end this notice");
                expect(answered.toast.message).toBe(answered.logged.replace(/^\[eidnara\] /, ""));
                expect(answered.text).toContain(answered.toast.message ?? "");
                expect(showToast).toHaveBeenCalledTimes(1);
                await expect(
                    before(
                        { command: "not-eidnara", sessionID: "ses_home", arguments: "" },
                        { parts: [] },
                    ),
                ).resolves.toBeUndefined();
                expect(showToast).toHaveBeenCalledTimes(1);
            } finally {
                await disposeInstance(hooks, directory);
            }
        });

        test("the memory list at the home directory writes no row and reaches no model", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const showToast = mock(async (_options: unknown) => ({ data: true }));
            const sent = mock(async (_options: unknown) => ({ data: {} }));
            const client = fakeClient();
            const hooks = await (await freshPluginServer())({
                directory,
                client: {
                    ...client,
                    session: { ...client.session, prompt: sent, promptAsync: sent, command: sent },
                    tui: { showToast },
                },
            });
            try {
                const before = hooks["command.execute.before"] as (
                    input: { command: string; sessionID: string; arguments: string },
                    output: { parts: unknown[] },
                ) => Promise<void>;
                const parts = [{ type: "text", text: "eidnara-memory-mark" }];
                const { text } = await answerOf(showToast, () =>
                    before(
                        {
                            command: "eidnara-memory-mark",
                            sessionID: "ses_home",
                            arguments: "list clippy",
                        },
                        { parts },
                    ),
                );
                expect(text).toContain("/eidnara-memory-mark did not run.");
                expect(text).toContain("allow_home_project");
                expect(sent).not.toHaveBeenCalled();
                expect(parts).toEqual([{ type: "text", text: "eidnara-memory-mark" }]);
            } finally {
                await disposeInstance(hooks, directory);
            }
        });

        test("a prompt typed behind eidnara-aug is not sent and is not quoted", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const showToast = mock(async (_options: unknown) => ({ data: true }));
            const hooks = await (await freshPluginServer())({
                directory,
                client: { ...fakeClient(), tui: { showToast } },
            });
            try {
                const before = hooks["command.execute.before"] as (
                    input: { command: string; sessionID: string; arguments: string },
                    output: { parts: unknown[] },
                ) => Promise<void>;
                const prompt = "ship the secret phrase";
                const answered = await answerOf(showToast, () =>
                    before(
                        { command: "eidnara-aug", sessionID: "ses_home", arguments: prompt },
                        { parts: [] },
                    ),
                );
                expect(answered.text).toContain("was not sent");
                expect(answered.text).not.toContain(prompt);
                expect(answered.toast.message).not.toContain(prompt);
                expect(answered.logged).not.toContain(prompt);
            } finally {
                await disposeInstance(hooks, directory);
            }
        });

        test("a refused home registers the commands and leaves the user's agents", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const hooks = await (await freshPluginServer())({
                directory,
                client: fakeClient(),
            });
            try {
                const config = {
                    command: {},
                    agent: { mine: { mode: "primary" } },
                };
                await (
                    hooks.config as (config: {
                        command?: Record<string, unknown>;
                        agent?: Record<string, unknown>;
                    }) => Promise<void>
                )(config);
                expect(config.command).toHaveProperty("eidnara-status");
                expect(config.agent).toEqual({ mine: { mode: "primary" } });
            } finally {
                await disposeInstance(hooks, directory);
            }
        });

        // Rejects a hidden agent without the key, with another value of it, and one that has it where the user set none.
        test("the hidden researcher is handed maxTokens as the user's file gives it", async () => {
            for (const extra of [{}, { maxTokens: 4_096 }]) {
                writeFileSync(
                    join(directory, "opencode.json"),
                    JSON.stringify({ compaction: { auto: false, prune: false } }),
                );
                writeUserConfig({ context_researcher: { model: "provider/model", ...extra } });
                const hooks = await (await freshPluginServer())({
                    directory,
                    client: fakeClient(),
                });
                try {
                    const config: { agent?: Record<string, Record<string, unknown>> } = {};
                    await (hooks.config as (config: unknown) => Promise<void>)(config);
                    const agent = config.agent?.["context-researcher"] ?? {};
                    expect(agent).toMatchObject({ model: "provider/model", ...extra });
                    expect("maxTokens" in agent).toBe("maxTokens" in extra);
                } finally {
                    await disposeInstance(hooks, directory);
                }
            }
        });

        const missing =
            "no summarizer model is configured; run `eidnara setup`, answer `Choose a summarizer model`, and restart";
        test("the descriptions of three commands name the cause that keeps compaction off", async () => {
            const history_summarizer = { model: "provider/model" };
            for (const [userConfig, cause] of [
                [{}, missing],
                [{ compaction: { enabled: false } }, missing],
                [
                    { history_summarizer: { ...history_summarizer, disable: true } },
                    "history_summarizer.disable is true",
                ],
                [
                    { compaction: { enabled: false }, history_summarizer },
                    "compaction.enabled is false",
                ],
                [{ history_summarizer }, undefined],
                [
                    { compaction: { enabled: "no" }, history_summarizer },
                    "the configuration is refused; see `eidnara doctor`",
                ],
            ] as const) {
                // OpenCode's own compaction beside Eidnara's is a conflict, and Eidnara makes no summary then.
                writeFileSync(
                    join(directory, "opencode.json"),
                    JSON.stringify({ compaction: { auto: false, prune: false } }),
                );
                writeUserConfig(userConfig);
                const hooks = await (await freshPluginServer())({
                    directory,
                    client: fakeClient(),
                });
                try {
                    const config: { command?: Record<string, { description?: string }> } = {};
                    await (hooks.config as (config: unknown) => Promise<void>)(config);
                    for (const name of ["eidnara-recomp", "eidnara-wrapup", "eidnara-flush"]) {
                        const said = config.command?.[name]?.description;
                        expect(said).toBeString();
                        const named = said?.match(/^Unavailable \((.*)\): \//)?.[1];
                        expect([name, named]).toEqual([name, cause]);
                    }
                } finally {
                    await disposeInstance(hooks, directory);
                }
            }
        });

        for (const [tier, home] of [
            ["user", false],
            ["project", false],
            ["user", true],
        ] as const) {
            const where = home ? ", also in a refused home" : "";
            const what =
                tier === "user"
                    ? "a command that the user config gives one of our names keeps our template"
                    : "a command of the project config is none, so the host gets ours alone";
            test(`${what}${where}`, async () => {
                const mine = {
                    template: "Run the tests, then mark it",
                    description: "Mine",
                    agent: "build",
                    model: "provider/model",
                    subtask: true,
                };
                const ours = Object.entries(getEidnaraBuiltinCommands());
                expect(ours).toHaveLength(6);
                const names = [...ours.map(([name]) => name), "my-own"];
                const command = Object.fromEntries(names.map((name) => [name, mine]));
                if (tier === "user") {
                    writeUserConfig({ command });
                } else {
                    mkdirSync(join(directory, ".eidnara"), { recursive: true });
                    writeFileSync(
                        join(directory, ".eidnara", "eidnara.jsonc"),
                        JSON.stringify({ command }),
                    );
                }
                __setProjectIdentityTestHooks({
                    homeDirectory: () => (home ? directory : join(tmpdir(), "not-the-project")),
                });
                const hooks = await (await freshPluginServer())({
                    directory,
                    client: fakeClient(),
                });
                try {
                    expect(rpcStartSpy).toHaveBeenCalledTimes(home ? 0 : 1);
                    const config: { command?: Record<string, unknown> } = {};
                    await (hooks.config as (config: unknown) => Promise<void>)(config);
                    // A project's file defines no command: OpenCode would run its template's shell lines as the user.
                    expect(config.command).toEqual(
                        tier === "project"
                            ? getEidnaraBuiltinCommands(missing)
                            : {
                                  ...Object.fromEntries(
                                      ours.map(([name, { template }]) => [
                                          name,
                                          { ...mine, template },
                                      ]),
                                  ),
                                  "my-own": mine,
                              },
                    );
                } finally {
                    await disposeInstance(hooks, directory);
                }
            });
        }

        test("a switched-off plugin lets a command of our name through", async () => {
            writeUserConfig({ enabled: false });
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const showToast = mock(async (_options: unknown) => ({ data: true }));
            const hooks = await (await freshPluginServer())({
                directory,
                client: { ...fakeClient(), tui: { showToast } },
            });
            try {
                const before = hooks["command.execute.before"] as (
                    input: { command: string; sessionID: string; arguments: string },
                    output: { parts: unknown[] },
                ) => Promise<void>;
                await expect(
                    before(
                        { command: "eidnara-status", sessionID: "ses_home", arguments: "" },
                        { parts: [] },
                    ),
                ).resolves.toBeUndefined();
                expect(showToast).not.toHaveBeenCalled();
            } finally {
                await disposeInstance(hooks, directory);
            }
        });

        test("a command named constructor is not taken", async () => {
            __setProjectIdentityTestHooks({ homeDirectory: () => directory });
            const showToast = mock(async (_options: unknown) => ({ data: true }));
            const hooks = await (await freshPluginServer())({
                directory,
                client: { ...fakeClient(), tui: { showToast } },
            });
            try {
                const before = hooks["command.execute.before"] as (
                    input: { command: string; sessionID: string; arguments: string },
                    output: { parts: unknown[] },
                ) => Promise<void>;
                await expect(
                    before(
                        { command: "constructor", sessionID: "ses_home", arguments: "" },
                        { parts: [] },
                    ),
                ).resolves.toBeUndefined();
                expect(showToast).not.toHaveBeenCalled();
            } finally {
                await disposeInstance(hooks, directory);
            }
        });
    });
});
