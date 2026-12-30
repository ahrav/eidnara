export const BYTE_BUDGET_BYTES_PER_TOKEN = 3.5;
const BYTE_BUDGET_REVISION = "utf8-bytes-div-3.5-v1";

/** A harness's own estimator validates the invocation locally; it is never the daemon's bound profile and never labeled exact. */
export type HarnessProfileIdentity = "opencode-heuristic" | "pi-heuristic";

export interface HarnessProfile {
    identity: HarnessProfileIdentity;
    revision: string;
    authority: "heuristic";
}

export function harnessProfile(identity: HarnessProfileIdentity): HarnessProfile {
    return {
        identity,
        revision: BYTE_BUDGET_REVISION,
        authority: "heuristic",
    };
}

export interface InvocationBudget {
    /** `undefined` when the host has not reported a context limit; nothing is gated then. */
    maxTokens: number | undefined;
    headroomPermille: number;
    profile: HarnessProfileIdentity;
    /**
     * UTF-8 bytes of text in what the user sent last; an image counts for nothing. Without a number
     * the candidate gets no share over the limit.
     */
    latestInputBytes?: (() => number | undefined) | undefined;
    /**
     * The candidate's tokens by the provider's count of the latest answered request and the text added
     * since. Where it answers a number, that is compared with the limit in the place of the charge.
     */
    countedTokens?: (() => number | undefined) | undefined;
}

export interface InvocationCharge {
    profile: HarnessProfile;
    entries: number;
    bytes: number;
    estimatedTokens: number;
    chargedTokens: number;
}

export type InvocationValidation =
    | {
          ok: true;
          candidate: InvocationCharge;
          reason: "fits" | "shrinks" | "small_growth" | "limit_unknown";
      }
    | {
          ok: false;
          candidate: InvocationCharge;
          incoming: InvocationCharge;
          limit: number;
          countedTokens: number | undefined;
      };

/**
 * `entryLengths` are UTF-8 byte counts. This separate admission heuristic keeps its existing
 * byte ratio and never substitutes for native token counting.
 */
export function chargeInvocation(
    entryLengths: readonly number[],
    budget: Pick<InvocationBudget, "headroomPermille" | "profile">,
): InvocationCharge {
    let bytes = 0;
    for (const length of entryLengths) bytes += length;
    const estimatedTokens = Math.ceil(bytes / BYTE_BUDGET_BYTES_PER_TOKEN);
    return {
        profile: harnessProfile(budget.profile),
        entries: entryLengths.length,
        bytes,
        estimatedTokens,
        chargedTokens: Math.ceil((estimatedTokens * (1000 + budget.headroomPermille)) / 1000),
    };
}

/**
 * A candidate over the limit may add this share of the limit to what a decline would serve. The
 * harness, or the daemon where it folds, makes room by the usage of the latest answered request,
 * which held what the plugin added to it. A larger addition comes back after each compaction and
 * might never fit.
 */
const GROWTH_SHARE = 0.25;

/**
 * The lowest limit the share applies from. This is a policy and no proof that the harness can make
 * room: by default Pi keeps its latest 20,000 tokens out of a compaction, and a smaller window is
 * more likely to leave it nothing to compact.
 */
const MIN_GROWTH_LIMIT = 48_000;

/**
 * No share while what the user sent last holds more text than 20,000 tokens, Pi's default for
 * `keepRecentTokens`. The compaction that follows a refusal takes a larger message into its
 * summary, and the user would be answered on that instead of on what they sent.
 */
export const MAX_LATEST_INPUT_BYTES = 20_000 * BYTE_BUDGET_BYTES_PER_TOKEN;

/**
 * The limit is judged by `countedTokens` where the caller has them, and otherwise by an estimate that
 * reads a tool's metadata, an image's base64, and the JSON around each message as text, so a long
 * session passes it well before its tokens do. Where the harness's own array is over the limit too, a
 * decline keeps nothing under it, since that array is what it serves. What the plugin adds is small
 * and its own, so it is judged by itself. The measure alone decides for a turn that a very large
 * message of the user begins, and wherever the caller gives no `latestInputBytes`.
 *
 * A candidate with no more bytes than a decline would serve is accepted over the limit, allowing
 * an oversized window to compact. A decline serves the incoming window and, when the window starts
 * after the host array's head, the host messages before it. `servedBeforeWindow(needed)` returns
 * at least `needed` UTF-8 bytes of those messages when they hold that many, their total otherwise,
 * and `undefined` when they were not read to an end. They can hold what the user sent last, so
 * there is no share then. The host messages behind a window that ends early are served with the
 * candidate and by a decline, so the caller puts their bytes into both lists of lengths.
 */
export function validateInvocation(
    candidateLengths: readonly number[],
    incomingLengths: readonly number[],
    budget: InvocationBudget,
    servedBeforeWindow?: (needed: number) => number | undefined,
): InvocationValidation {
    const candidate = chargeInvocation(candidateLengths, budget);
    if (budget.maxTokens === undefined) return { ok: true, candidate, reason: "limit_unknown" };
    const stated = budget.countedTokens?.() ?? 0;
    const countedTokens = stated > 0 && Number.isFinite(stated) ? stated : undefined;
    if ((countedTokens ?? candidate.chargedTokens) <= budget.maxTokens)
        return { ok: true, candidate, reason: "fits" };
    const incoming = chargeInvocation(incomingLengths, budget);
    if (candidate.bytes <= incoming.bytes) return { ok: true, candidate, reason: "shrinks" };
    const needed = candidate.bytes - incoming.bytes;
    const servedBefore = servedBeforeWindow ? servedBeforeWindow(needed) : 0;
    if (servedBefore !== undefined && servedBefore >= needed)
        return { ok: true, candidate, reason: "shrinks" };
    const added = chargeInvocation([needed - (servedBefore ?? 0)], budget).chargedTokens;
    if (
        servedBefore !== undefined &&
        budget.maxTokens >= MIN_GROWTH_LIMIT &&
        added <= budget.maxTokens * GROWTH_SHARE &&
        (budget.latestInputBytes?.() ?? Number.POSITIVE_INFINITY) <= MAX_LATEST_INPUT_BYTES
    )
        return { ok: true, candidate, reason: "small_growth" };
    return { ok: false, candidate, incoming, limit: budget.maxTokens, countedTokens };
}
