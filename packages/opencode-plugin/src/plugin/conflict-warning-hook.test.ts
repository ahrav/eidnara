import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { platform, tmpdir } from "node:os";
import { join } from "node:path";
import { closeReadOnlySessionDb } from "../hooks/context/read-session-db";
import {
    __ignoredNotificationTest,
    flushIgnoredMessages,
    sendIgnoredMessage,
} from "../hooks/context/send-session-notification";
import type { ConflictResult, ConflictWarning } from "../shared/conflict-detector";
import { formatConflictShort } from "../shared/conflict-detector";
import { AUTHORITY_PENDING_WARNING, ROOT_MISMATCH_WARNING } from "../shared/fold-authority-status";
import {
    __resetNotificationStateForTests,
    registerNotificationSink,
} from "../shared/rpc-notifications";
import { Database } from "../shared/sqlite";
import { closeQuietly } from "../shared/sqlite-helpers";
import {
    cleanupConflictWarnings,
    reconcileFoldAuthorityWarning,
    sendConflictWarning,
} from "./conflict-warning-hook";

const SESSION_ID = "ses_conflict_hook_test";
const REAL_TITLE = "Investigating the flaky cache";

let configHome: string;
let originalXdgConfigHome: string | undefined;
let directorySerial = 0;

/** Registers `sessionId` (default `SESSION_ID`) as the Desktop session for a
 *  fresh project directory, or for `options.directory` when a test rewrites
 *  the state for a directory it already seeded. */
function seedDesktopSession(
    options: { sidecarUrl?: string; sessionId?: string; directory?: string } = {},
): string {
    directorySerial += 1;
    const directory = options.directory ?? `/project/conflict-hook-${directorySerial}`;
    const stateDir = join(configHome, "ai.opencode.desktop");
    mkdirSync(stateDir, { recursive: true });
    const state: Record<string, string> = {
        "layout.page": JSON.stringify({
            lastProjectSession: { [directory]: { id: options.sessionId ?? SESSION_ID } },
        }),
    };
    if (options.sidecarUrl) {
        state.server = JSON.stringify({ currentSidecarUrl: options.sidecarUrl });
    }
    writeFileSync(join(stateDir, "opencode.global.dat"), JSON.stringify(state));
    return directory;
}

function titledClient() {
    const prompt = mock(async () => ({}));
    const get = mock(async () => ({ title: REAL_TITLE }));
    const messages = mock(async () => [
        {
            info: {
                role: "assistant",
                agent: "builder",
                model: { providerID: "anthropic", modelID: "claude-fable" },
                variant: "max",
            },
        },
    ]);
    return { client: { session: { prompt, get, messages } }, prompt };
}

const CONFLICT: ConflictResult = {
    disposition: "warn",
    reasons: ["another eidnara install is active"],
    unresolved: [],
} as unknown as ConflictResult;
/** As an earlier release wrote it, under which a conflict turned Eidnara off. */
const OLD_WARNING = "⚠️ Eidnara is disabled due to conflicting configuration:\n\n• another install";

// The Desktop state file location is platform-specific; only the Linux
// location is env-relocatable for an isolated test.
describe.if(platform() === "linux")(
    "conflict-warning senders route through sendIgnoredMessage",
    () => {
        beforeEach(() => {
            originalXdgConfigHome = process.env.XDG_CONFIG_HOME;
            configHome = join(tmpdir(), `conflict-hook-config-${Date.now()}-${directorySerial}`);
            process.env.XDG_CONFIG_HOME = configHome;
        });

        afterEach(() => {
            if (originalXdgConfigHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = originalXdgConfigHome;
            rmSync(configHome, { recursive: true, force: true });
            __ignoredNotificationTest.reset();
            __resetNotificationStateForTests();
        });

        it("defers the conflict warning while the assistant is mid-turn", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => true);
            const { client, prompt } = titledClient();

            await sendConflictWarning(client, directory, CONFLICT);

            expect(prompt).not.toHaveBeenCalled();
            expect(__ignoredNotificationTest.pendingTexts(SESSION_ID)).toHaveLength(1);
        });

        it("pins the session's agent, model, and variant onto the conflict warning", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const { client, prompt } = titledClient();

            await sendConflictWarning(client, directory, CONFLICT);

            expect(prompt).toHaveBeenCalledTimes(1);
            const input = prompt.mock.calls[0]?.[0] as {
                body: { agent?: string; model?: unknown; variant?: string };
            };
            expect(input.body.agent).toBe("builder");
            expect(input.body.model).toEqual({ providerID: "anthropic", modelID: "claude-fable" });
            expect(input.body.variant).toBe("max");
        });

        it("re-reads the Desktop state on every call so a reopened project targets its current session", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const { client, prompt } = titledClient();

            await sendConflictWarning(client, directory, CONFLICT);
            seedDesktopSession({ directory, sessionId: "ses_conflict_hook_reopened" });
            await sendConflictWarning(client, directory, CONFLICT);

            expect(prompt).toHaveBeenCalledTimes(2);
            const sessionIds = prompt.mock.calls.map(
                (call) => (call[0] as { path: { id: string } }).path.id,
            );
            expect(sessionIds).toEqual([SESSION_ID, "ses_conflict_hook_reopened"]);
        });

        it("does not persist a second warning while one is already in the session", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const prompt = mock(async () => ({}));
            const client = {
                session: {
                    prompt,
                    get: mock(async () => ({ title: REAL_TITLE })),
                    messages: mock(async () => [
                        {
                            info: { id: "msg_warning", role: "user" },
                            parts: [
                                {
                                    type: "text",
                                    text: formatConflictShort(CONFLICT),
                                    ignored: true,
                                },
                            ],
                        },
                    ]),
                },
            };

            await sendConflictWarning(client, directory, CONFLICT);

            expect(prompt).not.toHaveBeenCalled();
        });

        it("recognizes a persisted configuration warning as an existing conflict warning", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const prompt = mock(async () => ({}));
            const warning = {
                ...CONFLICT,
                disposition: "warn",
            } as unknown as ConflictResult;
            const client = {
                session: {
                    prompt,
                    get: mock(async () => ({ title: REAL_TITLE })),
                    messages: mock(async () => [
                        {
                            info: { id: "msg_warning", role: "user" },
                            parts: [
                                {
                                    type: "text",
                                    text: formatConflictShort(warning),
                                    ignored: true,
                                },
                            ],
                        },
                    ]),
                },
            };

            await sendConflictWarning(client, directory, warning);

            expect(prompt).not.toHaveBeenCalled();
        });

        it("replaces a warning that an earlier release left instead of keeping both", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const deletedUrls: string[] = [];
            const proxies: unknown[] = [];
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                input: string | URL | Request,
                init?: { proxy?: unknown },
            ) => {
                deletedUrls.push(String(input));
                proxies.push(init?.proxy);
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            const warning = {
                ...CONFLICT,
                disposition: "warn",
                reasons: ["no fold authority"],
            } as unknown as ConflictResult;
            try {
                const prompt = mock(async () => ({}));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages: mock(async () => [
                            {
                                info: { id: "msg_disabled", role: "user" },
                                parts: [
                                    {
                                        type: "text",
                                        text: OLD_WARNING,
                                        ignored: true,
                                    },
                                ],
                            },
                        ]),
                    },
                };

                await sendConflictWarning(client, directory, warning, "http://127.0.0.1:1");

                expect(deletedUrls).toEqual([
                    `http://127.0.0.1:1/session/${SESSION_ID}/message/msg_disabled`,
                ]);
                expect(proxies).toEqual([false]);
                expect(prompt).toHaveBeenCalledTimes(1);
            } finally {
                fetchSpy.mockRestore();
            }
        });

        // Rejects a second look whose cause nobody hears of, and two warnings where the first one still waits.
        it("a warning takes the place of one with another cause, of this start or an earlier one, and of no live one", async () => {
            const directory = seedDesktopSession();
            const deletedUrls: string[] = [];
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                input: string,
            ) => {
                deletedUrls.push(String(input));
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            const second = {
                ...CONFLICT,
                disposition: "warn",
                reasons: ["the second cause"],
            } as const;
            const first = { ...second, reasons: ["the first cause"] };
            const url = "http://127.0.0.1:1";
            try {
                __ignoredNotificationTest.setMidTurnDetector(() => true);
                const { client } = titledClient();
                const live = formatConflictShort({
                    ...second,
                    reasons: [AUTHORITY_PENDING_WARNING],
                } as never);
                await sendIgnoredMessage(client, SESSION_ID, live, {}, true);
                const pending = () => __ignoredNotificationTest.pendingTexts(SESSION_ID);
                await sendConflictWarning(client, directory, first as never, url);
                const [, before] = pending();
                await sendConflictWarning(client, directory, second as never, url);
                const [stays, waits, ...others] = pending();
                expect([stays, before?.includes("the first cause"), others]).toEqual([
                    live,
                    true,
                    [],
                ]);
                expect(waits).toContain("the second cause");
                // A third look finds no conflict any more.
                await cleanupConflictWarnings(client, directory, url);
                expect(pending()).toEqual([live]);

                __ignoredNotificationTest.reset();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const prompt = mock(async (_: unknown) => ({}));
                const standing = (id: string, text?: string) => ({
                    info: { id, role: "user" },
                    parts: [{ type: "text", text, ignored: true }],
                });
                const stands = [standing("msg_live", live), standing("msg_first", before)];
                const get = mock(async () => ({ title: REAL_TITLE }));
                const messages = mock(async () => stands);
                const shown = { session: { prompt, get, messages } };
                // The same cause once more writes nothing, and nothing can take a message out without the server's address.
                await sendConflictWarning(shown, directory, first as never, url);
                await sendConflictWarning(shown, directory, second as never);
                expect([deletedUrls, prompt.mock.calls]).toEqual([[], []]);
                await sendConflictWarning(shown, directory, second as never, url);
                expect(deletedUrls).toEqual([`${url}/session/${SESSION_ID}/message/msg_first`]);
                expect(JSON.stringify(prompt.mock.calls)).toContain("the second cause");
            } finally {
                fetchSpy.mockRestore();
            }
        });

        it("persists the conflict warning even when a TUI is connected", async () => {
            // cleanupConflictWarnings deletes the persisted warning row when
            // the conflict is resolved; a toast would leave nothing to clean
            // and vanish after five seconds despite the blocking state.
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const toasts: unknown[] = [];
            const unregister = registerNotificationSink({
                sessionId: SESSION_ID,
                protocol: 2,
                send: (notification) => toasts.push(notification),
            });
            try {
                const { client, prompt } = titledClient();
                await sendConflictWarning(client, directory, CONFLICT);
                expect(prompt).toHaveBeenCalledTimes(1);
                expect(toasts).toHaveLength(0);
            } finally {
                unregister();
            }
        });

        it("routes the enabled confirmation to the TUI toast when a TUI is connected", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warningText = OLD_WARNING;
            const toasts: unknown[] = [];
            const unregister = registerNotificationSink({
                sessionId: SESSION_ID,
                protocol: 2,
                send: (notification) => toasts.push(notification),
            });
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation(
                (async () => new Response("{}", { status: 200 })) as unknown as typeof fetch,
            );
            try {
                const prompt = mock(async () => ({}));
                const messages = mock(async () => ({
                    data: [
                        {
                            info: { id: "msg_warning", role: "user" },
                            parts: [{ type: "text", text: warningText, ignored: true }],
                        },
                    ],
                }));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                await cleanupConflictWarnings(client, directory, "http://127.0.0.1:1");

                expect(prompt).not.toHaveBeenCalled();
                expect(toasts).toHaveLength(1);
            } finally {
                unregister();
                fetchSpy.mockRestore();
            }
        });

        it("deletes a warning that later user and assistant turns have buried", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warningText = OLD_WARNING;
            const deletedUrls: string[] = [];
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                input: string | URL | Request,
            ) => {
                deletedUrls.push(String(input));
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            try {
                const prompt = mock(async () => ({}));
                // The SDK returns the bare array when the client is built with
                // `responseStyle: "data"`; the hook must read that shape too.
                const messages = mock(async () => [
                    {
                        info: { id: "msg_warning", role: "user" },
                        parts: [{ type: "text", text: warningText, ignored: true }],
                    },
                    {
                        info: { id: "msg_user", role: "user" },
                        parts: [{ type: "text", text: "carry on without eidnara" }],
                    },
                    {
                        info: { id: "msg_assistant", role: "assistant" },
                        parts: [{ type: "text", text: "sure" }],
                    },
                ]);
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                await cleanupConflictWarnings(client, directory, "http://127.0.0.1:1");

                expect(deletedUrls).toEqual([
                    `http://127.0.0.1:1/session/${SESSION_ID}/message/msg_warning`,
                ]);
                // The enabled confirmation persists when no TUI is connected.
                expect(prompt).toHaveBeenCalledTimes(1);
            } finally {
                fetchSpy.mockRestore();
            }
        });

        it("finds a warning buried under more than the SDK window through OpenCode's database", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warningText = formatConflictShort(CONFLICT);
            const dataHome = mkdtempSync(join(tmpdir(), "conflict-hook-data-"));
            const originalXdgDataHome = process.env.XDG_DATA_HOME;
            const dbPath = join(dataHome, "opencode", "opencode.db");
            mkdirSync(join(dataHome, "opencode"), { recursive: true });
            const db = new Database(dbPath);
            db.exec(`
                CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, time_created INTEGER NOT NULL, data TEXT NOT NULL);
                CREATE TABLE part (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, message_id TEXT NOT NULL, data TEXT NOT NULL);
            `);
            const insertMessage = db.prepare(
                "INSERT INTO message (id, session_id, time_created, data) VALUES (?, ?, ?, ?)",
            );
            const insertPart = db.prepare(
                "INSERT INTO part (id, session_id, message_id, data) VALUES (?, ?, ?, ?)",
            );
            // A malformed row elsewhere in the session must not abort the scan.
            insertMessage.run("msg_bad", SESSION_ID, 0, "{not json");
            insertPart.run("prt_bad", SESSION_ID, "msg_bad", "{not json");
            insertMessage.run("msg_warning", SESSION_ID, 1, JSON.stringify({ role: "user" }));
            insertPart.run(
                "prt_warning",
                SESSION_ID,
                "msg_warning",
                JSON.stringify({ type: "text", text: warningText, ignored: true }),
            );
            // A real user message that merely mentions the marker text keeps a non-ignored part and must survive.
            insertMessage.run("msg_quote", SESSION_ID, 2, JSON.stringify({ role: "user" }));
            insertPart.run(
                "prt_quote",
                SESSION_ID,
                "msg_quote",
                JSON.stringify({ type: "text", text: warningText }),
            );
            for (let index = 0; index < 60; index += 1) {
                insertMessage.run(
                    `msg_later_${index}`,
                    SESSION_ID,
                    10 + index,
                    JSON.stringify({ role: index % 2 === 0 ? "user" : "assistant" }),
                );
                insertPart.run(
                    `prt_later_${index}`,
                    SESSION_ID,
                    `msg_later_${index}`,
                    JSON.stringify({ type: "text", text: `turn ${index}` }),
                );
            }
            closeQuietly(db);
            process.env.XDG_DATA_HOME = dataHome;

            const deletedUrls: string[] = [];
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                input: string | URL | Request,
            ) => {
                deletedUrls.push(String(input));
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            const messages = mock(async () => []);
            try {
                const client = {
                    session: {
                        prompt: mock(async () => ({})),
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                await cleanupConflictWarnings(client, directory, "http://127.0.0.1:1");

                // The SDK mock returns no messages, so only the database scan can have found the warning.
                expect(deletedUrls).toEqual([
                    `http://127.0.0.1:1/session/${SESSION_ID}/message/msg_warning`,
                ]);
            } finally {
                fetchSpy.mockRestore();
                closeReadOnlySessionDb();
                if (originalXdgDataHome === undefined) delete process.env.XDG_DATA_HOME;
                else process.env.XDG_DATA_HOME = originalXdgDataHome;
                rmSync(dataHome, { recursive: true, force: true });
            }
        });

        it("skips the enabled confirmation while a warning row survives a failed DELETE", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warningText = formatConflictShort(CONFLICT);
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation(
                (async () => new Response("nope", { status: 500 })) as unknown as typeof fetch,
            );
            try {
                const prompt = mock(async () => ({}));
                const messages = mock(async () => ({
                    data: [
                        {
                            info: { id: "msg_warning", role: "user" },
                            parts: [{ type: "text", text: warningText, ignored: true }],
                        },
                    ],
                }));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                await cleanupConflictWarnings(client, directory, "http://127.0.0.1:1");

                expect(fetchSpy).toHaveBeenCalledTimes(1);
                expect(prompt).not.toHaveBeenCalled();
            } finally {
                fetchSpy.mockRestore();
            }
        });

        it("deletes a resolved configuration warning without announcing a re-enable", async () => {
            // A `warn` disposition keeps the plugin enabled, so cleanup clears its
            // message silently.
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warning = { ...CONFLICT, disposition: "warn" } as unknown as ConflictResult;
            const deletedUrls: string[] = [];
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                input: string | URL | Request,
            ) => {
                deletedUrls.push(String(input));
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            try {
                const prompt = mock(async () => ({}));
                const messages = mock(async () => ({
                    data: [
                        {
                            info: { id: "msg_warning", role: "user" },
                            parts: [
                                { type: "text", text: formatConflictShort(warning), ignored: true },
                            ],
                        },
                    ],
                }));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                await cleanupConflictWarnings(client, directory, "http://127.0.0.1:1");

                expect(deletedUrls).toEqual([
                    `http://127.0.0.1:1/session/${SESSION_ID}/message/msg_warning`,
                ]);
                expect(prompt).not.toHaveBeenCalled();
            } finally {
                fetchSpy.mockRestore();
            }
        });

        it("issues every warning DELETE concurrently so one stalled endpoint costs one timeout", async () => {
            const directory = seedDesktopSession();
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warningText = OLD_WARNING;
            const warningCount = 5;
            let inFlight = 0;
            let peakInFlight = 0;
            let release: () => void = () => {};
            const gate = new Promise<void>((resolve) => {
                release = resolve;
            });
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async () => {
                inFlight += 1;
                peakInFlight = Math.max(peakInFlight, inFlight);
                await gate;
                inFlight -= 1;
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            try {
                const prompt = mock(async () => ({}));
                const messages = mock(async () => ({
                    data: Array.from({ length: warningCount }, (_, i) => ({
                        info: { id: `msg_warning_${i}`, role: "user" },
                        parts: [{ type: "text", text: warningText, ignored: true }],
                    })),
                }));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                const cleanup = cleanupConflictWarnings(client, directory, "http://127.0.0.1:1");
                for (let i = 0; i < 10 && inFlight < warningCount; i++) {
                    await new Promise((resolve) => setTimeout(resolve, 0));
                }
                expect(peakInFlight).toBe(warningCount);
                release();
                await cleanup;

                expect(fetchSpy).toHaveBeenCalledTimes(warningCount);
                expect(prompt).toHaveBeenCalledTimes(1);
            } finally {
                fetchSpy.mockRestore();
            }
        });

        it("falls back to the Desktop sidecar URL when no serverUrl is supplied", async () => {
            const directory = seedDesktopSession({ sidecarUrl: "http://127.0.0.1:4096" });
            __ignoredNotificationTest.setMidTurnDetector(() => false);
            const warningText = formatConflictShort(CONFLICT);
            const deletedUrls: string[] = [];
            const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                input: string | URL | Request,
            ) => {
                deletedUrls.push(String(input));
                return new Response("{}", { status: 200 });
            }) as unknown as typeof fetch);
            try {
                const prompt = mock(async () => ({}));
                const messages = mock(async () => ({
                    data: [
                        {
                            info: { id: "msg_warning", role: "user" },
                            parts: [{ type: "text", text: warningText, ignored: true }],
                        },
                    ],
                }));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages,
                    },
                };

                await cleanupConflictWarnings(client, directory);

                expect(deletedUrls).toEqual([
                    `http://127.0.0.1:4096/session/${SESSION_ID}/message/msg_warning`,
                ]);
            } finally {
                fetchSpy.mockRestore();
            }
        });

        describe("live fold-authority warnings", () => {
            const SERVER = "http://127.0.0.1:1";
            const POLLED = "ses_polled";
            const warn = (reason: string): ConflictWarning => ({
                disposition: "warn",
                reasons: [reason],
                unresolved: [],
            });
            const SIBLING = warn(`${AUTHORITY_PENDING_WARNING}. another binding is open`);
            const LATER_BIND = warn(`${AUTHORITY_PENDING_WARNING}. it applies at the next bind`);
            const MISMATCH = warn(
                `${ROOT_MISMATCH_WARNING}: the daemon reads /a and this plugin reads /b`,
            );
            const STARTUP = warn("no fold authority");

            function sessionWith(texts: Record<string, string>) {
                const prompt = mock(async () => ({}));
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages: mock(async () =>
                            Object.entries(texts).map(([id, text]) => ({
                                info: { id, role: "user" },
                                parts: [{ type: "text", text, ignored: true }],
                            })),
                        ),
                    },
                };
                return { client, prompt };
            }

            function recordDeletes() {
                const deletedUrls: string[] = [];
                const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                    input: string | URL | Request,
                ) => {
                    deletedUrls.push(String(input));
                    return new Response("{}", { status: 200 });
                }) as unknown as typeof fetch);
                return { deletedUrls, restore: () => fetchSpy.mockRestore() };
            }

            const sentTexts = (prompt: ReturnType<typeof mock>) =>
                prompt.mock.calls.map(
                    (call) =>
                        (call[0] as { body: { parts: Array<{ text: string }> } }).body.parts[0]
                            ?.text,
                );

            it("replaces a live warning whose text changed instead of keeping the stale one", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const { client, prompt } = sessionWith({ msg_old: formatConflictShort(SIBLING) });
                const deletes = recordDeletes();
                try {
                    await reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        LATER_BIND,
                        SERVER,
                    );

                    expect(deletes.deletedUrls).toEqual([
                        `${SERVER}/session/${POLLED}/message/msg_old`,
                    ]);
                    expect(sentTexts(prompt)).toEqual([formatConflictShort(LATER_BIND)]);
                } finally {
                    deletes.restore();
                }
            });

            it("deletes the live warning once the conflict clears", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const { client, prompt } = sessionWith({ msg_old: formatConflictShort(MISMATCH) });
                const deletes = recordDeletes();
                try {
                    await reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        undefined,
                        SERVER,
                    );

                    expect(deletes.deletedUrls).toEqual([
                        `${SERVER}/session/${POLLED}/message/msg_old`,
                    ]);
                    expect(prompt).not.toHaveBeenCalled();
                } finally {
                    deletes.restore();
                }
            });

            it("keeps an identical live warning without sending it again", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const { client, prompt } = sessionWith({ msg_same: formatConflictShort(SIBLING) });
                const deletes = recordDeletes();
                try {
                    await reconcileFoldAuthorityWarning(client, directory, POLLED, SIBLING, SERVER);

                    expect(deletes.deletedUrls).toEqual([]);
                    expect(prompt).not.toHaveBeenCalled();
                } finally {
                    deletes.restore();
                }
            });

            it("leaves a startup warning in place and still delivers the live warning", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const { client, prompt } = sessionWith({
                    msg_startup: formatConflictShort(STARTUP),
                });
                const deletes = recordDeletes();
                try {
                    await reconcileFoldAuthorityWarning(client, directory, POLLED, SIBLING, SERVER);

                    expect(deletes.deletedUrls).toEqual([]);
                    expect(sentTexts(prompt)).toEqual([formatConflictShort(SIBLING)]);
                } finally {
                    deletes.restore();
                }
            });

            it("drops a warning still queued behind an active turn once the conflict clears", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => true);
                const { client } = sessionWith({});
                const deletes = recordDeletes();
                try {
                    await reconcileFoldAuthorityWarning(client, directory, POLLED, SIBLING, SERVER);
                    expect(__ignoredNotificationTest.pendingTexts(POLLED)).toEqual([
                        formatConflictShort(SIBLING),
                    ]);

                    await reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        LATER_BIND,
                        SERVER,
                    );
                    expect(__ignoredNotificationTest.pendingTexts(POLLED)).toEqual([
                        formatConflictShort(LATER_BIND),
                    ]);

                    await reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        undefined,
                        SERVER,
                    );
                    expect(__ignoredNotificationTest.pendingTexts(POLLED)).toEqual([]);
                    expect(deletes.deletedUrls).toEqual([]);
                } finally {
                    deletes.restore();
                }
            });

            it("serializes reconciliations so a slower warning poll cannot outlive a later clean poll", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                let releaseFirstLookup = (): void => {};
                const firstLookup = new Promise<void>((resolve) => {
                    releaseFirstLookup = resolve;
                });
                let lookups = 0;
                // A stateful session: a prompt persists a message, a DELETE removes it.
                const stored = new Map<string, string>();
                const prompt = mock(async (input: { body: { parts: Array<{ text: string }> } }) => {
                    stored.set(`msg_${stored.size + 1}`, input.body.parts[0]?.text ?? "");
                    return {};
                });
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => ({ title: REAL_TITLE })),
                        messages: mock(async () => {
                            lookups += 1;
                            if (lookups === 1) await firstLookup;
                            return [...stored].map(([id, text]) => ({
                                info: { id, role: "user" },
                                parts: [{ type: "text", text, ignored: true }],
                            }));
                        }),
                    },
                };
                const fetchSpy = spyOn(globalThis, "fetch").mockImplementation((async (
                    input: string | URL | Request,
                ) => {
                    stored.delete(String(input).split("/").at(-1) ?? "");
                    return new Response("{}", { status: 200 });
                }) as unknown as typeof fetch);
                try {
                    const warningPoll = reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        SIBLING,
                        SERVER,
                    );
                    const cleanPoll = reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        undefined,
                        SERVER,
                    );
                    await Promise.race([cleanPoll, new Promise((r) => setTimeout(r, 50))]);
                    releaseFirstLookup();
                    await Promise.all([warningPoll, cleanPoll]);

                    expect([...stored.values()]).toEqual([]);
                    expect(__ignoredNotificationTest.pendingTexts(POLLED)).toEqual([]);
                } finally {
                    fetchSpy.mockRestore();
                }
            });

            it("drops a warning the idle flush already holds once a clean poll clears it", async () => {
                const directory = seedDesktopSession();
                let midTurn = true;
                __ignoredNotificationTest.setMidTurnDetector(() => midTurn);
                let releaseTitleRead = (): void => {};
                const titleRead = new Promise<void>((resolve) => {
                    releaseTitleRead = resolve;
                });
                const stored = new Map<string, string>();
                const prompt = mock(async (input: { body: { parts: Array<{ text: string }> } }) => {
                    stored.set(`msg_${stored.size + 1}`, input.body.parts[0]?.text ?? "");
                    return {};
                });
                const client = {
                    session: {
                        prompt,
                        get: mock(async () => {
                            await titleRead;
                            return { title: REAL_TITLE };
                        }),
                        messages: mock(async () =>
                            [...stored].map(([id, text]) => ({
                                info: { id, role: "user" },
                                parts: [{ type: "text", text, ignored: true }],
                            })),
                        ),
                    },
                };
                const deletes = recordDeletes();
                try {
                    await reconcileFoldAuthorityWarning(client, directory, POLLED, SIBLING, SERVER);
                    expect(__ignoredNotificationTest.pendingTexts(POLLED)).toHaveLength(1);

                    midTurn = false;
                    const flush = flushIgnoredMessages(POLLED);
                    await new Promise((r) => setTimeout(r, 10));
                    await reconcileFoldAuthorityWarning(
                        client,
                        directory,
                        POLLED,
                        undefined,
                        SERVER,
                    );
                    releaseTitleRead();
                    await flush;

                    expect([...stored.values()]).toEqual([]);
                    expect(__ignoredNotificationTest.pendingTexts(POLLED)).toEqual([]);
                } finally {
                    deletes.restore();
                }
            });

            it("keeps a live warning through the startup cleanup", async () => {
                const directory = seedDesktopSession({ sessionId: POLLED });
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const { client } = sessionWith({
                    msg_live: formatConflictShort(SIBLING),
                    msg_stale: formatConflictShort(STARTUP),
                });
                const deletes = recordDeletes();
                try {
                    await cleanupConflictWarnings(client, directory, SERVER);

                    expect(deletes.deletedUrls).toEqual([
                        `${SERVER}/session/${POLLED}/message/msg_stale`,
                    ]);
                } finally {
                    deletes.restore();
                }
            });

            it("does not let a live warning suppress the startup warning", async () => {
                const directory = seedDesktopSession();
                __ignoredNotificationTest.setMidTurnDetector(() => false);
                const { client, prompt } = sessionWith({ msg_live: formatConflictShort(SIBLING) });

                await sendConflictWarning(client, directory, STARTUP);

                expect(sentTexts(prompt)).toEqual([formatConflictShort(STARTUP)]);
            });
        });
    },
);
