import { afterEach, beforeEach, describe, expect, jest, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as moduleTransport from "./hooks/context/module-transport";
import {
    __ignoredNotificationTest,
    sendIgnoredMessage,
} from "./hooks/context/send-session-notification";
import {
    __resetNotificationStateForTests,
    type RpcNotification,
    registerNotificationSink,
} from "./shared/rpc-notifications";
import * as rpcServer from "./shared/rpc-server";

const SESSION_ID = "ses_titled_idle";
const SESSION_TITLE = "Investigating the flaky cache";
const PAST_A_3000_MS_TIMER = 10_000;

let importCounter = 0;

async function freshPluginServer() {
    const module = (await import(`./index.ts?startup-notices=${importCounter++}`)) as {
        default: { server: (ctx: unknown) => Promise<Record<string, unknown>> };
    };
    return module.default.server;
}

/** The ignored-message writer can target the fixture's idle, titled session with an assistant turn. */
function titledSessionClient() {
    const prompt = mock(async (_input: unknown) => ({}));
    const promptAsync = mock(async (_input: unknown) => ({}));
    const list = mock(async () => [{ id: SESSION_ID, title: SESSION_TITLE }]);
    const client = {
        config: {
            get: async () => ({ data: { compaction: { auto: false, prune: false } } }),
            providers: async () => ({ data: { providers: [] } }),
        },
        session: {
            list,
            get: async () => ({ id: SESSION_ID, title: SESSION_TITLE }),
            messages: async () => [
                {
                    info: {
                        role: "assistant",
                        agent: "builder",
                        model: { providerID: "anthropic", modelID: "claude-fable" },
                    },
                    parts: [],
                },
            ],
            prompt,
            promptAsync,
        },
    };
    return { client, prompt, promptAsync, list };
}

type Hooks = Record<string, unknown>;

async function chatMessage(hooks: Hooks, sessionID: string): Promise<void> {
    const hook = hooks["chat.message"] as (input: unknown, output: unknown) => Promise<void>;
    await hook({ sessionID }, {});
}

async function dispose(hooks: Hooks, directory: string): Promise<void> {
    const event = hooks.event as (input: { event: unknown }) => Promise<void>;
    await event({ event: { type: "server.instance.disposed", properties: { directory } } });
}

async function runPastA3000MsTimer(): Promise<void> {
    jest.advanceTimersByTime(PAST_A_3000_MS_TIMER);
    jest.useRealTimers();
    await Bun.sleep(50);
}

function toasts(sent: readonly RpcNotification[]) {
    return sent
        .filter((notification) => notification.type === "toast")
        .map((notification) => ({
            sessionId: notification.sessionId,
            ...(notification.payload as { title: string; variant: string; message: string }),
        }));
}

describe("automatic startup notices", () => {
    let directory: string;
    let configHome: string;
    let dataHome: string;
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let demandStartSpy: ReturnType<typeof spyOn>;
    let refuseStart: (reason: string, remediation: string | null) => void;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-data-"));
        for (const key of ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "EIDNARA_MODEL_EXECUTION_CHILD"]) {
            savedEnv[key] = process.env[key];
        }
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        delete process.env.EIDNARA_MODEL_EXECUTION_CHILD;
        mkdirSync(join(configHome, "eidnara"), { recursive: true });
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer_timeout_ms: 5 }),
        );
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        const createDemandStart = moduleTransport.createLazyManagedDemandStart;
        refuseStart = () => {
            throw new Error("the plugin module never built its demand start");
        };
        demandStartSpy = spyOn(moduleTransport, "createLazyManagedDemandStart").mockImplementation(
            (options) => {
                refuseStart = (reason, remediation) => options.onRefusal?.(reason, remediation);
                return createDemandStart(options);
            },
        );
        __ignoredNotificationTest.setMidTurnDetector(() => false);
        jest.useFakeTimers();
    });

    afterEach(() => {
        jest.useRealTimers();
        demandStartSpy.mockRestore();
        rpcStartSpy.mockRestore();
        __ignoredNotificationTest.reset();
        __resetNotificationStateForTests();
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("with no TUI sink, a config warning and a start refusal never prompt a titled idle session", async () => {
        const fake = titledSessionClient();
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fake.client });

        refuseStart("harness_unavailable", "restart_with_supported_harness");
        await chatMessage(hooks, SESSION_ID);
        await runPastA3000MsTimer();
        await chatMessage(hooks, SESSION_ID);

        expect(fake.list).not.toHaveBeenCalled();
        expect(fake.prompt).not.toHaveBeenCalled();
        expect(fake.promptAsync).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts(SESSION_ID)).toEqual([]);

        // The control checks that the session mocks record prompt delivery by `sendIgnoredMessage`.
        await sendIgnoredMessage(fake.client, SESSION_ID, "control", {}, true);
        expect(fake.prompt).toHaveBeenCalledTimes(1);
        expect(fake.prompt.mock.calls[0]).toMatchObject([{ path: { id: SESSION_ID } }]);
    });

    test("with a TUI sink connected, each startup notice shows as one toast", async () => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: SESSION_ID,
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        const fake = titledSessionClient();
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fake.client });

        refuseStart("harness_unavailable", "restart_with_supported_harness");
        refuseStart("harness_unavailable", "restart_with_supported_harness");
        await chatMessage(hooks, SESSION_ID);
        await runPastA3000MsTimer();
        await chatMessage(hooks, SESSION_ID);

        const shown = toasts(sent);
        expect(shown.map(({ title, variant }) => ({ title, variant }))).toEqual([
            { title: "⚠️ Eidnara Config Warning", variant: "warning" },
            { title: "⚠️ Eidnara is off", variant: "warning" },
        ]);
        expect(shown[0]?.message).toContain("history_summarizer_timeout_ms");
        expect(shown[1]?.message).toContain("did not start (harness_unavailable)");
        expect(shown.every((toast) => toast.sessionId === undefined)).toBe(true);
        expect(fake.list).not.toHaveBeenCalled();
        expect(fake.prompt).not.toHaveBeenCalled();
        expect(fake.promptAsync).not.toHaveBeenCalled();
    });

    test("an instance disposed before 3000 ms leaves no startup notice to run", async () => {
        const fake = titledSessionClient();
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fake.client });
        await dispose(hooks, directory);

        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: SESSION_ID,
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        await runPastA3000MsTimer();

        expect(toasts(sent)).toEqual([]);
        expect(fake.list).not.toHaveBeenCalled();
        expect(fake.prompt).not.toHaveBeenCalled();
        expect(fake.promptAsync).not.toHaveBeenCalled();
    });
});
