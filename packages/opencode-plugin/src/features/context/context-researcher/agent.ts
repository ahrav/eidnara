import { CONTEXT_RESEARCHER_AGENT } from "../../../agents/context-researcher";
import { withContentLanguageDirective } from "../../../agents/language-directive";
import type { ContextResearcherConfig } from "../../../config/schema/eidnara";
import {
    childSessionMessagesFetcher,
    createChildSession,
    deleteChildSession,
} from "../../../hooks/context/child-session-spawn";
import type { PluginContext } from "../../../plugin/types";
import * as shared from "../../../shared";
import { extractLatestAssistantText } from "../../../shared/assistant-message-extractor";
import { shouldKeepSubagents } from "../../../shared/keep-subagents";
import { log, sessionLog } from "../../../shared/logger";
import { resolveFallbackChain } from "../../../shared/resolve-fallbacks";
import {
    CONTEXT_RESEARCHER_SYSTEM_PROMPT,
    isEmptyContextResearcherResult,
    stripThinkingBlocks,
} from "./core";

export { CONTEXT_RESEARCHER_SYSTEM_PROMPT };

/**
 * `nothing`: it ran, and found nothing that helps. `failed`: there is no answer, for a cause that the log has, or since
 * `signal` aborted. A signal that aborts late comes with any of the three, so its owner asks it first.
 * `cancelled` (seat h403's prototype): OpenCode ended the researcher's session by its own cancel, which a client of the
 * server sends to it.
 */
export type ResearcherAnswer =
    | { readonly kind: "found"; readonly text: string }
    | { readonly kind: "nothing" | "failed" | "cancelled" };

/** Seat h403's prototype. Whether a message of the child's holds the error that OpenCode records for its own cancel. */
function endedByOpenCodeCancel(messages: unknown): boolean {
    if (!Array.isArray(messages)) return false;
    return messages.some((message) => {
        const info = (message as { info?: { role?: unknown; error?: { name?: unknown } } } | null)
            ?.info;
        return info?.role === "assistant" && info.error?.name === "MessageAbortedError";
    });
}

export async function runContextResearcher(deps: {
    client: PluginContext["client"];
    sessionId?: string;
    projectPath: string;
    userMessage: string;
    config: ContextResearcherConfig;
    sessionDirectory?: string;
    language?: string;
    signal?: AbortSignal;
}): Promise<ResearcherAnswer> {
    const fallbackModels = resolveFallbackChain(deps.config.fallback_models);
    let agentSessionId: string | null = null;
    let failure: unknown;
    // Seat h403's prototype: set where the child's messages say that OpenCode cancelled it.
    let wasCancelled = false;
    const logFailure = (message: string, error: unknown): void => {
        if (deps.sessionId) sessionLog(deps.sessionId, message, error);
        else log(`[eidnara] ${message}`, error);
    };
    if (deps.signal?.aborted) return { kind: "failed" };
    try {
        const createResponse = await createChildSession({
            client: deps.client,
            parentSessionId: deps.sessionId,
            title: "eidnara-context_researcher",
            directory: deps.sessionDirectory ?? deps.projectPath,
        });
        const createdSession = shared.normalizeSDKResponse(
            createResponse,
            null as { id?: string } | null,
            { preferResponseOnMissingData: true },
        );
        agentSessionId = typeof createdSession?.id === "string" ? createdSession.id : null;
        if (!agentSessionId) {
            throw new Error("ContextResearcher could not create its child session.");
        }
        const childSessionId = agentSessionId;

        const systemPrompt = withContentLanguageDirective(
            deps.config.system_prompt?.trim() ||
                deps.config.prompt?.trim() ||
                CONTEXT_RESEARCHER_SYSTEM_PROMPT,
            deps.language,
        );

        const context_researcherRun = await shared.promptSyncWithValidatedOutputRetry(
            deps.client,
            {
                path: { id: childSessionId },
                query: { directory: deps.sessionDirectory ?? deps.projectPath },
                body: {
                    agent: CONTEXT_RESEARCHER_AGENT,
                    system: systemPrompt,
                    // synthetic: true hides the context_researcher prompt from the TUI subagent
                    // pane while still delivering it to the model.
                    parts: [{ type: "text", text: deps.userMessage, synthetic: true }],
                },
            },
            {
                timeoutMs: deps.config.timeout_ms,
                signal: deps.signal,
                fallbackModels,
                callContext: "context-researcher",
                fetchOutput: childSessionMessagesFetcher(
                    deps.client,
                    childSessionId,
                    deps.sessionDirectory ?? deps.projectPath,
                    50,
                    deps.signal,
                ),
                validateOutput: (messages) => {
                    wasCancelled = endedByOpenCodeCancel(messages);
                    const taskResult = extractLatestAssistantText(messages);
                    if (!taskResult) {
                        throw new Error("ContextResearcher returned no assistant output.");
                    }
                    const finalText = stripThinkingBlocks(taskResult);
                    if (finalText.length === 0) {
                        throw new Error("ContextResearcher returned no assistant output.");
                    }
                    return finalText;
                },
            },
        );

        // The no-result sentinel is a valid completion, not a failure, so it is filtered
        // after validation rather than thrown into the fallback-model retry.
        if (isEmptyContextResearcherResult(context_researcherRun.validated)) {
            return { kind: "nothing" };
        }
        return { kind: "found", text: context_researcherRun.validated };
    } catch (error) {
        failure = error;
        // The command's own signal has its own word, which its owner asks first.
        return { kind: wasCancelled && !deps.signal?.aborted ? "cancelled" : "failed" };
    } finally {
        if (agentSessionId && !shouldKeepSubagents()) {
            await deleteChildSession(deps.client, agentSessionId).catch((error: unknown) => {
                logFailure("failed to delete context_researcher child session:", error);
            });
        }
        // Last of all, since the error can quote a prompt that the user takes back while the child is deleted.
        if (failure && !deps.signal?.aborted) logFailure("context_researcher failed:", failure);
    }
}
