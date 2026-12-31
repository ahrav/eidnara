import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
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
import {
    __resetNotificationStateForTests,
    __waitingAnswersForTests,
    answerSession,
    isTuiConnected,
    notifySession,
} from "../shared/rpc-notifications";
import { EidnaraRpcServer } from "../shared/rpc-server";
import { answerOf } from "../testing/command-answer";
import { TYPED_SENTENCE } from "../testing/updated-package";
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
let drawText: ReturnType<typeof spyOn>;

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
    drawText = spyOn(resultDialog, "ResultDialog").mockImplementation(recordText as never);
});

afterEach(() => {
    stopAll();
    _resetNotificationSocketStateForTesting();
    __resetNotificationStateForTests();
    drawText.mockRestore();
});

async function waitFor(condition: () => boolean, label: string): Promise<void> {
    for (const end = Date.now() + 5_000; Date.now() < end; await Bun.sleep(10))
        if (condition()) return;
    throw new Error(`Timed out waiting for ${label}`);
}

/**
 * The entry of the terminal plugin in a host that shows the session, over the real socket to a server
 * whose status details `read` gives. `screen.dialog` is whether the host has a dialog open. No dialog is
 * closed unless a test closes it.
 */
async function terminal(read: Read, toastDurationMs = 5_000) {
    const directory = mkdtempSync(join(tmpdir(), "eidnara-tui-answers-"));
    started.push(() => rmSync(directory, { recursive: true, force: true }));
    const server = new EidnaraRpcServer(getEidnaraStorageDir(), directory);
    server.handle("status-detail", read);
    server.handle("toast-duration", async () => ({ toastDurationMs }));
    await server.start();
    started.push(() => server.stop());

    const screen = { dialog: false, opened: 0 };
    const toasts: unknown[] = [];
    const palette: PaletteEntry[] = [];
    const disposers: Array<() => void> = [];
    const dialog = {
        get open() {
            return screen.dialog;
        },
        replace(render: () => unknown) {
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
    return { screen, toasts, openStatus };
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
            expect(lines).toEqual([UNCONFIRMED_DAEMON, TYPED_SENTENCE]);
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
