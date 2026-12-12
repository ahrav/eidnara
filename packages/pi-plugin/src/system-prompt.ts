import { createHash } from "node:crypto";
import { estimateTokens } from "@eidnara/opencode/hooks/context/read-session-formatting";
import { BoundedSessionMap } from "@eidnara/opencode/shared/bounded-session-map";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import type { PromptSurfacePreset } from "@eidnara/opencode/shared/prompt-surface";
import { promptSurfaceHashMaterial } from "@eidnara/opencode/shared/prompt-surface-runtime";

export interface PiSystemPromptState {
    /** Hash of Pi's composed prompt at turn start and the prompt-surface preset. */
    systemPromptHash: string;
    /** Native count, or `null` when native token counting is unavailable. */
    systemPromptTokens: number | null;
}

const systemPromptStateBySession = new BoundedSessionMap<PiSystemPromptState>(1000);

export function piSystemPromptStateFor(sessionId: string): PiSystemPromptState | undefined {
    return systemPromptStateBySession.peek(sessionId);
}

/** Observe Pi's prompt without returning a replacement or retaining its text. */
export function recordPiSystemPrompt(
    sessionId: string,
    systemPrompt: string,
    preset: PromptSurfacePreset,
): void {
    const hash = createHash("md5")
        .update(promptSurfaceHashMaterial(systemPrompt, preset))
        .digest("hex");
    const previous = systemPromptStateBySession.get(sessionId);
    if (previous?.systemPromptHash === hash && previous.systemPromptTokens !== null) return;

    let tokens: number | null = null;
    try {
        tokens = estimateTokens(systemPrompt);
    } catch {
        // The hash is still available without native token counting.
    }
    systemPromptStateBySession.set(sessionId, {
        systemPromptHash: hash,
        systemPromptTokens: tokens,
    });
    if (!previous)
        sessionLog(
            sessionId,
            `system prompt hash initialized: ${hash} (len=${systemPrompt.length})`,
        );
    else if (previous.systemPromptHash !== hash)
        sessionLog(
            sessionId,
            `system prompt hash changed: ${previous.systemPromptHash} → ${hash} (len=${systemPrompt.length})`,
        );
}

export function clearPiSystemPromptSession(sessionId: string): void {
    systemPromptStateBySession.delete(sessionId);
}
