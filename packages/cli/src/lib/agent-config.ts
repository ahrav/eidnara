import {
    ContextResearcherConfigSchema,
    HistorySummarizerConfigSchema,
    shownFilePath,
} from "@eidnara/opencode/config/schema/eidnara";

export type AgentBlockKind = "history_summarizer" | "context-researcher";

/**
 * Takes each field out of `block` that its schema refuses, and names them, so that a file from setup loads without a
 * warning. A `disable` of a wrong form left in would keep the agent off beside the model that setup just wrote.
 * Fields are deleted in place because a comment-json block carries its
 * comments as symbol-keyed metadata that a copy would lose.
 */
export function pruneInvalidAgentFields(
    kind: AgentBlockKind,
    block: Record<string, unknown>,
): string[] {
    const schema =
        kind === "history_summarizer"
            ? HistorySummarizerConfigSchema
            : ContextResearcherConfigSchema;
    const result = schema.safeParse(block);
    if (result.success) return [];
    const invalid = new Set<string>();
    for (const issue of result.error.issues) {
        const field = issue.path[0];
        if (typeof field === "string") invalid.add(field);
    }
    // Leave a reference in the researcher's level for the loader to validate after expansion.
    const level = block.thinking_level;
    if (kind === "context-researcher" && typeof level === "string") {
        if (/\{(?:env|file):[^}]+\}/.test(level)) invalid.delete("thinking_level");
    }
    for (const field of invalid) delete block[field];
    return [...invalid].sort();
}

/** What setup says of the `fields` that {@link pruneInvalidAgentFields} took out of the file at `path`. */
export function droppedAgentFields(path: string, kind: AgentBlockKind, fields: string[]): string {
    const names = `field${fields.length > 1 ? "s" : ""} ${fields.join(", ")}`;
    return `Dropped invalid ${kind} ${names} from ${path}.`;
}

/**
 * Deletes from `block`, the `history_summarizer` of the file at `path`, the two keys that would count ahead of its
 * `model` and `fallback_models`, and tells `report` which of them were there, if any.
 */
export function removeModuleChain(
    block: Record<string, unknown>,
    path: string,
    report: ((notice: string) => void) | undefined,
): void {
    const found = ["module_model", "module_fallback_models"].filter((key) => key in block);
    if (found.length === 0) return;
    for (const key of found) delete block[key];
    const names = found.map((key) => `history_summarizer.${key}`).join(" and ");
    report?.(
        `When setup writes ${shownFilePath(path)}, it takes out ${names}, by your answer on the summarizer.`,
    );
}
