import { isRecord } from "@eidnara/opencode/shared/record-type-guard";

export interface StandingResearcher {
    readonly enabled: boolean;
    readonly model?: string;
    readonly thinkingLevel?: string;
}

/** The context_researcher as the text of the user's file has it, which setup offers as the answer to Enter. */
export function standingResearcher(document: Record<string, unknown>): StandingResearcher {
    const block = document.context_researcher;
    if (!isRecord(block)) return { enabled: false };
    const text = (value: unknown) =>
        typeof value === "string" && value.trim() !== "" ? value : undefined;
    return {
        // `enabled` is an old spelling, which setup takes out. A no in it stays a no.
        enabled: block.disable !== true && block.enabled !== false,
        model: text(block.model),
        thinkingLevel: text(block.thinking_level),
    };
}
