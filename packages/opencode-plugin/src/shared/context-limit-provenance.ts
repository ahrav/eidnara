export type ContextLimitProvenance = "prompt_only" | "combined" | "unknown";

/** A limit below it is an unrelated number, such as an error code. */
export const MIN_PLAUSIBLE_LIMIT = 1024;
/** One above it is a count of tokens and no limit. */
export const MAX_PLAUSIBLE_LIMIT = 10_000_000;

export function normalizeContextLimitProvenance(value: unknown): ContextLimitProvenance {
    if (value === "prompt_only" || value === "combined") return value;
    return "unknown";
}
