import { normalizeSummarizerChain } from "./fold-authority";

export function isContextResearcherRunnable(config: {
    context_researcher?: { disable?: boolean } | null;
}): boolean {
    return !!config.context_researcher && config.context_researcher.disable !== true;
}

/**
 * What `/eidnara-aug` says in both harnesses where no researcher runs. `disable` comes first: while it stands, no model
 * helps. It names no file as the source, since the loader can leave out a block that it finds invalid.
 */
export function contextResearcherOffText(config: {
    context_researcher?: { disable?: boolean } | null;
}): string {
    const cause = config.context_researcher?.disable
        ? "`context_researcher.disable` is true"
        : "no `context_researcher.model` is set";
    return `ContextResearcher is off, since ${cause} in the settings it was started with. To use /eidnara-aug, change that in eidnara.jsonc and restart your harness.`;
}

export function isHistorySummarizerRunnable(config: {
    history_summarizer?: { disable?: boolean } | null;
}): boolean {
    return config.history_summarizer?.disable !== true;
}

/**
 */
export function isCompactionEnabled(config: {
    compaction?: { enabled?: boolean } | null;
    history_summarizer?: unknown;
}): boolean {
    return (
        config.compaction?.enabled !== false &&
        normalizeSummarizerChain(config.history_summarizer).length > 0
    );
}
