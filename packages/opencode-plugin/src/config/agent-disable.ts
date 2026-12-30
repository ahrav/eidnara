import { emptyChainCause } from "./fold-authority";

export const COMPACTION_ENABLED_PATH = `compaction${"."}enabled`;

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

interface FoldingConfig {
    compaction?: { enabled?: boolean; edits?: boolean } | null;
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

/**
 * Whether the agent has `eidnara_reduce` in a session that Eidnara does not summarize. It equals `edits_alone` of
 * `crates/daemon/src/config.rs` for an admitted configuration: `withdrawUnresolvedFoldAuthority` takes the key out of a
 * refused one.
 */
export function isEditsAlone(config: FoldingConfig): boolean {
    return config.compaction?.edits === true && !isCompactionEnabled(config);
}

/** Whether `eidnara_reduce` is registered; `serves_edits` of `crates/daemon/src/config.rs`. */
export function isReduceOffered(config: FoldingConfig): boolean {
    return config.compaction?.edits === true || isCompactionEnabled(config);
}
