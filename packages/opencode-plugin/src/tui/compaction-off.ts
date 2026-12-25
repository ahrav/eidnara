import type { SidebarSnapshot } from "../shared/rpc-types";

/** Disabling Eidnara compaction does not enable the host's; the suffix says which owner, if any, the host reported. */
function compactionOwnerSuffix(snapshot: SidebarSnapshot): string {
    if (snapshot.native_compaction_active === undefined) return "compaction owner unknown";
    return snapshot.native_compaction_active ? "native compaction" : "no active compaction";
}

/** Prefers `native_context_usage_percentage`, measured against the unreserved model window; `contextLimit` subtracts the output reservation. */
export function nativeCompactionContextLabel(snapshot: SidebarSnapshot): string {
    const owner = compactionOwnerSuffix(snapshot);
    const native = snapshot.native_context_usage_percentage;
    if (typeof native === "number" && Number.isFinite(native)) {
        return `Context: ${native.toFixed(1)}% · ${owner}`;
    }
    if (snapshot.contextLimit <= 0) return `Context: unknown · ${owner}`;
    const percentage = (snapshot.inputTokens / snapshot.contextLimit) * 100;
    return `Context: ${percentage.toFixed(1)}% · ${owner}`;
}

/** Recovers the unreserved window from `inputTokens / percentage`, falling back to the reserved `contextLimit`. */
export function nativeContextLimit(snapshot: SidebarSnapshot): number {
    const native = snapshot.native_context_usage_percentage;
    if (
        typeof native === "number" &&
        Number.isFinite(native) &&
        native > 0 &&
        snapshot.inputTokens > 0
    ) {
        return Math.round(snapshot.inputTokens / (native / 100));
    }
    return snapshot.contextLimit;
}
