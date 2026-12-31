import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { pickModel } from "./model-picker";
import type { PromptIO } from "./prompts";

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
        // A `disable` in a wrong form counts as true, as the loaders read it.
        enabled:
            (block.disable === undefined || block.disable === false) && block.enabled !== false,
        model: text(block.model),
        thinkingLevel: text(block.thinking_level),
    };
}

/**
 * What is told where the researcher runs on GitHub Copilot and the file at `path` names no thinking level for it.
 * `isWritten` says that a file writes the model as this text; one that a variable gave is not shown.
 */
export function missingLevelNotice(
    { model, thinkingLevel }: Omit<StandingResearcher, "enabled">,
    path: string,
    isWritten: boolean,
): string | undefined {
    if (!model?.startsWith("github-copilot/") || thinkingLevel !== undefined) return undefined;
    return `context_researcher runs ${isWritten ? model : "a GitHub Copilot model"} without a thinking level, which GitHub Copilot refuses for a reasoning model. Set context_researcher.thinking_level in ${path}, such as "medium".`;
}

/** `keep` leaves the block as the user's file has it. */
export type ResearcherChoice =
    | { readonly kind: "keep" }
    | { readonly kind: "off" }
    | { readonly kind: "model"; readonly model: string };

/** What the questions on the researcher say in one harness. */
export interface ResearcherWords {
    readonly enable: string;
    /** What the harness, and the other one, make of a block without a model. */
    readonly withoutModel: string;
    /** Goes behind the question for the model. */
    readonly ofModels?: string;
}

/**
 * Asks what becomes of the context_researcher, with what stands in the user's file as the answer to Enter. A block that
 * is on without a model has a question of its own ahead of the others, since a no to `enable` would turn it off for both
 * harnesses.
 */
export async function pickResearcher(
    prompts: PromptIO,
    allModels: string[],
    standing: StandingResearcher,
    { enable, withoutModel, ofModels }: ResearcherWords,
): Promise<ResearcherChoice> {
    if (standing.enabled && standing.model === undefined) {
        const change = await prompts.confirm(
            `context_researcher names no model in your file, so ${withoutModel}. Change that?`,
            false,
        );
        if (!change) return { kind: "keep" };
    }
    if (!(await prompts.confirm(enable, standing.enabled))) return { kind: "off" };
    const role = "context-researcher";
    const model = await pickModel(prompts, allModels, role, standing.model, ofModels);
    return standing.enabled && model === standing.model
        ? { kind: "keep" }
        : { kind: "model", model };
}

/** Leaves the block as it stands, but for the old key `enabled`, at which the loaders refuse the whole file. */
export function keepResearcher(document: Record<string, unknown>): void {
    if (isRecord(document.context_researcher)) delete document.context_researcher.enabled;
}
