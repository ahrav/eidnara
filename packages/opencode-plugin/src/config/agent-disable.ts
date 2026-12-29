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
 * Whether `eidnara_reduce` is offered: where Eidnara folds, and where `compaction.edits` leaves it the marks and the
 * drops in a session that it does not summarize. The daemon reads the same key (`eidnara_folds` in
 * `crates/daemon/src/config.rs`) and serves such a session with its drops; the harness's own compaction stays on.
 */
export function isReduceOffered(config: FoldingConfig): boolean {
    return isCompactionEnabled(config) || config.compaction?.edits === true;
}
