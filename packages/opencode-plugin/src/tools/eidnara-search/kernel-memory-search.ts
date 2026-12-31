/**
 * Memory search ranks kernel memory rows from the project's visible rows,
 * which the daemon serves in bounded pages.
 */

import { Buffer } from "node:buffer";
import { createHash } from "node:crypto";

import { Deadline } from "../../shared/host-client";
import {
    isAvailable,
    isMemoryDecisionRow,
    type KernelClient,
    MAX_READ_OBJECT_IDS,
    type MemoryState,
    type ReadCursor,
    type ReadDecision,
    type ReadRow,
    type RouteCausality,
    type Surface,
    unavailable,
} from "../../shared/kernel-client";
import {
    ANTI_MEMORY_CATEGORY,
    type AntiMemoryPayload,
    antiMemoryExpired,
    parseAntiMemoryContent,
} from "../../shared/kernel-client/anti-memory";
import { isRecord } from "../../shared/record-type-guard";
import { EIDNARA_MEMORY_SOURCE_ID, FINDING_CATEGORY } from "../eidnara-memory/constants";
import {
    MAX_QUERY_ATOMS,
    MAX_RENDER_FIELD_BYTES,
    parseObjectIdQuery,
    splitQueryOperands,
} from "./bounds";

/** The observation that contests a user's statement: its own result id and excerpt. The excerpt is absent when its text or tip caution could not be checked. */
export interface MemoryContest {
    memory: string;
    excerpt?: string;
    /** Present where the excerpt ends in the ellipsis of its own cut. */
    isCut?: true;
}

export interface MemorySearchResult {
    source: "memory";
    /** The memory's stored text. */
    content: string;
    /** Decision rationale served alongside the stored text; lexical ranking scores it, so renderers that show ranked text include it. That of a finding is its evidence. */
    rationale?: string;
    score: number;
    /** Kernel object id of the memory (`mem_<32hex>`). */
    objectId: string;
    category: string;
    matchType: KernelMemoryMatchType;
    /** The route lanes that ranked a `fused` result. */
    lanes?: readonly string[];
    /** Present where the row is recorded under the memory tool's lineage. Its absence says nothing of the writer: the row can be capture's, another writer's, or a captured memory that the tool revised. */
    sourceName?: typeof EIDNARA_MEMORY_SOURCE_ID;
    policyLabel?: "labeled" | "stale";
    /** The causal class the daemon's route validated a `fused` result's claim under: `direct_observation`, `derived_reinjection`, or `unknown`. */
    provenance?: RouteCausality;
    /** Exact SHA-256 digest of the served revision's content bytes. */
    contentDigest?: string;
    /** The memory capture recorded as contradicting this user statement, before `resolveContests` judges whether the daemon serves it. */
    contestingMemoryId?: string;
    /** Present when capture recorded an observation that contradicts this user statement and the daemon serves that observation on explicit search. */
    contestedBy?: MemoryContest;
    /** `work` is present when the capture rationale specifies `lifetime: "current_work"`. */
    work?: WorkInProgress;
    /** Present on a labeled capture row whose rationale holds `changed_by`: a session review found a later user message that replaced the statement or made it moot. */
    changedBy?: MemoryChange;
}

/** A labeled row whose `changed_by` holds `effect` `replaced` or `moot`, a string `session`, and a string `message` supplies `effect`, and `memory` when the record names the row of the user's later sentence as a string. */
export interface MemoryChange {
    effect: "replaced" | "moot";
    memory?: string;
}

/** A labeled row whose `ended_by` holds a string `memory` and a string `session` reports `ended` and supplies `endedBy`. Otherwise, unlabeled rows report `live` and labeled rows omit `state`. */
export interface WorkInProgress {
    state?: "live" | "ended";
    endedBy?: string;
}

export interface AntiMemorySearchResult {
    source: "anti_memory";
    score: number;
    /** Kernel object id of the anti-memory (`mem_<32hex>`). */
    objectId: string;
    contentDigest: string;
    normalizedHash: string;
    trigger: string;
    rejectedStrategy: string;
    rejectionReason: string;
    saferAlternative: string | null;
    /** Decision rationale served alongside the anti-memory summary; lexical ranking scores it, so renderers that show ranked text include it. */
    rationale?: string;
    matchType: KernelMemoryMatchType | "semantic";
    /** The route lanes that ranked a `fused` result. */
    lanes?: readonly string[];
    policyLabel?: "labeled" | "stale";
    /** The causal class the daemon's route validated a `fused` result's claim under. */
    provenance?: RouteCausality;
}

export type KernelMemorySearchResult = MemorySearchResult | AntiMemorySearchResult;

/** How a result matched: `exact` for an object-id lookup and for a captured memory whose record names the whole query as its session or message, `lexical` for term-overlap ranking, `fused` for the daemon's ranked route. */
export type KernelMemoryMatchType = "exact" | "lexical" | "fused";

export type ChunkedObjectRead =
    | {
          ok: true;
          rows: ReadRow[];
          /** The commit sequence all rows were read at. */
          knownAsOf: number;
          unresolvedObjectIds: string[];
      }
    | { ok: false; state: MemoryState };

/**
 * Reads the named objects through the daemon's id filter, halving any chunk
 * whose reply is truncated: the filter bypasses the daemon's row cap but not
 * its serialization byte budget, and the budget keeps a newest-first prefix,
 * so a truncated filtered read has silently dropped the oldest named rows.
 * The daemon serves a page's first row whatever it weighs, so halving
 * reaches complete chunks by the single-id floor at the latest; a single id
 * whose read still reports truncated without serving its row, which a daemon
 * built before that rule sends, lands in `unresolvedObjectIds` instead of
 * passing as proven-missing.
 *
 * Later chunks use the first reply's `known_as_of` as `asOf` to pin all rows to one store state. A caller that continues an earlier read passes that read's `knownAsOf` as `asOf`, and every chunk reads that store state. A mismatched `known_as_of` means chunks do not share one store state, and the read fails closed with `snapshot_diverged`.
 */
export async function readObjectRowsChunked(args: {
    client: KernelClient;
    surface: Surface;
    gated: boolean;
    /** Any length; the read issues one filtered request per `MAX_READ_OBJECT_IDS` ids, the client's filter bound. */
    objectIds: readonly string[];
    signal?: AbortSignal;
    /** Each chunk's read receives this deadline's remainder, so every chunk ends by the same instant. */
    deadline?: Deadline;
    /** The store state to read; absent or `null` reads the tip. */
    asOf?: number | null;
    /** `false` leaves the rows' mutation tokens out of the token cache, for a read that a user's command makes and the agent does not see. */
    cacheTokens?: false;
}): Promise<ChunkedObjectRead> {
    const rows: ReadRow[] = [];
    const unresolvedObjectIds: string[] = [];
    let snapshot: number | null = args.asOf ?? null;
    const pending: (readonly string[])[] = [];
    for (let start = 0; start < args.objectIds.length; start += MAX_READ_OBJECT_IDS) {
        pending.push(args.objectIds.slice(start, start + MAX_READ_OBJECT_IDS));
    }
    while (pending.length > 0) {
        const chunk = pending.pop() as readonly string[];
        const read = await args.client.read({
            surface: args.surface,
            gated: args.gated,
            objectIds: chunk,
            asOf: snapshot,
            ...(args.cacheTokens === false ? { cacheTokens: false } : {}),
            ...(args.signal ? { signal: args.signal } : {}),
            ...(args.deadline ? { deadlineMs: args.deadline.remainingMs() } : {}),
        });
        if (!isAvailable(read)) return { ok: false, state: read.state };
        if (snapshot === null) {
            snapshot = read.known_as_of;
        } else if (read.known_as_of !== snapshot) {
            return { ok: false, state: unavailable("snapshot_diverged") };
        }
        if (read.truncated && chunk.length > 1) {
            const mid = Math.ceil(chunk.length / 2);
            pending.push(chunk.slice(0, mid), chunk.slice(mid));
            continue;
        }
        rows.push(...read.rows);
        if (
            read.truncated &&
            chunk.length === 1 &&
            !read.rows.some((row) => row.object.object_id === chunk[0])
        ) {
            unresolvedObjectIds.push(chunk[0] as string);
        }
    }
    return { ok: true, rows, knownAsOf: snapshot ?? 0, unresolvedObjectIds };
}

export interface SnapshotWords {
    readonly terms: readonly string[];
    readonly total: number;
    /** The whole query, trimmed and in its own case, for the ids that are compared whole. */
    readonly whole: string;
}

/** Prepare one word list for every page and the final rank; count distinct terms before the cap. */
export function prepareSnapshotWords(query: string): SnapshotWords {
    const all = [
        ...new Set(splitQueryOperands(query.toLowerCase()).filter((term) => term.length >= 2)),
    ];
    return { terms: all.slice(0, MAX_QUERY_ATOMS), total: all.length, whole: query.trim() };
}

/** The attribution that capture puts ahead of a quotation in a summary (host wire protocol, section 7.9): `USER_STATED`, `RELAYED_TEXT` or `ASSISTANT_REPORTED` of the daemon's `memory_capture.rs`. The list is a copy and changes with those. */
export const CAPTURE_LABEL = /^(?:(?<typed>User stated)|Relayed text|Assistant reported): /;

/** What capture puts ahead of a pasted block of a user message (host wire protocol, section 7.9): a copy of `LABEL` of the daemon's `pasted_text.rs`, which changes with it. It names a message and no writer, so it is no attribution, and the words that terms are looked for in keep it. */
export const PASTED_LABEL = /^From a user message: /;

/**
 * The text that terms are looked for in: the summary and the rationale. A capture row gives the summary without its attribution label
 * and, of its `record`, the `lead` and `quote` alone; a rationale that is no record stays whole. The label and the record's
 * keys and fixed values repeat from rule to rule, so a term that matched them would find rules that do not say it.
 *
 * The gateway's Find takes the same two members of a record (`said` in `crates/portable-gateway/src/find.rs`) and keeps the
 * label. It goes by the record alone, where this scan asks for capture's row as well (`isCaptureRow`).
 */
function rowText(row: ReadRow, record: Record<string, unknown> | undefined): string {
    const decision = row.decision;
    if (!decision) return "";
    const { summary, rationale } = decision.payload;
    if (!isCaptureRow(row)) return `${summary}\n${rationale}`;
    const said = record
        ? [record.lead, record.quote].filter((text) => typeof text === "string")
        : [rationale];
    return [summary.replace(CAPTURE_LABEL, ""), ...said].join("\n");
}

/** The parsed payload of a rejected-approach row: `null` when its summary is not the field-labeled anti-memory text form, and `undefined` for every other row. */
export function antiMemoryPayloadOfRow(row: ReadRow): AntiMemoryPayload | null | undefined {
    const decision = row.decision;
    if (decision?.decision_kind !== ANTI_MEMORY_CATEGORY) return undefined;
    try {
        return parseAntiMemoryContent(decision.payload.summary);
    } catch {
        return null;
    }
}

/** The source id of the rows automatic capture writes; capture records a contest in the rationale of those rows (host wire protocol, section 7.9). */
const CAPTURE_SOURCE_ID = "memory_capture";
/** The source kind of those rows. */
const CAPTURE_SOURCE_KIND = "assistant";

/** The longest contest text a result shows, in characters; the daemon cuts the `<project-memory>` block's contest text at the same length (host wire protocol, section 7.9). */
export const CONTEST_EXCERPT_CHARS = 240;

/** The most bytes a quoted contest excerpt holds, one rendered field's bound; the daemon applies the same bound (host wire protocol, section 7.9). */
export const CONTEST_EXCERPT_BYTES = MAX_RENDER_FIELD_BYTES;

/** Runs of characters with the Unicode `White_Space` property, which the daemon folds with `str::split_whitespace`. JavaScript's `\s` holds U+FEFF and lacks U+0085, so the property is named. */
const UNICODE_WHITESPACE = /\p{White_Space}+/u;

/** The contesting text as one bounded, quoted literal: runs of Unicode whitespace fold to single spaces, the text is cut to `CONTEST_EXCERPT_CHARS` characters with an ellipsis, and to fewer when the quoted form would pass `CONTEST_EXCERPT_BYTES`, and the result is a JSON string, so the text stays inside its quotation marks whatever it holds. The daemon builds the same literal from the same text. */
export function contestExcerpt(text: string): string {
    const folded = text.split(UNICODE_WHITESPACE).filter(Boolean).join(" ");
    const chars = Array.from(folded);
    for (let kept = Math.min(chars.length, CONTEST_EXCERPT_CHARS); ; kept -= 1) {
        const shown = chars.slice(0, kept).join("") + (kept < chars.length ? "\u2026" : "");
        const quoted = JSON.stringify(shown);
        if (Buffer.byteLength(quoted, "utf8") <= CONTEST_EXCERPT_BYTES || kept === 0) return quoted;
    }
}

/** The excerpt of a contesting text, and whether it lacks a part of it. A text can end in an ellipsis of its writer's, so the excerpt's own end does not tell. */
function excerptOf(text: string): Pick<MemoryContest, "excerpt" | "isCut"> {
    const excerpt = contestExcerpt(text);
    const whole = text.split(UNICODE_WHITESPACE).filter(Boolean).join(" ");
    return JSON.parse(excerpt) === whole ? { excerpt } : { excerpt, isCut: true };
}

/** The longest ID of a memory named by a row's record that is shown verbatim (host wire protocol, section 7.9). */
export const CONTEST_ID_CHARS = 128;

const PLAIN_CONTEST_ID = new RegExp(`^[A-Za-z0-9_.:-]{1,${CONTEST_ID_CHARS}}$`);

/** Whether the id of a memory that a row's record names, as what contests, ends or changes it, is shown as written. It judges the characters and the length alone. The search quotes any other id. The memory list leaves it out of a change, and prints that of a contesting memory as `markableId` writes it. */
export function isPlainContestId(id: string): boolean {
    return PLAIN_CONTEST_ID.test(id);
}

/** IDs outside `PLAIN_CONTEST_ID` use `contestExcerpt`'s bounded quoting to contain writer-controlled text (host wire protocol, section 7.9). The header of a search result shows its own id by the same rule, and that of a memory its category as well. */
export function contestMemoryId(id: string): string {
    return isPlainContestId(id) ? id : contestExcerpt(id);
}

/** The id of the memory a capture recorded as contradicting a user's statement. The record names the memory and holds none of its text. `undefined` for a row capture did not write and for a rationale that names no contesting memory. */
function contestingMemoryOf(row: ReadRow, decision: ReadDecision): string | undefined {
    const { rationale } = decision.payload;
    // The shape of a capture decision, as the daemon's `is_capture_memory` reads it.
    const captured = holdsCaptureRecord(row);
    if (!captured || !rationale.includes("contested_by")) return undefined;
    let parsed: unknown;
    try {
        parsed = JSON.parse(rationale);
    } catch {
        return undefined;
    }
    const contest = isRecord(parsed) ? parsed.contested_by : undefined;
    // The whole record, as the daemon reads it: a string id, an integer commit, and a session that is a string, null, or absent.
    const whole =
        isRecord(contest) &&
        typeof contest.memory === "string" &&
        Number.isSafeInteger(contest.stated_seq) &&
        (contest.session === undefined ||
            contest.session === null ||
            typeof contest.session === "string");
    return whole ? (contest.memory as string) : undefined;
}

export function isCaptureRow(row: ReadRow): boolean {
    return (
        isMemoryDecisionRow(row) &&
        row.object.source_id === CAPTURE_SOURCE_ID &&
        row.object.source_kind === CAPTURE_SOURCE_KIND
    );
}

/** Whether the row's rationale can be capture's record. That of a finding is its evidence, also where the finding came of a captured memory. */
function holdsCaptureRecord(row: ReadRow): boolean {
    return isCaptureRow(row) && row.decision?.decision_kind !== FINDING_CATEGORY;
}

/** The record that capture keeps in the rationale of its row (host wire protocol, sections 7.9 and 7.13): a JSON object whose `source` is capture's. `undefined` for every other row and rationale, such as the reason of an agent that revised a captured memory. */
export function captureRecordOf(row: ReadRow): Record<string, unknown> | undefined {
    if (!row.decision || !holdsCaptureRecord(row)) return undefined;
    try {
        const parsed: unknown = JSON.parse(row.decision.payload.rationale);
        return isRecord(parsed) && parsed.source === CAPTURE_SOURCE_ID ? parsed : undefined;
    } catch {
        return undefined;
    }
}

/**
 * The commit that first stored the statement of the row, where a person typed it and it is served with no label;
 * `undefined` for any other row. It is the row's own commit but where capture wrote the statement anew under another id,
 * since a contest was recorded or lifted, or the words were typed again (`rewrite_statement` of the daemon's
 * `memory_capture.rs`): that record names it, and one that names no earlier commit tells nothing.
 * An agent's revision can keep capture's lineage, record and words, and always has the label, as does a statement that
 * capture wrote anew because it ended or no longer applies.
 */
export function typedStatementSeq(row: ReadRow): number | undefined {
    const record = row.labeled ? undefined : captureRecordOf(row);
    if (!record || !row.decision?.payload.summary.match(CAPTURE_LABEL)?.groups?.typed)
        return undefined;
    const own = row.object.created_commit_seq;
    const { contested_by: contest, stated_seq } = record;
    if (contest == null && stated_seq == null) return own;
    const holder = contest ?? record;
    const seq = isRecord(holder) ? holder.stated_seq : undefined;
    const isEarlier = typeof seq === "number" && Number.isSafeInteger(seq) && seq > 0 && seq < own;
    return isEarlier ? seq : undefined;
}

/** Reads `record`, the row's `captureRecordOf`: the state of the work that it classes `current_work`. A rationale that does not name capture as its source is no such record. */
function workInProgressOf(
    row: ReadRow,
    record: Record<string, unknown> | undefined,
): WorkInProgress | undefined {
    // A rejected approach is shown as a warning, which has no state of work.
    if (row.decision?.decision_kind === ANTI_MEMORY_CATEGORY) return undefined;
    if (record?.lifetime !== "current_work") return undefined;
    const end = record.ended_by;
    // The whole record, as the daemon writes it: the ending fact's id and the session whose message ended the work, on a labeled fact.
    if (
        row.labeled &&
        isRecord(end) &&
        typeof end.memory === "string" &&
        typeof end.session === "string"
    ) {
        return { state: "ended", endedBy: end.memory };
    }
    return row.labeled ? {} : { state: "live" };
}

function changeOf(row: ReadRow, decision: ReadDecision): MemoryChange | undefined {
    const { rationale } = decision.payload;
    if (!holdsCaptureRecord(row) || !row.labeled) return undefined;
    let parsed: unknown;
    try {
        parsed = JSON.parse(rationale);
    } catch {
        return undefined;
    }
    const change = isRecord(parsed) ? parsed.changed_by : undefined;
    // The whole record, as the daemon writes it: a closed effect, the session and the message that had the change, and the later sentence's row when one was recorded.
    if (
        !isRecord(change) ||
        (change.effect !== "replaced" && change.effect !== "moot") ||
        typeof change.session !== "string" ||
        typeof change.message !== "string"
    ) {
        return undefined;
    }
    return typeof change.memory === "string"
        ? { effect: change.effect, memory: change.memory }
        : { effect: change.effect };
}

/** Whether a reader is shown this memory as a contesting observation: a live memory decision the daemon serves on explicit search, labeled or not, with normal sensitivity, that is no pasted block of a user message (`PASTED_TEXT`). A pasted block is text the user passed on and contests no statement; the daemon records no contest that names one. */
function servesAsObservation(row: ReadRow): boolean {
    return (
        isMemoryDecisionRow(row) &&
        row.decision.decision_kind !== "PASTED_TEXT" &&
        row.object.invalidated_commit_seq === null &&
        row.visibility !== "hidden" &&
        row.object.sensitivity === "normal"
    );
}

/**
 * Fills `contestedBy` from each observation's own explicit-search row at `asOf`, fetched by id if needed. A row that does not serve there, or whose own live head has a stale or disputed caution at the tip, adds no contest line. If the row or tip check cannot be read, show only the id.
 */
export async function resolveContests(args: {
    client: KernelClient;
    results: KernelMemorySearchResult[];
    /** Rows already read at `asOf`. */
    rows: readonly ReadRow[];
    asOf: number | null;
    signal?: AbortSignal;
    deadline?: Deadline;
    /** `false` keeps the token of a contesting memory that is read here out of the token cache. */
    cacheTokens?: false;
}): Promise<string | undefined> {
    const pending = args.results.filter(
        (result): result is MemorySearchResult & { contestingMemoryId: string } =>
            result.source === "memory" && result.contestingMemoryId !== undefined,
    );
    if (pending.length === 0) return undefined;
    const connection = args.client.connectionIdentity();
    const known = new Map(args.rows.map((row) => [row.object.object_id, row]));
    const missing = [
        ...new Set(
            pending.map((result) => result.contestingMemoryId).filter((id) => !known.has(id)),
        ),
    ];
    const unreadIds = new Set<string>();
    if (missing.length > 0) {
        const read = await readObjectRowsChunked({
            client: args.client,
            surface: "explicit_search",
            gated: false,
            objectIds: missing,
            asOf: args.asOf,
            ...(args.cacheTokens === false ? { cacheTokens: false } : {}),
            ...(args.signal ? { signal: args.signal } : {}),
            ...(args.deadline ? { deadline: args.deadline } : {}),
        });
        if (read.ok && (args.asOf === null || read.knownAsOf === args.asOf)) {
            for (const row of read.rows) known.set(row.object.object_id, row);
            // An id a capped read left out is unread, not absent.
            for (const id of read.unresolvedObjectIds) unreadIds.add(id);
        } else {
            for (const id of missing) unreadIds.add(id);
        }
    }
    const candidates = [...new Set(pending.map((result) => result.contestingMemoryId))].filter(
        (id) => {
            const row = known.get(id);
            return row !== undefined && servesAsObservation(row);
        },
    );
    const marked = new Set<string>();
    const deadline = args.deadline?.stage(2_000) ?? args.client.startDeadline(2_000);
    const isCurrent = () => args.client.connectionIdentity() === connection;
    for (let from = 0; from < candidates.length; from += CHAIN_IDS) {
        const asked = candidates.slice(from, from + CHAIN_IDS);
        // A daemon that comes between two of these calls is asked nothing more. One that came ahead of them is not told apart here: the list reads its page once more behind it.
        const marks = isCurrent()
            ? await args.client.contestMarks({
                  objectIds: asked,
                  ...(args.signal ? { signal: args.signal } : {}),
                  deadlineMs: deadline.remainingMs(),
              })
            : undefined;
        const checked =
            marks !== undefined &&
            isAvailable(marks) &&
            !args.signal?.aborted &&
            !deadline.isExpired() &&
            isCurrent();
        for (const id of checked ? marks.marked : []) marked.add(id);
        for (const id of checked ? marks.unread : asked) unreadIds.add(id);
    }
    let unresolved = false;
    const excerpts = new Map<string, ReturnType<typeof excerptOf>>();
    for (const result of pending) {
        delete result.contestedBy;
        if (marked.has(result.contestingMemoryId)) continue;
        const row = known.get(result.contestingMemoryId);
        if (unreadIds.has(result.contestingMemoryId)) {
            result.contestedBy = { memory: result.contestingMemoryId };
            unresolved = true;
        } else if (row !== undefined && servesAsObservation(row) && row.decision) {
            const memory = result.contestingMemoryId;
            const excerpt = excerpts.get(memory) ?? excerptOf(row.decision.payload.summary);
            excerpts.set(memory, excerpt);
            result.contestedBy = { memory, ...excerpt };
        }
    }
    return unresolved
        ? "Memory: The memory that contradicts this could not be checked just now."
        : undefined;
}

/** A rejected-approach row emits `anti_memory`. An unparseable stored summary becomes a warning carrying the raw summary as the rejected strategy. Callers pass a previously parsed `antiMemory` value to reuse the parse result, and `stale` as the `policyLabel` of a row marked so. */
export function memoryResultFromRow(
    row: ReadRow,
    score: number,
    matchType: KernelMemoryMatchType,
    antiMemory = antiMemoryPayloadOfRow(row),
    policyLabel: KernelMemorySearchResult["policyLabel"] = row.labeled ? "labeled" : undefined,
): KernelMemorySearchResult {
    const decision = row.decision;
    if (decision?.decision_kind === ANTI_MEMORY_CATEGORY) {
        const payload = antiMemory ?? null;
        // The digest of the served summary stands in for both content hashes.
        const digest = createHash("sha256").update(decision.payload.summary, "utf8").digest("hex");
        return {
            source: "anti_memory",
            score,
            objectId: row.object.object_id,
            contentDigest: digest,
            normalizedHash: digest,
            trigger: payload?.trigger ?? "",
            rejectedStrategy: payload?.rejectedStrategy ?? decision.payload.summary,
            rejectionReason:
                payload?.rejectionReason ??
                `stored anti-memory payload is unparseable${policyLabel === "stale" ? "" : "; the approach stays rejected"}`,
            saferAlternative: payload?.saferAlternative ?? null,
            // `rowText` ranks the rationale, so the warning carries it too; a hit matched only in the rationale would otherwise display none of the matched terms and read as unrelated.
            ...(decision.payload.rationale ? { rationale: decision.payload.rationale } : {}),
            matchType,
            ...(policyLabel ? { policyLabel } : {}),
        };
    }
    const contestingMemoryId = decision ? contestingMemoryOf(row, decision) : undefined;
    const work = workInProgressOf(row, captureRecordOf(row));
    const changedBy = decision ? changeOf(row, decision) : undefined;
    return {
        source: "memory",
        content: decision?.payload.summary ?? "",
        // A hit can match in the rationale alone, or in what a capture's record says there, so the rationale renders too; the hit would otherwise display none of the matched terms and read as unrelated.
        ...(decision?.payload.rationale ? { rationale: decision.payload.rationale } : {}),
        score,
        objectId: row.object.object_id,
        category: decision?.decision_kind ?? row.object.object_kind,
        matchType,
        // By the row's lineage and not by its text, which can open with the words of a quotation.
        ...(row.object.source_id === EIDNARA_MEMORY_SOURCE_ID
            ? { sourceName: EIDNARA_MEMORY_SOURCE_ID }
            : {}),
        ...(policyLabel ? { policyLabel } : {}),
        ...(contestingMemoryId === undefined ? {} : { contestingMemoryId }),
        ...(work === undefined ? {} : { work }),
        ...(changedBy === undefined ? {} : { changedBy }),
    };
}

export interface KernelMemorySearchArgs {
    rows: readonly ReadRow[];
    query: string | SnapshotWords;
    limit: number;
    /** When `ids` is omitted or `null` and `query` is a string, the resolver parses object ids from `query`. */
    ids?: readonly string[] | null;
    /** Objects already rendered in the injected baseline; a hit on one spends budget on visible text. */
    excludeObjectIds?: ReadonlySet<string> | null;
    /** The rows marked stale, which a text query puts last and labels `stale`. A row says that it is labeled and not why, so the caller asks the daemon. */
    stale?: ReadonlySet<string>;
    /** Expiry filtering compares timestamps against `nowMs`; defaults to the wall clock. */
    nowMs?: number;
}

/** An anti-memory past its rendered expiry never surfaces as a search hit; an unparseable summary never counts as expired. */
function isExpiredAntiMemoryRow(row: ReadRow, nowMs: number): boolean {
    const payload = antiMemoryPayloadOfRow(row);
    return payload != null && antiMemoryExpired(payload, nowMs);
}

/** An object-id query resolves exactly (in id order); text ranks rows by the share of query terms that `rowText` holds, and a captured memory whose record names the whole query as its session or message as an exact match of score 1, ties broken by standing (`standingOf`) and then newest first, with the rows in `stale` behind all others and labeled `stale`. A text query with no term of two characters matches nothing, also where it is such an id. `excludeObjectIds` applies to every text query; object-id queries ignore `excludeObjectIds` because an explicit id names one object and resolves even when the injected baseline already renders it. Either path returns `null` when nothing matches so the caller can fall through to the other sources. */
export function searchKernelMemoryRows(
    args: KernelMemorySearchArgs,
): KernelMemorySearchResult[] | null {
    const nowMs = args.nowMs ?? Date.now();
    const decisionRows = args.rows.filter((row) => isSearchableMemoryRow(row, nowMs));
    const ids =
        args.ids ?? (typeof args.query === "string" ? parseObjectIdQuery(args.query) : null);
    if (ids) {
        const byId = new Map(decisionRows.map((row) => [row.object.object_id, row]));
        const hits = ids
            .map((id) => byId.get(id))
            .filter((row): row is ReadRow => row !== undefined)
            .slice(0, args.limit)
            .map((row) => memoryResultFromRow(row, 1, "exact"));
        return hits.length > 0 ? hits : null;
    }
    const candidates = decisionRows.filter(
        (row) => !args.excludeObjectIds?.has(row.object.object_id),
    );
    const words = typeof args.query === "string" ? prepareSnapshotWords(args.query) : args.query;
    const scored = rankLexicalRows(candidates, words, args.limit, args.stale).map((entry) =>
        memoryResultFromRow(
            entry.row,
            entry.score,
            entry.matchType,
            undefined,
            args.stale?.has(entry.row.object.object_id) ? "stale" : undefined,
        ),
    );
    return scored.length > 0 ? scored : null;
}

/**
 * Where a row stands among rows of one score: a row that the daemon serves unlabeled first, such as the user's approved
 * statement, then a labeled row, then work in progress that ended. It reads the row and its `captureRecordOf` alone.
 */
function standingOf(row: ReadRow, record: Record<string, unknown> | undefined): number {
    if (!row.labeled) return 0;
    return workInProgressOf(row, record)?.state === "ended" ? 2 : 1;
}

/**
 * Ranks the rows that contain a query term, or whose capture record names the whole query as its session or message: those marked stale last, then best score first, then by standing (`standingOf`), then newest, then object id. A query with no term ranks none.
 * For a fixed query and fixed marks, each row keeps the same sort key across batches.
 */
function rankLexicalRows(
    rows: readonly ReadRow[],
    { terms, whole }: SnapshotWords,
    limit: number,
    stale: ReadonlySet<string> = new Set(),
): { row: ReadRow; score: number; matchType: "exact" | "lexical" }[] {
    if (terms.length === 0) return [];
    return rows
        .map((row) => {
            const record = captureRecordOf(row);
            const standing = standingOf(row, record);
            if (record && (record.session === whole || record.message === whole)) {
                return { row, score: 1, standing, matchType: "exact" as const };
            }
            const text = rowText(row, record).toLowerCase();
            const matched = terms.filter((term) => text.includes(term)).length;
            const score = matched / terms.length;
            return { row, score, standing, matchType: "lexical" as const };
        })
        .filter((entry) => entry.score > 0)
        .sort(
            (left, right) =>
                Number(stale.has(left.row.object.object_id)) -
                    Number(stale.has(right.row.object.object_id)) ||
                right.score - left.score ||
                left.standing - right.standing ||
                right.row.object.created_commit_seq - left.row.object.created_commit_seq ||
                left.row.object.object_id.localeCompare(right.row.object.object_id),
        )
        .slice(0, limit);
}

/** A later page's position: the first page's snapshot and the last row served so far, whose id is encoded once per page. */
interface ScanPosition {
    asOf: number;
    before: ReadCursor;
    beforeId: Buffer;
}

/** The daemon breaks commit ties by UTF-8 byte order, so ids compare as bytes here too. */
function followsCursor(position: ScanPosition, row: ReadRow): boolean {
    const seq = row.object.created_commit_seq;
    return (
        seq < position.before.createdCommitSeq ||
        (seq === position.before.createdCommitSeq &&
            Buffer.compare(Buffer.from(row.object.object_id, "utf8"), position.beforeId) > 0)
    );
}

/**
 * The default scan reads up to sixteen pages at the first page's snapshot. A page holds at most
 * 8,192 rows and 8 MiB of row bytes, or one heavier row alone (under 31 MiB for texts without
 * redaction placeholders), so sixteen full pages cover 131,072 memories (a project that keeps 100
 * memories a day for more than three years) and charge at most 128 MiB of rows, each page with a
 * small envelope beside them; sixteen pages of one heavier row each charge under 496 MiB.
 */
const MAX_SNAPSHOT_SCAN_PAGES = 16;

/** One scan spends at most the deadline one memory read had before the scan paged, so the fallback answers no later than it did; pages the deadline leaves unread are reported as truncation. */
const SNAPSHOT_SCAN_DEADLINE_MS = 10_000;

/** The rows a lexical search ranks: memory decisions, minus anti-memories past their expiry. */
function isSearchableMemoryRow(row: ReadRow, nowMs: number): boolean {
    return isMemoryDecisionRow(row) && !isExpiredAntiMemoryRow(row, nowMs);
}

/** The most ids that one `kernel.chain` takes (host wire protocol, section 7.12). */
const CHAIN_IDS = 64;
/** The labeled rows a scan keeps: one call asks for the marks of them all. A search answers at most `MAX_SEARCH_RESULT_LIMIT` rows, which is fewer. */
const MAX_LABELED_ROWS = CHAIN_IDS;

/**
 * The most questions for stale marks that one scan sends behind its pages' merges, each of at most `CHAIN_IDS` ids
 * (prototype of the outside seat h469). A working value: as many as the scan reads pages.
 */
const MAX_SCAN_MARK_CALLS = 16;

/**
 * The rows a scan carries from page to page, in rank order: the best `MAX_LABELED_ROWS` labeled rows that are not
 * known to be marked stale, the best `limit` labeled rows that are, the best `limit` unlabeled rows that cannot
 * expire, and the best `limit` unlabeled anti-memories that carry an expiry.
 * A row's sort key stays the same across pages, and a row changes its group once at most, when its mark is read, so
 * the caps on each page's merge keep the best rows of each group over every page read. The final ranking fills up to
 * `limit` slots from the retained rows still eligible after the scan.
 *
 * The scan asks which of the labeled rows it keeps are marked stale behind a page's merge that left a labeled row out
 * (`askMarks` below), so a row marked stale takes no place among the `MAX_LABELED_ROWS`. While every labeled row is
 * kept it asks nothing, and the caller's one question behind the scan stands as before. Where the daemon does not
 * answer, or the scan has sent `MAX_SCAN_MARK_CALLS` questions, the rest are kept unasked, as every labeled row was
 * before.
 */
function retainRankedRows(
    rows: readonly ReadRow[],
    words: SnapshotWords,
    limit: number,
    stale: ReadonlySet<string> = new Set(),
): { kept: ReadRow[]; crowded: boolean } {
    const room = { labeled: MAX_LABELED_ROWS, stale: limit, lasting: limit, expiring: limit };
    const kept: ReadRow[] = [];
    for (const { row } of rankLexicalRows(rows, words, Number.POSITIVE_INFINITY)) {
        const canExpire = antiMemoryPayloadOfRow(row)?.expiresAt != null;
        const group = row.labeled
            ? stale.has(row.object.object_id)
                ? "stale"
                : "labeled"
            : canExpire
              ? "expiring"
              : "lasting";
        if (room[group]-- > 0) kept.push(row);
    }
    // A labeled row that is not known to be marked stale found no room.
    return { kept, crowded: room.labeled < 0 };
}

/** What a scan knows of the stale marks: the ids it asked about, those of them marked stale, and how the asking went. */
interface ScanMarks {
    asked: Set<string>;
    stale: Set<string>;
    calls: number;
    /** The daemon did not answer a question, so the scan asks no further one. */
    lost: boolean;
    /** The scan had sent `MAX_SCAN_MARK_CALLS` questions when a kept labeled row was still unasked. */
    cut: boolean;
}

export type SnapshotScan =
    | {
          ok: true;
          rows: ReadRow[];
          truncated: boolean;
          /** The first page's `known_as_of`, the store state every page was read at; `null` when `maxPages` is zero. */
          knownAsOf: number | null;
          /** A kept labeled row was left unasked for its stale mark, since the scan had sent its bound of questions. */
          marksCut: boolean;
      }
    | { ok: false; state: MemoryState };

/**
 * Reads the surface page by page at the first page's snapshot. Among the rows of the pages read,
 * the retained rows hold the top `limit` results of the ranking of the unlabeled rows eligible at `nowMs`,
 * the scan's start by default, and the best `MAX_LABELED_ROWS` labeled ones. When retained
 * anti-memories expire before the final ranking, every unlabeled row that cannot expire (a memory,
 * or an anti-memory without an expiry) and ranks in the top `limit` of the rows still live then is
 * among the retained rows. Of the unlabeled anti-memories in the pages read that carry an expiry,
 * the scan retains the best `limit` among those eligible at `nowMs`. The scan does not know which
 * labeled rows are marked stale: the caller asks `readStaleMarks` for the retained ones.
 *
 * Only the first page can be gated; later pages read the first page's snapshot. `truncated`
 * reports rows left unread: after the first page for a query with no ranking term, after
 * `maxPages` pages, past the deadline, or when the daemon refuses a later page or answers it from
 * another snapshot, over another connection, or with a row at or before the cursor. A search the
 * caller's signal cancels answers its state, as a refused first page does.
 */
export async function scanSnapshotForLexicalSearch(args: {
    client: KernelClient;
    surface: Surface;
    gated: boolean;
    query: string | SnapshotWords;
    limit: number;
    /** The instant that decides which anti-memories have expired; the scan's start by default. */
    nowMs?: number;
    signal?: AbortSignal;
    /** Each page's read receives this deadline's remainder; the scan starts a `SNAPSHOT_SCAN_DEADLINE_MS` deadline by default. */
    deadline?: Deadline;
    maxPages?: number;
}): Promise<SnapshotScan> {
    const words = typeof args.query === "string" ? prepareSnapshotWords(args.query) : args.query;
    const nowMs = args.nowMs ?? Date.now();
    const deadline = args.deadline ?? Deadline.start(SNAPSHOT_SCAN_DEADLINE_MS);
    const maxPages = args.maxPages ?? MAX_SNAPSHOT_SCAN_PAGES;
    const connection = args.client.connectionIdentity();
    let kept: ReadRow[] = [];
    let position: ScanPosition | null = null;
    let knownAsOf: number | null = null;
    const marks: ScanMarks = {
        asked: new Set(),
        stale: new Set(),
        calls: 0,
        lost: false,
        cut: false,
    };
    // Asks which of the kept labeled rows are marked stale, and keeps the rows of `pool` anew by each answer that
    // names one, for as long as a labeled row of `pool` finds no room and a kept one is unasked. A question names the
    // kept labeled rows not yet asked, which are at most `MAX_LABELED_ROWS`, the ids that one request takes.
    const askMarks = async (pool: readonly ReadRow[], crowdedAtFirst: boolean): Promise<void> => {
        let crowded = crowdedAtFirst;
        while (crowded) {
            const unasked = kept
                .filter((row) => row.labeled && !marks.asked.has(row.object.object_id))
                .map((row) => row.object.object_id);
            if (unasked.length === 0 || marks.lost) return;
            if (marks.calls === MAX_SCAN_MARK_CALLS) {
                marks.cut = true;
                return;
            }
            marks.calls += 1;
            const answer = await args.client.staleMarks({
                objectIds: unasked,
                deadlineMs: deadline.remainingMs(),
                ...(args.signal ? { signal: args.signal } : {}),
            });
            if (!isAvailable(answer) || args.client.connectionIdentity() !== connection) {
                marks.lost = true;
                return;
            }
            for (const id of unasked) marks.asked.add(id);
            if (answer.stale.length === 0) return;
            for (const id of answer.stale) marks.stale.add(id);
            ({ kept, crowded } = retainRankedRows(pool, words, args.limit, marks.stale));
        }
    };
    for (let page = 0; page < maxPages; page += 1) {
        // `prior` is null on the first page alone.
        const prior = position;
        if (prior !== null && deadline.isExpired()) {
            return { ok: true, rows: kept, truncated: true, knownAsOf, marksCut: marks.cut };
        }
        const read = await args.client.read({
            surface: args.surface,
            gated: prior === null && args.gated,
            // The first page caches tokens as the single read did; later pages' rows mostly fall out of the ranking.
            cacheTokens: prior === null,
            ...(prior === null ? {} : { asOf: prior.asOf, before: prior.before }),
            ...(args.signal ? { signal: args.signal } : {}),
            deadlineMs: deadline.remainingMs(),
        });
        if (!isAvailable(read)) {
            // An expired deadline ends a page too, so only the caller's own signal marks a cancelled search.
            const cancelled = args.signal?.aborted === true;
            return prior === null || cancelled
                ? { ok: false, state: read.state }
                : { ok: true, rows: kept, truncated: true, knownAsOf, marksCut: marks.cut };
        }
        // A reply from another daemon connection can reuse the same `known_as_of` for a different store state.
        const continuesSnapshot =
            prior === null ||
            (read.known_as_of === prior.asOf &&
                args.client.connectionIdentity() === connection &&
                read.rows.every((row) => followsCursor(prior, row)));
        if (!continuesSnapshot) {
            return { ok: true, rows: kept, truncated: true, knownAsOf, marksCut: marks.cut };
        }
        knownAsOf = read.known_as_of;
        const candidates = read.rows.filter((row) => isSearchableMemoryRow(row, nowMs));
        const pool = [...kept, ...candidates];
        const merged = retainRankedRows(pool, words, args.limit, marks.stale);
        kept = merged.kept;
        await askMarks(pool, merged.crowded);
        const last = read.rows.at(-1);
        if (!read.truncated || last === undefined || words.terms.length === 0) {
            return {
                ok: true,
                rows: kept,
                truncated: read.truncated,
                knownAsOf,
                marksCut: marks.cut,
            };
        }
        const before = {
            createdCommitSeq: last.object.created_commit_seq,
            objectId: last.object.object_id,
        };
        position = {
            asOf: read.known_as_of,
            before,
            beforeId: Buffer.from(before.objectId, "utf8"),
        };
    }
    return { ok: true, rows: kept, truncated: true, knownAsOf, marksCut: marks.cut };
}
