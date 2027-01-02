import {
    afterEach,
    beforeEach,
    describe,
    expect,
    jest,
    mock,
    onTestFinished,
    spyOn,
    test,
} from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "./features/context/project-identity";
import * as moduleTransport from "./hooks/context/module-transport";
import {
    __ignoredNotificationTest,
    sendIgnoredMessage,
} from "./hooks/context/send-session-notification";
import { getEidnaraStorageDir } from "./shared/data-path";
import { HostClient } from "./shared/host-client";
import * as hostLifecycle from "./shared/host-lifecycle";
import { startObstacle } from "./shared/host-lifecycle/policy";
import {
    CONNECTION_FILE_ABSENT_NOTICE,
    NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE,
    STORAGE_UNAVAILABLE_NOTICE,
} from "./shared/host-lifecycle/start-notice";
import { setSessionOutdated } from "./shared/host-lifecycle/unconfirmed-daemon";
import * as logger from "./shared/logger";
import { certificatesNotice, networkNotice } from "./shared/network-report";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import { __blankScreenForTest, holdScreen } from "./shared/notice-turn";
import {
    __resetNotificationStateForTests,
    drainNotifications,
    isTuiConnected,
    pushNotification,
    type RpcNotification,
    registerNotificationSink,
} from "./shared/rpc-notifications";
import * as rpcServer from "./shared/rpc-server";
import { parseRpcPortFile, rpcPortDir } from "./shared/rpc-utils";
import { daemonHasRun } from "./testing/earlier-installation";
import { everyLogCall } from "./testing/every-log-call";
import {
    disposeInstance,
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
} from "./testing/plugin-server";
import { openRpcSocket, waitFor, waitForJsonMessage } from "./testing/rpc-websocket";
import { movedTurnClock, noNoticeWaits } from "./testing/turn-clock";
import { UPDATED_SENTENCE } from "./testing/updated-package";

const SESSION_ID = "ses_titled_idle";
const SESSION_TITLE = "Investigating the flaky cache";
const PAST_A_3000_MS_TIMER = 10_000;
const REFUSAL_TITLE = "⚠️ Eidnara is off";
const CERTIFICATES_TITLE = "⚠️ Eidnara's daemon lacks certificates";
const NEW_STORE_TITLE = "⚠️ Eidnara began a new store";
const AWS_ENV = ["AWS_PROFILE", "AWS_REGION", "AWS_CONFIG_FILE", "AWS_SHARED_CREDENTIALS_FILE"];

/** The ignored-message writer can target the fixture's idle, titled session with an assistant turn. */
function titledSessionClient() {
    const prompt = mock(async (_input: unknown) => ({}));
    const promptAsync = mock(async (_input: unknown) => ({}));
    const list = mock(async () => [{ id: SESSION_ID, title: SESSION_TITLE }]);
    const client = {
        config: {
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

async function runPastA3000MsTimer(): Promise<void> {
    jest.advanceTimersByTime(PAST_A_3000_MS_TIMER);
    jest.useRealTimers();
    await Bun.sleep(50);
}

function toasts(notifications: readonly RpcNotification[]) {
    return notifications
        .filter((notification) => notification.type === "toast")
        .map((notification) => ({
            sessionId: notification.sessionId,
            ...(notification.payload as { title: string; variant: string; message: string }),
        }));
}

function rpcEndpoint(directory: string): { port: number; token: string } {
    const dir = rpcPortDir(getEidnaraStorageDir(), directory);
    for (const entry of readdirSync(dir)) {
        const record = parseRpcPortFile(readFileSync(join(dir, entry), "utf8"));
        if (record?.pid === process.pid && typeof record.token === "string") {
            return { port: record.port, token: record.token };
        }
    }
    throw new Error(`no RPC port file for ${directory}`);
}

/** A notification pushed after the hello-ack arrives behind every frame that hello produced. */
async function receivedEverySentFrame(tui: ConnectedTui): Promise<void> {
    const type = `marker-${tui.markers++}`;
    pushNotification(type, {}, tui.sessionId);
    await waitFor(() => tui.notifications.some((n) => n.type === type), type);
}

type ConnectedTui = {
    ws: WebSocket;
    token: string;
    sessionId: string;
    notifications: RpcNotification[];
    markers: number;
};

async function hello(tui: ConnectedTui): Promise<void> {
    const ack = waitForJsonMessage(tui.ws, (message) => message.type === "hello-ack");
    tui.ws.send(
        JSON.stringify({ type: "hello", token: tui.token, sessionId: tui.sessionId, protocol: 2 }),
    );
    await ack;
    await receivedEverySentFrame(tui);
}

async function connectTui(directory: string, sessionId: string): Promise<ConnectedTui> {
    const { port, token } = rpcEndpoint(directory);
    const ws = await openRpcSocket(port, token);
    const tui: ConnectedTui = { ws, token, sessionId, notifications: [], markers: 0 };
    ws.addEventListener("message", (event) => {
        const frame = JSON.parse(String(event.data)) as {
            type?: string;
            notification?: RpcNotification;
        };
        if (frame.type === "notification" && frame.notification) {
            tui.notifications.push(frame.notification);
        }
    });
    await hello(tui);
    return tui;
}

describe("automatic startup notices", () => {
    let directory: string;
    let configHome: string;
    let dataHome: string;
    let restoreEnv: () => void;
    let realRpcServer: boolean;
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let lazyStartSpy: ReturnType<typeof spyOn>;
    let configureStartSpy: ReturnType<typeof spyOn>;
    let logWarnSpy: ReturnType<typeof spyOn>;
    let logErrorSpy: ReturnType<typeof spyOn>;
    let managedStartOk: boolean;
    let refuseStart: (
        reason: string,
        remediation: string | null,
        attempt?: object,
        state?: string,
        obstacle?: string,
    ) => void;
    let tellNetwork: (notice: string) => void;
    let tellNewStore: (directory: string) => void;
    let reportAbsentFile: (file: string) => void;
    let reportStorage: () => void;
    const sockets: WebSocket[] = [];

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-data-"));
        restoreEnv = isolateEnv([...HOST_CONFIG_ENV, ...AWS_ENV]);
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        __setProjectIdentityTestHooks({ homeDirectory: () => join(tmpdir(), "not-the-project") });
        mkdirSync(join(configHome, "eidnara"), { recursive: true });
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer_timeout_ms: 5 }),
        );
        realRpcServer = false;
        const start = rpcServer.EidnaraRpcServer.prototype.start;
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            function (this: rpcServer.EidnaraRpcServer) {
                return realRpcServer ? start.call(this) : Promise.resolve(0);
            },
        );
        managedStartOk = false;
        refuseStart = () => {
            throw new Error("the plugin module never built its demand start");
        };
        lazyStartSpy = spyOn(moduleTransport, "createLazyManagedDemandStart").mockImplementation(
            (options) => {
                refuseStart = (...refusal) => options.onRefusal?.(...refusal);
                tellNetwork = (notice) => options.onNetworkNotice?.(notice);
                tellNewStore = (directory) => options.onNewStore?.(directory);
                reportAbsentFile = (file) => options.onAbsentConnectionFile?.(file);
                reportStorage = () => options.onStorageUnavailable?.();
                return async () => ({
                    ok: managedStartOk,
                    reason: managedStartOk ? "started" : "harness_unavailable",
                    storage: null,
                });
            },
        );
        configureStartSpy = spyOn(moduleTransport, "configureManagedDemandStart");
        logWarnSpy = spyOn(logger.log, "warn");
        logErrorSpy = spyOn(logger.log, "error");
        __ignoredNotificationTest.setMidTurnDetector(() => false);
        // A test of the turns gives them a clock of its own.
        noNoticeWaits();
    });

    afterEach(() => {
        jest.useRealTimers();
        __blankScreenForTest();
        for (const ws of sockets.splice(0)) ws.close();
        rpcStartSpy.mockRestore();
        lazyStartSpy.mockRestore();
        configureStartSpy.mockRestore();
        logWarnSpy.mockRestore();
        logErrorSpy.mockRestore();
        __ignoredNotificationTest.reset();
        __resetNotificationStateForTests();
        __setProjectIdentityTestHooks({});
        __resetProjectIdentityForTests();
        restoreEnv();
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    function logLines(spy: ReturnType<typeof spyOn>, needle: string): string[] {
        return spy.mock.calls.map(([line]) => String(line)).filter((line) => line.includes(needle));
    }

    async function tui(dir: string, sessionId: string): Promise<ConnectedTui> {
        const connected = await connectTui(dir, sessionId);
        sockets.push(connected.ws);
        return connected;
    }

    test("with no TUI sink, each notice logs one warn or error line and nothing prompts a session", async () => {
        jest.useFakeTimers();
        const fake = titledSessionClient();
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fake.client });

        refuseStart("harness_unavailable", "restart_with_supported_harness");
        await chatMessage(hooks, SESSION_ID);
        await runPastA3000MsTimer();
        await chatMessage(hooks, SESSION_ID);

        expect(
            logLines(logWarnSpy, "history_summarizer_timeout_ms").filter((line) =>
                line.startsWith("[eidnara] config warning: "),
            ),
        ).toHaveLength(1);
        expect(logLines(logErrorSpy, "did not start (harness_unavailable)")).toHaveLength(1);
        expect(toasts(drainNotifications(0, SESSION_ID, { globalLastReceivedId: 0 }))).toEqual([]);
        expect(fake.list).not.toHaveBeenCalled();
        expect(fake.prompt).not.toHaveBeenCalled();
        expect(fake.promptAsync).not.toHaveBeenCalled();
        expect(__ignoredNotificationTest.pendingTexts(SESSION_ID)).toEqual([]);

        // The control checks that the session mocks record prompt delivery by `sendIgnoredMessage`.
        await sendIgnoredMessage(fake.client, SESSION_ID, "control", {}, true);
        expect(fake.prompt).toHaveBeenCalledTimes(1);
        expect(fake.prompt.mock.calls[0]).toMatchObject([{ path: { id: SESSION_ID } }]);
        await disposeInstance(hooks, directory);
    });

    test("a user whose file turns the summarizer off is told once, by the first start that a TUI sees", async () => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "openai/gpt-6", disable: true } }),
        );
        const sent: RpcNotification[] = [];
        const start = async () => {
            const { client } = titledSessionClient();
            return (await freshPluginServer())({ directory, client });
        };
        const told = () => toasts(sent).filter(({ title }) => title?.includes("summarizer is off"));

        const unseen = await start();
        await chatMessage(unseen, SESSION_ID);
        expect(logLines(logWarnSpy, "take `history_summarizer.disable` out of")).toHaveLength(1);
        const rule =
            "; a message can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case.";
        expect(logLines(logWarnSpy, rule)).toHaveLength(1);
        await disposeInstance(unseen, directory);

        registerNotificationSink({
            sessionId: SESSION_ID,
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        const seen = await start();
        expect(told()).toEqual([]);
        await chatMessage(seen, SESSION_ID);
        await chatMessage(seen, SESSION_ID);
        expect(told()).toHaveLength(1);
        expect(told()[0]?.message).toContain("Eidnara summarizes no session and takes no memory");
        expect(told()[0]?.message).toContain(
            "; it can be dropped after seven days, or 30 where nobody works.",
        );
        await disposeInstance(seen, directory);

        const later = await start();
        await chatMessage(later, SESSION_ID);
        expect(told()).toHaveLength(1);
        await disposeInstance(later, directory);
    });

    test("an earlier installation is told once what it keeps, behind the first turn that a TUI sees, and a new one nothing", async () => {
        const sent: RpcNotification[] = [];
        const told = () =>
            toasts(sent).filter(({ title }) => title === "Eidnara: what you had stays on");
        const start = async () => {
            const hooks = await (await freshPluginServer())({
                directory,
                client: titledSessionClient().client,
            });
            const before = told().length;
            await chatMessage(hooks, SESSION_ID);
            expect(told()).toHaveLength(before);
            const event = hooks.event as (input: { event: unknown }) => Promise<void>;
            // With no session named, no capture is waited for.
            await event({ event: { type: "session.idle", properties: {} } });
            await disposeInstance(hooks, directory);
        };
        const see = () =>
            registerNotificationSink({
                sessionId: SESSION_ID,
                protocol: 2,
                send: (notification) => sent.push(notification),
            });
        const dataRoot = join(getEidnaraStorageDir(), "..", "..");
        daemonHasRun(dataRoot);
        await start();
        see();
        await start();
        expect(told()).toMatchObject([
            {
                message: expect.stringContaining(
                    "memory.auto_search.enabled, temporal_awareness, todowrite.enabled",
                ),
            },
        ]);
        await start();
        expect(told()).toHaveLength(1);

        rmSync(join(dataRoot, "eidnara"), { recursive: true });
        sent.length = 0;
        await start();
        daemonHasRun(dataRoot);
        await start();
        expect(told()).toEqual([]);
    });

    test("a TUI connected before startup gets no config toast and one warning toast per refusal at once", async () => {
        jest.useFakeTimers();
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: "ses_other_project",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        const fake = titledSessionClient();
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fake.client });
        expect(toasts(sent)).toEqual([]);

        refuseStart("internal_error", "report_bug");
        const refusal = {
            sessionId: undefined,
            title: REFUSAL_TITLE,
            variant: "warning",
            message:
                "Run `eidnara doctor --harness opencode` for details.\n" +
                "Eidnara is off in this process: its daemon did not start (internal_error). " +
                "Suggested fix: report bug.",
            // Four times what OpenCode gives a toast: the text comes once and is long.
            duration: 20_000,
        };
        expect(toasts(sent)).toEqual([refusal]);
        refuseStart("internal_error", "report_bug");
        expect(toasts(sent)).toEqual([refusal]);

        // Three demands that wait for the same start each report its timeout, which counts as one attempt.
        const attempt = {};
        for (let demand = 0; demand < 3; demand += 1)
            refuseStart("startup_timeout", "wait_and_retry", attempt);
        expect(toasts(sent)).toEqual([refusal]);

        // The toast begins with how to replace the other daemon and names no other fix.
        refuseStart("native_payload_invalid", "reinstall_eidnara", undefined, "running");
        const replacement = {
            ...refusal,
            message:
                "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, " +
                "and open the harness again.\n" +
                "Eidnara is off in this process (native_payload_invalid). " +
                "The daemon that runs is not confirmed as this install's, as after an update. " +
                "If this comes back and you use two harnesses, install the same release for both. Eidnara's log has the rest.",
        };
        expect(toasts(sent)).toEqual([refusal, replacement]);
        expect(logLines(logErrorSpy, "If you updated Eidnara alone, run")).toHaveLength(1);

        await chatMessage(hooks, SESSION_ID);
        await runPastA3000MsTimer();
        await chatMessage(hooks, SESSION_ID);

        expect(toasts(sent)).toEqual([refusal, replacement]);
        expect(toasts(drainNotifications(0, "ses_later", { globalLastReceivedId: 0 }))).toEqual([]);
        expect(fake.list).not.toHaveBeenCalled();
        expect(fake.prompt).not.toHaveBeenCalled();
        expect(fake.promptAsync).not.toHaveBeenCalled();
        await disposeInstance(hooks, directory);
    });

    test("the toast of a session that an update left behind leads with what helps", async () => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: "ses_other_project",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        setSessionOutdated(true);
        try {
            for (const state of ["stopped", "running"])
                refuseStart("native_payload_invalid", "reinstall_eidnara", {}, state);
        } finally {
            setSessionOutdated(false);
            await disposeInstance(hooks, directory);
        }
        expect(toasts(sent).map(({ message }) => message)).toEqual([
            `${UPDATED_SENTENCE}\nEidnara is off in this process (native_payload_invalid).`,
        ]);
    });

    /** A plugin with one message to capture, the outages of its daemon, and the toasts that OpenCode itself shows. */
    async function capturingPlugin() {
        realRpcServer = true;
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const { client } = titledSessionClient();
        const shown: string[] = [];
        const info = {
            id: "typed",
            role: "user",
            sessionID: SESSION_ID,
            time: { created: Date.now() },
        };
        const typed = { info, parts: [{ type: "text", text: "Name each branch by its ticket." }] };
        const time = { created: 1, updated: 1 };
        const named = { id: SESSION_ID, projectID: "project", directory, version: "1.19.6", time };
        const host = {
            ...client,
            command: { list: async () => ({ data: [] }) },
            session: {
                ...client.session,
                get: async () => ({ data: { ...named, title: SESSION_TITLE } }),
                messages: async () => ({ data: [typed] }),
            },
            tui: {
                showToast: async ({ body }: { body: { message: string } }) => {
                    shown.push(body.message);
                    return { data: true };
                },
            },
        };
        const hooks = await (await freshPluginServer())({ directory, client: host });
        const event = hooks.event as (input: unknown) => Promise<void>;
        const demandStart = configuredDemandStart();
        const refuse = () => {
            managedStartOk = false;
            refuseStart("harness_unavailable", "restart_with_supported_harness");
        };
        const drains = spyOn(logger.sessionLog, "warn");
        const facts = spyOn(logger, "logFact");
        const warnings = async (expected: number) => {
            shown.length = 0;
            for (const spy of [drains, facts]) spy.mockClear();
            const drained = () =>
                drains.mock.calls.some(([, said]) => said === "memory capture drain failed:");
            const offered = () => facts.mock.calls.some(([, fact]) => fact.event === "pending");
            const incomplete = () => shown.filter((said) => said.startsWith("Capture incomplete."));
            await event({ event: { type: "session.idle", properties: { sessionID: SESSION_ID } } });
            // Each of the two says that it failed right ahead of its look at the toast.
            await waitFor(() => offered() && drained(), "both failures");
            await Bun.sleep(0);
            expect(incomplete()).toHaveLength(expected);
        };
        const answersRoute = () => clientSpy.mock.calls.at(-1)?.[1]?.({}, Uint8Array.of(1));
        const startsWell = async () => {
            managedStartOk = true;
            await demandStart({ origin: "plugin" as never, capability: "context" });
        };
        const end = async () => {
            for (const spy of [clientSpy, drains, facts]) spy.mockRestore();
            await disposeInstance(hooks, directory);
        };
        return { refuse, warnings, answersRoute, startsWell, end };
    }

    test.each([
        ["a terminal takes the notice, and behind a good start", "at once", "start", false],
        ["a terminal comes and takes it, and behind a good start", "later", "start", false],
        ["a terminal takes the notice, and behind a daemon that serves", "at once", "route", false],
        ["the terminal that took an earlier notice has gone", "earlier", "start", true],
        ["the terminal that took this notice has gone", "gone", "start", true],
        ["another terminal comes behind the one that took it", "replaced", "start", true],
        ["no terminal is there", "never", "start", true],
    ] as const)("a capture behind a refused start, where %s", async (_name, comes, recovery, isTold) => {
        const { refuse, warnings, answersRoute, startsWell, end } = await capturingPlugin();
        try {
            if (comes === "earlier") {
                const gone = await tui(directory, SESSION_ID);
                refuseStart("wedged", "inspect_daemon");
                await receivedEverySentFrame(gone);
                expect(toasts(gone.notifications)).toHaveLength(1);
                gone.ws.close();
                await waitFor(() => !isTuiConnected(SESSION_ID), "the end of the terminal");
            }
            const early = comes === "at once" ? await tui(directory, SESSION_ID) : undefined;
            refuse();
            if (comes === "gone" || comes === "replaced") {
                const gone = await tui(directory, SESSION_ID);
                expect(toasts(gone.notifications)).toHaveLength(1);
                await warnings(0);
                gone.ws.close();
                await waitFor(() => !isTuiConnected(SESSION_ID), "the end of the terminal");
                if (comes === "replaced")
                    expect(toasts((await tui(directory, "ses_B")).notifications)).toEqual([]);
            }
            const terminal = comes === "later" ? await tui(directory, SESSION_ID) : early;
            if (terminal) await receivedEverySentFrame(terminal);
            expect(toasts(terminal?.notifications ?? [])).toHaveLength(isTold ? 0 : 1);
            for (let start = 0; terminal && start < 3; start += 1)
                refuseStart("startup_timeout", "wait_and_retry", {});
            await warnings(isTold ? 1 : 0);
            if (!terminal) return;
            // A reason is told once, so a second outage brings no notice of its own.
            if (recovery === "route") answersRoute();
            else {
                await startsWell();
                tellNetwork("What the network settings are.");
            }
            refuse();
            await warnings(1);
            await receivedEverySentFrame(terminal);
            expect(toasts(terminal.notifications)).toHaveLength(recovery === "route" ? 2 : 3);
        } finally {
            await end();
        }
    });

    test.each([
        ["alone", 0],
        ["with a notice of another kind", 1],
    ] as const)("a refusal that no terminal took ends with the daemon's return, %s", async (_name, others) => {
        const { refuse, warnings, answersRoute, end } = await capturingPlugin();
        try {
            refuse();
            if (others > 0) tellNetwork(certificatesNotice("file_missing"));
            answersRoute();
            const late = await tui(directory, SESSION_ID);
            expect(toasts(late.notifications)).toHaveLength(others);
            refuse();
            await warnings(1);
        } finally {
            await end();
        }
    });

    test("a refusal waits for a terminal of any directory, behind a start that ran out of its time too", async () => {
        realRpcServer = true;
        const other = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-other-"));
        const server = await freshPluginServer();
        const { client } = titledSessionClient();
        const first = await server({ directory, client });
        const second = await server({ directory: other, client });
        try {
            refuseStart("harness_unavailable", "restart_with_supported_harness");
            for (let start = 0; start < 3; start += 1)
                refuseStart("startup_timeout", "wait_and_retry", {});
            const seen = async (at: string, sessionId: string) =>
                toasts((await tui(at, sessionId)).notifications).map(({ message }) => message);
            expect(await seen(directory, "ses_A")).toEqual([
                expect.stringContaining("(harness_unavailable)"),
            ]);
            expect(await seen(other, "ses_B")).toEqual([]);
            // The instance that listened last ends, and what waits is still handed over.
            for (const socket of sockets) socket.close();
            await waitFor(() => !isTuiConnected(), "the end of the terminals");
            refuseStart("wedged", "inspect_daemon");
            await disposeInstance(second, other);
            expect(await seen(directory, "ses_C")).toEqual([expect.stringContaining("(wedged)")]);
            // A notice that comes once is heard by that instance, and the terminal of the other one has it at once.
            const last = await tui(directory, "ses_D");
            tellNewStore("/srv/eidnara/context");
            await receivedEverySentFrame(last);
            expect(toasts(last.notifications)).toMatchObject([{ title: NEW_STORE_TITLE }]);
        } finally {
            await disposeInstance(second, other);
            await disposeInstance(first, directory);
            rmSync(other, { recursive: true, force: true });
        }
    });

    test("the toast names the directory that keeps the daemon from starting, and the log does not", async () => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: "ses_other_project",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        const knew = "What it knew of '/srv/data'.";
        refuseStart("data_dir_insecure", "secure_data_directory", {}, "unavailable", knew);
        const shown = toasts(sent).map((toast) => toast.message);
        expect(shown).toHaveLength(1);
        expect(shown[0]).toEndWith(
            "Suggested fix: secure data directory. What it knew of '/srv/data'.",
        );
        expect(logLines(logErrorSpy, "(data_dir_insecure)")).toHaveLength(1);
        expect(logLines(logErrorSpy, "/srv/data")).toEqual([]);

        // The remedy leads the toast and is taken out behind the text. A path that holds the same words stays whole.
        const odd =
            "What it knew of '/srv/a Run `eidnara doctor --harness opencode` for details.'.";
        refuseStart("wedged", "inspect_daemon", {}, "wedged", odd);
        const last = toasts(sent).at(-1)?.message;
        expect(last).toStartWith("Run `eidnara doctor --harness opencode` for details.\n");
        expect(last).toEndWith(` Suggested fix: inspect daemon. ${odd}`);
        const named = `What it knew of '/srv/${UPDATED_SENTENCE}'.`;
        refuseStart("insufficient_storage", "free_disk_space", {}, "stopped", named);
        const third = toasts(sent).at(-1)?.message;
        expect(third).toStartWith("Run `eidnara doctor --harness opencode` for details.\n");
        expect(third).toEndWith(named);
        await disposeInstance(hooks, directory);
    });

    test("a refusal shown live on one TUI is absent from a later TUI's hello backlog", async () => {
        realRpcServer = true;
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const first = await tui(directory, "ses_A");
            refuseStart("harness_unavailable", "restart_with_supported_harness");
            await waitFor(() => toasts(first.notifications).length === 1, "live refusal toast");
            const [shown] = first.notifications.filter((n) => n.type === "toast");
            first.ws.send(JSON.stringify({ type: "ack", ids: [shown?.id] }));
            pushNotification("ses-b-backlog-marker", {}, "ses_B");

            const later = await tui(directory, "ses_B");

            expect(later.notifications.map((n) => n.type)).toContain("ses-b-backlog-marker");
            expect(toasts(later.notifications)).toEqual([]);
            expect(toasts(first.notifications)).toHaveLength(1);
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    test("a refusal raised before any TUI connects reaches the first TUI hello once, escaped", async () => {
        realRpcServer = true;
        const profile = "mid\u202e\u2028way";
        const awsConfig = join(configHome, "aws-config");
        writeFileSync(awsConfig, `[profile ${profile}]\ncredential_process = ada\n`);
        const fake = titledSessionClient();
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fake.client });
        try {
            process.env.AWS_PROFILE = profile;
            process.env.AWS_REGION = "us-west-2";
            process.env.AWS_CONFIG_FILE = awsConfig;
            refuseStart("harness_unavailable", null);
            expect(logLines(logErrorSpy, `AWS profile "${profile}" supplies`)).toHaveLength(1);

            const first = await tui(directory, "ses_A");
            const shown = String.raw`mid\u202e\u2028way`;
            expect(toasts(first.notifications)).toEqual([
                {
                    sessionId: undefined,
                    title: REFUSAL_TITLE,
                    variant: "warning",
                    message:
                        "Run `eidnara doctor --harness opencode` for details.\n" +
                        "Eidnara is off in this process: its daemon did not start (harness_unavailable). " +
                        `AWS profile "${shown}" supplies credentials through credential_process. ` +
                        "The daemon accepts SSO profiles, role profiles, including a role whose source " +
                        "profile holds static keys, or the AWS_* environment credentials when " +
                        "AWS_PROFILE is unset.",
                    duration: 20_000,
                },
            ]);

            await hello(first);
            const second = await tui(directory, "ses_C");
            refuseStart("harness_unavailable", null);
            await receivedEverySentFrame(second);

            expect(toasts(first.notifications)).toHaveLength(1);
            expect(toasts(second.notifications)).toEqual([]);
            expect(fake.prompt).not.toHaveBeenCalled();
            expect(fake.promptAsync).not.toHaveBeenCalled();
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    test.each([
        ["a held refusal", "harness_unavailable", 1],
        ["a held word on starts that ran out of their time", "startup_timeout", 3],
    ])("a managed start that succeeds after %s leaves it out of the next hello", async (_name, reason, starts) => {
        realRpcServer = true;
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            for (let start = 0; start < starts; start += 1) refuseStart(reason, null, {});
            expect(logLines(logErrorSpy, `(${reason})`)).toHaveLength(1);
            const demandStart = configuredDemandStart();
            managedStartOk = true;
            expect(
                (await demandStart({ origin: "plugin" as never, capability: "context" })).ok,
            ).toBe(true);

            const first = await tui(directory, "ses_A");

            expect(first.notifications.map((n) => n.type)).toContain("marker-0");
            expect(toasts(first.notifications)).toEqual([]);
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    test.each([
        [
            "the user's certificates",
            certificatesNotice("file_missing"),
            "⚠️ Eidnara's daemon lacks certificates",
            "NODE_EXTRA_CA_CERTS (file_missing)",
        ],
        [
            "this terminal's proxy",
            networkNotice(
                { network: { taken: [], left_out: {} } },
                { HTTPS_PROXY: "p" },
                "opencode",
            ) ?? "",
            "⚠️ Eidnara's daemon has other network settings",
            "the daemon's model calls do not get this terminal's proxy and can fail where the network needs one",
        ],
    ])("a daemon without %s is a toast of its own, which that very start does not drop", async (_, notice, title, text) => {
        realRpcServer = true;
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            tellNetwork(notice);
            managedStartOk = true;
            const demandStart = configuredDemandStart();
            await demandStart({ origin: "plugin" as never, capability: "context" });

            const first = await tui(directory, "ses_A");
            expect(toasts(first.notifications)).toMatchObject([
                { title, message: expect.stringContaining(text) },
            ]);
            const second = await tui(directory, "ses_B");
            expect(toasts(second.notifications)).toEqual([]);
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    // Rejects the title and the doctor's sentence of a start that failed, a path that loses words of its own, steps that a
    // long path pushes out, a notice that the very start which began the store drops or that the next one takes the place
    // of, and a path in the log.
    test.each([
        // With 52 bytes of plain letters the whole text has the 512 characters of a toast.
        [
            "a root that fills it",
            `/srv/${"d".repeat(47)}`,
            `/srv/${"d".repeat(47)}/eidnara/context`,
        ],
        // Each of these has 84 bytes, the most that a daemon takes.
        [
            "a root with words of the doctor's",
            `/srv/${"d".repeat(26)} Run \`eidnara doctor --harness opencode\` for details.`,
            "…ncode` for details./eidnara/context",
        ],
        [
            "a root whose characters are escaped",
            `/srv/${"\u001b".repeat(79)}`,
            `…${"\\u001b".repeat(14)}/eidnara/context`,
            "`eidnara daemon stop` with its HOME and XDG_DATA_HOME",
        ],
    ])("a new store is a toast of its own, held through its start for the first TUI, over %s", async (_, root, shown, stop = `\`XDG_DATA_HOME='${root}' eidnara daemon stop\``) => {
        realRpcServer = true;
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        const logs = everyLogCall(spyOn);
        try {
            tellNewStore(`${root}/eidnara/context`);
            tellNewStore(`${root}/eidnara/context`);
            tellNetwork(certificatesNotice("file_missing"));
            managedStartOk = true;
            await configuredDemandStart()({ origin: "plugin" as never, capability: "context" });

            const first = await tui(directory, "ses_A");
            expect(toasts(first.notifications)).toMatchObject([
                { title: CERTIFICATES_TITLE },
                {
                    title: NEW_STORE_TITLE,
                    message:
                        `Eidnara found no store at ${shown} and begins a new, empty one. If you had memory here before, its disk may not be mounted, ` +
                        `or \`XDG_DATA_HOME\` is not set as it was then: close every harness and run ${stop}. Once it says ` +
                        "`(stopped)` or `(already_stopped)`, mount the disk or set the variable, and open the harness again. What was saved " +
                        "until then stays in the new store.",
                },
            ]);
            const second = await tui(directory, "ses_B");
            expect(toasts(second.notifications)).toEqual([]);
            const line = "[eidnara] Eidnara found no store and begins a new, empty one.";
            expect(logs.calls.filter(([said]) => said === line)).toHaveLength(1);
            expect(logs.text()).not.toContain("eidnara/context");
        } finally {
            logs.restore();
            await disposeInstance(hooks, directory);
        }
    });

    test("what the host answers about a route is one toast with its steps, held for the first TUI through a later start", async () => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-test" },
                compaction: { enabled: false },
            }),
        );
        realRpcServer = true;
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const leftOutSpy = spyOn(moduleTransport, "runnerLeftOut");
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            if (answered === undefined) throw new Error("the plugin listens to no route answer");
            const daemon = Uint8Array.of(1);
            const both = {
                credentialDifferences: { anthropic: "differs" },
                harnessUnavailable: "descriptor_absent",
            } as const;
            answered({ credentialDifferences: { openai: "differs" } }, daemon);
            answered(both, daemon);
            managedStartOk = true;
            const demandStart = configuredDemandStart();
            await demandStart({ origin: "plugin" as never, capability: "context" });

            // The hello alone brings the notice: no route has answered since this TUI connected.
            const first = await tui(directory, "ses_A");
            expect(toasts(first.notifications)).toMatchObject([
                {
                    title: "⚠️ Eidnara's daemon does less for this session",
                    variant: "warning",
                    message: expect.stringMatching(
                        /^For its model calls, Eidnara's daemon runs OpenCode .* another ANTHROPIC_API_KEY than this session, .* run `eidnara daemon stop`, and start again\./,
                    ),
                },
            ]);

            answered(both, daemon);
            const second = await tui(directory, "ses_B");
            await receivedEverySentFrame(first);
            expect(toasts(first.notifications)).toHaveLength(1);
            expect(toasts(second.notifications)).toEqual([]);
            expect(
                logLines(logWarnSpy, "another ANTHROPIC_API_KEY than this session"),
            ).toHaveLength(1);

            // Another daemon, which has no runner for OpenCode, answers while both are open.
            answered({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(2));
            await receivedEverySentFrame(second);
            const missing = {
                title: "⚠️ Eidnara's daemon does less for this session",
                message: expect.stringMatching(
                    /^For its model calls, Eidnara's daemon runs OpenCode .* cannot sort memories .* Install it with `npm install -g opencode-ai@/,
                ),
            };
            expect(toasts(second.notifications)).toMatchObject([missing]);

            leftOutSpy.mockReturnValue("harness_copy_unwritable");
            answered({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(3));
            await receivedEverySentFrame(second);
            const unwritten = {
                message: expect.stringContaining("This session could not write one"),
            };
            expect(toasts(second.notifications)).toMatchObject([missing, unwritten]);
        } finally {
            leftOutSpy.mockRestore();
            clientSpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test.each([
        "drops",
        "throws",
    ] as const)("the next authenticated hello gets notices when the only live sink %s", async (failure) => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-test" },
                compaction: { enabled: false },
            }),
        );
        realRpcServer = true;
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        const attempted: RpcNotification[] = [];
        const disconnect = registerNotificationSink({
            sessionId: SESSION_ID,
            protocol: 2,
            send(notice) {
                attempted.push(notice);
                if (failure === "throws") throw new Error("closed fixture socket");
                return false;
            },
        });
        try {
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            if (!answered) throw new Error("the plugin listens to no route answer");
            answered({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(1));
            refuseStart("internal_error", "report_bug");
            const expected = toasts(attempted);
            expect(expected.map(({ title }) => title)).toEqual([
                "⚠️ Eidnara's daemon does less for this session",
                REFUSAL_TITLE,
            ]);
            expect(toasts(drainNotifications(0, SESSION_ID, { globalLastReceivedId: 0 }))).toEqual(
                [],
            );
            disconnect();

            // What did not start comes ahead of what a route was answered with.
            const first = await tui(directory, "ses_A");
            expect(toasts(first.notifications)).toEqual(expected.toReversed());
            const second = await tui(directory, "ses_B");
            expect(toasts(second.notifications)).toEqual([]);
        } finally {
            disconnect();
            clientSpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("a request that is refused as too long is answered by what the daemon said of the latest route", async () => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-test" } }),
        );
        // As `eidnara setup` leaves it: with OpenCode's own compaction on, the plugin stands aside.
        writeFileSync(
            join(directory, "opencode.json"),
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const server = await freshPluginServer();
        const { client } = titledSessionClient();
        const showToast = mock(async (_toast: { body: { message: string } }) => ({ data: true }));
        const hooks = await server({ directory, client: { ...client, tui: { showToast } } });
        try {
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            if (!answered) throw new Error("the plugin listens to no route answer");
            const refused = async (sessionID: string) => {
                showToast.mockClear();
                const error = { name: "ContextOverflowError", data: { message: "too long" } };
                const event = { type: "session.error", properties: { sessionID, error } };
                await (hooks.event as (input: unknown) => Promise<void>)({ event });
                await Bun.sleep(0);
                return showToast.mock.calls.map(([{ body }]) => body.message).join();
            };
            const daemon = Uint8Array.of(7);
            answered({ credentialDifferences: { anthropic: "differs" } }, daemon, {});
            expect(await refused("ses_other_key")).toContain("Type /compact there");
            answered({ credentialDifferences: {} }, daemon, {});
            expect(await refused("ses_same_key")).toContain("Eidnara tries to make room");
            // OpenCode has not said where it sends its calls, and the daemon makes none for such a route.
            answered({}, daemon, undefined);
            expect(await refused("ses_unsaid")).toContain("Type /compact there");

            // No daemon came. A start that ran out of its time says nothing of the next one, and one that was refused does.
            answered({ credentialDifferences: {} }, daemon, {});
            refuseStart("startup_timeout", "wait_and_retry");
            expect(await refused("ses_slow_start")).toContain("Eidnara tries to make room");
            refuseStart("incompatible_daemon", "restart_daemon", undefined, "running");
            expect(await refused("ses_no_daemon")).toContain("Type /compact there");
            // The old daemon is stopped by now, and the new one is slow. No route has said that there is one.
            refuseStart("startup_timeout", "wait_and_retry");
            expect(await refused("ses_still_none")).toContain("Type /compact there");
            answered({ credentialDifferences: {} }, daemon, {});
            expect(await refused("ses_daemon_again")).toContain("Eidnara tries to make room");
            reportAbsentFile("/srv/no-daemon.json");
            expect(await refused("ses_no_file")).toContain("Type /compact there");
            answered({ credentialDifferences: {} }, daemon, {});
            expect(await refused("ses_file_again")).toContain("Eidnara tries to make room");
        } finally {
            clientSpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("a refused start names /compact where Eidnara was to make room, and is short enough with it", async () => {
        const said = "In a long session, type /compact.";
        const model = "anthropic/claude-test";
        for (const [config, unfolded] of [
            [{ history_summarizer: { model } }, true],
            [{ history_summarizer: { model }, compaction: { enabled: false } }, false],
            [{}, false],
        ] as const) {
            writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), JSON.stringify(config));
            const native = { auto: !unfolded, prune: !unfolded };
            writeFileSync(join(directory, "opencode.json"), JSON.stringify({ compaction: native }));
            const sent: RpcNotification[] = [];
            const disconnect = registerNotificationSink({
                sessionId: SESSION_ID,
                protocol: 2,
                send: (notice) => sent.push(notice),
            });
            const server = await freshPluginServer();
            const hooks = await server({ directory, client: titledSessionClient().client });
            try {
                const isSlow = (reason: string) => {
                    for (let start = 0; start < 3; start += 1)
                        refuseStart(reason, "wait_and_retry");
                };
                isSlow("startup_timeout");
                refuseStart("internal_error", "report_bug");
                // The process has had no daemon since, and a start that only runs out of its time says nothing of that.
                isSlow("native_probe_unavailable");
                tellNetwork(
                    "Eidnara's daemon was started with other network settings than this terminal: no proxy.",
                );
                reportAbsentFile("/srv/no-daemon.json");
                const told = toasts(sent).map(({ message }) => String(message).includes(said));
                // The fourth one is that of a start that a daemon came of.
                expect([config, told]).toEqual([config, [false, unfolded, false, false, unfolded]]);
                refuseStart("native_payload_invalid", "reinstall_eidnara", undefined, "running");
                reportStorage();
                process.env.AWS_PROFILE = "work";
                process.env.AWS_REGION = "us-west-2";
                process.env.AWS_CONFIG_FILE = join(configHome, "aws-config");
                writeFileSync(
                    process.env.AWS_CONFIG_FILE,
                    "[profile work]\nrole_arn = r\nsource_profile = base\n[profile base]\ncredential_process = ada\n",
                );
                refuseStart("harness_unavailable", null);
                const messages = toasts(sent).map(({ message }) => String(message));
                expect(messages).toHaveLength(8);
                for (const message of messages) {
                    const words = wordsIn(message);
                    expect([message, words <= MAX_NOTICE_WORDS]).toEqual([message, true]);
                }
                if (!unfolded) continue;
                // With the harness in it the toast on a store that did not open has 76 words, so it leads with the
                // doctor's sentence without one. Each other toast names the harness.
                expect([messages[1], messages[6]]).toEqual([
                    "Run `eidnara doctor --harness opencode` for details.\n" +
                        "In a long session, type /compact.\n" +
                        "Eidnara is off in this process: its daemon did not start (internal_error). Suggested fix: report bug.",
                    "Run `eidnara doctor` for details.\n" +
                        "In a long session, type /compact.\n" +
                        "Eidnara is off in this process: its daemon is running, but its memory store did not open (storage_unavailable). " +
                        "The `store open failed` line in ~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME) " +
                        "gives the kind of failure; once that is repaired, run `eidnara daemon restart`. The Memory Store reset in section 5 of " +
                        "https://github.com/ahrav/eidnara/blob/main/docs/memory-reviewer-operations.md moves one of an earlier " +
                        "baseline aside: messages, summaries, prompts, notes; statements stay.",
                ]);
            } finally {
                disconnect();
                await disposeInstance(hooks, directory);
            }
        }
    });

    test("a notice about a daemon that was replaced before a TUI came is not shown", async () => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-test" },
                compaction: { enabled: false },
            }),
        );
        realRpcServer = true;
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            answered?.({ credentialDifferences: { anthropic: "differs" } }, Uint8Array.of(1));
            answered?.({ credentialDifferences: {} }, Uint8Array.of(2));
            const first = await tui(directory, "ses_A");
            expect(toasts(first.notifications)).toEqual([]);
            expect(logLines(logWarnSpy, "than the ANTHROPIC_API_KEY")).toHaveLength(1);
        } finally {
            clientSpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("a notice of a route waits for the one before it, and a refused start does not", async () => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-test" },
                compaction: { enabled: false },
            }),
        );
        const shown: string[] = [];
        const send = ({ payload }: RpcNotification) => shown.push(String(payload.title)) > 0;
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const handoffSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "setHelloHandoff");
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        const { move } = movedTurnClock();
        holdScreen();
        const [route, off] = ["⚠️ Eidnara's daemon does less for this session", REFUSAL_TITLE];
        /** Each has the screen for twenty seconds. */
        const comeInTurn = async (before: string[], titles: string[]) => {
            await move(19_999);
            expect(shown).toEqual(before);
            await move(1);
            expect(shown).toEqual(titles);
        };
        try {
            const answered = clientSpy.mock.calls.at(-1)?.[1];
            const handoff = handoffSpy.mock.calls.at(-1)?.[0];
            if (!answered || !handoff) throw new Error("the plugin listens to no route answer");
            // Both are held for the first terminal, which says hello.
            answered({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(1));
            refuseStart("internal_error", "report_bug");
            handoff(send);
            // Another notice has the screen, and the daemon that did not start waits for none.
            expect(shown).toEqual([off]);
            await comeInTurn([off], [off, route]);

            registerNotificationSink({ sessionId: SESSION_ID, protocol: 2, send });
            refuseStart("native_payload_invalid", "reinstall_eidnara", undefined, "running");
            expect(shown).toEqual([off, route, off]);
            answered({ harnessUnavailable: "descriptor_absent" }, Uint8Array.of(2));
            await comeInTurn([off, route, off], [off, route, off, route]);
        } finally {
            clientSpy.mockRestore();
            handoffSpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    /** What the terminals of a plugin are sent, by its title. `later` lets a notice have its twenty seconds. */
    async function screens() {
        const model = "anthropic/claude-test";
        const config = { history_summarizer: { model }, compaction: { enabled: false } };
        writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), JSON.stringify(config));
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const handoffSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "setHelloHandoff");
        const hooks = await (await freshPluginServer())({
            directory,
            client: titledSessionClient().client,
        });
        const clock = movedTurnClock();
        const time = spyOn(performance, "now").mockImplementation(clock.now);
        onTestFinished(async () => {
            for (const spy of [time, clientSpy, handoffSpy]) spy.mockRestore();
            await disposeInstance(hooks, directory);
        });
        return {
            later: (ms = 20_000) => clock.move(ms),
            tellRoute: () =>
                clientSpy.mock.calls.at(-1)?.[1]?.(
                    { harnessUnavailable: "descriptor_absent" },
                    Uint8Array.of(1),
                ),
            /** A terminal as it says hello. */
            terminal: () => {
                const titles: string[] = [];
                const send = ({ payload }: RpcNotification) =>
                    titles.push(String(payload.title)) > 0;
                const leave = registerNotificationSink({
                    sessionId: SESSION_ID,
                    protocol: 2,
                    send,
                });
                handoffSpy.mock.calls[0]?.[0](send);
                return { titles, leave };
            },
        };
    }

    // Rejects a repeat for one terminal alone, and one at each notice that comes.
    test("a new store's notice that another start notice cuts off comes once more, to each terminal", async () => {
        const { later, terminal } = await screens();
        const first = terminal();
        holdScreen(20_000);
        tellNewStore("/srv/eidnara/context");
        const second = terminal();
        await later();
        tellNetwork(certificatesNotice("file_missing"));
        await later();
        refuseStart("wedged", "inspect_daemon");
        for (let turn = 0; turn < 3; turn += 1) await later();
        const sent = [NEW_STORE_TITLE, CERTIFICATES_TITLE, NEW_STORE_TITLE, REFUSAL_TITLE];
        expect([first.titles, second.titles]).toEqual([sent, sent]);
    });

    // Rejects a repeat behind a notice that came when this one had had its time.
    test("a new store's notice that had its time does not come again", async () => {
        const { later, tellRoute, terminal } = await screens();
        const { titles } = terminal();
        await later(0);
        holdScreen(20_000);
        tellNewStore("/srv/eidnara/context");
        tellRoute();
        await later();
        await later();
        tellNetwork(certificatesNotice("file_missing"));
        for (let turn = 0; turn < 3; turn += 1) await later();
        const route = "⚠️ Eidnara's daemon does less for this session";
        expect(titles).toEqual([NEW_STORE_TITLE, route, CERTIFICATES_TITLE]);
    });

    // Rejects a start that ran out of its time in the place of the certificates, and a hello that cuts the store's off for good.
    test("the certificates wait for a terminal, and a new store's notice that they cut off at its hello comes once more", async () => {
        const { later, terminal } = await screens();
        const gone = terminal();
        tellNewStore("/srv/eidnara/context");
        await later(0);
        gone.leave();
        tellNetwork(certificatesNotice("file_missing"));
        for (let start = 0; start < 3; start += 1)
            refuseStart("startup_timeout", "wait_and_retry", {});
        const { titles } = terminal();
        await later();
        await later();
        expect([gone.titles, titles]).toEqual([
            [NEW_STORE_TITLE],
            [CERTIFICATES_TITLE, NEW_STORE_TITLE],
        ]);
    });

    test("the word that the summarizer is off counts as told when its turn has come, and not before", async () => {
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "openai/gpt-6", disable: true } }),
        );
        const titles: string[] = [];
        registerNotificationSink({
            sessionId: SESSION_ID,
            protocol: 2,
            send: ({ payload }) => titles.push(String(payload.title)) > 0,
        });
        const server = await freshPluginServer();
        const { client } = titledSessionClient();
        const hooks = await server({ directory, client });
        const file = join(getEidnaraStorageDir(), "notices", "summarizer-off-opencode");
        try {
            const { move } = movedTurnClock();
            refuseStart("internal_error", "report_bug");
            await chatMessage(hooks, SESSION_ID);
            await move(19_999);
            // The next start finds it untold.
            expect([titles, existsSync(file)]).toEqual([[REFUSAL_TITLE], false]);
            await disposeInstance(hooks, directory);
            await move(1);
            expect([titles, existsSync(file)]).toEqual([[REFUSAL_TITLE], false]);
        } finally {
            await disposeInstance(hooks, directory);
        }
        noNoticeWaits();
        const next = await (await freshPluginServer())({
            directory,
            client: titledSessionClient().client,
        });
        try {
            await chatMessage(next, SESSION_ID);
            expect(titles.at(-1)).toBe("Eidnara: the summarizer is off");
            expect(existsSync(file)).toBe(true);
        } finally {
            await disposeInstance(next, directory);
        }
    });

    test("disposing the instance drops its held refusal", async () => {
        const handoffSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "setHelloHandoff");
        try {
            const server = await freshPluginServer();
            const hooks = await server({ directory, client: titledSessionClient().client });
            refuseStart("harness_unavailable", "restart_with_supported_harness");
            const handoff = handoffSpy.mock.calls.at(-1)?.[0] as rpcServer.HelloHandoff | undefined;
            expect(handoff).toBeDefined();

            await disposeInstance(hooks, directory);
            const sends: RpcNotification[] = [];
            handoff?.((notification) => sends.push(notification) > 0);

            expect(sends).toEqual([]);
        } finally {
            handoffSpy.mockRestore();
        }
    });

    function realLazyStartOver(outcome: () => unknown): ReturnType<typeof spyOn> {
        lazyStartSpy.mockRestore();
        return spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            demandStart: async () => outcome(),
            obstacle: () => undefined,
        } as never);
    }

    function configuredDemandStart(): moduleTransport.ManagedDemandStart {
        const demandStart = configureStartSpy.mock.calls.at(-1)?.[0] as
            | moduleTransport.ManagedDemandStart
            | undefined;
        if (demandStart === undefined) throw new Error("the plugin configured no demand start");
        return demandStart;
    }

    const status = (transport: moduleTransport.HostModuleTransport): Promise<unknown> =>
        transport.call({
            sessionId: SESSION_ID,
            projectRoot: directory,
            method: "session.status",
            body: { method: "session.status" },
        });

    const STARTED = { ok: true, reason: "started", remediation: null, checks: [] };
    const STORAGE_TOAST = {
        sessionId: undefined,
        title: REFUSAL_TITLE,
        variant: "warning",
        message: `Run \`eidnara doctor --harness opencode\` for details.\n${STORAGE_UNAVAILABLE_NOTICE}`,
        duration: 20_000,
    };

    test("a managed root refused before demand produces one toast without preparing a start", async () => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: SESSION_ID,
            protocol: 2,
            send: (notice) => sent.push(notice),
        });
        const prepare = realLazyStartOver(() => {
            throw new Error("a refused root must not prepare a start");
        });
        const dial = spyOn(HostClient, "connect").mockRejectedValue(new Error("dial observed"));
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        // A long home. The toast shows 512 characters of the notice, and the step has to be among them.
        const root = `${dataHome}/${"d".repeat(Math.max(1, 236 - dataHome.length))}/..`;
        try {
            process.env.XDG_DATA_HOME = root;
            const transport = new moduleTransport.HostModuleTransport({
                demandStart: configuredDemandStart(),
            });
            process.env.XDG_DATA_HOME = dataHome;
            for (let attempt = 0; attempt < 2; attempt++) {
                await expect(
                    transport.call({
                        sessionId: SESSION_ID,
                        projectRoot: directory,
                        method: "kernel.read",
                        body: { method: "kernel.read" },
                    }),
                ).rejects.toMatchObject({ code: "data_dir_insecure" });
            }
            const notices = toasts(sent);
            expect(notices).toHaveLength(1);
            expect(notices[0]?.message).toContain("data_dir_insecure");
            expect(notices[0]?.message).toContain("Suggested fix: secure data directory.");
            // The root is the one that this transport was made with, also where the environment names another by now.
            expect(notices[0]?.message).toContain(
                `Eidnara refuses its data root '${root}': its name goes up with \`..\`.`,
            );
            expect(prepare).not.toHaveBeenCalled();
            expect(dial).not.toHaveBeenCalled();
        } finally {
            prepare.mockRestore();
            dial.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    // Rejects a toast that takes the doctor out by a word of the path, and a text whose path comes ahead of what to do.
    test.each([
        ["holds the setting's name", "/srv/host.connection_file/data", true],
        ["is long", `/srv/${"d".repeat(400)}`, false],
    ])("a toast on a data root whose path %s keeps the doctor and what to do", async (_, root, isShown) => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: "ses_other_project",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const reason = "unsupported_filesystem";
            const obstacle = startObstacle(reason, root);
            refuseStart(reason, "set_data_directory", undefined, "stopped", obstacle);
            const [message = ""] = toasts(sent).map((toast) => toast.message);
            expect(message).toStartWith("Run `eidnara doctor --harness opencode` for details.\n");
            expect(message).toContain("Set XDG_DATA_HOME");
            expect(message).toContain('by the steps in the README ("Another `XDG_DATA_HOME`")');
            expect(message.includes(root)).toBe(isShown);
            // Where nothing folds, six words more stand in it, and two of the doctor's go.
            expect(wordsIn(message) + 6 - 2).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
        } finally {
            await disposeInstance(hooks, directory);
        }
    });

    test("a live TUI gets no toast for a healthy start and one storage toast per process", async () => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: "ses_other_project",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        let outcome: unknown = { result: STARTED, storage: "ready" };
        const policySpy = realLazyStartOver(() => outcome);
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const demandStart = configuredDemandStart();
            const demand = { origin: "managed-default" as const, capability: "context" as const };

            await demandStart(demand);
            expect(toasts(sent)).toEqual([]);

            outcome = {
                result: { ok: false, reason: "harness_unavailable", remediation: null },
                storage: null,
            };
            await demandStart(demand);
            expect(toasts(sent).map((toast) => toast.message)).toEqual([
                expect.stringContaining("did not start (harness_unavailable)"),
            ]);

            outcome = { result: STARTED, storage: "unavailable", storageReported: false };
            await demandStart(demand);
            expect(toasts(sent)).toHaveLength(1);

            outcome = { result: STARTED, storage: "unavailable", storageReported: true };
            await demandStart(demand);
            await demandStart(demand);
            expect(toasts(sent).slice(1)).toEqual([STORAGE_TOAST]);
            expect(logLines(logErrorSpy, "storage_unavailable")).toHaveLength(1);
        } finally {
            policySpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("what is told of the daemon that host.connection_file names leaves the doctor out", async () => {
        const sent: RpcNotification[] = [];
        registerNotificationSink({
            sessionId: "ses_other_project",
            protocol: 2,
            send: (notification) => sent.push(notification),
        });
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ host: { connection_file: join(dataHome, "named.json") } }),
        );
        const policySpy = realLazyStartOver(() => ({ result: STARTED, storage: "ready" }));
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const demandStart = configuredDemandStart();
            for (let report = 0; report < 2; report++) demandStart.reportForeignDaemon?.();
            expect(toasts(sent)).toEqual([
                { ...STORAGE_TOAST, message: NAMED_DAEMON_OF_ANOTHER_BUILD_NOTICE },
            ]);

            // As long as the notice shows whole: the toast cuts behind 512 characters.
            const connectionFile = join(
                realpathSync(dataHome),
                "d".repeat(Math.max(1, 230 - dataHome.length)),
                "no-daemon.json",
            );
            for (let made = 0; made < 2; made++) {
                const transport = new moduleTransport.HostModuleTransport({
                    connectionFile,
                    demandStart,
                });
                for (let call = 0; call < 2; call++)
                    await expect(status(transport)).rejects.toThrow();
            }
            const message = `${CONNECTION_FILE_ABSENT_NOTICE} The file: ${connectionFile}`;
            expect(toasts(sent).slice(1)).toEqual([{ ...STORAGE_TOAST, message }]);
            expect(message.length).toBeGreaterThan(480);
            expect(logLines(logErrorSpy, "is not there")).toEqual([
                `[eidnara] ${CONNECTION_FILE_ABSENT_NOTICE}`,
            ]);
        } finally {
            policySpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("a storage notice raised before any TUI connects reaches the first TUI hello once", async () => {
        realRpcServer = true;
        const policySpy = realLazyStartOver(() => ({
            result: STARTED,
            storage: "unavailable",
            storageReported: true,
        }));
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const demandStart = configuredDemandStart();
            const demand = { origin: "managed-default" as const, capability: "context" as const };
            expect((await demandStart(demand)).storage).toBe("unavailable");
            await demandStart(demand);

            const first = await tui(directory, "ses_A");
            expect(toasts(first.notifications)).toEqual([STORAGE_TOAST]);

            await hello(first);
            const second = await tui(directory, "ses_C");
            await demandStart(demand);
            await receivedEverySentFrame(second);
            expect(toasts(first.notifications)).toHaveLength(1);
            expect(toasts(second.notifications)).toEqual([]);
        } finally {
            policySpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("a terminal that names a session has what waits read, once, and one that names none does not", async () => {
        realRpcServer = true;
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-test" },
                compaction: { enabled: false },
            }),
        );
        const claims: string[] = [];
        const callSpy = spyOn(
            moduleTransport.HostModuleTransport.prototype,
            "call",
        ).mockImplementation(async ({ method, sessionId }) => {
            if (method === "memory.capture.next") claims.push(sessionId);
            return { state: "ready" };
        });
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: titledSessionClient().client });
        try {
            const { port, token } = rpcEndpoint(directory);
            const home = await openRpcSocket(port, token);
            sockets.push(home);
            const ack = waitForJsonMessage(home, (message) => message.type === "hello-ack");
            home.send(JSON.stringify({ type: "hello", token, protocol: 2 }));
            await ack;
            const shown = await tui(directory, SESSION_ID);
            await waitFor(() => claims.length > 0, "the claim of the opening");
            await hello(shown);
            await tui(directory, SESSION_ID);
            await Bun.sleep(0);
            expect(claims).toEqual([SESSION_ID]);
        } finally {
            callSpy.mockRestore();
            await disposeInstance(hooks, directory);
        }
    });

    test("a project's config warning reaches no other project's TUI and no hello backlog", async () => {
        realRpcServer = true;
        writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), "{}");
        const other = mkdtempSync(join(tmpdir(), "eidnara-startup-notice-other-"));
        mkdirSync(join(other, ".eidnara"));
        writeFileSync(
            join(other, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ toast_duration_ms: "slow" }),
        );
        const server = await freshPluginServer();
        const clean = await server({ directory, client: titledSessionClient().client });
        try {
            const cleanTui = await tui(directory, "ses_A");
            const warned = await server({ directory: other, client: titledSessionClient().client });
            try {
                const warnedTui = await tui(other, "ses_B");
                await receivedEverySentFrame(cleanTui);

                expect(logLines(logWarnSpy, '"toast_duration_ms": invalid value')).toHaveLength(1);
                expect(toasts(cleanTui.notifications)).toEqual([]);
                expect(toasts(warnedTui.notifications)).toEqual([]);
            } finally {
                await disposeInstance(warned, other);
            }
        } finally {
            await disposeInstance(clean, directory);
            rmSync(other, { recursive: true, force: true });
        }
    });
});
