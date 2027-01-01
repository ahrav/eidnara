import { CONTEXT_RESEARCHER_AGENT } from "../../../agents/context-researcher";
import { withContentLanguageDirective } from "../../../agents/language-directive";
import type { ContextResearcherConfig } from "../../../config/schema/eidnara";
import {
    childSessionMessagesFetcher,
    createChildSession,
    deleteChildSession,
    isRecordedAbort,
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
 */
export type ResearcherAnswer =
    | { readonly kind: "found"; readonly text: string }
    | { readonly kind: "nothing" | "failed" };

/** The error that OpenCode recorded on the last answer of the child session. */
function lastAnswerError(messages: unknown): unknown {
    // A transcript that OpenCode refuses comes as the SDK's own object.
    if (!Array.isArray(messages)) return undefined;
    const answers = messages.filter((message) => message?.info?.role === "assistant");
    return answers.at(-1)?.info?.error;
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

        // Aborted where OpenCode ended the child's run: the list of models then ends as by a cancel of our own.
        const ended = new AbortController();
        const context_researcherRun = await shared.promptSyncWithValidatedOutputRetry(
            deps.client,
            {
                path: { id: childSessionId },
                query: { directory: deps.sessionDirectory ?? deps.projectPath },
                signal: ended.signal,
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
                    const taskResult = extractLatestAssistantText(messages);
                    const finalText = taskResult ? stripThinkingBlocks(taskResult) : "";
                    if (finalText.length === 0) {
                        // An abort is no model's fault, so it ends the list.
                        if (isRecordedAbort(lastAnswerError(messages))) ended.abort();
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
        return { kind: "failed" };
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
