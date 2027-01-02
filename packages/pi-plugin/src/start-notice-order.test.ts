import { afterEach, describe, expect, it, jest, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
    __setProjectIdentityTestHooks,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import {
    CONNECTION_FILE_ABSENT_NOTICE,
    NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE,
    STORAGE_UNAVAILABLE_NOTICE,
} from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import {
    movedAddresses,
    startedWith,
    statedAddresses,
} from "@eidnara/opencode/shared/provider-address";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import { OWN_PLATFORM } from "@eidnara/opencode/testing/own-platform";
import { eventually } from "./__tests__/test-utils";
import type { default as IndexExtension, __test as IndexTest } from "./index";
import { resetPiKernelClientsForTest } from "./kernel-client-pi";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const tempRoots: string[] = [];
const NOTHING_REGISTERED = {
    getRegisteredProviderConfig: () => undefined,
    getRegisteredNativeProvider: () => undefined,
};
const originalEnv = {
    AWS_ENDPOINT_URL: process.env.AWS_ENDPOINT_URL,
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};

type Handler = (event: unknown, ctx: unknown) => unknown;

function orderedPi() {
    const handlers = new Map<string, Handler[]>();
    const pi = {
        on: (event: string, handler: Handler) => {
            handlers.set(event, [...(handlers.get(event) ?? []), handler]);
        },
        registerTool: () => undefined,
        registerFlag: () => undefined,
        registerCommand: () => undefined,
        registerEntryRenderer: () => undefined,
        appendEntry: () => undefined,
        sendMessage: () => undefined,
        sendUserMessage: () => undefined,
    } as unknown as ExtensionAPI;
    return { pi, handlers };
}

function branchReader(branch: Array<{ id: string; [key: string]: unknown }>) {
    return {
        getBranch: () => {
            throw new Error("memory capture called getBranch");
        },
        getLeafId: () => branch.at(-1)?.id ?? null,
        getEntry: (id: string) => {
            const index = branch.findIndex((entry) => entry.id === id);
            if (index < 0) return undefined;
            return { ...branch[index], parentId: index > 0 ? branch[index - 1]?.id : null };
        },
    };
}

/** Each run announces every refusal reason once, so the test loads its own instance of the extension module. */
async function freshExtension(): Promise<{
    extension: typeof IndexExtension;
    __test: typeof IndexTest;
}> {
    const module = (await import("./index.ts?start-notice-order")) as {
        default: typeof IndexExtension;
        __test: typeof IndexTest;
    };
    return { extension: module.default, __test: module.__test };
}

let activeTest: typeof IndexTest | undefined;

afterEach(() => {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    __setProjectIdentityTestHooks({});
    activeTest?.clearPiEidnaraActive();
    resetPiKernelClientsForTest();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi start notice delivery order", () => {
    it("shows a refusal raised by this turn's memory capture once", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-start-notice-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        const { extension, __test } = await freshExtension();
        activeTest = __test;
        __test.clearPiEidnaraActive();
        const { pi, handlers } = orderedPi();
        await extension(pi);
        const agentEnds = handlers.get("agent_end") ?? [];
        expect(agentEnds.length).toBeGreaterThan(1);

        const notify = mock((_text: string, _level: string) => undefined);
        const ctx = {
            cwd: process.cwd(),
            model: { provider: "openai", id: "test" },
            sessionManager: {
                getSessionId: () => "start-notice-order",
                ...branchReader([
                    {
                        id: "source-1",
                        type: "message",
                        message: { role: "user", content: "Production uses port 4567." },
                    },
                ]),
            },
            hasUI: true,
            ui: { setStatus: mock(() => undefined), notify },
        };
        // The turn does not wait for the capture, whose end shows what the start refused.
        for (const handler of agentEnds) await handler({}, ctx);
        await eventually(() => notify.mock.calls.length > 0);
        await __test.settleMemoryCapture();

        expect(notify).toHaveBeenCalledTimes(1);
        // This checkout links the host package that the packages name, and has none for another platform's.
        const reason = OWN_PLATFORM.named_by_packages
            ? "unsupported_install_layout"
            : "native_payload_missing";
        expect(notify.mock.calls[0]?.[0]).toContain(reason);
        expect(notify.mock.calls[0]?.[1]).toBe("warning");
    });

    it("knows from the first event on where Pi sends the calls of each provider, and that no address is known before", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-addresses-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        const file = join(root, "config", "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, '{ "history_summarizer": { "model": "openai/m" } }');
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        const { extension, __test } = await freshExtension();
        activeTest = __test;
        __test.clearPiEidnaraActive();
        const { pi, handlers } = orderedPi();
        let status: ((args: string, ctx: unknown) => Promise<void>) | undefined;
        const shown: string[] = [];
        Object.assign(pi, {
            registerCommand: (name: string, { handler }: { handler: typeof status }) => {
                if (name === "eidnara-status") status = handler;
            },
            appendEntry: (_type: string, data: unknown) => shown.push(JSON.stringify(data)),
            sendMessage: (message: unknown) => shown.push(JSON.stringify(message)),
        });
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        await extension(pi);
        // The process's own transport goes by its Pi, wherever the session is.
        const [, answered, own] = clientSpy.mock.calls.at(-1) ?? [];
        clientSpy.mockRestore();
        const project = resolveProjectRootDirectory(process.cwd());
        expect(movedAddresses(project)).toBeUndefined();
        expect(own?.current()).toBeUndefined();
        // A variable of the start can name an address for Bedrock, which the transport compares with the daemon's.
        expect(own?.environment).toBeDefined();
        expect(startedWith(project)).toBe(own?.environment);

        const gateway = "https://gateway.example";
        const models = [{ provider: "openai", id: "m", baseUrl: "https://api.openai.com/v1" }];
        const ctx = {
            cwd: process.cwd(),
            modelRegistry: { getAll: () => models, ...NOTHING_REGISTERED },
        };
        const seen: unknown[] = [];
        for (const handler of handlers.get("session_start") ?? []) {
            await Promise.resolve(handler({}, ctx)).catch(() => undefined);
            seen.push(movedAddresses(project));
        }
        // Whichever handler opens the first route finds the addresses there.
        expect(seen[0]).toEqual({});
        const stated = () => statedAddresses(project, own, own?.current());
        expect(stated()).toEqual({ openai: "not_moved" });
        const { argv } = process;
        try {
            process.argv = [...argv, "--no-extensions"];
            expect(stated()).toEqual({});
        } finally {
            process.argv = argv;
        }
        // Pi's list can grow by a model that the user has not named for the daemon.
        models.push({ provider: "openai", id: "grown", baseUrl: "https://new.example" });
        expect(movedAddresses(project)).toEqual({});
        models.push({ provider: "anthropic", id: "m", baseUrl: gateway });
        expect(movedAddresses(project)).toEqual({ anthropic: gateway });
        expect(own?.current()).toEqual({ anthropic: gateway });

        // The status goes by what the daemon answered to the latest route.
        let history_summarizer: object = {
            model_failures: [{ model: "anthropic/m", cause: "harness_unavailable" }],
        };
        const callSpy = spyOn(
            moduleTransport.HostModuleTransport.prototype,
            "call",
        ).mockImplementation(async () => ({
            history_summarizer,
            capture: "off",
            summary: "fold authority eidnara; user config none; session ses: idle",
        }));
        const still = "A long session is still summarized by the summarizer model";
        const statusText = async () => {
            shown.length = 0;
            const sessionManager = { getSessionId: () => "ses-pi-moved", ...branchReader([]) };
            await status?.("", { ...ctx, hasUI: false, sessionManager });
            return shown.join();
        };
        try {
            const differs = { credentialDifferences: { anthropic: "differs" } } as const;
            answered?.(differs, Uint8Array.of(1), { anthropic: gateway });
            expect(await statusText()).toContain("sends the calls to anthropic to gateway.example");
            expect(await statusText()).toContain(still);
            // Without the addresses the daemon calls no model for the session.
            answered?.({ credentialDifferences: {} }, Uint8Array.of(1), undefined);
            const unaddressed = await statusText();
            expect(unaddressed).toContain("it gets no summaries");
            expect(unaddressed).not.toContain(still);
            // Also what no try has shown yet.
            history_summarizer = {};
            const keyless = "Eidnara's daemon has no OPENAI_API_KEY, this session shows none";
            expect(await statusText()).not.toContain(keyless);
            const answer = { credentialDifferences: {}, keyless: ["openai"] } as const;
            answered?.(answer, Uint8Array.of(1), {});
            expect(await statusText()).toContain(keyless);
            // A missing key for the first model ends the chain, so no summary can come.
            expect(await statusText()).not.toContain(still);
            // The latest route counts, so a word on an earlier one does not stay.
            answered?.(differs, Uint8Array.of(1), { anthropic: gateway });
            const asked = await statusText();
            expect(asked).toContain(still);
            expect(asked).not.toContain(keyless);
            answered?.(answer, Uint8Array.of(1), {});
            // Another list, by which the daemon goes at once, and no route opens for it.
            writeFileSync(file, '{ "history_summarizer": { "model": "anthropic/m" } }');
            expect(await statusText()).not.toContain(keyless);
        } finally {
            callSpy.mockRestore();
        }
        for (const handler of handlers.get("session_shutdown") ?? [])
            await Promise.resolve(handler({ reason: "quit" }, ctx)).catch(() => undefined);
        expect(movedAddresses(project)).toEqual({});
    });

    it("knows in a subagent's own process as well where Pi sends the calls", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-subagent-addresses-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        const project = resolveProjectRootDirectory(process.cwd());
        const { pi, handlers } = orderedPi();
        const { default: subagentExtension } = await import("./subagent-entry");
        subagentExtension(pi);
        const models = [
            { provider: "anthropic", id: "m", baseUrl: "https://gateway.example" },
            { provider: "openai", id: "m", baseUrl: "https://api.openai.com/v1" },
        ];
        const ctx = {
            cwd: process.cwd(),
            modelRegistry: { getAll: () => models, ...NOTHING_REGISTERED },
        };
        const { argv, exitCode } = process;
        try {
            for (const [flags, stated] of [
                [[], { openai: "not_moved" }],
                [["--no-extensions"], {}],
            ] as const) {
                process.argv = [...argv, ...flags];
                for (const handler of handlers.get("session_start") ?? [])
                    await Promise.resolve(handler({}, ctx)).catch(() => undefined);
                const moved = movedAddresses(project);
                expect(moved).toEqual({ anthropic: "https://gateway.example" });
                expect(statedAddresses(project, undefined, moved)).toEqual(stated);
            }
            expect(startedWith(project)).toBeDefined();
        } finally {
            process.argv = argv;
            process.exitCode = exitCode ?? 0;
        }
    });

    it("shows once that the daemon was started with another key, and that it has no Pi", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-credential-notice-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        mkdirSync(join(root, "config", "eidnara"), { recursive: true });
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-test" } }),
        );
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const leftOutSpy = spyOn(moduleTransport, "runnerLeftOut");
        try {
            const module = (await import("./index.ts?credential-notice")) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
                showPendingStartNotices: (ctx: { hasUI: boolean; ui: unknown }) => void;
            };
            activeTest = module.__test;
            module.__test.clearPiEidnaraActive();
            await module.default(orderedPi().pi);
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            if (answered === undefined) throw new Error("the extension listens to no route answer");
            const notify = mock((_text: string, _level: string) => undefined);
            const daemon = Uint8Array.of(1);
            answered({ credentialDifferences: {} }, daemon);
            answered(
                { credentialDifferences: { anthropic: "differs", openai: "differs" } },
                daemon,
            );
            answered({ credentialDifferences: { anthropic: "differs" } }, daemon);
            module.showPendingStartNotices({ hasUI: true, ui: { notify } });
            expect(notify.mock.calls).toEqual([
                [expect.stringContaining("than the ANTHROPIC_API_KEY of this session"), "warning"],
            ]);

            answered({ harnessUnavailable: "descriptor_absent" }, daemon);
            answered({ harnessUnavailable: "descriptor_absent" }, daemon);
            module.showPendingStartNotices({ hasUI: true, ui: { notify } });
            expect(notify.mock.calls.slice(1)).toEqual([
                [expect.stringContaining("Eidnara's daemon runs Pi "), "warning"],
            ]);

            leftOutSpy.mockReturnValue("harness_copy_unwritable");
            answered({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(2));
            module.showPendingStartNotices({ hasUI: true, ui: { notify } });
            expect(notify.mock.calls.slice(2)).toEqual([
                [expect.stringContaining("This session could not write one"), "warning"],
            ]);
        } finally {
            leftOutSpy.mockRestore();
            clientSpy.mockRestore();
        }
    });

    it.each([
        "ui",
        "headless",
        "stale",
    ] as const)("handles a route answer after session_start and before the opening drain settles: %s", async (surface) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-late-notice-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        mkdirSync(join(root, "config", "eidnara"), { recursive: true });
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-test" } }),
        );
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const claimed = Promise.withResolvers<void>();
        const letAnswer = Promise.withResolvers<void>();
        const answeredRoute = Promise.withResolvers<void>();
        const finish = Promise.withResolvers<void>();
        const call = spyOn(
            moduleTransport.HostModuleTransport.prototype,
            "call",
        ).mockImplementation(async ({ method }) => {
            if (method !== "memory.capture.next") return { state: "accepted" };
            const send = clientSpy.mock.calls.at(-1)?.[1];
            if (!send) throw new Error("no route listener");
            claimed.resolve();
            await letAnswer.promise;
            try {
                send({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(1));
                answeredRoute.resolve();
            } catch (error) {
                answeredRoute.reject(error);
                throw error;
            }
            await finish.promise;
            return { state: surface === "ui" ? "store_failed" : "pending" };
        });
        const { pi, handlers } = orderedPi();
        const notify = mock((_text: string, _level: string) => undefined);
        const base = {
            cwd: root,
            mode: "tui",
            model: { provider: "anthropic", id: "claude-test" },
            sessionManager: { getSessionId: () => "opening", ...branchReader([]) },
            ui: { notify, setStatus: () => undefined, setWidget: () => undefined },
        };
        let stale = false;
        try {
            const module = (await import(`./index.ts?late-notice-${surface}`)) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
            };
            activeTest = module.__test;
            activeTest.clearPiEidnaraActive();
            await module.default(pi);
            jest.useFakeTimers();
            const starts = handlers.get("session_start") ?? [];
            expect(starts.length).toBeGreaterThan(0);
            for (const handler of starts)
                await handler(
                    { reason: "startup" },
                    {
                        ...base,
                        get hasUI() {
                            if (stale) throw new Error("ended fixture context");
                            return surface !== "headless";
                        },
                    },
                );
            jest.advanceTimersByTime(250);
            await claimed.promise;
            expect(notify).not.toHaveBeenCalled();
            stale = surface === "stale";
            letAnswer.resolve();
            await answeredRoute.promise;
            expect(notify).toHaveBeenCalledTimes(surface === "ui" ? 1 : 0);
            finish.resolve();
            await activeTest.settleMemoryCapture();

            // A replacement with a usable UI takes the waiting notice, not one that already went out.
            for (const handler of starts)
                await handler({ reason: "resume" }, { ...base, hasUI: true });
            expect(notify.mock.calls).toEqual([
                [expect.stringContaining("Eidnara's daemon runs Pi "), "warning"],
            ]);
        } finally {
            letAnswer.resolve();
            finish.resolve();
            jest.useRealTimers();
            try {
                for (const shutdown of handlers.get("session_shutdown") ?? [])
                    await shutdown({ reason: "quit" }, { ...base, hasUI: true });
            } finally {
                call.mockRestore();
                clientSpy.mockRestore();
            }
        }
    });

    it("names the principal of the user config, and no project's, for the routes of a session and of a subagent", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-principal-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        const project = join(root, "project");
        for (const [dir, principal] of [
            [join(root, "config", "eidnara"), "Jos\u{e9} Jose\u{301} "],
            [join(project, ".eidnara"), "mallory"],
        ] as const) {
            mkdirSync(dir, { recursive: true });
            writeFileSync(join(dir, "eidnara.jsonc"), JSON.stringify({ principal }));
        }
        const cwd = spyOn(process, "cwd").mockReturnValue(project);
        const principalSpy = spyOn(moduleTransport, "configurePrincipal");
        try {
            delete process.env[EIDNARA_PI_SUBAGENT_ENV];
            const module = (await import("./index.ts?principal")) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
            };
            activeTest = module.__test;
            activeTest.clearPiEidnaraActive();
            await module.default(orderedPi().pi);
            const file = join(root, "config", "eidnara", "eidnara.jsonc");
            const named = [{ name: "Jos\u{e9} Jose\u{301} ", file, readAtMs: expect.any(Number) }];
            expect(principalSpy.mock.calls).toEqual([named]);

            const { default: subagent } = await import("./subagent-entry");
            const { pi, handlers } = orderedPi();
            subagent(pi);
            for (const start of handlers.get("session_start") ?? []) await start({}, {});
            expect(principalSpy.mock.calls).toEqual([named, named]);

            // With the name taken out of the file, the next load of the extension, as at a reload, names nobody.
            writeFileSync(file, "{}");
            activeTest.clearPiEidnaraActive();
            await module.default(orderedPi().pi);
            expect(principalSpy.mock.calls).toEqual([named, named, [undefined]]);
        } finally {
            principalSpy.mockRestore();
            cwd.mockRestore();
            moduleTransport.configurePrincipal(undefined);
        }
    });

    it("shows a root refused before demand once without preparing a start", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-root-refusal-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        const prepare = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockImplementation(
            () => {
                throw new Error("a refused root must not prepare a start");
            },
        );
        const dial = spyOn(HostClient, "connect").mockRejectedValue(new Error("dial observed"));
        const configureSpy = spyOn(moduleTransport, "configureManagedDemandStart");
        const { pi, handlers } = orderedPi();
        const notify = mock((_text: string, _level: string) => undefined);
        const ctx = {
            cwd: root,
            hasUI: true,
            mode: "tui",
            // The registry of another Pi, which has no list of all models. The refusal stands all the same.
            modelRegistry: { find: () => undefined },
            sessionManager: { getSessionId: () => "pi-root-refusal", ...branchReader([]) },
            ui: { notify, setStatus: () => undefined, setWidget: () => undefined },
        };
        try {
            const module = (await import("./index.ts?root-refusal-notice")) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
            };
            activeTest = module.__test;
            module.__test.clearPiEidnaraActive();
            await module.default(pi);
            for (const start of handlers.get("session_start") ?? [])
                await start({ reason: "startup" }, ctx);
            expect(notify).not.toHaveBeenCalled();
            const demandStart = configureSpy.mock.calls.at(-1)?.[0];
            if (demandStart === undefined)
                throw new Error("the extension configured no demand start");
            process.env.XDG_DATA_HOME = `${root}/..`;
            const transport = new moduleTransport.HostModuleTransport({ demandStart });
            process.env.XDG_DATA_HOME = join(root, "data");
            for (let attempt = 0; attempt < 2; attempt++) {
                await expect(
                    transport.call({
                        sessionId: "pi-root-refusal",
                        projectRoot: root,
                        method: "kernel.read",
                        body: { method: "kernel.read" },
                    }),
                ).rejects.toMatchObject({ code: "data_dir_insecure" });
            }
            expect(notify).toHaveBeenCalledTimes(1);
            expect(notify.mock.calls[0]?.[0]).toContain("data_dir_insecure");
            expect(notify.mock.calls[0]?.[0]).toContain("Suggested fix: secure data directory.");
            expect(notify.mock.calls[0]?.[0]).toContain(
                `Eidnara refuses its data root '${root}/..': its name goes up with \`..\`.`,
            );
            expect(notify.mock.calls[0]?.[1]).toBe("warning");
            expect(prepare).not.toHaveBeenCalled();
            expect(dial).not.toHaveBeenCalled();

            for (let report = 0; report < 2; report++) demandStart.reportForeignDaemon?.();
            expect(notify.mock.calls.slice(1)).toEqual([
                [NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE, "warning"],
            ]);

            const connectionFile = join(realpathSync(root), "no-daemon.json");
            for (let call = 0; call < 2; call++) {
                const named = new moduleTransport.HostModuleTransport({
                    connectionFile,
                    demandStart,
                });
                dial.mockRestore();
                await expect(
                    named.call({
                        sessionId: "pi-root-refusal",
                        projectRoot: root,
                        method: "session.status",
                        body: { method: "session.status" },
                    }),
                ).rejects.toMatchObject({ code: "not_found" });
            }
            expect(notify.mock.calls.slice(2)).toEqual([
                [`${CONNECTION_FILE_ABSENT_NOTICE} The file: ${connectionFile}`, "warning"],
            ]);
        } finally {
            try {
                for (const shutdown of handlers.get("session_shutdown") ?? [])
                    await shutdown({ reason: "quit" }, ctx);
            } finally {
                configureSpy.mockRestore();
                dial.mockRestore();
                prepare.mockRestore();
            }
        }
    });

    it("tells a Pi once of an address for Bedrock, whichever side names it", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-one-address-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        process.env.AWS_ENDPOINT_URL = "https://gw.corp";
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        mkdirSync(join(root, "config", "eidnara"), { recursive: true });
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "amazon-bedrock/m" } }),
        );
        let endpoint: string | null = null;
        const network = { taken: [], left_out: {} };
        const healthy = { ok: true, reason: "healthy", remediation: null, checks: [], network };
        const policySpy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            demandStart: async () => ({
                result: { ...healthy, bedrock_endpoint: endpoint },
                storage: "ready",
            }),
        } as never);
        const configureSpy = spyOn(moduleTransport, "configureManagedDemandStart");
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const warned = spyOn(loggerModule.log, "warn");
        try {
            const module = (await import("./index.ts?one-address")) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
                showPendingStartNotices: (ctx: { hasUI: boolean; ui: unknown }) => void;
            };
            activeTest = module.__test;
            module.__test.clearPiEidnaraActive();
            await module.default(orderedPi().pi);
            const demandStart = configureSpy.mock.calls.at(-1)?.[0];
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            if (!demandStart || !answered) throw new Error("the extension listens to neither");
            const notify = mock((_text: string, _level: string) => undefined);
            const show = () => module.showPendingStartNotices({ hasUI: true, ui: { notify } });
            const demand = { origin: "managed-default" as const, capability: "context" as const };

            // The daemon has none. The start hears of the difference, and so does the answer to the route.
            await demandStart(demand);
            show();
            answered({ credentialDifferences: { "amazon-bedrock": "differs" } }, Uint8Array.of(1), {
                "amazon-bedrock": "https://gw.corp",
            });
            show();
            expect(notify.mock.calls).toEqual([
                [
                    expect.stringContaining("to gw.corp, and Eidnara's daemon does not use"),
                    "warning",
                ],
            ]);
            // The last way finds no room in the notice, and stands in a log that takes warnings alone.
            const last = "unless you turned that off in its own settings.";
            expect(notify.mock.calls[0]?.[0]).not.toContain(last);
            expect(warned.mock.calls.map(([line]) => String(line))).toContainEqual(
                expect.stringContaining(last),
            );

            // The daemon has one and this Pi none. Its route differs in nothing, so the start alone can tell.
            delete process.env.AWS_ENDPOINT_URL;
            endpoint = "https://gw.corp";
            await demandStart(demand);
            answered({ credentialDifferences: {} }, Uint8Array.of(2), {});
            show();
            expect(notify.mock.calls.slice(1)).toEqual([
                [expect.stringContaining("its text goes to the daemon's address"), "warning"],
            ]);
        } finally {
            policySpy.mockRestore();
            configureSpy.mockRestore();
            clientSpy.mockRestore();
            warned.mockRestore();
        }
    });

    // Rejects a notice that waits for the next turn, one that a reload loses or tells again, and a path in the log.
    it.each([
        false,
        true,
    ])("tells once of a new store whose start ends behind a reload, with the new session open: %p", async (isOpen) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-new-store-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        Reflect.deleteProperty(globalThis, Symbol.for("eidnara.pi.new-store-notice"));
        const started = { ok: true, reason: "started", remediation: null, checks: [] };
        const ends: (() => void)[] = [];
        const store = "/srv/data/eidnara/context";
        const policySpy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            demandStart: async (request: { onNewStore?: (directory: string) => void }) => {
                ends.push(() => request.onNewStore?.(store));
                return { result: started, storage: "ready" };
            },
        } as never);
        const configureSpy = spyOn(moduleTransport, "configureManagedDemandStart");
        const logs = everyLogCall(spyOn);
        const notify = mock((_text: string, _level: string) => undefined);
        const told = () => notify.mock.calls.filter(([text]) => text.includes("no store at"));
        const ctx = { hasUI: true, ui: { notify } };
        /** A session of a new module instance, whose demand starts the daemon. */
        const session = async (name: string) => {
            const module = (await import(`./index.ts?new-store-${name}-${isOpen}`)) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
            };
            activeTest = module.__test;
            module.__test.clearPiEidnaraActive();
            const { pi, handlers } = orderedPi();
            await module.default(pi);
            await configureSpy.mock.calls.at(-1)?.[0]?.({
                origin: "managed-default",
                capability: "context",
            });
            return (event: string) =>
                Promise.allSettled(
                    (handlers.get(event) ?? []).map(async (on) => on({ reason: "reload" }, ctx)),
                );
        };
        const one = [[expect.stringContaining(`no store at ${store} and begins a new`), "warning"]];
        try {
            const first = await session("first");
            await first("session_start");
            await first("session_shutdown");
            const second = await session("second");
            if (!isOpen) ends[0]?.();
            await second("session_start");
            if (isOpen) ends[0]?.();
            expect(told()).toEqual(one);
            ends[1]?.();
            expect(told()).toEqual(one);
            const line = "[eidnara] Eidnara found no store and begins a new, empty one.";
            expect(logs.warned).toContainEqual([line]);
            expect(logs.text()).not.toContain(store);
        } finally {
            logs.restore();
            configureSpy.mockRestore();
            policySpy.mockRestore();
        }
    });

    it("shows one storage notice per process and none for a healthy or refused start", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-storage-notice-"));
        tempRoots.push(root);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        const started = { ok: true, reason: "started", remediation: null, checks: [] };
        let outcome: unknown = { result: started, storage: "ready" };
        const policySpy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            demandStart: async () => outcome,
            obstacle: () => "What it knew of '/srv/data'.",
        } as never);
        const configureSpy = spyOn(moduleTransport, "configureManagedDemandStart");
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const warned = spyOn(loggerModule.log, "warn").mockImplementation(() => {});
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => {});
        Object.assign(loggerModule.log, { warn: warned });
        try {
            const module = (await import("./index.ts?storage-notice")) as {
                default: typeof IndexExtension;
                __test: typeof IndexTest;
                showPendingStartNotices: (ctx: { hasUI: boolean; ui: unknown }) => void;
            };
            activeTest = module.__test;
            module.__test.clearPiEidnaraActive();
            await module.default(orderedPi().pi);
            const demandStart = configureSpy.mock.calls.at(-1)?.[0];
            if (demandStart === undefined)
                throw new Error("the extension configured no demand start");
            const notify = mock((_text: string, _level: string) => undefined);
            const ctx = { hasUI: true, ui: { notify } };
            const demand = { origin: "managed-default" as const, capability: "context" as const };

            await demandStart(demand);
            outcome = {
                result: { ok: false, reason: "lifecycle_busy", remediation: "wait_and_retry" },
                storage: null,
            };
            await demandStart(demand);
            module.showPendingStartNotices(ctx);
            expect(notify).not.toHaveBeenCalled();

            outcome = { result: started, storage: "unavailable", storageReported: true };
            await demandStart(demand);
            await demandStart(demand);
            module.showPendingStartNotices(ctx);
            module.showPendingStartNotices(ctx);
            expect(notify.mock.calls).toEqual([[STORAGE_UNAVAILABLE_NOTICE, "warning"]]);

            // Three demands that wait for the same start each report its timeout, which counts as one attempt.
            const timedOut = { ok: false, state: "unavailable", reason: "startup_timeout" };
            outcome = {
                result: { ...timedOut, remediation: "wait_and_retry" },
                storage: null,
                attempt: {},
            };
            for (let waiting = 0; waiting < 3; waiting += 1) await demandStart(demand);
            const other = { ok: false, state: "running", reason: "incompatible_daemon" };
            outcome = { result: { ...other, remediation: "align_versions" }, storage: null };
            await demandStart(demand);
            module.showPendingStartNotices(ctx);
            expect(notify.mock.calls.slice(1)).toEqual([
                [
                    expect.stringContaining(
                        "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, and open the harness again. " +
                            "If this comes back and you use two harnesses, install the same release for both. Eidnara's log has the rest.",
                    ),
                    "warning",
                ],
            ]);
            // What the notice leaves out stands in a log that takes warnings alone.
            expect(warned.mock.calls.map(([line]) => String(line))).toContainEqual(
                expect.stringContaining(
                    "If you updated Eidnara alone, run `eidnara daemon restart`",
                ),
            );

            outcome = {
                result: { ok: false, reason: "data_dir_insecure", remediation: null },
                storage: null,
            };
            await demandStart(demand);
            // Pi can refuse to show a notice with an error that quotes it. The notice waits, and the log has no path.
            notify.mockImplementationOnce((text) => {
                throw new TypeError(`stale context: ${text}`);
            });
            module.showPendingStartNotices(ctx);
            module.showPendingStartNotices(ctx);
            expect(notify.mock.calls.slice(3)).toEqual([
                [expect.stringContaining("What it knew of '/srv/data'."), "warning"],
            ]);
            const calls = [...warned.mock.calls, ...logSpy.mock.calls];
            const lines = calls.map((args) => args.map(String).join(" "));
            expect(lines.filter((line) => line.includes("(data_dir_insecure)"))).toHaveLength(1);
            expect(
                lines.filter((line) => line.includes("notice not shown: TypeError")),
            ).toHaveLength(1);
            expect(lines.filter((line) => line.includes("/srv/data"))).toEqual([]);

            // A daemon serves again before the notice that there is none was shown.
            const full = { ok: false, state: "stopped", reason: "insufficient_storage" };
            outcome = { result: { ...full, remediation: "free_disk_space" }, storage: null };
            await demandStart(demand);
            expect(String(warned.mock.calls.at(-1)?.[0])).toContain("(insufficient_storage)");
            const shown = notify.mock.calls.length;
            clientSpy.mock.calls.at(-1)?.[1]?.({}, Uint8Array.of(1));
            module.showPendingStartNotices(ctx);
            expect(notify).toHaveBeenCalledTimes(shown);
        } finally {
            clientSpy.mockRestore();
            logSpy.mockRestore();
            warned.mockRestore();
            configureSpy.mockRestore();
            policySpy.mockRestore();
        }
    });
});
