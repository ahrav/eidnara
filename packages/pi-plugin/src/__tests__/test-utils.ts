import type { ContextEvent, ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
    KernelClient,
    type KernelClientResolver,
    TokenCache,
} from "@eidnara/opencode/shared/kernel-client";
import {
    FakeKernel,
    FakeKernelTransport,
} from "@eidnara/opencode/shared/kernel-client-testing/fake-kernel";

export type PiMessage = ContextEvent["messages"][number];

export function userMessage(
    content:
        | string
        | Array<{ type: "text"; text: string } | { type: "image"; data: string; mimeType: string }>,
    timestamp = 1,
): PiMessage {
    return { role: "user", content, timestamp } as PiMessage;
}

export function assistantMessage(
    text: string,
    timestamp = 2,
    extra: Partial<Record<string, unknown>> = {},
): PiMessage {
    return {
        role: "assistant",
        content: [{ type: "text", text }],
        api: "test-api",
        provider: "test-provider",
        model: "test-model",
        usage: {
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 0,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
        stopReason: "stop",
        timestamp,
        ...extra,
    } as PiMessage;
}

export function assistantToolCall(
    id: string,
    name: string,
    args: Record<string, unknown> = {},
    timestamp = 2,
): PiMessage {
    return {
        role: "assistant",
        content: [{ type: "toolCall", id, name, arguments: args }],
        api: "test-api",
        provider: "test-provider",
        model: "test-model",
        usage: {},
        stopReason: "stop",
        timestamp,
    } as PiMessage;
}

export function toolResultMessage(toolCallId: string, text: string, timestamp = 3): PiMessage {
    return {
        role: "toolResult",
        toolCallId,
        toolName: "Read",
        content: [{ type: "text", text }],
        isError: false,
        timestamp,
    } as PiMessage;
}

export function textOf(message: PiMessage | undefined): string {
    if (!message) return "";
    const content = (message as { content?: unknown }).content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return content
        .filter((part): part is { type: "text"; text: string } => {
            return (
                typeof part === "object" &&
                part !== null &&
                (part as { type?: unknown }).type === "text" &&
                typeof (part as { text?: unknown }).text === "string"
            );
        })
        .map((part) => part.text)
        .join("");
}

/** `recordingSelect` creates a test double for `ctx.ui.select`. */
export function recordingSelect(answer: (options: string[]) => string | undefined) {
    const questions: Array<{
        title: string;
        options: string[];
        opts?: { signal?: AbortSignal; blockedKind?: string };
    }> = [];
    const select = async (
        title: string,
        options: string[],
        opts?: { signal?: AbortSignal; blockedKind?: string },
    ) => {
        questions.push({ title, options, opts });
        return answer(options);
    };
    return { select, questions };
}

export const INVOCATION_INTERRUPTS: ReadonlyArray<
    readonly [
        reason: string,
        interrupt: (lifetime: AbortController, session: { id: string }) => void,
    ]
> = [
    ["the runtime is shutting down", (lifetime) => lifetime.abort()],
    [
        "the invoking session is no longer current",
        (_lifetime, session) => {
            session.id = "ses-2";
        },
    ],
];

export function createFakePi() {
    const handlers = new Map<string, (...args: never[]) => unknown>();
    const commands = new Map<string, unknown>();
    const sentMessages: string[] = [];
    return {
        pi: {
            on: (event: string, handler: (...args: never[]) => unknown) => {
                handlers.set(event, handler);
            },
            registerCommand: (name: string, command: unknown) => {
                commands.set(name, command);
            },
            sendUserMessage: (message: string) => {
                sentMessages.push(message);
            },
        },
        handlers,
        commands,
        sentMessages,
    };
}

export function fakeContext(
    sessionId = "ses-test",
    cwd = process.cwd(),
    entryIds: string[] = ["entry-1"],
    /**
     */
    messages?: PiMessage[],
) {
    return {
        cwd,
        hasUI: true,
        signal: new AbortController().signal,
        ui: { notify: () => undefined },
        sessionManager: {
            getSessionId: () => sessionId,
            getBranch: () =>
                entryIds.map((id, index) => ({
                    type: "message",
                    id,
                    message: messages?.[index] ?? userMessage("", index + 1),
                })),
        },
        getContextUsage: () => ({ tokens: 0, percent: 0, contextWindow: 100_000 }),
    };
}

/**
 * Registration-counting Pi fake: every register/emit surface records its
 * name into a list, so a test can assert that a second init registered
 * NOTHING (no duplicate tools, events, commands, timers, or watchers). The
 * `on` recorder is the key seam for the init latch: a second init that no-ops
 * must not register any event handlers, because those handlers would wire
 * timers / background scans.
 */
export function createCountingPi() {
    const events: string[] = [];
    const tools: string[] = [];
    const flags: string[] = [];
    const commands: string[] = [];
    const commandDefinitions = new Map<string, unknown>();
    const entryRenderers: string[] = [];
    const handlers = new Map<string, (...args: never[]) => unknown>();
    const allHandlers = new Map<string, Array<(...args: never[]) => unknown>>();
    const pi = {
        on: (event: string, handler: (...args: never[]) => unknown) => {
            events.push(event);
            handlers.set(event, handler);
            allHandlers.set(event, [...(allHandlers.get(event) ?? []), handler]);
        },
        registerTool: (tool: { name?: string }) => {
            tools.push(tool.name ?? "<unnamed>");
        },
        registerFlag: (name: string) => {
            flags.push(name);
        },
        registerCommand: (name: string, definition: unknown) => {
            commands.push(name);
            commandDefinitions.set(name, definition);
        },
        registerEntryRenderer: (customType: string) => {
            entryRenderers.push(customType);
        },
        appendEntry: () => undefined,
        sendMessage: () => undefined,
        sendUserMessage: () => undefined,
    } as unknown as ExtensionAPI;
    return {
        pi,
        events,
        tools,
        flags,
        commands,
        commandDefinitions,
        entryRenderers,
        handlers,
        allHandlers,
    };
}

/** A kernel client resolver over an in-memory fake; `transport.calls` records every round trip. */
export function fakeKernelResolver(kernel = new FakeKernel()): {
    kernel: FakeKernel;
    transport: FakeKernelTransport;
    tokens: TokenCache;
    kernelClient: KernelClientResolver;
} {
    const transport = new FakeKernelTransport(kernel);
    const tokens = new TokenCache();
    return {
        kernel,
        transport,
        tokens,
        kernelClient: ({ sessionId, projectRoot }) =>
            new KernelClient({
                transport,
                enabled: true,
                sessionId,
                projectRoot,
                tokens,
            }),
    };
}
