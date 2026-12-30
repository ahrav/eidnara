import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { EidnaraConfigSchema } from "../config/schema/eidnara";
import { createEidnaraCommandHandler } from "../hooks/context/command-handler";
import { createLiveSessionState } from "../hooks/context/live-session-state";
import { registerRpcHandlers } from "../plugin/rpc-handlers";
import { getEidnaraStorageDir } from "../shared/data-path";
import { UNCONFIRMED_DAEMON } from "../shared/host-lifecycle/unconfirmed-daemon";
import { memoryOffNotice } from "../shared/memory-capture";
import { EidnaraRpcClient } from "../shared/rpc-client";
import {
    __resetNotificationStateForTests,
    __setAnswerWaitForTests,
    __waitingAnswersForTests,
    answerSession,
    isTuiConnected,
    notifySession,
    type RpcNotification,
    registerNotificationSink,
} from "../shared/rpc-notifications";
import { EidnaraRpcServer } from "../shared/rpc-server";
import { answerOf, expectSentinel } from "../testing/command-answer";
import { everyLogCall } from "../testing/every-log-call";
import { _resetNotificationSocketStateForTesting } from "./data/notification-socket";
import plugin from "./index.tsx";
import * as resultDialog from "./result-dialog";

const SESSION = "ses_answers";
/** Longer than the socket takes for its look at the route and at the open dialog. */
const ONE_LOOK_MS = 1_200;

type Read = (params: Record<string, unknown>) => Promise<Record<string, unknown>>;
type PaletteEntry = { name: string; run: () => void };

const started: Array<() => void> = [];
/** The texts that were put into a dialog of ours. The status draws no text of this kind. */
const texts: Array<{ title: string; message: string }> = [];
let drawText: ReturnType<typeof spyOn>[] = [];
let rpcCalls: ReturnType<typeof spyOn<EidnaraRpcClient, "call">>;

function recordText({ title, message }: { title: string; message: string }): null {
    texts.push({ title, message });
    return null;
}

function stopAll(): void {
    for (const stop of started.splice(0).reverse()) stop();
}

beforeEach(() => {
    __resetNotificationStateForTests();
    texts.length = 0;
    rpcCalls = spyOn(EidnaraRpcClient.prototype, "call");
    drawText = (["ResultDialog", "WaitDialog"] as const).map((dialog) =>
        spyOn(resultDialog, dialog).mockImplementation(recordText as never),
    );
});

afterEach(() => {
    stopAll();
    _resetNotificationSocketStateForTesting();
    __resetNotificationStateForTests();
    for (const drawn of drawText) drawn.mockRestore();
    rpcCalls.mockRestore();
});

async function waitFor(condition: () => boolean, label: string): Promise<void> {
    for (const end = Date.now() + 5_000; Date.now() < end; await Bun.sleep(10))
        if (condition()) return;
    throw new Error(`Timed out waiting for ${label}`);
}

/**
 * The entry of the terminal plugin in a host that shows the session, over the real socket to a server
 * whose status details `read` gives. `screen.dialog` is whether the host has a dialog open. No dialog is
 * closed unless a test or the plugin closes it. As OpenCode 1.19.6 does, the host calls what a dialog was given for its
 * close ahead of the change, on Escape and where another dialog takes the place alike.
 */
async function terminal(read: Read, toastDurationMs = 5_000) {
    const directory = mkdtempSync(join(tmpdir(), "eidnara-tui-answers-"));
    started.push(() => rmSync(directory, { recursive: true, force: true }));
    const server = new EidnaraRpcServer(getEidnaraStorageDir(), directory);
    const ends = new AbortController();
    started.push(() => ends.abort());
    registerRpcHandlers(server, {
        directory,
        config: EidnaraConfigSchema.parse({}),
        admission: { status: "admitted" },
        client: null,
        liveSessionState: createLiveSessionState(),
        lifetime: ends.signal,
    });
    server.handle("status-detail", read);
    server.handle("toast-duration", async () => ({ toastDurationMs }));
    await server.start();
    started.push(() => server.stop());

    const screen = { dialog: false, opened: 0 };
    const toasts: unknown[] = [];
    const palette: PaletteEntry[] = [];
    const disposers: Array<() => void> = [];
    let onClose: (() => void) | undefined;
    const closing = () => {
        const callback = onClose;
        onClose = undefined;
        callback?.();
    };
    const dialog = {
        get open() {
            return screen.dialog;
        },
        clear() {
            closing();
            screen.dialog = false;
        },
        replace(render: () => unknown, onItsClose?: () => void) {
            closing();
            onClose = onItsClose;
            screen.dialog = true;
            screen.opened += 1;
            try {
                render();
            } catch {
                // The status draws on a renderer, and this host has none.
            }
        },
    };
    const api = {
        route: { current: { name: "session", params: { sessionID: SESSION } } },
        state: { path: { directory }, session: { messages: () => [] } },
        client: {
            config: { get: async () => ({ data: { compaction: { auto: true, prune: false } } }) },
        },
        ui: { dialog, toast: (toast: unknown) => toasts.push(toast) },
        slots: { register: () => undefined },
        keymap: {
            registerLayer: (layer: { commands: PaletteEntry[] }) => palette.push(...layer.commands),
        },
        lifecycle: {
            signal: new AbortController().signal,
            onDispose: (dispose: () => void) => disposers.push(dispose),
        },
    };
    await plugin.tui(api as never, undefined, undefined as never);
    started.push(() => {
        for (const dispose of disposers) dispose();
    });
    await waitFor(() => isTuiConnected(SESSION), "the terminal's hello");
    const openStatus = () => palette.find(({ name }) => name === "eidnara.status")?.run();
    const { route } = api;
    const pressEscape = dialog.clear;
    return { directory, dialog, pressEscape, route, screen, server, toasts, openStatus };
}

const TYPED = "Paint the teapot blue.";
const AUG = "/eidnara-aug";
const WAIT = {
    title: AUG,
    message: "Preparing augmentation… Press Escape to cancel. Your prompt is then not sent.",
};
const TAKEN_BACK = {
    title: `${AUG}: Cancelled`,
    message: `Your prompt was not sent. This is what you typed:\n\n${TYPED}`,
};

/** What the server answered to each cancel that this terminal sent. */
async function cancels(): Promise<unknown[]> {
    // The terminal sends one a microtask behind the close of its dialog.
    await Promise.resolve();
    const { calls, results } = rpcCalls.mock;
    const sent = results.filter((_, at) => calls[at]?.[0] === "cancel-augmentation");
    return Promise.all(sent.map(({ value }) => value));
}

/**
 * Types `/eidnara-aug` at the real command, whose researcher is held until `answer` and by its child session's removal until
 * `removeChild`. `calls` has the signal of each call of the model, and `onSend` runs as the prompt goes out.
 */
function typeAug(onSend: () => unknown = () => undefined, sessionID = SESSION) {
    const model = Promise.withResolvers<void>();
    const removal = Promise.withResolvers<void>();
    const calls: AbortSignal[] = [];
    const parts = [{ type: "text", text: "The teapot is in src/teapot.ts." }];
    const answered = { info: { role: "assistant", time: { created: Date.now() } }, parts };
    const session = {
        create: async () => ({ data: { id: "child" } }),
        prompt: async ({ signal }: { signal: AbortSignal }) => {
            calls.push(signal);
            await model.promise;
        },
        messages: async () => ({ data: [answered] }),
        abort: mock(async (_input: unknown) => ({ data: true })),
        delete: mock(() => removal.promise),
        promptAsync: mock(async (_input: unknown) => onSend()),
    };
    const showToast = mock((_toast: unknown) => undefined);
    const handler = createEidnaraCommandHandler({
        moduleClient: { call: async () => ({ ok: true }) },
        showToast,
        isSubagentSession: () => false,
        researcherOffText: "",
        context_researcher: {
            config: { timeout_ms: 30_000 },
            projectPath: "/repo",
            client: { session } as never,
        },
    });
    const run = handler["command.execute.before"](
        { command: "eidnara-aug", sessionID, arguments: TYPED },
        { parts: [{ type: "text", text: "" }] },
        {},
    );
    void run.catch(() => undefined);
    return {
        run,
        session,
        calls,
        showToast,
        answer: () => model.resolve(),
        removeChild: () => removal.resolve(),
    };
}

function answer(type: string, payload: Record<string, unknown>): void {
    const command = "eidnara-status";
    answerSession({ command, sessionId: SESSION, type, payload, onUnshown: () => undefined });
}

const waiting = () => __waitingAnswersForTests(SESSION).length;
const acknowledged = () => waitFor(() => waiting() === 0, "the acknowledgement");

/** What a server answers for a session in which nothing has happened. */
const NOTHING_YET: Read = async () => ({ usagePercentage: 0, inputTokens: 0 });

describe("answers in OpenCode's terminal", () => {
    test("a result waits for an open dialog and is acknowledged while its own stands open", async () => {
        const { screen } = await terminal(NOTHING_YET);
        screen.dialog = true;
        const result = { title: "Eidnara Memory", message: "No memory is stored." };
        answer("action", { action: "show-result-dialog", ...result });
        await Bun.sleep(ONE_LOOK_MS);
        expect(screen.opened).toBe(0);
        expect(waiting()).toBe(1);

        screen.dialog = false;
        await acknowledged();
        expect(screen).toEqual({ dialog: true, opened: 1 });
        expect(texts).toEqual([result]);
    });

    test("a status leaves a dialog alone that opened while its details were read, and comes behind it", async () => {
        const reads: Array<() => void> = [];
        const { screen, toasts } = await terminal(async () => {
            await new Promise<void>((resolve) => reads.push(resolve));
            return NOTHING_YET();
        });
        answer("action", { action: "show-status-dialog", title: "Eidnara Status", message: "-" });
        await waitFor(() => reads.length === 1, "the read of the details");
        screen.dialog = true;
        reads[0]?.();
        // Frames are handled one by one, so the toast comes when the status has been dealt with.
        notifySession("toast", { message: "progress" }, SESSION);
        await waitFor(() => toasts.length === 1, "the toast behind the status");
        expect(screen.opened).toBe(0);
        expect(waiting()).toBe(1);

        screen.dialog = false;
        await waitFor(() => reads.length === 2, "the second read");
        reads[1]?.();
        await acknowledged();
        expect(screen).toEqual({ dialog: true, opened: 1 });
        // Counts of zero that were read are a status and no failure.
        expect(texts).toEqual([]);
    });

    test("a status whose details cannot be read shows what the command read, and the palette says so", async () => {
        let read = NOTHING_YET;
        const { screen, openStatus } = await terminal(() => read());
        const handler = createEidnaraCommandHandler({
            moduleClient: { call: async () => ({ ok: true, tag_count: 3 }) },
            isSubagentSession: () => false,
            researcherOffText: "",
        });
        const failures: Read[] = [
            async () => ({ error: "database busy" }),
            async () => {
                throw new Error("database busy");
            },
        ];
        for (read of failures) {
            screen.dialog = false;
            const command = { command: "eidnara-status", sessionID: SESSION, arguments: "" };
            const output = { parts: [{ type: "text", text: "" }] };
            const text = await answerOf(handler["command.execute.before"](command, output, {}));
            expect(text).toContain("3 tags");
            await acknowledged();
            const [title = "", ...message] = text.split("\n\n");
            expect(texts.splice(0)).toEqual([{ title, message: message.join("\n\n") }]);
        }

        // The palette has no answer of a command to show, so each failure gets the one text that says so: an error
        // of the server has words of its own, which are no text for a user.
        for (read of failures) {
            texts.length = 0;
            openStatus();
            await waitFor(() => texts.length > 0, "the dialog of the palette's entry");
            expect(texts).toEqual([
                {
                    title: "Eidnara Status: Unavailable",
                    message:
                        "The status could not be read. To check Eidnara's setup, run:\neidnara doctor",
                },
            ]);
        }

        texts.length = 0;
        read = async () => ({ error: UNCONFIRMED_DAEMON });
        openStatus();
        await waitFor(() => texts.length > 0, "the dialog of a refused start");
        expect(texts).toEqual([
            { title: "Eidnara Status: Unavailable", message: UNCONFIRMED_DAEMON },
        ]);
    });

    test("the palette says what still holds where the daemon gives no status", async () => {
        const directory = process.cwd();
        const liveSessionState = createLiveSessionState();
        const handlers = new Map<string, Read>();
        const handle = (method: string, handler: Read) => handlers.set(method, handler);
        const ends = new AbortController();
        let failure = new Error("database busy");
        const off = { kind: "native", reason: "history_summarizer.disable" } as const;
        const unreadFile = { tier: "user", shownPath: "/u/eidnara.jsonc", unread: true } as const;
        const config = {
            ...EidnaraConfigSchema.parse({ memory: { enabled: false } }),
            memoryOffSources: [unreadFile],
        };
        registerRpcHandlers({ handle } as unknown as EidnaraRpcServer, {
            directory,
            config,
            admission: { status: "admitted" },
            // OpenCode names the directory of this session alone.
            client: {
                session: {
                    get: async ({ path: { id } }: { path: { id: string } }) => {
                        if (id !== SESSION) throw new Error("the session is not named");
                        return { data: { id, directory } };
                    },
                },
            } as never,
            liveSessionState,
            rustModeModuleClient: { call: () => Promise.reject(failure) },
            foldAuthority: { startup: off, readDisk: () => off, publish: () => undefined },
            lifetime: ends.signal,
        });
        const detail = handlers.get("status-detail") ?? NOTHING_YET;
        try {
            const { screen, openStatus } = await terminal((params) => detail(params));
            const shown = async () => {
                texts.length = 0;
                screen.dialog = false;
                openStatus();
                await waitFor(() => texts.length > 0, "the dialog of the palette's entry");
                return texts.map(({ message }) => message.split("\n\n"));
            };
            const unread =
                "The status could not be read. To check Eidnara's setup, run:\neidnara doctor";
            const memoryOff = memoryOffNotice(config) ?? "";
            expect(memoryOff).toContain("/u/eidnara.jsonc");
            const compactionOff = "Compaction is disabled: history_summarizer.disable";
            liveSessionState.standingNotices.set("ses_other", "Of another session.");
            expect(await shown()).toEqual([[unread, memoryOff, compactionOff]]);

            const standing = "This session goes on without its memory.";
            liveSessionState.standingNotices.set(SESSION, standing);
            expect(await shown()).toEqual([[unread, memoryOff, standing, compactionOff]]);

            const code = "incompatible_daemon";
            failure = Object.assign(new Error("a text"), { code, state: "running" });
            const [[...lines] = []] = await shown();
            expect(lines.splice(-3)).toEqual([memoryOff, standing, compactionOff]);
            expect(lines.join("\n\n")).toBe(UNCONFIRMED_DAEMON);
        } finally {
            ends.abort();
        }
    });

    test("a short answer is a toast, and a dialog where toasts are muted", async () => {
        const title = "Eidnara Recomp: Started";
        const message = `## ${title}\n\nHistorySummarizer recomp started.`;
        const muted = await terminal(NOTHING_YET, 0);
        // Progress stays muted. What it told is over by the time anybody could look.
        notifySession("toast", { title, message: "Starting…", variant: "info" }, SESSION);
        answer("toast", { title, message, variant: "info" });
        await acknowledged();
        expect(muted.toasts).toEqual([]);
        expect(muted.screen).toEqual({ dialog: true, opened: 1 });
        expect(texts).toEqual([{ title, message: "HistorySummarizer recomp started." }]);

        stopAll();
        await waitFor(() => !isTuiConnected(SESSION), "the end of the muted terminal");
        const { screen, toasts } = await terminal(NOTHING_YET);
        answer("toast", { title, message, variant: "info" });
        await acknowledged();
        expect(toasts).toEqual([{ message, variant: "info", duration: 5_000 }]);
        expect(screen.opened).toBe(0);
    });
});

describe("the wait of /eidnara-aug in OpenCode's terminal", () => {
    test("Escape ends the researcher's call, sends nothing and gives the prompt back", async () => {
        const { pressEscape, screen, toasts } = await terminal(NOTHING_YET);
        const logged = everyLogCall(spyOn);
        try {
            const aug = typeAug();
            aug.removeChild();
            await waitFor(() => screen.dialog && aug.calls.length > 0, "the wait");
            pressEscape();
            const text = await answerOf(aug.run);

            expect(text).toBe(`${TAKEN_BACK.title}\n\n${TAKEN_BACK.message}`);
            expect(aug.calls.map(({ aborted }) => aborted)).toEqual([true]);
            const child = { path: { id: "child" }, query: { directory: "/repo" } };
            expect(aug.session.abort.mock.calls).toEqual([[child]]);
            await acknowledged();
            expect(texts).toEqual([WAIT, TAKEN_BACK]);
            pressEscape();
            expect(await cancels()).toHaveLength(1);
            expect(aug.session.promptAsync).not.toHaveBeenCalled();
            // OpenCode's toast would reach the terminals of other sessions, and a word of our terminal's own could be untrue.
            expect([toasts, aug.showToast.mock.calls]).toEqual([[], []]);
            expect(logged.text()).not.toContain(TYPED);
            expect(logged.text()).not.toContain("failed");
        } finally {
            logged.restore();
        }
    });

    test("Escape keeps the prompt back also where the researcher has just answered", async () => {
        const { pressEscape, screen } = await terminal(NOTHING_YET);
        const aug = typeAug();
        await waitFor(() => screen.dialog, "the wait");
        aug.answer();
        await waitFor(() => aug.session.delete.mock.calls.length > 0, "the researcher's answer");
        pressEscape();
        expect(await cancels()).toHaveLength(1);
        aug.removeChild();

        expect(await answerOf(aug.run)).toStartWith(TAKEN_BACK.title);
        expect(aug.session.promptAsync).not.toHaveBeenCalled();
    });

    test("Escape ends the wait of its own session and no other", async () => {
        const { pressEscape, screen } = await terminal(NOTHING_YET);
        const [own, other] = [typeAug(), typeAug(undefined, "ses_other")];
        for (const { removeChild } of [own, other]) removeChild();
        await waitFor(() => screen.dialog && other.calls.length > 0, "the wait");
        pressEscape();
        await answerOf(own.run);
        expect(other.calls.map(({ aborted }) => aborted)).toEqual([false]);
        other.answer();
        await expectSentinel(other.run, "eidnara-aug");

        expect(other.session.promptAsync).toHaveBeenCalledTimes(1);
        expect(own.session.promptAsync).not.toHaveBeenCalled();
    });

    test("with no key pressed the prompt goes out and the dialog closes", async () => {
        const { screen, toasts } = await terminal(NOTHING_YET);
        const aug = typeAug();
        aug.removeChild();
        await waitFor(() => screen.dialog, "the wait");
        aug.answer();
        await expectSentinel(aug.run, "eidnara-aug");

        await waitFor(() => !screen.dialog, "the closed dialog");
        expect(await cancels()).toEqual([]);
        expect(aug.session.promptAsync).toHaveBeenCalledTimes(1);
        expect(aug.session.abort).not.toHaveBeenCalled();
        expect([texts, toasts]).toEqual([[WAIT], []]);
    });

    test("another dialog that takes the place of the wait takes no prompt back, and stays open", async () => {
        const { dialog, screen, toasts } = await terminal(NOTHING_YET);
        const aug = typeAug();
        aug.removeChild();
        await waitFor(() => screen.dialog && aug.calls.length > 0, "the wait");
        dialog.replace(() => null);
        expect(await cancels()).toEqual([]);
        aug.answer();
        await expectSentinel(aug.run, "eidnara-aug");

        notifySession("toast", { message: "behind the wait" }, SESSION);
        await waitFor(() => toasts.length === 1, "the toast behind the wait");
        expect(aug.session.promptAsync).toHaveBeenCalledTimes(1);
        expect(screen).toEqual({ dialog: true, opened: 2 });
    });

    test("a dialog that is open already stays, the notice names no key, and the wait opens behind that dialog", async () => {
        const { screen, toasts } = await terminal(NOTHING_YET);
        __setAnswerWaitForTests(5);
        screen.dialog = true;
        const aug = typeAug();
        aug.removeChild();
        await waitFor(() => toasts.length > 0, "the notice");
        const notice = { message: "Preparing augmentation…", variant: "info", duration: 5_000 };
        expect(toasts).toEqual([notice]);
        expect(screen).toEqual({ dialog: true, opened: 0 });

        screen.dialog = false;
        await waitFor(() => screen.dialog, "the wait behind the other dialog");
        expect(texts).toEqual([WAIT]);
        aug.answer();
        await expectSentinel(aug.run, "eidnara-aug");
    });

    test("a wait that is over is offered to no terminal", async () => {
        const { screen } = await terminal(NOTHING_YET);
        screen.dialog = true;
        const aug = typeAug();
        aug.removeChild();
        await waitFor(() => aug.calls.length > 0 && waiting() === 1, "the wait");
        aug.answer();
        await expectSentinel(aug.run, "eidnara-aug");
        expect(waiting()).toBe(0);
    });

    test("Escape takes back the first prompt of a session, which the terminal comes to behind the command", async () => {
        const { pressEscape, route, screen } = await terminal(NOTHING_YET);
        const { current } = route;
        route.current = { name: "home" } as never;
        await waitFor(() => !isTuiConnected(SESSION), "the home screen");
        const aug = typeAug();
        aug.removeChild();
        await waitFor(() => aug.calls.length > 0, "the researcher's call");
        route.current = current;
        await waitFor(() => screen.dialog, "the wait");
        pressEscape();

        expect(await answerOf(aug.run)).toStartWith(TAKEN_BACK.title);
        expect(aug.session.promptAsync).not.toHaveBeenCalled();
    });

    test("a wait that ended while the terminal had no server leaves no dialog, and its close takes nothing back", async () => {
        const { screen, server } = await terminal(NOTHING_YET);
        const aug = typeAug();
        aug.removeChild();
        await waitFor(() => screen.dialog && waiting() === 0, "the wait");
        server.stop();
        aug.answer();
        await expectSentinel(aug.run, "eidnara-aug");
        expect(screen.dialog).toBe(true);

        await server.start();
        await waitFor(() => !screen.dialog, "the closed dialog");
        expect(await cancels()).toEqual([]);
        expect(aug.session.promptAsync).toHaveBeenCalledTimes(1);

        // A dialog that is not of a wait stays where the socket opens anew.
        screen.dialog = true;
        server.stop();
        await waitFor(() => !isTuiConnected(SESSION), "the end of the server");
        await server.start();
        await waitFor(() => isTuiConnected(SESSION), "the terminal's next hello");
        expect(screen.dialog).toBe(true);
    });

    test("a cancel that comes behind the send ends nothing and no answer says that it did", async () => {
        const { directory } = await terminal(NOTHING_YET);
        const frames: RpcNotification[] = [];
        const own = { sessionId: SESSION, protocol: 2 };
        registerNotificationSink({ ...own, send: (frame) => frames.push(frame) });
        const others: RpcNotification[] = [];
        const other = { sessionId: "ses_other", protocol: 2 };
        registerNotificationSink({ ...other, send: (frame) => others.push(frame) });
        const cancel = async () => {
            const client = new EidnaraRpcClient(getEidnaraStorageDir(), directory);
            return client.call("cancel-augmentation", { id: frames[0]?.payload.id });
        };
        const aug = typeAug(cancel);
        aug.removeChild();
        aug.answer();
        await expectSentinel(aug.run, "eidnara-aug");
        await cancel();

        expect(aug.showToast).not.toHaveBeenCalled();
        expect(frames[0]?.payload).toMatchObject({ action: "show-wait-dialog", ...WAIT });
        expect(aug.session.promptAsync).toHaveBeenCalledTimes(1);
        expect(waiting()).toBe(0);
        // A terminal of another session gets an id and no word of the wait.
        const { id } = frames[0]?.payload ?? {};
        expect(others.map(({ payload }) => payload)).toEqual([{ action: "close-wait-dialog", id }]);
    });
});
