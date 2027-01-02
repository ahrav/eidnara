import { CONTEXT_RESEARCHER_AGENT } from "../../../agents/context-researcher";
import { withContentLanguageDirective } from "../../../agents/language-directive";
import type { ContextResearcherConfig } from "../../../config/schema/eidnara";
import {
    childSessionMessagesFetcher,
    childSystemTexts,
    createChildSession,
    deleteChildSession,
    isRecordedAbort,
} from "../../../hooks/context/child-session-spawn";
import type { PluginContext } from "../../../plugin/types";
import * as shared from "../../../shared";
import {
    extractLatestAssistantText,
    latestAssistant,
} from "../../../shared/assistant-message-extractor";
import { caughtField } from "../../../shared/guarded-read";
import { shouldKeepSubagents } from "../../../shared/keep-subagents";
import { log, sessionLog } from "../../../shared/logger";
import { parseProviderModel, resolveFallbackChain } from "../../../shared/resolve-fallbacks";
import {
    CONTEXT_RESEARCHER_SYSTEM_PROMPT,
    isEmptyContextResearcherResult,
    stripThinkingBlocks,
    UNSEARCHED_NOTICE,
} from "./core";

export { CONTEXT_RESEARCHER_SYSTEM_PROMPT };

/**
 * `nothing`: it ran, and found nothing that helps. `failed`: there is no answer, for a cause that the log has, or since
 * `signal` aborted. A signal that aborts late comes with any of the three, so its owner asks it first.
 */
export type ResearcherAnswer =
    | { readonly kind: "found"; readonly text: string }
    | { readonly kind: "nothing" | "failed"; readonly notice?: string };

const UNSEARCHED = "got no answer from the memory";
type ToolPart = { type?: string; tool?: string; state?: { output?: string } };
const toolParts = (message: unknown): ToolPart[] => {
    const parts = caughtField(message, "parts");
    return Array.isArray(parts) ? parts.filter((part) => caughtField(part, "type") === "tool") : [];
};
/** One that failed has no output, or an error as its output. */
const isAnsweredSearch = ({ tool, state }: ToolPart) =>
    tool === "eidnara_search" && state?.output?.startsWith("Error:") === false;

/**
 * The one place that says whether the last message of a model's own session is the researcher's answer: whole, and behind a
 * search that gave one, since the block names the memory as its source. A pause of the provider has the finish `stop` too.
 */
export function readAnswer(messages: unknown) {
    const last = latestAssistant(messages);
    const { agent, error, finish } = last?.info ?? {};
    const text = stripThinkingBlocks(extractLatestAssistantText([last]) ?? "");
    const isOwn = agent === CONTEXT_RESEARCHER_AGENT && toolParts(last).length === 0;
    const hasSearched = [messages].flat().flatMap(toolParts).some(isAnsweredSearch);
    let refused = hasSearched ? undefined : UNSEARCHED;
    if (error || finish !== "stop" || !isOwn)
        refused = `gave no whole answer (${caughtField(error, "name") ?? finish})`;
    if (!text) refused = "returned no assistant output";
    return { text, refused, isAborted: isRecordedAbort(error) };
}

export async function runContextResearcher(deps: {
    client: PluginContext["client"];
    sessionId?: string;
    projectPath: string;
    userMessage: string;
    config: ContextResearcherConfig;
    /** `null` where it is not known: then there is no answer, and no child starts. */
    sessionDirectory?: string | null;
    language?: string;
    signal?: AbortSignal;
}): Promise<ResearcherAnswer> {
    const fallbackModels = resolveFallbackChain(deps.config.fallback_models);
    const directory = deps.sessionDirectory ?? deps.projectPath;
    const children: string[] = [];
    let isUnsearched = false;
    let failure: unknown;
    // Aborted where OpenCode recorded an abort, which is no model's fault: the list then ends as by a cancel of our own.
    const ended = new AbortController();
    const logFailure = (message: string, error: unknown): void => {
        if (deps.sessionId) sessionLog(deps.sessionId, message, error);
        else log(`[eidnara] ${message}`, error);
    };
    if (deps.signal?.aborted || deps.sessionDirectory === null) return { kind: "failed" };
    // One for each model of the list, so that none reads what was refused of another.
    const openSession = async (systemText: string) => {
        isUnsearched = false;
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
        const agentSessionId = typeof createdSession?.id === "string" ? createdSession.id : null;
        if (!agentSessionId) {
            throw new Error("ContextResearcher could not create its child session.");
        }
        children.push(agentSessionId);
        childSystemTexts.set(agentSessionId, systemText);
        return agentSessionId;
    };
    try {
        const agentPrompt = deps.config.prompt?.trim() || CONTEXT_RESEARCHER_SYSTEM_PROMPT;
        const systemPrompt = withContentLanguageDirective(
            deps.config.system_prompt?.trim() || agentPrompt,
            deps.language,
        );
        // As OpenCode joins the prompt that the agent is registered with and the `system` of the request.
        const systemText = `${agentPrompt}\n${systemPrompt}`;
        // Another plugin can register the agent with a model of its own.
        const model = parseProviderModel(deps.config.model ?? "");

        const context_researcherRun = await shared.promptSyncWithValidatedOutputRetry(
            deps.client,
            {
                path: { id: await openSession(systemText) },
                query: { directory: deps.sessionDirectory ?? deps.projectPath },
                signal: ended.signal,
                body: {
                    agent: CONTEXT_RESEARCHER_AGENT,
                    ...(model ? { model } : {}),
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
                openFallbackSession: () => openSession(systemText),
                fetchOutput: ({ path }) =>
                    childSessionMessagesFetcher(deps.client, path.id, directory, 50, deps.signal)(),
                validateOutput: (messages) => {
                    const { text, refused, isAborted } = readAnswer(messages);
                    if (isAborted) ended.abort();
                    isUnsearched = refused === UNSEARCHED;
                    if (refused) throw new Error(`ContextResearcher ${refused}.`);
                    return text;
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
        failure = ended.signal.aborted ? new Error("OpenCode aborted its session.") : error;
        return { kind: "failed", ...(isUnsearched ? { notice: UNSEARCHED_NOTICE } : {}) };
    } finally {
        for (const id of shouldKeepSubagents() ? [] : children) {
            await deleteChildSession(deps.client, id).catch((error: unknown) => {
                logFailure("failed to delete context_researcher child session:", error);
            });
        }
        for (const id of children) childSystemTexts.delete(id);
        // Last of all, since the error can quote a prompt that the user takes back while the child is deleted.
        if (failure && !deps.signal?.aborted) logFailure("context_researcher failed:", failure);
    }
}
