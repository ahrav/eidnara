import { createHash } from "node:crypto";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { piModelRefToCanonical } from "../../shared/harness-provider-map";
import { sessionLog } from "../../shared/logger";
import { type PromptSurfaceConfig, resolvePromptSurface } from "../../shared/prompt-surface";
import {
    guidanceMarkerCount,
    promptSurfaceHashMaterial,
} from "../../shared/prompt-surface-runtime";
import { childSystemTexts } from "./child-session-spawn";
import {
    resolveEidnaraReduceAvailability,
    subagentReduceAvailability,
} from "./eidnara-reduce-availability";
import {
    EIDNARA_INTERNAL_AGENT_SIGNATURES,
    INTERNAL_OPENCODE_AGENT_SIGNATURES,
    SUBAGENT_SUMMARY_SIGNATURE,
} from "./internal-agent-signatures";
import { estimateTokens } from "./read-session-formatting";

/** The plugin's per-session view of the host system prompt, refreshed on every tracked pass. */
export interface SystemPromptState {
    /** Hexadecimal MD5 of the frozen prompt content and the prompt-surface preset; empty until the eidnara_reduce verdict is frozen and the model is known. */
    systemPromptHash: string;
    systemPromptTokens: number;
    isSubagent: boolean;
}

/** Everything the handler remembers per session; one LRU entry bounds it all by `SYSTEM_PROMPT_STATE_CAPACITY`. */
interface SessionTracking {
    /** Sticky dates change only on cache-busting passes, preventing midnight cache rebuilds. */
    stickyDate?: string;
    prompt?: SystemPromptState;
    /** Set once the guidance fetch has failed and been logged; later failures stay quiet. */
    guidanceFailureLogged?: boolean;
}

/** One entry per tracked session; the LRU bound matches the eidnara_reduce verdict caches. */
const SYSTEM_PROMPT_STATE_CAPACITY = 1000;

/** Appended between the host system prompt and the daemon-rendered guidance block, which opens with its own `## Eidnara` heading line. */
const SYSTEM_PROMPT_GUIDANCE_SEPARATOR = "\n\n";

/** Inputs the daemon's `guidance.get` route needs to select and pin the guidance block for one call. */
export interface GuidanceFetchArgs {
    sessionId: string;
    /** Whether `eidnara_reduce` is callable in this session; selects the full or no-reduce variant. */
    toolPresent: boolean;
    modelKey: string | undefined;
    /** A cache-busting pass may advance the pinned date, so cached bytes are not reused for it. */
    isCacheBusting: boolean;
}

/**
 * The host emits `Today's date: ${new Date().toDateString()}`, e.g. `Today's date: Tue Sep 08 2026`.
 * Matches only complete date lines, excluding prose mentions and date-shaped examples mid-sentence.
 * The lookarounds keep the matched text to the phrase itself, so the rewrite preserves indentation.
 */
export const DATE_LINE =
    /(?<=(?:^|\n)[ \t]*)Today's date: [A-Z][a-z]{2} [A-Z][a-z]{2} \d{2} \d{4}(?=[ \t]*(?:\n|$))/;
export const DATE_LINE_ALL = new RegExp(DATE_LINE.source, "g");

/**
 * OpenCode joins the agent prompt first into one system segment (`session/llm/request.ts`), so a
 * built-in prompt's opening line is the opening of a segment. Only match segment openings so
 * custom agents quoting a signature are not classified as internal.
 */
function segmentOpensWith(
    systemSegments: readonly string[],
    signatures: readonly string[],
): boolean {
    return systemSegments.some((segment) => {
        const opening = segment.trimStart();
        return signatures.some((signature) => opening.startsWith(signature));
    });
}

/** Title, summary, and compaction calls share the main session id; tracking their hash would flush the main agent's cache. */
function isInternalOpenCodeAgent(systemSegments: readonly string[]): boolean {
    return segmentOpensWith(systemSegments, INTERNAL_OPENCODE_AGENT_SIGNATURES);
}

/** Hidden child agents use fixed prompts, so their hashes must not enter primary-session tracking. */
export function isEidnaraInternalAgent(systemSegments: readonly string[] | string): boolean {
    const segments = typeof systemSegments === "string" ? [systemSegments] : systemSegments;
    return segmentOpensWith(segments, EIDNARA_INTERNAL_AGENT_SIGNATURES);
}

export function createSystemPromptHashHandler(deps: {
    promptSurface?: PromptSurfaceConfig;
    /** Whether this instance registers no `eidnara_reduce`. */
    compactionOff?: boolean;
    /** Whether OpenCode's configuration takes the tool from every agent of this instance. */
    isReduceTakenAway?: () => boolean;
    /** `resolveModel` recovers the session's latest model when the transform input omits it. */
    resolveModel?: (sessionId: string) => { providerID: string; modelID: string } | undefined;
    isSubagentSession?: (sessionId: string) => boolean;
    /** Membership at handler entry marks the pass cache-busting; the handler drains the entry at exit. */
    systemPromptRefreshSessions: Set<string>;
    /** A hash change adds the session so history is re-read. */
    historyRefreshSessions: Set<string>;
    pendingMaterializationSessions: Set<string>;
    lastHeuristicsTurnId: Map<string, string>;
    /** When false, the plugin tracks no prompt hash for any agent. */
    injectionEnabled?: boolean;
    /** A call whose system prompt contains one of these substrings is not tracked. */
    injectionSkipSignatures?: string[];
    /** Prompt signatures identify hidden children before session-created tracking adds them to `internalChildSessions`. */
    internalChildSessions?: Set<string>;
    /**
     * Returns the daemon-rendered guidance block (`guidance.get` bytes) for the call, or
     * `undefined` to inject nothing. A rejection is logged once per session and the call
     * proceeds without guidance; the prompt hash then covers whatever was injected.
     */
    fetchGuidance?: (args: GuidanceFetchArgs) => Promise<string | undefined>;
}): {
    handler: (
        input: {
            sessionID?: string;
            model?: { providerID?: string; modelID?: string };
        },
        output: { system: string[] },
    ) => Promise<void>;
    promptStateFor: (sessionId: string) => SystemPromptState | undefined;
    clearSession: (sessionId: string) => void;
} {
    const isSubagentSession = deps.isSubagentSession ?? (() => false);

    const trackingBySession = new BoundedSessionMap<SessionTracking>(SYSTEM_PROMPT_STATE_CAPACITY);

    const handler = async (
        input: {
            sessionID?: string;
            model?: { providerID?: string; modelID?: string };
        },
        output: { system: string[] },
    ): Promise<void> => {
        const sessionId = input.sessionID;
        if (!sessionId) return;

        // Parentage is immutable, so a recorded subagent stays one even when the lookup later fails or no longer knows the session.
        const isKnownSubagent = (): boolean => {
            if (trackingBySession.peek(sessionId)?.prompt?.isSubagent) return true;
            try {
                return isSubagentSession(sessionId);
            } catch (error) {
                sessionLog(sessionId, "system-prompt-hash subagent lookup failed:", error);
                return false;
            }
        };

        const fullPromptForDetection = output.system.join("\n");
        const own = childSystemTexts.get(sessionId);
        if (
            isInternalOpenCodeAgent(output.system) ||
            (segmentOpensWith(output.system, [SUBAGENT_SUMMARY_SIGNATURE]) &&
                (own !== undefined || isKnownSubagent()))
        ) {
            sessionLog(
                sessionId,
                "system-prompt-hash skipped (OpenCode internal agent: title/summary/compaction)",
            );
            return;
        }

        if (own !== undefined) {
            output.system.splice(0, Number.POSITIVE_INFINITY, own);
            sessionLog(sessionId, "system prompt: sent an Eidnara child's own text alone");
            return;
        }
        if (deps.internalChildSessions?.has(sessionId) || isEidnaraInternalAgent(output.system)) {
            sessionLog(sessionId, "system-prompt-hash skipped (Eidnara internal child)");
            return;
        }

        const injectionEnabled = deps.injectionEnabled !== false;
        const skipSignatures = deps.injectionSkipSignatures ?? [];
        if (!injectionEnabled) {
            sessionLog(sessionId, "system-prompt-hash skipped (injection globally disabled)");
            return;
        }
        if (skipSignatures.some((sig) => sig.length > 0 && fullPromptForDetection.includes(sig))) {
            sessionLog(
                sessionId,
                "system-prompt-hash skipped (matched system_prompt_injection.skip_signatures)",
            );
            return;
        }

        const beganAsSubagent = isKnownSubagent();
        const reduceAvailability = beganAsSubagent
            ? subagentReduceAvailability
            : (session: string, registered: boolean) =>
                  resolveEidnaraReduceAvailability(session, registered, deps.isReduceTakenAway?.());
        const availability = reduceAvailability(sessionId, deps.compactionOff !== true);
        // Same gate as the transform's `tool_present`: a provisional verdict selects the no-reduce guidance so the model is never told to use a surface the transform has turned off.
        const toolPresent = availability.frozen && availability.callable;
        const inputModel = input.model;
        const liveModel =
            inputModel?.providerID && inputModel.modelID
                ? { providerID: inputModel.providerID, modelID: inputModel.modelID }
                : deps.resolveModel?.(sessionId);
        const modelKey =
            liveModel?.providerID && liveModel.modelID
                ? piModelRefToCanonical(`${liveModel.providerID}/${liveModel.modelID}`)
                : undefined;
        const promptSurface = resolvePromptSurface(deps.promptSurface, modelKey);

        const isCacheBusting = deps.systemPromptRefreshSessions.has(sessionId);

        // The guidance block explains the tags, `<session-history>`, and memory tools the
        // transform serves; without it the model meets that structure unannounced. OpenAI-
        // compatible templates allow one system message, so it is appended to the host entry.
        // A prompt that already carries the heading line is not injected twice; prose that
        // mentions the marker does not count.
        if (
            deps.fetchGuidance &&
            output.system.length > 0 &&
            guidanceMarkerCount(fullPromptForDetection) === 0
        ) {
            try {
                const guidance = await deps.fetchGuidance({
                    sessionId,
                    toolPresent,
                    modelKey,
                    isCacheBusting,
                });
                // The parent can have been learned during the wait. What was asked for a session of the user's own is no
                // guidance for a subagent then, and this request goes out without any.
                if (guidance && guidance.length > 0 && isKnownSubagent() === beganAsSubagent) {
                    output.system[0] = `${output.system[0]}${SYSTEM_PROMPT_GUIDANCE_SEPARATOR}${guidance}`;
                    sessionLog(
                        sessionId,
                        `injected guidance into system prompt (toolPresent=${toolPresent}, bytes=${guidance.length})`,
                    );
                }
            } catch (error) {
                const tracked = trackingBySession.peek(sessionId) ?? {};
                if (!tracked.guidanceFailureLogged) {
                    trackingBySession.set(sessionId, { ...tracked, guidanceFailureLogged: true });
                    sessionLog.warn(
                        sessionId,
                        "guidance fetch failed; system prompt continues without the Eidnara block:",
                        error,
                    );
                }
            }
        }

        const liveSystemContent = output.system.join("\n");
        if (liveSystemContent.length === 0) return;
        const tracked = trackingBySession.get(sessionId) ?? {};
        const previousState = tracked.prompt;
        const previousHash = previousState?.systemPromptHash ?? "";
        const hasPersistedHash = previousHash !== "" && previousHash !== "0";
        // Asked behind the wait for the guidance, during which the parent can have been learned.
        const isSubagent = isKnownSubagent();
        // Every element containing a date line participates in freezing.
        // A host prompt with a matching date line must freeze that line too; otherwise its hash changes at midnight.
        const dateElementIndexes: number[] = [];
        let currentDate: string | undefined;
        for (let i = 0; i < output.system.length; i++) {
            const match = output.system[i].match(DATE_LINE);
            if (!match) continue;
            dateElementIndexes.push(i);
            currentDate ??= match[0];
        }
        const stickyDate = tracked.stickyDate;
        const stableCandidate =
            currentDate && stickyDate && currentDate !== stickyDate
                ? liveSystemContent.replace(DATE_LINE_ALL, stickyDate)
                : liveSystemContent;
        const stableCandidateHash = createHash("md5")
            .update(promptSurfaceHashMaterial(stableCandidate, promptSurface.preset))
            .digest("hex");
        const contentOrPresetChanged = hasPersistedHash && stableCandidateHash !== previousHash;
        const dateMayAdvance = isCacheBusting || contentOrPresetChanged;

        if (currentDate && !stickyDate) {
            tracked.stickyDate = currentDate;
            trackingBySession.set(sessionId, tracked);
        } else if (currentDate && stickyDate && currentDate !== stickyDate) {
            if (dateMayAdvance) {
                tracked.stickyDate = currentDate;
                trackingBySession.set(sessionId, tracked);
                sessionLog(
                    sessionId,
                    `system prompt date updated: ${stickyDate} → ${currentDate} (cache-busting pass)`,
                );
            } else if (dateElementIndexes.length > 0) {
                for (const index of dateElementIndexes) {
                    output.system[index] = output.system[index].replace(DATE_LINE_ALL, stickyDate);
                }
                sessionLog(
                    sessionId,
                    `system prompt date frozen: real=${currentDate}, using=${stickyDate} (defer pass)`,
                );
            }
        }

        const systemContent = output.system.join("\n");

        // The hash waits for a frozen eidnara_reduce verdict, a known model, and one classification through the whole call; the classification does not, so a subagent's first turn is not reported as primary.
        const hashReady =
            availability.frozen && modelKey !== undefined && isSubagent === beganAsSubagent;
        const currentHash = hashReady
            ? createHash("md5")
                  .update(promptSurfaceHashMaterial(systemContent, promptSurface.preset))
                  .digest("hex")
            : previousHash;

        // A Set does not record when an entry was added.
        let refreshRaisedThisPass = false;
        if (hashReady && hasPersistedHash && previousHash !== currentHash) {
            sessionLog(
                sessionId,
                `system prompt hash changed: ${previousHash} → ${currentHash} (len=${systemContent.length}), triggering flush`,
            );
            // A prompt-content or preset change must refresh history, adjuncts, and materialization together.
            deps.historyRefreshSessions.add(sessionId);
            deps.systemPromptRefreshSessions.add(sessionId);
            refreshRaisedThisPass = true;
            deps.pendingMaterializationSessions.add(sessionId);
            deps.lastHeuristicsTurnId.delete(sessionId);
        } else if (hashReady && !hasPersistedHash) {
            sessionLog(
                sessionId,
                `system prompt hash initialized: ${currentHash} (len=${systemContent.length})`,
            );
        }

        // Failed token estimation must not abort the LLM call; the hash still updates.
        if (currentHash !== previousHash || previousState === undefined) {
            let systemPromptTokens = previousState?.systemPromptTokens ?? 0;
            try {
                systemPromptTokens = estimateTokens(systemContent);
            } catch (error) {
                sessionLog(
                    sessionId,
                    "system prompt token estimate failed (using prior count):",
                    error,
                );
            }
            tracked.prompt = {
                systemPromptHash: currentHash,
                systemPromptTokens,
                isSubagent,
            };
            trackingBySession.set(sessionId, tracked);
        } else if (previousState.isSubagent !== isSubagent) {
            // An unchanged hash still records a changed classification without re-estimating tokens.
            tracked.prompt = { ...previousState, isSubagent };
            trackingBySession.set(sessionId, tracked);
        }

        // A pass that cannot persist the hash leaves the refresh flag for the one that can.
        if (!hashReady) return;

        // Drain only the refresh entry present at handler entry; one raised by this pass's hash change stays so the next pass is cache-busting.
        if (isCacheBusting && !refreshRaisedThisPass) {
            deps.systemPromptRefreshSessions.delete(sessionId);
        }
    };

    return {
        handler,
        promptStateFor: (sessionId: string) => trackingBySession.peek(sessionId)?.prompt,
        clearSession: (sessionId: string) => {
            trackingBySession.delete(sessionId);
        },
    };
}
