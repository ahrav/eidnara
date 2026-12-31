/**
 * The daemon-produced members mirror `crates/daemon/src/kernel_routes/state.rs`
 * one to one; the literal sets below must stay byte-identical to that file's
 * serde output. The client-only members describe outcomes the daemon never
 * sees: the feature is off, the caller cancelled, a start was refused for the
 * build beside a running daemon or behind an update, a start got no answer from
 * a running daemon, the call's time ran out, a call found no place to
 * wait, or no daemon could be reached. `MEMORY_STATE_GUIDANCE` is total over `StateKey`, so adding a member
 * without guidance is a compile error.
 */

import type { MemoryOffSource } from "../../config/project-security";
import type { RouteMemoryOff } from "../host-client/memory-off";
import { buildRefusalAdvice, UNCONFIRMED_CAUSE } from "../host-lifecycle/unconfirmed-daemon";

export const UNAVAILABLE_REASONS = [
    "store_starting",
    "store_unavailable",
    "store_unsupported",
    "store_busy",
    "no_required_consumer",
    "snapshot_diverged",
    "queue_full",
] as const;
export type DaemonUnavailableReason = (typeof UNAVAILABLE_REASONS)[number];

export const CONFLICT_REASONS = ["known_as_of_advanced", "retracted", "superseded"] as const;
export type ConflictReason = (typeof CONFLICT_REASONS)[number];

export const INVALID_REASONS = [
    "project_mismatch",
    "operation_key_reused",
    "class_over_declared",
    "invalid_input",
    "admission_policy",
    "not_found",
    "already_exists",
    "revision_not_advanced",
    "scope_reserved",
    "payload_too_large",
    "page_digest",
    "page_index",
    "page_too_large",
    "payload_digest",
    "upload_not_found",
    "ingestion_fail_closed",
    "artifact_unusable",
    "unsupported_retention",
    "internal",
] as const;
export type DaemonInvalidReason = (typeof INVALID_REASONS)[number];

/** `daemon_absent`, `daemon_unconfirmed`, `daemon_silent`, `deadline_passed`, `lane_full` and `outcome_unknown` are minted by the client; the daemon cannot report its own absence, a start that it refused or gave no answer, a call whose time ran out, a call that found no place in the transport's lane, or a response the transport lost after the request was sent. */
export type UnavailableReason =
    | DaemonUnavailableReason
    | "daemon_absent"
    | "daemon_unconfirmed"
    | "daemon_silent"
    | "deadline_passed"
    | "lane_full"
    | "outcome_unknown";
/** `unrecognized_state` is minted by the client for a `state` it cannot classify. */
export type InvalidReason = DaemonInvalidReason | "unrecognized_state";

export interface LagFacts {
    lag_positions: number;
    oldest_unconsumed_age_ms: number;
}

export type MemoryState =
    | { kind: "available" }
    | ({ kind: "stale" } & LagFacts)
    | ({ kind: "abstained" } & LagFacts)
    /** `withoutRemedy` goes with a `daemon_unconfirmed` whose advice does not reach the daemon. */
    | { kind: "unavailable"; reason: UnavailableReason; withoutRemedy?: true }
    | { kind: "conflict"; reason: ConflictReason }
    | { kind: "invalid"; reason: Exclude<InvalidReason, "unsupported_retention"> }
    /** `path` names the daemon's path that refused. */
    | { kind: "invalid"; reason: "unsupported_retention"; path?: "memory_write" }
    | { kind: "disabled"; sources?: readonly OffSource[] }
    | { kind: "cancelled" };

/** A file that turns memory off: one that the plugin's own load read, or the one that the daemon named at the route's open. */
export type OffSource = MemoryOffSource | RouteMemoryOff;

const namedAtOpen = (sources: readonly OffSource[] = []) => sources.find((from) => "cause" in from);
const OWNER = { user: "your own", project: "the project's", checkout_root: "the checkout root's" };

/** `kind` for members without a reason, `kind:reason` for members with one. */
export type StateKey = MemoryState extends infer S
    ? S extends { kind: infer K extends string; reason: infer R extends string }
        ? `${K}:${R}`
        : S extends { kind: infer K extends string }
          ? K
          : never
    : never;

export function stateKey(state: MemoryState): StateKey {
    return ("reason" in state ? `${state.kind}:${state.reason}` : state.kind) as StateKey;
}

export interface Guidance {
    /** For a tool result: one sentence, or a few where the state names its cause and the way back. */
    tool: string;
}

/**
 * The switch, with each file in which the plugin's own load read its `false`. Of a file that it could not read it says that
 * instead, since nobody wrote the switch there. `sources` are the files that turned the switch at `key` off. With none it
 * names the switch alone, so it is asked only where that one is known to be off. Of a file that the daemon named it says also
 * what brings the memory back, and claims no more than that where the daemon's cause is one that this client does not know.
 */
export function memoryOffCause(
    sources: readonly OffSource[] = [],
    key: "memory.enabled" | "memory.auto_capture" = "memory.enabled",
): string {
    const files = (isUnread: boolean) =>
        sources
            .filter(({ unread = false }) => unread === isUnread)
            .map(({ tier, shownPath }) => `${tier ? OWNER[tier] : "the"} file ${shownPath}`);
    const opened = namedAtOpen(sources);
    const [unread, off] = [files(true), files(false)];
    const causes =
        unread.length > 0
            ? [`Eidnara cannot read ${unread.join(" and ")}; \`eidnara doctor\` says why`]
            : [];
    const isOther = opened?.cause === "other";
    const says = isOther ? "memory is off" : `${key} ${opened ? "counts as" : "="} false`;
    if (off.length > 0 || causes.length === 0)
        causes.push(`${says}${off.map((file) => ` in ${file}`).join(" and")}`);
    if (opened) causes.push("a new session reads the file again");
    return causes.join(", and ");
}

export function memoryOffSentence(sources?: readonly OffSource[]): string {
    const since = namedAtOpen(sources)
        ? "The daemon read this when it opened this session's route, and it holds from this session's start."
        : "The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.";
    return `Memory is disabled by configuration (${memoryOffCause(sources)}). ${since}`;
}

export const MEMORY_STATE_GUIDANCE = {
    available: {
        tool: "Memory is current.",
    },
    stale: {
        tool: "Memory results may lag recent changes; the projector has not caught up.",
    },
    abstained: {
        tool: "Automatic memory search was withheld because the projector is behind; use explicit search if needed.",
    },
    "unavailable:store_starting": {
        tool: "Memory is unavailable while the store opens; it becomes available once opening completes.",
    },
    "unavailable:store_unavailable": {
        tool: "Memory is unavailable because the store failed or lost its lease.",
    },
    "unavailable:store_unsupported": {
        tool: "Memory is unavailable because this build cannot open the store; run the doctor check.",
    },
    "unavailable:store_busy": {
        tool: "Memory is unavailable because the store is busy; the next natural request re-probes.",
    },
    "unavailable:no_required_consumer": {
        tool: "Memory freshness cannot be judged because no consumer is registered.",
    },
    "unavailable:snapshot_diverged": {
        tool: "Memory is unavailable because the known snapshot is ahead of the store; cached tokens were dropped.",
    },
    "unavailable:queue_full": {
        tool: "Memory is unavailable because the artifact upload queue is full.",
    },
    "unavailable:daemon_absent": {
        tool: "Memory is unavailable because the daemon is not running.",
    },
    "unavailable:daemon_unconfirmed": {
        // Read at each use, since an update can come behind this process.
        get tool() {
            return buildRefusalAdvice();
        },
    },
    "unavailable:daemon_silent": {
        tool: "Memory is unavailable because a daemon holds this data root and gives no answer; nothing was written. `eidnara daemon status` says more.",
    },
    "unavailable:deadline_passed": {
        tool: "The daemon did not answer in time; nothing was written.",
    },
    "unavailable:lane_full": {
        tool: "Memory is busy with other calls. Nothing is wrong: send this call again by itself.",
    },
    "unavailable:outcome_unknown": {
        tool: "The memory request was interrupted after it was sent and may have been applied; read the memory back to see whether it took effect.",
    },
    "conflict:known_as_of_advanced": {
        tool: "The object changed since it was read; read it again before writing.",
    },
    "conflict:retracted": {
        tool: "The object was retracted; read again and choose a live object.",
    },
    "conflict:superseded": {
        tool: "The object was superseded; read again and target its replacement.",
    },
    "invalid:project_mismatch": {
        tool: "The request named a project other than the bound one.",
    },
    "invalid:operation_key_reused": {
        tool: "The operation key was already used.",
    },
    "invalid:class_over_declared": {
        tool: "The asserted source or sensitivity class is above what the daemon derives.",
    },
    "invalid:invalid_input": {
        tool: "The kernel rejected the request as invalid input.",
    },
    "invalid:admission_policy": {
        tool: "Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (memory.enabled is false, or it could not read a configuration file whole; its log names the file, or the operator archived it), and then no retry can succeed, or none before the operator's restore.",
    },
    "invalid:not_found": {
        tool: "The named object does not exist, is not live, or is not scoped to this project.",
    },
    "invalid:already_exists": {
        tool: "The write named an id the registry already holds; retrying the same write cannot succeed.",
    },
    "invalid:revision_not_advanced": {
        tool: "The successor's source revision does not exceed its predecessor's; use a higher revision.",
    },
    "invalid:scope_reserved": {
        tool: "A foreign scope occupies this project's reserved scope id; the write cannot succeed until it is removed.",
    },
    "invalid:payload_too_large": {
        tool: "The payload exceeds the size the kernel accepts.",
    },
    "invalid:page_digest": {
        tool: "An upload page did not match its declared digest.",
    },
    "invalid:page_index": {
        tool: "An upload page fell outside the declared layout.",
    },
    "invalid:page_too_large": {
        tool: "An upload page decodes to more bytes than one page may carry.",
    },
    "invalid:payload_digest": {
        tool: "The assembled payload did not hash to the declared digest.",
    },
    "invalid:upload_not_found": {
        tool: "The named upload is not in flight on this route.",
    },
    "invalid:ingestion_fail_closed": {
        tool: "Artifact ingestion is fail-closed until the store reopens.",
    },
    "invalid:artifact_unusable": {
        tool: "The artifact is not live or holds a secret the redactor cannot rewrite.",
    },
    "invalid:unsupported_retention": {
        tool: "Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.",
    },
    "invalid:internal": {
        tool: "Memory hit an internal error; see the plugin log.",
    },
    "invalid:unrecognized_state": {
        tool: "The daemon answered with a state this client does not recognize; update the plugin or daemon.",
    },
    disabled: {
        tool: memoryOffSentence(),
    },
    cancelled: {
        tool: "The memory request was cancelled before it completed.",
    },
} as const satisfies Record<StateKey, Guidance>;

export function guidanceFor(state: MemoryState): Guidance {
    if (state.kind === "disabled") return { tool: memoryOffSentence(state.sources) };
    if (state.kind === "unavailable" && state.withoutRemedy) return { tool: UNCONFIRMED_CAUSE };
    return MEMORY_STATE_GUIDANCE[stateKey(state)];
}

/** The word of a status in the place of a count, where the daemon named a file for memory that is off. */
export function memoryOffWord(state: MemoryState): string | undefined {
    if (state.kind !== "disabled" || !namedAtOpen(state.sources)) return undefined;
    return `off: ${memoryOffCause(state.sources)}`;
}

export const ALL_STATE_KEYS = Object.keys(MEMORY_STATE_GUIDANCE) as StateKey[];

export const available = (): MemoryState => ({ kind: "available" });
export const unavailable = (reason: UnavailableReason): MemoryState => ({
    kind: "unavailable",
    reason,
});
export const conflict = (reason: ConflictReason): MemoryState => ({ kind: "conflict", reason });
export const invalid = (reason: InvalidReason): MemoryState => ({ kind: "invalid", reason });
export const disabled = (sources?: readonly OffSource[]): MemoryState => ({
    kind: "disabled",
    sources,
});
export const cancelled = (): MemoryState => ({ kind: "cancelled" });
export const stale = (lag: LagFacts): MemoryState => ({ kind: "stale", ...lag });
export const abstained = (lag: LagFacts): MemoryState => ({ kind: "abstained", ...lag });

/** The states of a write that never got to the store whose text says that nothing was written, or asks for the call again. They say nothing of an earlier delivery of the same call. `daemon_absent` and `daemon_unconfirmed` can be of such a write too, and keep their own answers. */
export const UNSENT_WRITE_STATES: ReadonlySet<string> = new Set<StateKey>([
    "unavailable:lane_full",
    "unavailable:daemon_silent",
    "unavailable:deadline_passed",
]);

/** What a write that never got to the store adds to its answer, since an earlier delivery of the same call can stand: `left` says what that one would have left and the check to make of it. The full lane claims nothing of a write, so it is named behind a create alone, where a new call would store a second memory. */
export function earlierDeliveryText(state: MemoryState, left: string, isCreate = false): string {
    const key = stateKey(state);
    if (!UNSENT_WRITE_STATES.has(key) || (key === "unavailable:lane_full" && !isCreate)) return "";
    return ` If an earlier delivery of this call was stored, ${left} before you send the call again.`;
}

const CANONICAL_ROW_STATES: ReadonlySet<string> = new Set<StateKey>([
    "stale",
    "unavailable:no_required_consumer",
]);

export function leavesCanonicalRows(state: MemoryState | string): boolean {
    return CANONICAL_ROW_STATES.has(typeof state === "string" ? state : stateKey(state));
}
