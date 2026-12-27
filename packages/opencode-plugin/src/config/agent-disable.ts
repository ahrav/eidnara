import { emptyChainCause } from "./fold-authority";

/**
 */
export const COMPACTION_ENABLED_PATH = `compaction${"."}enabled`;

export function isContextResearcherRunnable(config: {
    context_researcher?: { disable?: boolean } | null;
}): boolean {
    return !!config.context_researcher && config.context_researcher.disable !== true;
}

interface FoldingConfig {
    compaction?: { enabled?: boolean } | null;
    history_summarizer?: unknown;
}

/** Why Eidnara folds nothing by `config`; `undefined` where it folds. */
export function compactionOffCause(config: FoldingConfig): string | undefined {
    return (
        emptyChainCause(config.history_summarizer) ??
        (config.compaction?.enabled === false ? `${COMPACTION_ENABLED_PATH} is false` : undefined)
    );
}

export function isCompactionEnabled(config: FoldingConfig): boolean {
    return compactionOffCause(config) === undefined;
}
