/**
 * The only place daemon bytes become a `MemoryState`. Every parser here is
 * total: a shape violation yields `invalid(unrecognized_state)` instead of a
 * throw, so a malformed daemon reply degrades to a typed state.
 */

import { isRecord } from "../record-type-guard";
import {
    available,
    CONFLICT_REASONS,
    type ConflictReason,
    type DaemonInvalidReason,
    type DaemonUnavailableReason,
    INVALID_REASONS,
    invalid,
    type MemoryState,
    UNAVAILABLE_REASONS,
} from "./state";

export const SENSITIVITIES = ["normal", "sensitive", "secret"] as const;
export type Sensitivity = (typeof SENSITIVITIES)[number];

export const VISIBILITIES = ["visible", "labeled", "hidden"] as const;
export type Visibility = (typeof VISIBILITIES)[number];

export interface ObjectRow {
    object_id: string;
    object_kind: string;
    domain_id: string;
    source_kind: string;
    source_id: string;
    source_revision: number;
    created_commit_seq: number;
    invalidated_commit_seq: number | null;
    superseded_by: string | null;
    sensitivity: Sensitivity;
}

export interface MutationToken {
    object_id: string;
    known_as_of: number;
}

export interface DecisionPayload {
    summary: string;
    rationale: string;
    /** The stored names of who wrote the decision and of whom it applies to; a row that names neither carries neither. */
    author?: string;
    applies_to?: string;
}

/** The decision row a `decision` object carries; other object kinds carry none. */
export interface ReadDecision {
    decision_kind: string;
    payload: DecisionPayload;
}

export interface ReadRow {
    object: ObjectRow;
    visibility: Visibility;
    labeled: boolean;
    scope_id: string | null;
    token: MutationToken;
    decision?: ReadDecision;
}

export const MEMORY_DOMAIN_ID = "memory";

/**
 * `kernel.read` rejects a longer `object_ids` filter with `invalid_params`.
 * A filtered read scopes visible rows to named objects before the daemon applies its row cap, so a targeted lookup reaches rows a capped unfiltered read drops.
 */
export const MAX_READ_OBJECT_IDS = 64;
/** The most items one `review.candidates` page carries (host wire protocol, section 7.8). */
export const CANDIDATES_PAGE_MAX = 64;

/** `kernel.commit` rejects an envelope carrying more operations with `invalid_params` before any kernel work. Mirrors the daemon route's `MAX_OPERATIONS`. */
export const MAX_COMMIT_OPERATIONS = 256;

/** `kernel.commit` rejects an envelope carrying more tokens with `invalid_params` before any kernel work. Mirrors the daemon route's `MAX_TOKENS`. */
export const MAX_COMMIT_TOKENS = 1024;

/** A decision row in the memory domain; `decision_kind` carries the memory category, not the domain. */
export function isMemoryDecisionRow(row: ReadRow): row is ReadRow & { decision: ReadDecision } {
    return row.decision !== undefined && row.object.domain_id === MEMORY_DOMAIN_ID;
}

export interface ReadPayload {
    known_as_of: number;
    tip: number;
    gated: boolean;
    /** Whether the daemon dropped rows to fit its per-read row and byte bounds; dropped rows are the oldest, and objects they name still mutate through commit-side token checks. */
    truncated: boolean;
    rows: ReadRow[];
    /** The memories that the block of a new session has no room for. Absent where nobody asked, or the daemon could not fit one. */
    block_left_out?: string[];
}

/** The event kinds a host command may name; each is a disposition transition the kernel's fixed table resolves, never a maturity promotion. */
export const DISPOSITION_EVENTS = [
    "mark_stale",
    "mark_disputed",
    "explicit_reject",
    "contradict",
    "quarantine",
] as const;
export type DispositionEvent = (typeof DISPOSITION_EVENTS)[number];

/** What one disposition operation did or would do. `outcome` is the kernel's command result and `disposition` the resulting state; `denied` marks a relaxation refused for want of a valid approval. */
export interface DispositionResult {
    object_id: string;
    event: DispositionEvent;
    outcome: string;
    previous_disposition: string;
    disposition: string;
    denied: boolean;
}

export interface SurfaceVisibilities {
    auto_inject: Visibility;
    auto_search: Visibility;
    explicit_search: Visibility;
}

/** `visibility_changes` is true when a surface that serves the object now would show a different verdict afterwards. */
export interface DispositionPreview extends DispositionResult {
    current: SurfaceVisibilities;
    projected: SurfaceVisibilities;
    visibility_changes: boolean;
}

export interface PreviewPayload {
    known_as_of: number;
    previews: DispositionPreview[];
    /** Present when the intent's identity is already recorded: the commit would replay this receipt, so nothing was judged and `previews` is empty. */
    receipt?: { commit_seq: number; replayed: true };
}

export interface CommitPayload {
    receipt: { commit_seq: number; replayed: boolean };
    known_as_of: number;
    tokens: MutationToken[];
    /** IDs of supersede survivors whose replacement spec was discarded because the survivor was already live; the daemon only re-pointed the predecessor, so the submitted content was not written. */
    merged: string[];
    /** One entry per disposition operation, in request order. */
    dispositions: DispositionResult[];
}

export interface ParsedResponse {
    state: MemoryState;
    /** The response body minus `state`; empty when the state is not `available`. */
    payload: Record<string, unknown>;
}

const UNRECOGNIZED: MemoryState = invalid("unrecognized_state");

function isNonNegativeInteger(value: unknown): value is number {
    return typeof value === "number" && Number.isSafeInteger(value) && value >= 0;
}

function isStringArray(value: unknown): value is string[] {
    return Array.isArray(value) && value.every((item) => typeof item === "string");
}

function oneOf<const T extends readonly string[]>(set: T, value: unknown): value is T[number] {
    return typeof value === "string" && (set as readonly string[]).includes(value);
}

/** The transport hands back either the body or `{result: body}`. */
function responseBody(raw: unknown): Record<string, unknown> | null {
    if (!isRecord(raw)) return null;
    if (isRecord(raw.result) && !("state" in raw)) return raw.result;
    return raw;
}

export function parseKernelState(raw: unknown): MemoryState {
    if (!isRecord(raw) || typeof raw.kind !== "string") return UNRECOGNIZED;
    switch (raw.kind) {
        case "available":
            return { kind: "available" };
        case "stale":
        case "abstained":
            if (
                !isNonNegativeInteger(raw.lag_positions) ||
                !isNonNegativeInteger(raw.oldest_unconsumed_age_ms)
            ) {
                return UNRECOGNIZED;
            }
            return {
                kind: raw.kind,
                lag_positions: raw.lag_positions,
                oldest_unconsumed_age_ms: raw.oldest_unconsumed_age_ms,
            };
        case "unavailable":
            return oneOf(UNAVAILABLE_REASONS, raw.reason)
                ? { kind: "unavailable", reason: raw.reason as DaemonUnavailableReason }
                : UNRECOGNIZED;
        case "conflict":
            return oneOf(CONFLICT_REASONS, raw.reason)
                ? { kind: "conflict", reason: raw.reason as ConflictReason }
                : UNRECOGNIZED;
        case "invalid":
            if (raw.reason === "unsupported_retention" && raw.path === "memory_write")
                return { kind: "invalid", reason: raw.reason, path: raw.path };
            return oneOf(INVALID_REASONS, raw.reason)
                ? { kind: "invalid", reason: raw.reason as DaemonInvalidReason }
                : UNRECOGNIZED;
        default:
            return UNRECOGNIZED;
    }
}

export function parseKernelResponse(raw: unknown): ParsedResponse {
    const body = responseBody(raw);
    if (!body) return { state: UNRECOGNIZED, payload: {} };
    const state = parseKernelState(body.state);
    if (state.kind !== "available") return { state, payload: {} };
    const { state: _state, ...payload } = body;
    return { state, payload };
}

function parseToken(raw: unknown): MutationToken | null {
    if (!isRecord(raw)) return null;
    if (typeof raw.object_id !== "string" || !isNonNegativeInteger(raw.known_as_of)) return null;
    return { object_id: raw.object_id, known_as_of: raw.known_as_of };
}

function parseTokens(raw: unknown): MutationToken[] | null {
    if (!Array.isArray(raw)) return null;
    const tokens: MutationToken[] = [];
    for (const item of raw) {
        const token = parseToken(item);
        if (!token) return null;
        tokens.push(token);
    }
    return tokens;
}

function parseStrings(raw: unknown): string[] | null {
    if (!Array.isArray(raw)) return null;
    const strings: string[] = [];
    for (const item of raw) {
        if (typeof item !== "string") return null;
        strings.push(item);
    }
    return strings;
}

/** Half of a surrogate pair. It has no UTF-8 form, so no JSON the daemon emits carries one, and no id holds one. */
export const LONE_SURROGATE = /\p{Surrogate}/u;

function parseObjectRow(raw: unknown): ObjectRow | null {
    if (!isRecord(raw)) return null;
    const strings = ["object_id", "object_kind", "domain_id", "source_kind", "source_id"] as const;
    for (const key of strings) {
        if (typeof raw[key] !== "string") return null;
    }
    if (LONE_SURROGATE.test(raw.object_id as string)) return null;
    if (!isNonNegativeInteger(raw.source_revision)) return null;
    if (!isNonNegativeInteger(raw.created_commit_seq)) return null;
    // The registry's CHECK constraint keeps an invalidation strictly after creation.
    if (
        raw.invalidated_commit_seq !== null &&
        (!isNonNegativeInteger(raw.invalidated_commit_seq) ||
            raw.invalidated_commit_seq <= raw.created_commit_seq)
    ) {
        return null;
    }
    if (raw.superseded_by !== null && typeof raw.superseded_by !== "string") return null;
    if (!oneOf(SENSITIVITIES, raw.sensitivity)) return null;
    return {
        object_id: raw.object_id as string,
        object_kind: raw.object_kind as string,
        domain_id: raw.domain_id as string,
        source_kind: raw.source_kind as string,
        source_id: raw.source_id as string,
        source_revision: raw.source_revision,
        created_commit_seq: raw.created_commit_seq,
        invalidated_commit_seq: raw.invalidated_commit_seq,
        superseded_by: raw.superseded_by,
        sensitivity: raw.sensitivity,
    };
}

/** `undefined` for an absent or null decision; `null` for a malformed one. */
function parseReadDecision(raw: unknown): ReadDecision | undefined | null {
    if (raw === undefined || raw === null) return undefined;
    if (!isRecord(raw) || typeof raw.decision_kind !== "string") return null;
    const payload = raw.payload;
    if (!isRecord(payload)) return null;
    if (typeof payload.summary !== "string" || typeof payload.rationale !== "string") return null;
    // A name that is present is a string: read as absent, a broken `applies_to` would say that the store names no principal the record applies to.
    const { author, applies_to } = payload;
    if (author !== undefined && typeof author !== "string") return null;
    if (applies_to !== undefined && typeof applies_to !== "string") return null;
    return {
        decision_kind: raw.decision_kind,
        payload: {
            summary: payload.summary,
            rationale: payload.rationale,
            ...(author === undefined ? {} : { author }),
            ...(applies_to === undefined ? {} : { applies_to }),
        },
    };
}

function parseReadRow(raw: unknown): ReadRow | null {
    if (!isRecord(raw)) return null;
    const object = parseObjectRow(raw.object);
    const token = parseToken(raw.token);
    if (!object || !token) return null;
    if (!oneOf(VISIBILITIES, raw.visibility) || typeof raw.labeled !== "boolean") return null;
    if (raw.visibility === "hidden" || object.sensitivity === "secret") return null;
    if (raw.labeled !== (raw.visibility === "labeled")) return null;
    if (raw.scope_id !== null && typeof raw.scope_id !== "string") return null;
    if (token.object_id !== object.object_id) return null;
    const decision = parseReadDecision(raw.decision);
    if (decision === null) return null;
    // A decision object always carries its decision row; a daemon that omits it
    // predates the field, and the row would otherwise vanish silently.
    if (decision === undefined && object.object_kind === "decision") return null;
    if (decision !== undefined && object.object_kind !== "decision") return null;
    return {
        object,
        visibility: raw.visibility,
        labeled: raw.labeled,
        scope_id: raw.scope_id,
        token,
        ...(decision === undefined ? {} : { decision }),
    };
}

export type Parsed<P> = { state: MemoryState; payload: P | null };

function failed<P>(): Parsed<P> {
    return { state: UNRECOGNIZED, payload: null };
}

export function parseReadResponse(raw: unknown): Parsed<ReadPayload> {
    const { state, payload } = parseKernelResponse(raw);
    if (state.kind !== "available") return { state, payload: null };
    // A snapshot must not be newer than the store tip.
    if (
        !isNonNegativeInteger(payload.known_as_of) ||
        !isNonNegativeInteger(payload.tip) ||
        payload.known_as_of > payload.tip
    ) {
        return failed();
    }
    if (typeof payload.gated !== "boolean" || !Array.isArray(payload.rows)) return failed();
    // A daemon that predates the flag omits it.
    if (payload.truncated !== undefined && typeof payload.truncated !== "boolean") {
        return failed();
    }
    const truncated = payload.truncated === true;
    const { block_left_out } = payload;
    if (block_left_out !== undefined && !isStringArray(block_left_out)) return failed();
    const rows: ReadRow[] = [];
    for (const item of payload.rows) {
        const row = parseReadRow(item);
        if (!row || row.token.known_as_of !== payload.known_as_of) return failed();
        rows.push(row);
    }
    // The store keys an object by its id, so a page names each once. What is known by id would speak for both rows.
    if (new Set(rows.map((row) => row.object.object_id)).size < rows.length) return failed();
    return {
        state,
        payload: {
            known_as_of: payload.known_as_of,
            tip: payload.tip,
            gated: payload.gated,
            truncated,
            rows,
            ...(block_left_out === undefined ? {} : { block_left_out }),
        },
    };
}

const CAUTIONS = ["inferred", "outdated", "disputed"] as const;
type StaleMarks = { stale: string[]; disputed: string[] };

/** Which of `ids` a `kernel.chain` answer says are marked stale, and which disputed (host wire protocol, section 7.12). An answer that leaves one of them `unresolved`, or gives an entry of no documented form, does not say it of all, so it is refused. */
export function parseStaleMarks(raw: unknown, ids: readonly string[]): Parsed<StaleMarks> {
    const { state, payload: chains } = parseChainEntries(raw, ids);
    if (chains === null) return { state, payload: null };
    const isResolved = ({ state, head_id, caution }: Record<string, unknown>) =>
        state === "resolved" &&
        typeof head_id === "string" &&
        (caution === undefined || oneOf(CAUTIONS, caution));
    if (!chains.every((chain) => chain.state === "absent" || isResolved(chain))) return failed();
    // A caution is the chain head's own, so it speaks only for a named id that is the head.
    const marked = (caution: string) => (id: string, at: number) => {
        const chain = chains[at];
        return chain?.state === "resolved" && chain.head_id === id && chain.caution === caution;
    };
    const stale = ids.filter(marked("outdated"));
    return { state, payload: { stale, disputed: ids.filter(marked("disputed")) } };
}

/** Own-head marks at the tip, and ids whose same live head could not be checked. */
export function parseContestMarks(
    raw: unknown,
    ids: readonly string[],
): Parsed<{ marked: string[]; unread: string[] }> {
    const { state, payload: chains } = parseChainEntries(raw, ids);
    if (chains === null) return { state, payload: null };
    const marked: string[] = [];
    const unread: string[] = [];
    for (const [at, id] of ids.entries()) {
        const head = chains[at];
        if (head?.state !== "resolved" || head.head_id !== id || head.head_live !== true)
            unread.push(id);
        else if (head.caution === "outdated" || head.caution === "disputed") marked.push(id);
        else if (head.caution !== undefined && head.caution !== "inferred") unread.push(id);
    }
    return { state, payload: { marked, unread } };
}

function parseDispositionResult(raw: unknown): DispositionResult | null {
    if (!isRecord(raw)) return null;
    if (typeof raw.object_id !== "string" || !oneOf(DISPOSITION_EVENTS, raw.event)) return null;
    for (const key of ["outcome", "previous_disposition", "disposition"] as const) {
        if (typeof raw[key] !== "string") return null;
    }
    if (typeof raw.denied !== "boolean") return null;
    return {
        object_id: raw.object_id,
        event: raw.event,
        outcome: raw.outcome as string,
        previous_disposition: raw.previous_disposition as string,
        disposition: raw.disposition as string,
        denied: raw.denied,
    };
}

function parseDispositionResults(raw: unknown): DispositionResult[] | null {
    if (!Array.isArray(raw)) return null;
    const results: DispositionResult[] = [];
    for (const item of raw) {
        const result = parseDispositionResult(item);
        if (!result) return null;
        results.push(result);
    }
    return results;
}

function parseSurfaceVisibilities(raw: unknown): SurfaceVisibilities | null {
    if (!isRecord(raw)) return null;
    const { auto_inject, auto_search, explicit_search } = raw;
    if (
        !oneOf(VISIBILITIES, auto_inject) ||
        !oneOf(VISIBILITIES, auto_search) ||
        !oneOf(VISIBILITIES, explicit_search)
    ) {
        return null;
    }
    return { auto_inject, auto_search, explicit_search };
}

const SURFACE_KEYS = ["auto_inject", "auto_search", "explicit_search"] as const;

/** The daemon's rule: a surface serving the object now would show a different verdict; a hidden surface changing is not a visible change. */
export function visibilityChanges(
    current: SurfaceVisibilities,
    projected: SurfaceVisibilities,
): boolean {
    return SURFACE_KEYS.some(
        (surface) => current[surface] !== "hidden" && current[surface] !== projected[surface],
    );
}

function parseDispositionPreview(raw: unknown): DispositionPreview | null {
    const result = parseDispositionResult(raw);
    if (!result || !isRecord(raw)) return null;
    const current = parseSurfaceVisibilities(raw.current);
    const projected = parseSurfaceVisibilities(raw.projected);
    if (!current || !projected || typeof raw.visibility_changes !== "boolean") return null;
    // The flag gates the confirmation prompt, so a reply whose flag disagrees with its own verdicts is refused rather than trusted.
    if (raw.visibility_changes !== visibilityChanges(current, projected)) return null;
    return { ...result, current, projected, visibility_changes: raw.visibility_changes };
}

export function parsePreviewResponse(raw: unknown): Parsed<PreviewPayload> {
    const { state, payload } = parseKernelResponse(raw);
    if (state.kind !== "available") return { state, payload: null };
    if (!isNonNegativeInteger(payload.known_as_of) || !Array.isArray(payload.previews)) {
        return failed();
    }
    const previews: DispositionPreview[] = [];
    for (const item of payload.previews) {
        const preview = parseDispositionPreview(item);
        if (!preview) return failed();
        previews.push(preview);
    }
    if (payload.receipt === undefined) {
        return { state, payload: { known_as_of: payload.known_as_of, previews } };
    }
    const receipt = payload.receipt;
    if (!isRecord(receipt) || !isNonNegativeInteger(receipt.commit_seq)) return failed();
    if (receipt.replayed !== true || previews.length > 0) return failed();
    return {
        state,
        payload: {
            known_as_of: payload.known_as_of,
            previews,
            receipt: { commit_seq: receipt.commit_seq, replayed: true },
        },
    };
}

export function parseCommitResponse(raw: unknown): Parsed<CommitPayload> {
    const { state, payload } = parseKernelResponse(raw);
    if (state.kind !== "available") return { state, payload: null };
    const receipt = payload.receipt;
    if (!isRecord(receipt) || !isNonNegativeInteger(receipt.commit_seq)) return failed();
    if (typeof receipt.replayed !== "boolean") return failed();
    // `known_as_of` and every token position are `receipt.commit_seq` on the daemon side; a payload that disagrees would cache a mutation boundary that masks an intervening change or forces a spurious conflict.
    if (payload.known_as_of !== receipt.commit_seq) return failed();
    const tokens = parseTokens(payload.tokens);
    if (!tokens || tokens.some((token) => token.known_as_of !== receipt.commit_seq)) {
        return failed();
    }
    // A daemon that predates the field omits it.
    const merged = payload.merged === undefined ? [] : parseStrings(payload.merged);
    if (!merged) return failed();
    // The daemon omits the list when the envelope carried no disposition.
    const dispositions =
        payload.dispositions === undefined ? [] : parseDispositionResults(payload.dispositions);
    if (!dispositions) return failed();
    return {
        state,
        payload: {
            receipt: { commit_seq: receipt.commit_seq, replayed: receipt.replayed },
            known_as_of: receipt.commit_seq,
            tokens,
            merged,
            dispositions,
        },
    };
}

/** Terminal codes `retrieval.query` answers instead of a ranking. */
const ROUTE_TERMINALS = [
    "unauthorized",
    "deadline",
    "cancelled",
    "lane_unavailable",
    "required_context_failure",
    "disabled",
] as const;
export type RouteTerminal = (typeof ROUTE_TERMINALS)[number];

export const ROUTE_LANES = ["exact", "lexical", "dense"] as const;
export type RouteLane = (typeof ROUTE_LANES)[number];

/** The canonical decision a ranked claim occurrence validated to on the daemon's explicit-search surface. */
export interface RouteCanonicalReference {
    decision_object_id: string;
    source_revision: number;
    /** `labeled` obliges the rendered result to carry the claim's label. */
    visibility: "visible" | "labeled";
    /** The claim's causal class at the daemon's validation snapshot; it informs presentation, never ranking. */
    causality: RouteCausality;
}

/** The closed set of causal-class codes; the daemon emits a new code only in the change that adds it here, while the plugins ship with the daemon in one payload. */
export const ROUTE_CAUSALITIES = ["direct_observation", "derived_reinjection", "unknown"] as const;
export type RouteCausality = (typeof ROUTE_CAUSALITIES)[number];

export interface RouteEntry {
    occurrence_id: string;
    /** 1-based fused position; positions rise strictly across a ranking and skip where the daemon withheld an occurrence. */
    position: number;
    /** Lanes that ranked the occurrence, in route lane order. */
    lanes: RouteLane[];
    canonical: RouteCanonicalReference | null;
}

export type QueryPayload =
    | {
          kind: "fused";
          degraded: boolean;
          truncated: boolean;
          lanes: Record<RouteLane, LaneStatus>;
          entries: RouteEntry[];
      }
    | { kind: "terminal"; terminal: RouteTerminal; reason: string | null };

/** `reason` is the bound that decided the lane's status; `also` names the lane's further bounds, in the daemon's order. */
export type LaneStatus = { status: string; reason: string | null; also: string[] };

function parseRouteEntry(raw: unknown): RouteEntry | null {
    if (!isRecord(raw) || typeof raw.occurrence_id !== "string") return null;
    if (!isNonNegativeInteger(raw.position) || raw.position < 1 || !isRecord(raw.lanes)) {
        return null;
    }
    const contributing = raw.lanes;
    if (Object.keys(contributing).some((lane) => !ROUTE_LANES.includes(lane as RouteLane))) {
        return null;
    }
    const lanes = ROUTE_LANES.filter((lane) => contributing[lane] !== undefined);
    let canonical: RouteCanonicalReference | null = null;
    if (raw.canonical !== undefined) {
        const reference = raw.canonical;
        if (
            !isRecord(reference) ||
            typeof reference.decision_object_id !== "string" ||
            !isNonNegativeInteger(reference.source_revision) ||
            (reference.visibility !== "visible" && reference.visibility !== "labeled") ||
            !oneOf(ROUTE_CAUSALITIES, reference.causality)
        ) {
            return null;
        }
        canonical = {
            decision_object_id: reference.decision_object_id,
            source_revision: reference.source_revision,
            visibility: reference.visibility,
            causality: reference.causality,
        };
    }
    return { occurrence_id: raw.occurrence_id, position: raw.position, lanes, canonical };
}

/**
 * `retrieval.query` answers a bare ranking or terminal document. Before the route runs, the daemon's shared kernel scope binding answers a project mismatch or an unopened store with a state-only envelope, which keeps its typed state; an envelope claiming `available` carries no ranking and is `unrecognized_state`, as is any other shape.
 */
export function parseQueryResponse(raw: unknown): Parsed<QueryPayload> {
    if (!isRecord(raw)) return failed();
    if (raw.kind === undefined && raw.state !== undefined) {
        const state = parseKernelState(raw.state);
        return state.kind === "available" ? failed() : { state, payload: null };
    }
    if (raw.kind === "terminal") {
        if (!ROUTE_TERMINALS.includes(raw.terminal as RouteTerminal)) return failed();
        if (raw.reason !== undefined && typeof raw.reason !== "string") return failed();
        return {
            state: available(),
            payload: {
                kind: "terminal",
                terminal: raw.terminal as RouteTerminal,
                reason: typeof raw.reason === "string" ? raw.reason : null,
            },
        };
    }
    if (raw.kind !== "fused") return failed();
    if (typeof raw.degraded !== "boolean" || typeof raw.truncated !== "boolean") return failed();
    if (!isRecord(raw.lanes) || !Array.isArray(raw.entries)) return failed();
    const lanes = {} as Record<RouteLane, LaneStatus>;
    for (const lane of ROUTE_LANES) {
        const status = raw.lanes[lane];
        if (!isRecord(status) || typeof status.status !== "string") return failed();
        if (status.reason !== undefined && typeof status.reason !== "string") return failed();
        if (status.also !== undefined && !isStringArray(status.also)) return failed();
        lanes[lane] = {
            status: status.status,
            reason: typeof status.reason === "string" ? status.reason : null,
            also: status.also ?? [],
        };
    }
    // The daemon drops withheld occurrences after fusion and keeps each survivor's fused position, so positions rise strictly but may skip.
    const entries: RouteEntry[] = [];
    let previous = 0;
    for (const item of raw.entries) {
        const entry = parseRouteEntry(item);
        if (!entry || entry.position <= previous) return failed();
        previous = entry.position;
        entries.push(entry);
    }
    return {
        state: available(),
        payload: {
            kind: "fused",
            degraded: raw.degraded,
            truncated: raw.truncated,
            lanes,
            entries,
        },
    };
}

/** The terminals `review.candidates` answers in place of a page. */
export const CANDIDATE_TERMINALS = ["disabled", "store_unavailable", "not_live"] as const;
export type CandidateTerminal = (typeof CANDIDATE_TERMINALS)[number];

/** One `review.candidates` item: ids, integers, and times; `score` is in basis points. */
export interface CandidateItem {
    evidence_id: string;
    decision_object_id: string;
    decision_id: string;
    matched_terms: number;
    decision_terms: number;
    score: number;
    publish_tip: number;
    created_at_ms: number;
}

export type CandidatesPayload =
    | { kind: "page"; as_of: number; items: CandidateItem[]; next: string | null }
    | { kind: "terminal"; terminal: CandidateTerminal };

export const CANDIDATE_ITEM_KEYS = [
    "evidence_id",
    "decision_object_id",
    "decision_id",
    "matched_terms",
    "decision_terms",
    "score",
    "publish_tip",
    "created_at_ms",
] as const satisfies readonly (keyof CandidateItem)[];

/** Fails to compile when `CandidateItem` gains a key the list above omits. */
const CANDIDATE_ITEM_KEYS_COVER_THE_ITEM: Exclude<
    keyof CandidateItem,
    (typeof CANDIDATE_ITEM_KEYS)[number]
> extends never
    ? true
    : never = true;
void CANDIDATE_ITEM_KEYS_COVER_THE_ITEM;

/** The candidate store holds an id of 1 to 512 UTF-8 bytes with no control character, and the dispute route accepts the same shape, so an item carrying another is one no row stored. */
const STORABLE_ID_MAX_BYTES = 512;
const CONTROL_CHARACTER = /\p{Cc}/u;
function isStorableId(value: unknown): value is string {
    if (
        typeof value !== "string" ||
        value.length === 0 ||
        CONTROL_CHARACTER.test(value) ||
        LONE_SURROGATE.test(value)
    ) {
        return false;
    }
    return new TextEncoder().encode(value).length <= STORABLE_ID_MAX_BYTES;
}

const TERMS_MAX = 4_294_967_295;

function parseCandidateItem(raw: unknown): CandidateItem | null {
    if (!isRecord(raw) || Object.keys(raw).length !== CANDIDATE_ITEM_KEYS.length) return null;
    const { evidence_id, decision_object_id, decision_id } = raw;
    const { matched_terms, decision_terms, score, publish_tip, created_at_ms } = raw;
    if (
        !isStorableId(evidence_id) ||
        !isStorableId(decision_object_id) ||
        !isStorableId(decision_id) ||
        !isNonNegativeInteger(matched_terms) ||
        !isNonNegativeInteger(decision_terms) ||
        !isNonNegativeInteger(score) ||
        !isNonNegativeInteger(publish_tip) ||
        !isNonNegativeInteger(created_at_ms)
    ) {
        return null;
    }
    // A row holds `1 <= matched_terms <= decision_terms` in the store's u32 columns, so `matched_terms * 10000` is exact in a double, and `score = matched_terms * 10000 / decision_terms` in integer arithmetic.
    if (
        matched_terms < 1 ||
        decision_terms < matched_terms ||
        decision_terms > TERMS_MAX ||
        score < 1 ||
        score !== Math.floor((matched_terms * 10_000) / decision_terms)
    ) {
        return null;
    }
    return {
        evidence_id,
        decision_object_id,
        decision_id,
        matched_terms,
        decision_terms,
        score,
        publish_tip,
        created_at_ms,
    };
}

/** `later` follows `earlier` in a page: a lower score, the same score at an earlier creation time, or the same score and time at a greater evidence id in UTF-8 byte order, the order the store's `evidence_id>?` comparison uses. */
function inReaderOrder(earlier: CandidateItem, later: CandidateItem): boolean {
    if (earlier.score !== later.score) return later.score < earlier.score;
    if (earlier.created_at_ms !== later.created_at_ms) {
        return later.created_at_ms < earlier.created_at_ms;
    }
    return compareUtf8(earlier.evidence_id, later.evidence_id) < 0;
}

function compareUtf8(a: string, b: string): number {
    const encoder = new TextEncoder();
    const [x, y] = [encoder.encode(a), encoder.encode(b)];
    const shared = Math.min(x.length, y.length);
    for (let i = 0; i < shared; i += 1) {
        if (x[i] !== y[i]) return (x[i] as number) - (y[i] as number);
    }
    return x.length - y.length;
}

/** A `review.candidates` answer: a kernel state, a closed terminal, or a page whose items carry exactly the documented keys. */
export function parseCandidatesResponse(raw: unknown): Parsed<CandidatesPayload> {
    if (!isRecord(raw)) return failed();
    // The daemon answers a state on its own; a body carrying a state beside a kind is not its answer.
    if (raw.state !== undefined) {
        if (raw.kind !== undefined) return failed();
        const state = parseKernelState(raw.state);
        return state.kind === "available" ? failed() : { state, payload: null };
    }
    if (raw.kind === "terminal") {
        return oneOf(CANDIDATE_TERMINALS, raw.terminal)
            ? { state: available(), payload: { kind: "terminal", terminal: raw.terminal } }
            : failed();
    }
    if (raw.kind !== "page" || !isNonNegativeInteger(raw.as_of) || !Array.isArray(raw.items)) {
        return failed();
    }
    // The cursor is opaque to the client; the daemon judges its form on the way back in.
    const next = raw.next;
    if (next !== null && (typeof next !== "string" || next.length === 0)) return failed();
    if (raw.items.length > CANDIDATES_PAGE_MAX) return failed();
    const items: CandidateItem[] = [];
    for (const entry of raw.items) {
        const item = parseCandidateItem(entry);
        // The daemon leaves out a row whose publish_tip is past as_of and orders a page by score descending, creation time descending, then evidence id ascending, so a page breaking either is not its answer.
        if (!item || item.publish_tip > raw.as_of) return failed();
        const previous = items.at(-1);
        if (previous && !inReaderOrder(previous, item)) return failed();
        // The store keys a row by its evidence id within the decision, so a page names each id once.
        if (items.some((earlier) => earlier.evidence_id === item.evidence_id)) return failed();
        items.push(item);
    }
    return {
        state: available(),
        payload: { kind: "page", as_of: raw.as_of, items, next },
    };
}

/** The entries of a `kernel.chain` answer, one beside each of `ids` (host wire protocol, section 7.12). */
function parseChainEntries(
    raw: unknown,
    ids: readonly string[],
): Parsed<Record<string, unknown>[]> {
    const { state, payload } = parseKernelResponse(raw);
    if (state.kind !== "available") return { state, payload: null };
    const chains = payload.chains;
    if (!Array.isArray(chains) || chains.length !== ids.length || !chains.every(isRecord)) {
        return failed();
    }
    return { state, payload: chains };
}

/** The live head of the chain of each of `ids` that a `kernel.chain` answer gives one for. Each entry stands apart: one that is `absent` or `unresolved`, or whose head is not live, leaves out its own id alone. */
export function parseChainHeads(
    raw: unknown,
    ids: readonly string[],
): Parsed<{ heads: ReadonlyMap<string, string> }> {
    const { state, payload: chains } = parseChainEntries(raw, ids);
    if (chains === null) return { state, payload: null };
    const heads = new Map<string, string>();
    for (const [at, id] of ids.entries()) {
        const chain = chains[at];
        if (chain?.state !== "resolved" || chain.head_live !== true) continue;
        if (typeof chain.head_id === "string") heads.set(id, chain.head_id);
    }
    return { state, payload: { heads } };
}

/** Where the chain of an id ends, and whether that head lives. */
export type ChainEnds = ReadonlyMap<string, { head: string; live: boolean }>;

/** One result that a tool gave in a session of the project, cut around the words that were asked for. */
export interface PrintedOutput {
    tool: string;
    session_id: string;
    at_ms: number;
    status: "completed" | "error";
    exit_code?: number;
    /** Whether the harness had cut the result ahead of the daemon. */
    truncated?: boolean;
    text: string;
}

export interface ToolOutputPayload {
    /** At most three, the best first. */
    hits: PrintedOutput[];
    /** Where a bound kept results out: how many, and the time of the oldest one that was looked through. */
    left_out?: number;
    since_ms?: number;
}

function isPrintedOutput(raw: unknown): raw is PrintedOutput {
    if (!isRecord(raw)) return false;
    const { tool, session_id, at_ms, status, exit_code, truncated, text } = raw;
    return (
        [tool, session_id, text].every((value) => typeof value === "string") &&
        isNonNegativeInteger(at_ms) &&
        (status === "completed" || status === "error") &&
        (exit_code === undefined || Number.isSafeInteger(exit_code)) &&
        (truncated === undefined || typeof truncated === "boolean")
    );
}

export function parseToolOutputResponse(raw: unknown): Parsed<ToolOutputPayload> {
    const { state, payload } = parseKernelResponse(raw);
    if (state.kind !== "available") return { state, payload: null };
    const { hits, left_out, since_ms } = payload;
    if (!Array.isArray(hits) || !hits.every(isPrintedOutput)) return failed();
    for (const count of [left_out, since_ms])
        if (count !== undefined && !isNonNegativeInteger(count)) return failed();
    return { state, payload: { hits, left_out, since_ms } as ToolOutputPayload };
}

/** The head of the chain of each of `ids` that a `kernel.chain` answer resolves, live or not. An id that is its own head and does not live was retired with no version in its place. Each entry stands apart, as in `parseChainHeads`. */
export function parseChainEnds(raw: unknown, ids: readonly string[]): Parsed<{ ends: ChainEnds }> {
    const { state, payload: chains } = parseChainEntries(raw, ids);
    if (chains === null) return { state, payload: null };
    const ends = new Map<string, { head: string; live: boolean }>();
    for (const [at, id] of ids.entries()) {
        const { state: entry, head_id: head, head_live: live } = chains[at] ?? {};
        if (entry !== "resolved" || typeof head !== "string" || typeof live !== "boolean") continue;
        ends.set(id, { head, live });
    }
    return { state, payload: { ends } };
}
