import { dirname } from "node:path";
import {
    type FauxResponseStep,
    fauxAssistantMessage,
    fauxProvider,
    getCurrentSystemPrompt,
    InMemoryCredentialStore,
} from "@earendil-works/pi-ai";
import {
    type AgentSession,
    createAgentSession,
    DefaultResourceLoader,
    type ExtensionFactory,
    type ExtensionUIContext,
    ModelRegistry,
    ModelRuntime,
    SessionManager,
    type SessionStartEvent,
    SettingsManager,
} from "@earendil-works/pi-coding-agent";

export interface TestAgentSession {
    session: AgentSession;
    modelRuntime: ModelRuntime;
    sessionManager: SessionManager;
    /** Every provider request the faux model answered: its messages and system prompt. */
    requests: { messages: unknown[]; systemPrompt: string | undefined }[];
    respond(steps: FauxResponseStep[]): void;
    dispose(): Promise<void>;
}

/**
 * Opens a session file for a test. Without a `sessionDir`, Pi 1.8 puts the sessions an opened
 * manager creates (`/new`, `/fork`, `/clone`) in the default directory of the session's cwd under
 * the agent directory (`PI_CODING_AGENT_DIR`, or `~/.pi/agent`). The file's own folder is passed,
 * so those sessions stay beside the file in the test's directory. Reading the file is the same
 * either way.
 */
export function openSessionFile(path: string, cwd: string): SessionManager {
    return SessionManager.open(path, dirname(path), cwd);
}

export async function createTestAgentSession(args: {
    cwd: string;
    extensionFactories: ExtensionFactory[];
    additionalModelId?: string;
    /** The window of the additional model; that of the first when unset. */
    additionalContextWindow?: number;
    sessionManager?: SessionManager;
    contextWindow?: number;
    /** Selects a virtual model that declares this window and routes to the first model. */
    virtualWindow?: number;
    settings?: Record<string, unknown>;
    /** Tool names to enable; none when unset. */
    tools?: string[];
    /** How many requests the faux model answers and records; 256 when unset. */
    answers?: number;
    tokenSize?: { min?: number; max?: number };
    tokensPerSecond?: number;
    /** The start as the extensions hear it, `type` apart; a `startup` when unset. */
    startEvent?: Omit<SessionStartEvent, "type">;
    /** The interface the extensions see, as in Pi's TUI; the session has none when unset. */
    ui?: Pick<ExtensionUIContext, "notify"> &
        Partial<Pick<ExtensionUIContext, "setStatus" | "setWidget" | "custom" | "select">>;
}): Promise<TestAgentSession> {
    const faux = fauxProvider({
        provider: "faux",
        models: ["faux-model", ...(args.additionalModelId ? [args.additionalModelId] : [])].map(
            (id, index) => ({
                id,
                contextWindow:
                    (index > 0 ? args.additionalContextWindow : undefined) ??
                    args.contextWindow ??
                    200_000,
                maxTokens: 8_192,
            }),
        ),
        ...(args.tokenSize ? { tokenSize: args.tokenSize } : {}),
        ...(args.tokensPerSecond ? { tokensPerSecond: args.tokensPerSecond } : {}),
    });
    const requests: { messages: unknown[]; systemPrompt: string | undefined }[] = [];
    const script: FauxResponseStep[] = [];
    const answer: FauxResponseStep = (context) => {
        // The provider context carries the system prompt as a system message; a request records
        // the conversation without it and the prompt beside it.
        requests.push({
            messages: structuredClone(
                context.messages.filter((message) => message.role !== "system"),
            ),
            systemPrompt: getCurrentSystemPrompt(context.messages),
        });
        const next = script.shift();
        if (typeof next === "function")
            return next(context, undefined, faux.state, faux.getModel());
        return next ?? fauxAssistantMessage("ok");
    };
    faux.setResponses(Array.from({ length: args.answers ?? 256 }, () => answer));
    const settingsManager = SettingsManager.inMemory({
        compaction: { enabled: false },
        ...args.settings,
    });
    const modelRuntime = await ModelRuntime.create({
        credentials: new InMemoryCredentialStore(),
        modelsPath: null,
        refreshOnCreate: false,
    });
    // Pi checks configured auth before an extension may switch models and before a virtual model may
    // route. The faux request itself needs none.
    const checked = args.additionalModelId !== undefined || args.virtualWindow !== undefined;
    if (checked && faux.provider.auth.apiKey) {
        faux.provider.auth.apiKey.check = async () => ({ type: "api_key" });
    }
    modelRuntime.registerNativeProvider(faux.provider);
    if (args.virtualWindow !== undefined) {
        modelRuntime.registerVirtualModel({
            provider: "faux",
            id: "auto",
            name: "auto",
            contextWindow: args.virtualWindow,
            maxTokens: 8_192,
            route: () => ({ model: faux.getModel(), thinkingLevel: "off" }),
        });
    }
    await modelRuntime.setRuntimeApiKey("faux", "test-key");
    // The runtime checks its providers in the background, and a check of all of them can overtake the
    // one for this key. Until one has ended, a virtual model routes to no model of the provider.
    while (args.virtualWindow !== undefined && !modelRuntime.hasConfiguredAuth("faux"))
        await Bun.sleep(1);
    const sessionManager = args.sessionManager ?? SessionManager.inMemory(args.cwd);
    const resourceLoader = new DefaultResourceLoader({
        cwd: args.cwd,
        agentDir: args.cwd,
        settingsManager,
        extensionFactories: args.extensionFactories,
        noSkills: true,
        noPromptTemplates: true,
        noThemes: true,
        noContextFiles: true,
    });
    await resourceLoader.reload();
    const { session } = await createAgentSession({
        cwd: args.cwd,
        agentDir: args.cwd,
        modelRuntime,
        model: new ModelRegistry(modelRuntime).find("faux", "auto") ?? faux.getModel(),
        settingsManager,
        sessionManager,
        resourceLoader,
        sessionStartEvent: { type: "session_start", reason: "startup", ...args.startEvent },
        ...(args.tools ? { tools: args.tools } : { noTools: "all" as const }),
    });
    await session.bindExtensions(
        args.ui
            ? {
                  uiContext: {
                      setStatus: () => undefined,
                      setWidget: () => undefined,
                      ...args.ui,
                  } as unknown as ExtensionUIContext,
                  mode: "tui",
              }
            : {},
    );
    return {
        session,
        modelRuntime,
        sessionManager,
        requests,
        respond: (steps) => script.push(...steps),
        async dispose() {
            await session.extensionRunner?.emit({ type: "session_shutdown", reason: "quit" });
            session.dispose();
        },
    };
}
