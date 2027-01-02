import { describe, expect, mock, spyOn, test } from "bun:test";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { invalidateToolPermissionDenied } from "./eidnara-reduce-availability";
import type { ContextUsageEntry } from "./event-handler";
import {
    createChatMessageHook,
    createEventHook,
    createToolExecuteAfterHook,
} from "./hook-handlers";
import * as moduleTransport from "./module-transport";

type TodoStateCall = { sessionId: string; stateJson: string; ownerMessageId: string };

function createForwardingHook(options?: {
    subagentSessions?: ReadonlySet<string>;
    client?: Parameters<typeof createToolExecuteAfterHook>[0]["client"];
}): { hook: ReturnType<typeof createToolExecuteAfterHook>; calls: TodoStateCall[] } {
    const calls: TodoStateCall[] = [];
    const hook = createToolExecuteAfterHook({
        subagentSessions: options?.subagentSessions ?? new Set(),
        client:
            options?.client ??
            ({
                app: { agents: async () => ({ data: [] }) },
                session: { get: async () => ({ data: {} }) },
            } as never),
        todoStateSet: async (input) => {
            calls.push(input);
        },
    });
    return { hook, calls };
}

describe("createToolExecuteAfterHook todo snapshots", () => {
    test("no forwarder means todo state is not captured", async () => {
        const hook = createToolExecuteAfterHook({
            subagentSessions: new Set(),
        });
        await expect(
            hook({
                tool: "todowrite",
                sessionID: "ses-no-forwarder",
                args: { todos: [{ id: "1", content: "x", status: "pending" }] },
            }),
        ).resolves.toBeUndefined();
    });
    test("permission-denied todowrite capture is refused, including lookalike calls", async () => {
        let denied = true;
        const client = {
            app: {
                agents: async () => ({
                    data: [
                        {
                            name: "build",
                            permission: { todowrite: denied ? "deny" : "allow" },
                        },
                    ],
                }),
            },
            session: {
                get: async () => ({ data: {} }),
            },
        } as never;
        const { hook, calls } = createForwardingHook({ client });

        // The hook forwards the input's agent; the SDK session payload carries none.
        await hook({
            tool: "todowrite",
            sessionID: "ses-denied-capture",
            agent: "build",
            args: {
                todos: [{ status: "pending", priority: "high", content: "Must not capture" }],
            },
        });
        expect(calls).toEqual([]);

        // A third-party lookalike is never accepted as a native todowrite capture.
        denied = false;
        invalidateToolPermissionDenied("ses-denied-capture");
        await hook({
            tool: "mcp_Todowrite",
            sessionID: "ses-denied-capture",
            agent: "build",
            args: {
                todos: [{ status: "pending", priority: "high", content: "Still refuse" }],
            },
        });
        expect(calls).toEqual([]);

        await hook({
            tool: "todowrite",
            sessionID: "ses-denied-capture",
            agent: "build",
            args: {
                todos: [{ status: "pending", priority: "high", content: "Capture now" }],
            },
        });
        expect(calls).toHaveLength(1);
        expect(calls[0]?.stateJson).toContain("Capture now");
    });

    test("a permission read that never settles suppresses capture within the deadline", async () => {
        const client = {
            app: { agents: () => new Promise<never>(() => {}) },
            session: { get: async () => ({ data: {} }) },
        } as never;
        const { hook, calls } = createForwardingHook({ client });

        const startedAt = performance.now();
        await hook({
            tool: "todowrite",
            sessionID: "ses-permission-hung",
            agent: "build",
            args: { todos: [{ status: "pending", priority: "high", content: "Must not capture" }] },
        });
        const elapsedMs = performance.now() - startedAt;

        expect(calls).toHaveLength(0);
        expect(elapsedMs).toBeGreaterThanOrEqual(1_500);
        expect(elapsedMs).toBeLessThan(10_000);
    });

    test("multiple todowrite calls forward each snapshot in order", async () => {
        const { hook, calls } = createForwardingHook();

        await hook({
            tool: "todowrite",
            sessionID: "ses-todo",
            args: { todos: [{ content: "First", status: "pending", priority: "low" }] },
        });
        await hook({
            tool: "todowrite",
            sessionID: "ses-todo",
            args: { todos: [{ content: "Second", status: "in_progress", priority: "high" }] },
        });

        expect(calls.map((call) => call.stateJson)).toEqual([
            '[{"content":"First","status":"pending","priority":"low"}]',
            '[{"content":"Second","status":"in_progress","priority":"high"}]',
        ]);
    });

    test("non-todowrite tools, subagent sessions, and foreign or malformed todo payloads are not forwarded", async () => {
        const refused: Array<{
            label: string;
            subagentSessions?: ReadonlySet<string>;
            input: Parameters<ReturnType<typeof createToolExecuteAfterHook>>[0];
        }> = [
            {
                label: "non-todowrite tool",
                input: {
                    tool: "read",
                    sessionID: "ses-other",
                    args: { todos: [{ content: "Nope", status: "pending", priority: "high" }] },
                },
            },
            {
                label: "subagent session",
                subagentSessions: new Set(["ses-sub"]),
                input: {
                    tool: "todowrite",
                    sessionID: "ses-sub",
                    args: { todos: [{ content: "Sub work", status: "pending", priority: "high" }] },
                },
            },
            {
                label: "foreign status",
                input: {
                    tool: "todowrite",
                    sessionID: "ses-foreign",
                    args: { todos: [{ content: "Third-party", status: "done" }] },
                },
            },
            {
                label: "missing todos",
                input: { tool: "todowrite", sessionID: "ses-malformed", args: {} },
            },
            {
                label: "non-array todos",
                input: {
                    tool: "todowrite",
                    sessionID: "ses-malformed",
                    args: { todos: { content: "Not an array", status: "pending" } },
                },
            },
            {
                label: "todo without status",
                input: {
                    tool: "todowrite",
                    sessionID: "ses-malformed",
                    args: { todos: [{ content: "Missing status" }] },
                },
            },
        ];

        for (const { label, subagentSessions, input } of refused) {
            const { hook, calls } = createForwardingHook({ subagentSessions });
            await hook(input);
            expect(calls, label).toEqual([]);
        }
    });
});

describe("createEventHook session openings", () => {
    test("notes that a session opens before the event handler settles, a fork's too, by the server's time and at no other event", () => {
        const opened = spyOn(moduleTransport, "noteSessionOpened").mockReturnValue(undefined);
        try {
            const hook = createEventHook({
                eventHandler: () => new Promise(() => {}),
                contextUsageMap: new BoundedSessionMap<ContextUsageEntry>(8),
                liveModelBySession: new Map(),
                variantBySession: new Map(),
                agentBySession: new Map(),
                sessionDirectoryBySession: new Map(),
                historyRefreshSessions: new Set(),
                deferredHistoryRefreshSessions: new Set(),
                systemPromptRefreshSessions: new Set(),
                pendingMaterializationSessions: new Set(),
                deferredMaterializationSessions: new Set(),
                lastHeuristicsTurnId: new Map(),
                client: undefined as never,
                protectedTags: 5,
            });
            const time = (created: unknown) => ({ time: { created } });
            for (const [type, sessionID, info] of [
                ["session.created", "ses_new", { id: "ses_new", ...time(1_000) }],
                ["session.updated", "ses_old", { id: "ses_old", ...time(1_001) }],
                ["session.created", "ses_fork", { id: "ses_fork", ...time(1_002) }],
                ["session.created", "ses_one", { id: "ses_two", ...time(1_003) }],
                ["session.created", "ses_untimed", { id: "ses_untimed", ...time("1004") }],
                ["session.created", "ses_bare", undefined],
            ] as const)
                void hook({ event: { type, properties: { sessionID, info } } });
            // Rejects an update as an opening: it comes in a session that this server did not make, too. Rejects the time
            // at which the event came, which can be behind the session's first message, and an event without a session's own.
            expect(opened.mock.calls).toEqual([
                ["ses_new", 1_000],
                ["ses_fork", 1_002],
            ]);
        } finally {
            opened.mockRestore();
        }
    });
});

describe("createEventHook question answers", () => {
    test("hands a question's part on before the event handler settles, and no other part", () => {
        const checkpointAnswers = mock((_part: unknown) => {});
        const hook = createEventHook({
            checkpointAnswers,
            eventHandler: () => new Promise(() => {}),
            contextUsageMap: new BoundedSessionMap<ContextUsageEntry>(8),
            liveModelBySession: new Map(),
            variantBySession: new Map(),
            agentBySession: new Map(),
            sessionDirectoryBySession: new Map(),
            historyRefreshSessions: new Set(),
            deferredHistoryRefreshSessions: new Set(),
            systemPromptRefreshSessions: new Set(),
            pendingMaterializationSessions: new Set(),
            deferredMaterializationSessions: new Set(),
            lastHeuristicsTurnId: new Map(),
            client: undefined as never,
            protectedTags: 5,
        });
        const update = (part: unknown) =>
            void hook({ event: { type: "message.part.updated", properties: { part } } });
        const part = { type: "tool", tool: "question", state: { status: "completed" } };
        update({ type: "tool", tool: "bash" });
        update({ type: "text", text: "question" });
        update(undefined);
        void hook({ event: { type: "message.part.updated" } });
        void hook({ event: { type: "message.updated", properties: { part } } });
        expect(checkpointAnswers).not.toHaveBeenCalled();
        update(part);
        expect(checkpointAnswers.mock.calls).toEqual([[part]]);
    });
});

describe("createEventHook live model tracking", () => {
    function makeAssistantEvent(
        sessionID: string,
        providerID: string,
        modelID: string,
        id = `msg-${Math.random().toString(36).slice(2)}`,
    ) {
        return {
            event: {
                type: "message.updated",
                properties: {
                    info: {
                        role: "assistant",
                        sessionID,
                        id,
                        providerID,
                        modelID,
                        finish: "stop",
                        tokens: { input: 1000, cache: { read: 0, write: 0 } },
                    },
                },
            },
        };
    }

    function makeHook(
        liveModelBySession: Map<string, { providerID: string; modelID: string }>,
        contextUsageMap = new BoundedSessionMap<ContextUsageEntry>(8),
    ) {
        const sessionDirectoryBySession = new Map<string, string>();
        const hook = createEventHook({
            eventHandler: async () => {},
            contextUsageMap,
            liveModelBySession,
            variantBySession: new Map(),
            agentBySession: new Map(),
            sessionDirectoryBySession,
            historyRefreshSessions: new Set(),
            deferredHistoryRefreshSessions: new Set(),
            systemPromptRefreshSessions: new Set(),
            pendingMaterializationSessions: new Set(),
            deferredMaterializationSessions: new Set(),
            lastHeuristicsTurnId: new Map(),
            client: undefined as never,
            protectedTags: 5,
        });
        return { hook, sessionDirectoryBySession };
    }

    test("records the latest assistant model per session across a mid-session switch", async () => {
        const sessionId = "ses-model-switch";
        const liveModelBySession = new Map<string, { providerID: string; modelID: string }>();
        const { hook } = makeHook(liveModelBySession);

        await hook(makeAssistantEvent(sessionId, "anthropic", "claude-small"));
        expect(liveModelBySession.get(sessionId)).toEqual({
            providerID: "anthropic",
            modelID: "claude-small",
        });

        await hook(makeAssistantEvent(sessionId, "anthropic", "claude-large"));
        expect(liveModelBySession.get(sessionId)).toEqual({
            providerID: "anthropic",
            modelID: "claude-large",
        });
    });

    test("an update to an older response does not move the live model off the newest response", async () => {
        const sessionId = "ses-model-older-edit";
        const liveModelBySession = new Map<string, { providerID: string; modelID: string }>();
        const contextUsageMap = new BoundedSessionMap<ContextUsageEntry>(8);
        contextUsageMap.set(sessionId, {
            usage: { percentage: 10, inputTokens: 10_000 },
            updatedAt: Date.now(),
            hasUsageTokens: true,
            messageID: "msg-9",
            model: { providerID: "anthropic", modelID: "claude-large" },
        });
        const { hook } = makeHook(liveModelBySession, contextUsageMap);

        await hook(makeAssistantEvent(sessionId, "anthropic", "claude-large", "msg-9"));
        await hook(makeAssistantEvent(sessionId, "anthropic", "claude-small", "msg-3"));
        expect(liveModelBySession.get(sessionId)).toEqual({
            providerID: "anthropic",
            modelID: "claude-large",
        });

        await hook(makeAssistantEvent(sessionId, "openai", "gpt", "msg-9z"));
        expect(liveModelBySession.get(sessionId)).toEqual({ providerID: "openai", modelID: "gpt" });
    });

    test("session.deleted clears the session's live state", async () => {
        const sessionId = "ses-deleted";
        const liveModelBySession = new Map<string, { providerID: string; modelID: string }>();
        const { hook, sessionDirectoryBySession } = makeHook(liveModelBySession);
        sessionDirectoryBySession.set(sessionId, "/tmp/project");

        await hook(makeAssistantEvent(sessionId, "anthropic", "claude-small"));
        await hook({
            event: { type: "session.deleted", properties: { info: { id: sessionId } } },
        });

        expect(liveModelBySession.has(sessionId)).toBe(false);
        expect(sessionDirectoryBySession.has(sessionId)).toBe(false);
    });
});

describe("createChatMessageHook live session tracking", () => {
    test("tracks model, variant, and agent per session", async () => {
        const liveModelBySession = new Map<string, { providerID: string; modelID: string }>();
        const variantBySession = new Map<string, string | undefined>();
        const agentBySession = new Map<string, string>();
        const hook = createChatMessageHook({
            liveModelBySession,
            variantBySession,
            agentBySession,
        });

        await hook({
            sessionID: "ses",
            variant: "low",
            agent: "build",
            model: { providerID: "anthropic", modelID: "claude" },
        });
        await hook({ sessionID: "ses", variant: "high" });

        expect(liveModelBySession.get("ses")).toEqual({
            providerID: "anthropic",
            modelID: "claude",
        });
        expect(variantBySession.get("ses")).toBe("high");
        expect(agentBySession.get("ses")).toBe("build");
    });
});
