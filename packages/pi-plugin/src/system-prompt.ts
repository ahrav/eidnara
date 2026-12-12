import { createHash } from "node:crypto";
import type { EidnaraConfig } from "@eidnara/opencode/config/schema/eidnara";
import { estimateTokens } from "@eidnara/opencode/hooks/context/read-session-formatting";
import { BoundedSessionMap } from "@eidnara/opencode/shared/bounded-session-map";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import type { PromptSurfacePreset } from "@eidnara/opencode/shared/prompt-surface";
import { promptSurfaceHashMaterial } from "@eidnara/opencode/shared/prompt-surface-runtime";

export interface PiSystemPromptState {
    systemPromptHash: string;
    systemPromptTokens: number | null;
}

interface Observation {
    state?: PiSystemPromptState;
    revision?: symbol;
    preset: PromptSurfacePreset;
    signatures?: string;
}

const observations = new BoundedSessionMap<Observation>(1000);

export function piSystemPromptStateFor(sessionId: string): PiSystemPromptState | undefined {
    return observations.peek(sessionId)?.state;
}

function measurePrompt(
    sessionId: string,
    prompt: string,
    preset: PromptSurfacePreset,
    previous?: PiSystemPromptState,
): PiSystemPromptState {
    const hash = createHash("md5").update(promptSurfaceHashMaterial(prompt, preset)).digest("hex");
    if (previous?.systemPromptHash === hash && previous.systemPromptTokens !== null)
        return previous;
    let tokens: number | null = null;
    try {
        tokens = estimateTokens(prompt);
    } catch {
        // An unavailable count does not discard a known hash.
    }
    if (previous?.systemPromptHash !== hash) {
        const change = previous
            ? `changed: ${previous.systemPromptHash} → ${hash}`
            : `initialized: ${hash}`;
        sessionLog(sessionId, `system prompt hash ${change} (len=${prompt.length})`);
    }
    return { systemPromptHash: hash, systemPromptTokens: tokens };
}

/** Return the digest for this pass. Only the digest and count survive the read, not the prompt. */
export function observePiSystemPrompt(
    sessionId: string,
    config: EidnaraConfig["system_prompt_injection"] | undefined,
    preset: PromptSurfacePreset,
    read: () => string,
    replayRevision?: () => symbol,
): string {
    try {
        if (config?.enabled !== false) {
            const revision = replayRevision?.();
            const signatures = revision && JSON.stringify(config?.skip_signatures);
            const previous = observations.get(sessionId);
            if (
                revision &&
                previous?.revision === revision &&
                previous.preset === preset &&
                previous.signatures === signatures &&
                previous.state?.systemPromptTokens !== null
            ) {
                return previous.state?.systemPromptHash ?? "";
            }
            const prompt = read();
            const skipped = config?.skip_signatures?.some(
                (sig) => sig.length > 0 && prompt.includes(sig),
            );
            const state = skipped
                ? undefined
                : measurePrompt(sessionId, prompt, preset, previous?.state);
            observations.set(sessionId, { state, revision, preset, signatures });
            return state?.systemPromptHash ?? "";
        }
    } catch {
        sessionLog(sessionId, "system prompt observation unavailable");
    }
    clearPiSystemPromptSession(sessionId);
    return "";
}

export function clearPiSystemPromptSession(sessionId: string): void {
    observations.delete(sessionId);
}
