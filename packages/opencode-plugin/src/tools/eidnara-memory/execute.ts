/**
 * The harness-neutral body of `eidnara_memory`: reads and writes project memory
 * through the kernel client and renders every outcome as tool text. The
 * OpenCode and Pi tool wrappers parse their own argument shapes and call
 * `executeEidnaraMemory`, so both harnesses produce byte-identical results.
 */

import { earlierVersionText, newestVersions } from "../../shared/earlier-version";
import {
    type CommitResult,
    type DecisionSpecInput,
    deriveObjectId,
    isAvailable,
    isMemoryDecisionRow,
    isServedMemoryDecisionRow,
    type KernelClient,
    MEMORY_DOMAIN_ID,
    type MemoryState,
    type MutationArgs,
    OPERATION_KEY_SEPARATOR,
    type ReadDecision,
    type ReadRow,
    readStaleMarks,
    renderToolStateText,
    SENSITIVITIES,
    type Sensitivity,
    type SourceKind,
    sha256Hex,
    stateKey,
} from "../../shared/kernel-client";
import {
    ANTI_MEMORY_CATEGORY,
    ANTI_MEMORY_DEFAULT_TTL_MS,
    type AntiMemoryPayload,
    MemoryInputError,
    parseAntiMemoryContent,
    renderAntiMemoryContent,
} from "../../shared/kernel-client/anti-memory";
import { earlierDeliveryText } from "../../shared/kernel-client/state";
import { MEMORY_MARK_COMMAND, markableId, namedFileAnswer } from "../../shared/memory-mark-command";
import { keptFor, shownPersonName } from "../../shared/named-person";
import {
    MAX_RENDER_FIELD_BYTES,
    OBJECT_ID,
    TRUNCATION_MARKER,
    truncateUtf8Bytes,
} from "../eidnara-search/bounds";
import {
    CAPTURE_LABEL,
    contestMemoryId,
    isCaptureRow,
    PASTED_LABEL,
    readObjectRowsChunked,
} from "../eidnara-search/kernel-memory-search";
import { executeCandidates } from "./candidates";
import {
    EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES,
    EIDNARA_MEMORY_SOURCE_ID,
    FINDING_CATEGORY,
    GET_MAX_CLAIMS,
    MERGE_MAX_TARGETS,
} from "./constants";
import { executeDispute } from "./dispute";
import type { EidnaraMemoryAction, EidnaraMemoryArgs } from "./types";
import {
    assertEidnaraMemoryFieldTypes,
    assertEidnaraMemoryWriteShape,
    requireFindingEvidence,
} from "./write-shape";

/** Every memory the tool writes lives in this kernel domain. */
export const EIDNARA_MEMORY_DOMAIN_ID = MEMORY_DOMAIN_ID;
export { EIDNARA_MEMORY_SOURCE_ID };
export const EIDNARA_MEMORY_ACTOR = "agent:opencode";

function uniqueIds(ids: readonly string[] | undefined): string[] {
    // The wrappers fall back to unvalidated raw arguments when schema parsing fails, so the check rejects non-string entries before `.trim()` throws a TypeError.
    if (ids !== undefined && (!Array.isArray(ids) || ids.some((id) => typeof id !== "string"))) {
        throw new MemoryInputError("'objectIds' must be an array of strings");
    }
    return [...new Set((ids ?? []).map((id) => id.trim()).filter((id) => id.length > 0))];
}

type MemoryMark = "stale" | "disputed";
/** A row as `get` returns it: with the mark that the daemon holds for it. */
type MarkedRow = ReadRow & { marked?: MemoryMark | undefined };

/** What `marked` says of a memory that `get` returns. */
const MARKED_NOTE =
    "`marked` stale says that the memory is marked stale: it no longer holds, and it stands here as history; disputed says that the daemon holds it as disputed: check it before you rely on it.";
const MARKS_UNREAD_NOTE = "Which of these memories are marked stale or disputed could not be read.";
/** What a `get` of one memory says where that fits the answer but for `MARKS_UNREAD_NOTE`. */
const NO_NOTE_ROOM =
    "whether this memory is marked stale or disputed could not be read, and the answer has no room to say so beside its text; ask for it again once the daemon answers";

/** The mark of each of `rows` that the daemon holds as marked stale or disputed, by its id. A row says that it is labeled and not why, so the daemon is asked about the labeled ones, and where none is labeled nothing is asked. `undefined` where it did not say it of all of them. */
async function readMarks(
    client: KernelClient,
    rows: readonly ReadRow[],
    signal: AbortSignal | undefined,
): Promise<ReadonlyMap<string, MemoryMark> | undefined> {
    const marks = new Map<string, MemoryMark>();
    if (!rows.some((row) => row.labeled)) return marks;
    const disputed = new Set<string>();
    const stale = await readStaleMarks(client, rows, signal, undefined, disputed);
    if (stale === undefined) return undefined;
    for (const id of disputed) marks.set(id, "disputed");
    for (const id of stale) marks.set(id, "stale");
    return marks;
}

function memoryView(row: MarkedRow): Record<string, unknown> {
    const decision = row.decision;
    const category = decision?.decision_kind ?? row.object.object_kind;
    const content = decision?.payload.summary ?? "";
    let antiMemory: AntiMemoryPayload | undefined;
    if (category === ANTI_MEMORY_CATEGORY) {
        try {
            antiMemory = parseAntiMemoryContent(content);
        } catch {
            antiMemory = undefined;
        }
    }
    return {
        objectId: row.object.object_id,
        category,
        content,
        ...(antiMemory ? { antiMemory } : {}),
        ...(decision?.payload.rationale ? { rationale: decision.payload.rationale } : {}),
        labeled: row.labeled,
        ...(row.marked ? { marked: row.marked } : {}),
        sensitivity: row.object.sensitivity,
        knownAsOf: row.token.known_as_of,
    };
}

function boundedText(text: string, fieldBytes: number): string {
    if (Buffer.byteLength(text, "utf8") <= fieldBytes) return text;
    return `${truncateUtf8Bytes(text, fieldBytes)}${TRUNCATION_MARKER}`;
}

function boundedMemoryView(row: MarkedRow, fieldBytes: number): Record<string, unknown> {
    const view = memoryView(row);
    const bounded: Record<string, unknown> = { ...view };
    if (typeof view.content === "string") bounded.content = boundedText(view.content, fieldBytes);
    if (typeof view.rationale === "string") {
        bounded.rationale = boundedText(view.rationale, fieldBytes);
    }
    if (view.antiMemory !== undefined) {
        const antiMemory: Record<string, unknown> = {
            ...(view.antiMemory as Record<string, unknown>),
        };
        for (const [key, value] of Object.entries(antiMemory)) {
            if (typeof value === "string") antiMemory[key] = boundedText(value, fieldBytes);
        }
        bounded.antiMemory = antiMemory;
    }
    return bounded;
}

function serializedBytes(view: Record<string, unknown>): number {
    return Buffer.byteLength(JSON.stringify(view), "utf8");
}

/** A raw per-field cap does not bound the serialized view: JSON escaping multiplies a field's bytes (a control character costs six), and an anti-memory repeats its summary across `content` and every parsed field. The cap therefore halves until the serialized view fits the response budget; `null` means no cap fits, which only an oversized unbounded field such as the object id or category can cause. */
function boundedMemoryViewWithinBudget(
    row: MarkedRow,
    budgetBytes: number,
): Record<string, unknown> | null {
    for (let fieldBytes = MAX_RENDER_FIELD_BYTES; fieldBytes >= 1; fieldBytes >>= 1) {
        const view = boundedMemoryView(row, fieldBytes);
        if (serializedBytes(view) <= budgetBytes) return view;
    }
    return null;
}

/** Retains the leading rows whose serialized views fit `budgetBytes` and elides the rest. A first row that alone exceeds the budget is field-bounded and re-measured against the same budget, so the serialized views never exceed it; the row is elided only when no field cap fits. */
function packMemoryViews(
    rows: readonly MarkedRow[],
    viewOf: (row: ReadRow) => Record<string, unknown>,
    budgetBytes: number,
): { views: Record<string, unknown>[]; elidedRows: ReadRow[] } {
    const views: Record<string, unknown>[] = [];
    let usedBytes = 0;
    for (const [index, row] of rows.entries()) {
        const view = viewOf(row);
        const cost = serializedBytes(view);
        if (usedBytes + cost > budgetBytes) {
            if (views.length > 0) return { views, elidedRows: rows.slice(index) };
            const bounded = boundedMemoryViewWithinBudget(row, budgetBytes);
            if (bounded === null) return { views, elidedRows: rows.slice(index) };
            views.push(bounded);
            return { views, elidedRows: rows.slice(index + 1) };
        }
        views.push(view);
        usedBytes += cost;
    }
    return { views, elidedRows: [] };
}

/**
 * Echoes caller-supplied ids while their serialized bytes fit `remainingBytes`, each field-bounded
 * first, and counts the rest. The count lets the caller learn how many ids went unserved without
 * the response repeating arbitrarily long input.
 */
function packEchoedIds(
    ids: readonly string[],
    remainingBytes: number,
): { ids: string[]; elidedCount: number } {
    const echoed: string[] = [];
    let usedBytes = 0;
    for (const [index, id] of ids.entries()) {
        const bounded = boundedText(id, MAX_RENDER_FIELD_BYTES);
        const cost = Buffer.byteLength(JSON.stringify(bounded), "utf8") + 1;
        if (usedBytes + cost > remainingBytes) {
            return { ids: echoed, elidedCount: ids.length - index };
        }
        echoed.push(bounded);
        usedBytes += cost;
    }
    return { ids: echoed, elidedCount: 0 };
}

/** Tool text for a state other than `available`; a conflict names the object to re-read, and asks for a retry only where the object still stands; a refusal by the admission policy names the user's own ways. */
export function renderEidnaraMemoryStateText(
    state: MemoryState,
    objectIds: readonly string[],
): string {
    const text = renderToolStateText(state);
    if (state.kind === "conflict" && objectIds.length > 0) {
        const gone = state.reason === "superseded" || state.reason === "retracted";
        return `Error: ${text} Re-read ${objectIds.join(", ")} with eidnara_memory get${gone ? "" : ", then retry"}.`;
    }
    if (stateKey(state) === "invalid:admission_policy" && objectIds.length > 0) {
        const named = objectIds.map(markableId).join(" or ");
        const id = objectIds.length === 1 ? named : "<object_id>";
        const which = named === id ? "" : " The daemon names none of them, so the user picks one.";
        // The same reason answers a failure lineage and a sensitivity floor, so the cause is only likely.
        return `Error: ${text} If memory is on for this session, the likely cause is that ${named} rests on the user's own statement or approval, which this tool cannot lower, or is a memory kept for the whole project that this tool did not write, which this tool can change in no session that names a principal. Tell the user the two ways, in a session opened at the root of this project: /${MEMORY_MARK_COMMAND} mark_stale ${id} takes it out of the <project-memory> block, and /${MEMORY_MARK_COMMAND} explicit_reject ${id} hides it from every list and search.${which} Its text stays in the store either way.`;
    }
    return `Error: ${text}`;
}

/** The tool call a write derives its object ids from, beside the client's project root. */
export interface EidnaraMemoryWriteIdentity {
    sessionId: string;
    toolCallId: string;
}

interface RootedWriteIdentity extends EidnaraMemoryWriteIdentity {
    projectRoot: string;
}

/**
 * Object and decision ids derive from the project root and the tool call, so a
 * call that this build delivers again names the ids of its first delivery, and
 * no second object is minted. The daemon reports `replayed` where the rest of
 * the operation is equal too. An object id is unique in the whole store, so two
 * projects whose sessions and calls have equal ids need two.
 * The root goes in as its digest, since a path may hold the field separator.
 *
 * An earlier build's ids hold no root, and no stored id is derived again. Where
 * such a build delivered a call first and this build delivers it again:
 * - a create that the record still holds, in plain words or as a rejected approach, is answered with it, where
 *   `findEqualMemory` finds it; any other create derives another id under the same
 *   operation key, so the daemon answers `operation_key_reused` and writes nothing;
 * - an archive has no derived id in its operation, so it replays and reports
 *   success;
 * - a revise or a merge never reaches the commit: it looks for its successor
 *   under the new id, finds none, and stops at the target that is gone. The tool
 *   then answers as for a call that is asked again under a new call id
 *   (`unservedText`), and no `operation_key_reused` is sent.
 *
 * A build that kept every create for the project derives the id that this build derives. Where it delivered a create on
 * a route that names a person, and this build delivers it again without `forProject`, the `spec` differs in
 * `principal_only`, so the daemon answers `operation_key_reused` and writes nothing.
 */
function derivedId(prefix: string, identity: RootedWriteIdentity, index: number): string {
    return deriveObjectId(
        prefix,
        sha256Hex(identity.projectRoot),
        identity.sessionId,
        identity.toolCallId,
        prefix,
        `${index}`,
    );
}

function contentOf(args: EidnaraMemoryArgs): string {
    if (args.antiMemory) return renderAntiMemoryContent(args.antiMemory);
    const content = args.content?.trim() ?? "";
    if (!content) throw new MemoryInputError("content is required");
    return content;
}

/** The store holds one text beside a summary, so evidence stands ahead of a reason. */
function rationaleOf(args: EidnaraMemoryArgs): string {
    return args.evidence?.trim() || (args.reason?.trim() ?? "");
}

function decisionSpec(
    args: EidnaraMemoryArgs,
    category: string,
    identity: RootedWriteIdentity,
    lineage: { sourceId: string; sourceRevision: number },
): DecisionSpecInput {
    requireFindingEvidence(category, args.evidence);
    return {
        decision_id: derivedId("dec", identity, 0),
        object_id: derivedId("mem", identity, 0),
        domain_id: EIDNARA_MEMORY_DOMAIN_ID,
        decision_kind: category,
        payload: { summary: contentOf(args), rationale: rationaleOf(args) },
        source_id: lineage.sourceId,
        source_revision: lineage.sourceRevision,
    };
}

/** Whether the daemon keeps the row for the route's person alone. A `spec` of such a memory holds `principal_only`, and one of the project's leaves it out: `false` would change the digest of a write sent again. */
const isOwnRow = (row: ReadRow): boolean => keptFor(row) === "person";

/**
 * All predecessors must share source_id and source_kind because a successor
 * has one source lineage.
 */
function successorLineage(predecessors: readonly ReadRow[]): {
    sourceId: string;
    sourceKind: SourceKind;
} {
    const first = predecessors[0] as ReadRow;
    for (const row of predecessors) {
        if (
            row.object.source_id !== first.object.source_id ||
            row.object.source_kind !== first.object.source_kind
        ) {
            throw new MemoryInputError(
                "merge targets have different lineages (source_id/source_kind); one survivor cannot supersede them all. Merge same-lineage memories only.",
            );
        }
    }
    return {
        sourceId: first.object.source_id,
        // The store holds only source kinds the daemon admitted.
        sourceKind: first.object.source_kind as SourceKind,
    };
}

function rowCategory(row: ReadRow): string {
    return row.decision?.decision_kind ?? row.object.object_kind;
}

/** One survivor cannot replace facts from different categories, so every merge predecessor must carry the same `decision_kind`. */
function requireMergeableCategory(predecessors: readonly ReadRow[]): string {
    const categories = [...new Set(predecessors.map(rowCategory))].sort();
    if (categories.length > 1) {
        throw new MemoryInputError(
            `merge targets span categories (${categories.join(", ")}); one survivor cannot replace facts from different categories. Merge same-category memories only.`,
        );
    }
    return categories[0] as string;
}

/** An anti-memory records a rejected strategy; a successor on the other arm would flip the negation, so the successor's anti-memory arm must match the predecessors'. The caller supplies the action-specific error for each direction. */
function requireMatchingAntiArm(
    successorCategory: string,
    predecessorCategory: string,
    errors: { toAnti: string; toPositive: string },
): void {
    const successorAnti = successorCategory === ANTI_MEMORY_CATEGORY;
    if (successorAnti !== (predecessorCategory === ANTI_MEMORY_CATEGORY)) {
        throw new MemoryInputError(successorAnti ? errors.toAnti : errors.toPositive);
    }
}

/** The kernel admits only the envelope's first supersede of a survivor and folds later targets in without re-admission, and an omitted sensitivity defaults to `normal`; the successor therefore asserts the strictest sensitivity any predecessor holds so a sensitive predecessor's content never reaches automatic surfaces. */
function strictestSensitivity(predecessors: readonly ReadRow[]): Sensitivity {
    // `SENSITIVITIES` is ordered least to most strict.
    const rank = predecessors.reduce(
        (max, row) => Math.max(max, SENSITIVITIES.indexOf(row.object.sensitivity)),
        0,
    );
    return SENSITIVITIES[rank] as Sensitivity;
}

/** What a refusal adds where a row stands under the id that this tool call writes under. The id derives from the call, so the row proves a committed write. It does not prove that the write was this request: the store and `kernel.read` mask a secret in a text, and a masked text equals neither the one a redelivery states nor the one its digest was made of. */
function unmatchedWriteText(objectId: string): string {
    return `A call with this tool-call id has already written ${objectId}. That write could not be matched with this request; a secret that is masked in the stored text is one cause. Read ${objectId} with eidnara_memory get before you write again.`;
}

/**
 * Every mutation target must be a memory this project can read: the daemon
 * resolves ids store-wide and checks only the tokens it is handed, so the
 * project-scoped read is the authorization boundary. Rows follow `targets`
 * order because `revisionArgs` inherits from the caller's first target.
 * `writtenId` is the id that this tool call writes under. Where a row stands
 * under it, the refusal goes by that write and not by `unserved`.
 */
async function requireVisible(
    rows: readonly ReadRow[],
    targets: readonly string[],
    writtenId: string,
    unserved: (missing: readonly string[], targets: readonly string[]) => Promise<string>,
): Promise<ReadRow[]> {
    const byId = new Map(rows.map((row) => [row.object.object_id, row]));
    const missing = targets.filter((id) => !byId.has(id));
    if (missing.length > 0) {
        if (!byId.has(writtenId)) throw new MemoryInputError(await unserved(missing, targets));
        const refusal = `memory not found or not visible from this project: ${missing.join(", ")}`;
        // A committed revise or merge retired every target, so a target that is still served says that this request is another one.
        const allGone = missing.length === targets.length;
        throw new MemoryInputError(
            allGone ? `${refusal}. ${unmatchedWriteText(writtenId)}` : refusal,
        );
    }
    return targets.map((id) => byId.get(id) as ReadRow);
}

/** Whether the daemon's answer to a probe is one that stands ahead of its receipts, so that no word of the targets may follow it: the refusal beside a transient result, or an outcome that is not known. */
function tellsNothingOfTargets(probe: CommitResult): boolean {
    return (
        isRefusedBesideTransient(probe) ||
        (!isAvailable(probe) && stateKey(probe.state) === "unavailable:outcome_unknown")
    );
}

function requireTarget(args: EidnaraMemoryArgs): string {
    if (args.objectId !== undefined && typeof args.objectId !== "string") {
        throw new MemoryInputError("'objectId' must be a string");
    }
    const objectId = args.objectId?.trim();
    if (!objectId) {
        throw new MemoryInputError(
            `'objectId' is required when action is '${String(args.action)}'`,
        );
    }
    return objectId;
}

function refuseNamedFiles(targets: readonly string[]): void {
    const answer = namedFileAnswer(targets);
    if (answer !== undefined) throw new MemoryInputError(answer);
}

/** What the answer to a create, a revise and a merge says of a memory: its id, where it is served, and on a route that names a person whom it is kept for. The memory is the one that the call wrote, or for a create the one that stands already with its words. That goes by the row's own members, and never by the text. Called behind the commit or the look for an equal memory, each of which can have opened the route. */
function writtenMemory(
    client: KernelClient,
    spec: Pick<DecisionSpecInput, "object_id" | "principal_only">,
) {
    const person = client.person();
    let kept = "Stored for search.";
    if (person !== undefined) {
        kept = spec.principal_only
            ? `Kept for ${shownPersonName(person)} alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id.`
            : "Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has.";
    }
    return {
        objectId: spec.object_id,
        served: "search_only",
        note: `${kept} It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.`,
    };
}

/** What the `note` of a create says behind its other words where the look for an equal memory could not compare the project's. */
const NOT_COMPARED =
    " This memory was not compared with the project's memories, which could not all be read, so it can stand beside one of the same words.";

/** The answer to a create whose route came to name another person than the one whom the create is kept for while the call ran. This delivery sent no commit. */
const MOVED_ROUTE =
    "Error: The name of this session's route changed while the call ran, so this call wrote nothing. Send the call again.";

/** What the answer to an applied archive says that the act did. */
const ARCHIVE_NOTE =
    "The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.";

/** The answer to a rewrite that the admission policy refuses where the read served a target of the user's, else `undefined`. A memory of capture that is served with no label rests on the user's statement or on an approval, and the daemon refuses to rewrite it; capture replaces one of normal sensitivity alone, so a stricter one is not named here. A labeled row may be protected as well, which it does not tell. An archive names one target and asks for no new rule, so its two ways are the user's marks, in the words of the likely-cause answer. Where capture is off, nothing reads a typed sentence, so a revise and a merge name the user's mark and a `create` as the one way. A `create` stores at normal sensitivity, for the whole project or, where the session's route names a person (`isNamed`), for that person alone unless its call says `forProject`. So the `create` is named with that argument there, and where a target is kept for one person or is stricter, the mark stands alone and the user is asked first. */
function refusedRewriteText(
    action: EidnaraMemoryAction,
    state: MemoryState,
    targetRows: readonly ReadRow[],
    captureOff: ExecuteEidnaraMemoryArgs["captureOff"],
    isNamed: boolean,
): string | undefined {
    if (stateKey(state) !== "invalid:admission_policy") return undefined;
    const ids = targetRows
        .filter((row) => !row.labeled && isCaptureRow(row) && row.object.sensitivity === "normal")
        .map((row) => markableId(row.object.object_id));
    if (ids.length === 0) return undefined;
    const [rests, them, marked] =
        ids.length === 1
            ? ["This memory rests", "it", `${ids[0]} to take it out`]
            : [`${ids.join(" and ")} rest`, "them", "with the id to take out"];
    const off = captureOff?.();
    const each = ids.length === 1 ? marked : "with each id to take out";
    const isForEveryone = targetRows.every(
        ({ object, decision }) =>
            object.sensitivity === "normal" && decision?.payload.applies_to === undefined,
    );
    const stored = isForEveryone
        ? `, and then store the new rule with this tool's create${isNamed ? ", with forProject set to true" : ""}. A rule stored so is found by a search and is given to no session unasked.`
        : `. This tool's create would store the new rule for ${isNamed ? "this user alone, or with forProject set to true for " : ""}everyone in this project, so ask the user first.`;
    const ways =
        action === "archive"
            ? `/${MEMORY_MARK_COMMAND} mark_stale ${ids[0]} takes it out of the <project-memory> block, and /${MEMORY_MARK_COMMAND} explicit_reject ${ids[0]} hides it from every list and search. Its text stays in the store either way.`
            : `state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /${MEMORY_MARK_COMMAND} mark_stale ${marked}. The typed rule is normally enough; if the old rule still shows afterwards, take it out with that mark, and do not mark the new one.`;
    const told =
        off !== undefined
            ? `Memory capture is off (${off}), so a sentence that the user types now replaces nothing. Tell the user the one way, in a session opened at the root of this project: run /${MEMORY_MARK_COMMAND} mark_stale ${each}${stored}`
            : `Tell the user the two ways, in a session opened at the root of this project: ${ways}`;
    return `Error: ${rests} on the user's own statement or on an approval, and this tool does not change or archive ${them}; nothing was written. ${told} If memory was switched off for this session since this call read the memory, that is the cause instead.`;
}

/** The category of a pasted block of a user message: a copy of `CATEGORY` of the daemon's `pasted_text.rs`, which changes with it. The daemon knows such a block by it and keeps it out of memory review, so under another one the block would lose that. */
const PASTED_TEXT_CATEGORY = "PASTED_TEXT";

/** Refuses a rewrite of what capture recorded and keeps for search: a successor keeps its predecessor's lineage, so the model's words would stand as capture's record. It judges what the call states and not what a revise inherits, so a new category alone passes, except on a pasted block, which keeps its category; `null` and a blank `evidence` count as omitted, as `revisionArgs` and `rationaleOf` take them. A call that names a row of capture's served with no label, of whatever sensitivity, passes here: the checks behind this one and the daemon answer it. */
function refuseCapturedRewrite(
    action: "revise" | "merge",
    args: EidnaraMemoryArgs,
    targetRows: readonly ReadRow[],
): void {
    const captured = targetRows.filter(isCaptureRow);
    if (captured.length === 0 || captured.some((row) => !row.labeled)) return;
    const statesText = args.content != null || args.reason != null || args.evidence?.trim();
    const mayRefile =
        action === "revise" && !captured.some((row) => rowCategory(row) === PASTED_TEXT_CATEGORY);
    if (mayRefile && !statesText) return;
    const ids = captured.map((row) => markableId(row.object.object_id)).join(" and ");
    const [refused, admitted] = mayRefile
        ? [
              "rewrite its text or its record",
              `${ids}, and, in a session that names no person or where the memory is kept for the session's own person, a revise that states its category alone`,
          ]
        : ["merge or rewrite what capture recorded", "each"];
    // A note of this tool's is kept for the whole project where its call says `forProject`, so a call that names a memory kept for one person, capture's or this tool's own, gets no advice to state it there.
    const advice = targetRows.some(
        (row) => isOwnRow(row) || row.decision?.payload.applies_to !== undefined,
    )
        ? ""
        : " To correct it, create a memory of your own, unless one with those words stands already; where this session's route names the user, set forProject to true for it, or it is kept for this user alone.";
    throw new MemoryInputError(
        `memory capture recorded ${ids} from what was said in a session, and this tool does not ${refused}; nothing was written.${advice} The daemon admits an archive of ${admitted}, unless the memory rests on the user's statement, or the session names a person and the memory is kept for the whole project.`,
    );
}

/** Refuses a change of the whole project's memory that a person's session asks for without `forProject: true`. It asks about the rows of this tool's own lineage alone: the daemon refuses a rewrite of any other row of the project's on such a route, whatever the call says. A row whose scope tells no reader goes to the daemon too. Called behind the read, which can have opened the route, and behind the replay probes. */
function refuseUnaskedProjectChange(
    client: KernelClient,
    args: EidnaraMemoryArgs,
    targetRows: readonly ReadRow[],
): void {
    if (client.person() === undefined || args.forProject === true) return;
    const ids = targetRows
        .filter(
            (row) =>
                keptFor(row) === "project" && row.object.source_id === EIDNARA_MEMORY_SOURCE_ID,
        )
        .map((row) => markableId(row.object.object_id));
    if (ids.length === 0) return;
    const are = ids.length === 1 ? "is a memory" : "are memories";
    throw new MemoryInputError(
        `${ids.join(" and ")} ${are} of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.`,
    );
}

/** `written` names the written object (the survivor for revise/merge) apart from the retired predecessors that `objects` also lists; `archive` writes none. `targetRows` are the targets as the read ahead of the commit served them, in the caller's order; a refusal alone reads them. A lost answer names the written object as well: the write stands under it, if it stands. */
function renderCommit(
    action: EidnaraMemoryAction,
    result: CommitResult,
    targetRows: readonly ReadRow[],
    written?: ReturnType<typeof writtenMemory>,
    captureOff?: ExecuteEidnaraMemoryArgs["captureOff"],
    isNamed = false,
): string {
    const writtenObjectId = written?.objectId;
    if (!isAvailable(result)) {
        const text =
            refusedRewriteText(action, result.state, targetRows, captureOff, isNamed) ??
            renderEidnaraMemoryStateText(
                result.state,
                targetRows.map((row) => row.object.object_id),
            );
        return writtenObjectId !== undefined &&
            stateKey(result.state) === "unavailable:outcome_unknown"
            ? `${text} If this call was stored, its memory is \`${writtenObjectId}\`: read it before you send the call again.`
            : text;
    }
    return JSON.stringify({
        action,
        outcome: result.receipt.replayed ? "already applied" : "applied",
        commitSeq: result.receipt.commit_seq,
        knownAsOf: result.known_as_of,
        ...written,
        ...(action === "archive" ? { note: ARCHIVE_NOTE } : {}),
        objects: result.tokens.map((token) => token.object_id),
    });
}

/** Whether the daemon took no write beside a transient result, whatever the call names and whether it was applied earlier. */
function isRefusedBesideTransient(result: CommitResult): boolean {
    return !isAvailable(result) && stateKey(result.state) === "invalid:unsupported_retention";
}

/** The answer to a write whose first read failed; `left` is what an earlier delivery of the same call would have left, with the check to make of it. */
function notRead(state: MemoryState, targets: readonly string[], left: string): string {
    return renderEidnaraMemoryStateText(state, targets) + earlierDeliveryText(state, left);
}

export interface ExecuteEidnaraMemoryArgs {
    client: KernelClient;
    args: EidnaraMemoryArgs;
    action: EidnaraMemoryAction;
    identity: EidnaraMemoryWriteIdentity;
    actor: string;
    /** The source kind `create` commits under; replacements inherit the predecessor's kind. */
    sourceKind?: SourceKind;
    /** The host tool call's abort signal, forwarded into every daemon read and commit. */
    signal?: AbortSignal;
    /** Whether the tool's allowlist admits `dispute`; `candidates` replies name who can file their confirm forms. */
    disputeAdmitted: boolean;
    /** Why capture is off by what the plugin knows, or `undefined` while it is on; the refusal of a revise or a merge alone asks. */
    captureOff?: () => string | undefined;
    /** Resolves the session's directory, as the harness gives it, to the project's root anew. The client's own root where it is left out. */
    rootNow?: () => string;
    /** See `heldGet`, which alone sets it. */
    isHeld?: true;
}

const ROUTE_CHANGED =
    "The project of this session's directory or the name that it reads as changed while the call ran, so no memory is given. Send the call again.";

/**
 * A `get` whose every answer is for the person, and of the project, that the session had when the call began: the client
 * throws at any other. At the end both are asked for once more, the project from the session's directory. Where one
 * differs no memory is given, since it can be one that is kept for another person or project. Where the connection alone
 * changed, the first look lacks what was not asked yet, so a second one is made over the new connection. Where that one
 * gives only an error, as while the store opens, the first stands, with its word on what was not read. A call that is
 * cancelled by then ends as the second look does.
 */
async function heldGet(input: ExecuteEidnaraMemoryArgs): Promise<string> {
    const { client, rootNow = () => client.projectRoot } = input;
    const changed = new MemoryInputError(ROUTE_CHANGED);
    const start = client.routeNow(rootNow());
    const look = async (route: typeof start) => {
        const held = client.heldTo(route, changed);
        const answer = await executeEidnaraMemory({ ...input, client: held, isHeld: true });
        const current = client.routeNow(rootNow());
        if (current?.reader !== start?.reader) throw changed;
        return { answer, current, isError: answer.startsWith("Error:") };
    };
    const first = await look(start);
    if (first.current?.connection === start?.connection) return first.answer;
    const second = await look(first.current);
    const isLost = second.isError && !first.isError && !input.signal?.aborted;
    return isLost ? first.answer : second.answer;
}

/** The memories of a reply to a read of `objectIds`, each once. A row that the read did not ask for answers no id. Without ids every row was asked for. */
function askedMemoryRows(rows: readonly ReadRow[], objectIds?: readonly string[]): ReadRow[] {
    const asked = objectIds && new Set(objectIds);
    return rows.filter(
        (row) => isMemoryDecisionRow(row) && (!asked || asked.delete(row.object.object_id)),
    );
}

/** `objectIds` scopes the read to the named objects, so a preflight or replay probe reaches a target beyond the daemon's row cap. */
async function readMemoryRows(
    client: KernelClient,
    signal?: AbortSignal,
    objectIds?: readonly string[],
): Promise<
    | { ok: true; rows: ReadRow[]; knownAsOf: number; truncated: boolean }
    | { ok: false; state: MemoryState }
> {
    const read = await client.read({
        surface: "explicit_search",
        gated: false,
        ...(signal ? { signal } : {}),
        ...(objectIds === undefined ? {} : { objectIds }),
    });
    if (!isAvailable(read)) return { ok: false, state: read.state };
    return {
        ok: true,
        rows: askedMemoryRows(read.rows, objectIds),
        knownAsOf: read.known_as_of,
        truncated: read.truncated,
    };
}

/** The order of the daemon's reply, newest first and then by id, which the halves of a cut one do not keep between them. */
function byServingOrder({ object: left }: ReadRow, { object: right }: ReadRow): number {
    return (
        right.created_commit_seq - left.created_commit_seq ||
        Buffer.compare(Buffer.from(left.object_id), Buffer.from(right.object_id))
    );
}

/** The revise and merge preflight reads its targets through chunked filtered reads: the id filter bypasses the daemon's row cap but not its byte budget, and a byte-truncated preflight would misclassify the dropped live targets as missing. After chunking, `truncated` is true only for an id whose single-row read stayed truncated, so `requireVisible` rejects only targets the daemon provably does not serve. */
async function readMemoryRowsChunked(
    client: KernelClient,
    objectIds: readonly string[],
    signal?: AbortSignal,
    asOf?: number,
): Promise<
    | { ok: true; rows: ReadRow[]; knownAsOf: number; truncated: boolean }
    | { ok: false; state: MemoryState }
> {
    const read = await readObjectRowsChunked({
        client,
        surface: "explicit_search",
        gated: false,
        objectIds,
        asOf,
        ...(signal ? { signal } : {}),
    });
    if (!read.ok) return read;
    return {
        ok: true,
        rows: askedMemoryRows(read.rows, objectIds).sort(byServingOrder),
        knownAsOf: read.knownAsOf,
        truncated: read.unresolvedObjectIds.length > 0,
    };
}

/** An anti-memory predecessor's summary is parsed back into an `antiMemory` payload — never inherited as `content` — because `assertEidnaraMemoryWriteShape` requires the payload arm for the anti-memory category. `null` counts as omitted for every inherited field, matching the shape assertion's admission of null optional strings on the schema-fallback path; a strict `undefined` test would let `reason: null` reach `decisionSpec` as an explicit empty rationale and erase the stored one. The stored rationale of a finding is its evidence, which new evidence alone replaces while the memory stays a finding. */
function revisionArgs(
    args: EidnaraMemoryArgs,
    predecessors: readonly ReadRow[],
): EidnaraMemoryArgs {
    const decision = predecessors[0]?.decision;
    const merged: EidnaraMemoryArgs = {
        ...args,
        ...(args.category == null && decision ? { category: decision.decision_kind } : {}),
        ...(args.reason == null && decision?.payload.rationale
            ? { reason: decision.payload.rationale }
            : {}),
        ...(decision?.decision_kind === FINDING_CATEGORY &&
        (args.category == null || args.category.trim() === FINDING_CATEGORY) &&
        !args.evidence?.trim()
            ? { evidence: decision.payload.rationale }
            : {}),
    };
    if (args.content != null || args.antiMemory != null || !decision) return merged;
    if (merged.category?.trim() !== ANTI_MEMORY_CATEGORY) {
        return { ...merged, content: decision.payload.summary };
    }
    try {
        return { ...merged, antiMemory: parseAntiMemoryContent(decision.payload.summary) };
    } catch {
        throw new MemoryInputError(
            "the anti-memory being replaced has an unparseable stored payload; pass a full antiMemory payload to replace it",
        );
    }
}

function nextSourceRevision(predecessors: readonly ReadRow[]): number {
    return predecessors.reduce((max, row) => Math.max(max, row.object.source_revision), 0) + 1;
}

/** A `retire_decision` operation carries no payload, so the caller's reason rides in the commit intent's `cause` after the tool-call id. `cause` is audit text only — the operation key derives from the session and tool-call identity — so a redelivered call keeps its key regardless of the reason text. */
function archiveCause(identity: EidnaraMemoryWriteIdentity, reason: string | undefined): string {
    const trimmed = reason?.trim();
    return trimmed ? `${identity.toolCallId} reason: ${trimmed}` : identity.toolCallId;
}

/** The stable write identity the operation key derives from: the session scopes the harness-local tool-call id, so two sessions reusing one tool-call id key distinct operations. */
function operationIdOf(identity: EidnaraMemoryWriteIdentity): string {
    return `${identity.sessionId}${OPERATION_KEY_SEPARATOR}${identity.toolCallId}`;
}

/** A caller-supplied anti-memory without an explicit expiry gets the default horizon: kernel writes have no lifecycle expiry, so the horizon rides in the rendered payload and the read sites filter on it. The expiry is day-aligned because the rendered payload feeds the commit's request digest: a redelivered tool call must produce byte-identical operations to replay instead of hitting `operation_key_reused`. */
function withAntiMemoryExpiry(args: EidnaraMemoryArgs): EidnaraMemoryArgs {
    if (!args.antiMemory || args.antiMemory.expiresAt != null) return args;
    const expiresAt = Math.ceil((Date.now() + ANTI_MEMORY_DEFAULT_TTL_MS) / DAY_MS) * DAY_MS;
    return { ...args, antiMemory: { ...args.antiMemory, expiresAt } };
}

const DAY_MS = 24 * 60 * 60 * 1_000;

/** A stored row cannot reveal whether its expiry was generated or explicit, so the replay probes substitute it only when it could have been generated: every generated expiry is UTC-day-aligned, and time moves forward, so an earlier delivery's generated expiry never exceeds the retry's regenerated one. An explicit expiry outside that envelope keeps its digest conflict instead of being erased by the substitution. */
function plausiblyGeneratedExpiry(
    stored: number | null | undefined,
    retryGenerated: number | null | undefined,
): boolean {
    return (
        typeof stored === "number" &&
        typeof retryGenerated === "number" &&
        stored % DAY_MS === 0 &&
        stored <= retryGenerated
    );
}

/** The create replay probe answers "already applied" only when the stored row equals the spec this request derives on its own: the derived category and rationale (empty when omitted) must equal the stored decision kind and rationale, a caller-supplied summary must equal the stored one byte for byte, and an anti-memory must re-render to the stored payload under the stored expiry — the one field a generated expiry legitimately drifts on — so any other changed content surfaces the daemon's `operation_key_reused` rejection. The row must also carry the create spec's lineage, `eidnara_memory` at revision 1: a revise or merge under the same identity derives the same object id but writes revision 2 or later, and the stored operation for such a row was a supersede, not the insert this request would issue. */
function replayMatchesRow(args: EidnaraMemoryArgs, row: ReadRow): boolean {
    const decision = row.decision;
    if (!decision) return false;
    if (row.object.source_id !== EIDNARA_MEMORY_SOURCE_ID || row.object.source_revision !== 1) {
        return false;
    }
    if (decision.decision_kind !== (args.category?.trim() ?? "")) return false;
    if (decision.payload.rationale !== rationaleOf(args)) return false;
    if (args.antiMemory) {
        try {
            const stored = parseAntiMemoryContent(decision.payload.summary);
            if (!plausiblyGeneratedExpiry(stored.expiresAt, args.antiMemory.expiresAt)) {
                return false;
            }
            const rendered = renderAntiMemoryContent({
                ...args.antiMemory,
                expiresAt: stored.expiresAt ?? null,
            });
            return rendered === decision.payload.summary;
        } catch {
            return false;
        }
    }
    if (args.content == null) return false;
    return decision.payload.summary === args.content.trim();
}

/** The revise and merge replay probe compares only the fields this request states: an omitted category, content, or reason inherits from the retired predecessors, which no read serves, so it is consistent with whatever the successor holds, and the daemon's digest probe on the row-rebuilt spec is what proves the identity committed that successor. An explicit field must equal the stored one so a request that names different content keeps the daemon's `operation_key_reused` rejection. A reason beside no evidence is not compared with a finding's rationale, which it did not replace. A generated anti-memory expiry is the one field a redelivery legitimately drifts on — it is day-aligned at delivery time — so the comparison re-renders under the stored expiry when the stored value could have been generated, mirroring the create probe. `unservedText` puts the same question to the newest version behind a target that is not served, and a revise puts it to its own target with no expiry substituted. No digest probe follows either: a comparison loosened for the probe's sake would call a change standing that is not. */
function replayMatchesSuccessor(
    args: EidnaraMemoryArgs,
    row: ReadRow,
    generatedExpiry: boolean,
): boolean {
    const decision = row.decision;
    if (!decision) return false;
    if (args.category != null && decision.decision_kind !== args.category.trim()) return false;
    const statesRationale =
        args.evidence?.trim() ||
        (args.reason != null && decision.decision_kind !== FINDING_CATEGORY);
    if (statesRationale && decision.payload.rationale !== rationaleOf(args)) return false;
    if (args.antiMemory) {
        try {
            if (!generatedExpiry) {
                return renderAntiMemoryContent(args.antiMemory) === decision.payload.summary;
            }
            const stored = parseAntiMemoryContent(decision.payload.summary);
            if (!plausiblyGeneratedExpiry(stored.expiresAt, args.antiMemory.expiresAt)) {
                return false;
            }
            const rendered = renderAntiMemoryContent({
                ...args.antiMemory,
                expiresAt: stored.expiresAt ?? null,
            });
            return rendered === decision.payload.summary;
        } catch {
            return false;
        }
    }
    if (args.content == null) return true;
    return decision.payload.summary === args.content.trim();
}

/** The row a redelivered revise or merge already wrote: the successor id derives from the project root and the write identity, and a committed request retired every one of its targets, so recovery requires all named targets gone. A successor that an earlier build wrote stands under an id without the root, so none is found for it. A redelivery naming a still-visible target differs from what committed and keeps the ordinary visibility error. */
function redeliveredSuccessor(
    args: EidnaraMemoryArgs,
    identity: RootedWriteIdentity,
    rows: readonly ReadRow[],
    targets: readonly string[],
    generatedExpiry: boolean,
): ReadRow | null {
    const present = new Set(rows.map((row) => row.object.object_id));
    if (targets.some((id) => present.has(id))) return null;
    const successor = rows.find((row) => row.object.object_id === derivedId("mem", identity, 0));
    if (!successor || !replayMatchesSuccessor(args, successor, generatedExpiry)) return null;
    return successor;
}

/** Rebuilds the committed successor spec byte-for-byte from the row that commit wrote: the daemon stores every spec field verbatim, and the request digest canonicalizes key order, so a probe carrying this spec hashes identically to the original envelope. Target absence alone proves only that the named objects are not currently visible — the digest comparison is what proves they were the committed request's predecessors. */
function successorSpec(identity: RootedWriteIdentity, successor: ReadRow): DecisionSpecInput {
    const decision = successor.decision as ReadDecision;
    return {
        decision_id: derivedId("dec", identity, 0),
        object_id: successor.object.object_id,
        domain_id: EIDNARA_MEMORY_DOMAIN_ID,
        decision_kind: decision.decision_kind,
        payload: {
            summary: decision.payload.summary,
            rationale: decision.payload.rationale,
        },
        source_id: successor.object.source_id,
        source_revision: successor.object.source_revision,
        sensitivity: successor.object.sensitivity,
        ...(isOwnRow(successor) ? { principal_only: true } : {}),
    };
}

/** Renders a create replay from the row the first delivery wrote. Only `create` uses this: a redelivered generated-expiry create hashes to a different digest, so the daemon answers `operation_key_reused` and no replayed receipt exists to render from; a create touches exactly the object it inserted, so the row alone names the complete affected set. Revise and merge render their replayed probe receipt instead, whose tokens also list the retired predecessors. `knownAsOf` is the row's creating commit because a daemon replay reports the stored receipt's commit sequence as `known_as_of`, not the tip the probe read. */
function renderReplayedOutcome(action: EidnaraMemoryAction, row: ReadRow, written: object): string {
    return JSON.stringify({
        action,
        outcome: "already applied",
        commitSeq: row.object.created_commit_seq,
        knownAsOf: row.object.created_commit_seq,
        ...written,
        objects: [row.object.object_id],
    });
}

/** How many equal memories `findEqualMemory` asks the marks of: the ids that one `kernel.chain` takes. */
const EQUAL_ROWS_ASKED = 64;

/** Two texts that differ in the white space around them, or in the kind or the width of a run inside them, are the same memory. White space is what Unicode calls so, as the daemon folds it: `\s` holds U+FEFF and lacks U+0085. U+FEFF counts as white space at the two ends alone, where a stored text has lost it. */
function foldedText(text: string): string {
    return text
        .split(/\p{White_Space}+/u)
        .filter(Boolean)
        .join(" ")
        .trim();
}

/** Whether a stored row reaches everyone that the new memory would reach, which `isOwn` says is kept for the route's person. A row of the project's reaches every session of it, and one that is kept for the route's person reaches that person alone. */
function reachesReadersOf(isOwn: boolean, row: ReadRow): boolean {
    return keptFor(row) === "project" || (isOwn && isOwnRow(row));
}

/**
 * Looks for the memory that `create` would store a second time, since a model that asks again in a later turn sends a
 * new call id, which no receipt answers. The answer is a memory of the tool's lineage with the category of `spec` whose
 * text `held` says holds the create's words, whatever its reason, that the route is served, that is no
 * rejected approach past its expiry at the read and again when it is chosen, that reaches everyone whom the new
 * memory would reach, that no
 * mark holds stale or disputed, and that is still the live head of its chain when the marks are asked. `keptForPerson`
 * says whether the new memory is kept for the route's person, and is asked behind the read, which can open the route.
 * The answer is "not_compared" where the daemon did not serve every row or every mark that it
 * rests on. The row that this call's own id wrote ends the look, since the receipt answers its redelivery; where that
 * row is no longer served, an equal one answers it. Two creates in flight do not see each other.
 */
async function findEqualMemory(
    client: KernelClient,
    spec: Pick<DecisionSpecInput, "object_id" | "source_id" | "decision_kind">,
    held: (row: ReadRow) => boolean,
    keptForPerson: () => boolean,
    signal?: AbortSignal,
): Promise<ReadRow | "not_compared" | undefined> {
    // The rows are compared and dropped, so their tokens stay out of the cache.
    const read = await client.read({
        surface: "explicit_search",
        gated: false,
        cacheTokens: false,
        ...(signal ? { signal } : {}),
    });
    if (!isAvailable(read)) return "not_compared";
    if (read.rows.some((row) => row.object.object_id === spec.object_id)) return undefined;
    if (read.truncated) return "not_compared";
    const isOwn = keptForPerson();
    const nowMs = Date.now();
    const equal = read.rows.filter(
        (row) =>
            isMemoryDecisionRow(row) &&
            row.object.source_id === spec.source_id &&
            row.decision.decision_kind === spec.decision_kind &&
            reachesReadersOf(isOwn, row) &&
            held(row) &&
            isServedMemoryDecisionRow(row, nowMs),
    );
    // Only a labeled row can be marked.
    const unlabeled = equal.find((row) => !row.labeled);
    if (unlabeled) return unlabeled;
    const asked = equal.slice(0, EQUAL_ROWS_ASKED);
    if (asked.length === 0) return undefined;
    // One question says of each row whether it is still the live head of its own chain and whether a mark is on it. A row that was retired or replaced since the read is not one that stands, and an answer of another daemon or for another reader says nothing of these rows.
    const connection = client.connectionIdentity();
    const objectIds = asked.map((row) => row.object.object_id);
    const marks = await client.contestMarks({ objectIds, ...(signal ? { signal } : {}) });
    if (!isAvailable(marks) || client.connectionIdentity() !== connection) return "not_compared";
    const { marked, unread } = marks;
    // The marks can take their time, and a rejected approach can pass its expiry meanwhile: one that has is not the one that stands.
    const chosenAt = Date.now();
    const stands = asked.find(
        (row) =>
            !marked.includes(row.object.object_id) &&
            !unread.includes(row.object.object_id) &&
            isServedMemoryDecisionRow(row, chosenAt),
    );
    const isWhole = unread.length === 0 && asked.length === equal.length;
    return stands ?? (isWhole ? undefined : "not_compared");
}

/** The answer to a create whose words `row` holds already: that memory's id and its stored reason, and that nothing was written. The note quotes an id that is no plain word. `isOwn` says that the create was for the route's person alone, and `wouldExpire` when a rejected approach of this call that stated no expiry would have expired. */
function renderStoredOutcome(
    client: KernelClient,
    action: EidnaraMemoryAction,
    row: ReadRow,
    isOwn: boolean,
    wouldExpire?: number | null,
): string {
    const { object_id: objectId, created_commit_seq: commitSeq } = row.object;
    const id = contestMemoryId(objectId);
    const written = writtenMemory(client, { object_id: objectId, principal_only: isOwnRow(row) });
    // A revise that gives a finding a reason alone keeps its evidence, and one of the project's memory in a person's session is refused without the word. The reason of a create that was a person's own would reach every session with that revise, also on a route that has lost its name, and so would the later expiry.
    const isFinding = rowCategory(row) === FINDING_CATEGORY;
    const needsWord = client.person() !== undefined && !isOwnRow(row);
    const needed = [
        ...(isFinding ? ["evidence"] : []),
        ...(needsWord ? ["forProject: true"] : []),
    ].join(" and ");
    // The advice names the memory as `revise` takes it: by its id where the note shows that whole, and by this answer's `objectId` where the note quotes it. An id that `revise` would trim names no memory to it, so no revise is advised.
    const target =
        id === objectId
            ? id
            : objectId === objectId.trim() && "the memory that `objectId` of this answer names";
    const revise = (to: string, given: string) =>
        target ? `; to give it ${to}, revise ${target}${given && ` with ${given}`}` : "";
    const asks = (what: string) =>
        target && isOwn && !isOwnRow(row)
            ? ` That gives ${what} to every session of the project, so ask the user first.`
            : "";
    const reason = `${isFinding ? "Its evidence is the reason that" : "Its reason is the one"} this answer gives${revise("another", needed)}.${asks("the reason")}`;
    // The memory that stands keeps its own expiry, so the answer tells where that is another than the call would have got, and how to give it that one: a revise of a rejected approach that a tool takes names its category.
    const expiry =
        wouldExpire == null
            ? null
            : parseAntiMemoryContent(row.decision?.payload.summary ?? "").expiresAt;
    const fields = [
        `category ${ANTI_MEMORY_CATEGORY}`,
        "this antiMemory",
        ...(needed ? [needed] : []),
    ];
    const kept =
        expiry == null || expiry === wouldExpire
            ? ""
            : ` It keeps its expiry, ${new Date(expiry).toISOString()}, and not the later one that this call would give${revise("that one", fields.join(" and "))}.${asks("the later expiry")}`;
    return JSON.stringify({
        action,
        outcome: "already stored",
        commitSeq,
        knownAsOf: row.token.known_as_of,
        ...written,
        rationale: boundedText(row.decision?.payload.rationale ?? "", MAX_RENDER_FIELD_BYTES),
        note: `${written.note} These words are stored already as ${id}; nothing was written.${kept} ${reason}`,
        objects: [objectId],
    });
}

/** `get` reads additional head rows at the first read's `knownAsOf` so both row reads use the same store snapshot. */
async function readNewestVersions(
    client: KernelClient,
    earlierIds: readonly string[],
    returned: ReadonlySet<string>,
    asOf: number,
    signal?: AbortSignal,
): Promise<{ heads: [string, string][]; rows: ReadRow[]; truncated: boolean }> {
    const heads = [...(await newestVersions(client, earlierIds, { signal }))];
    const unread = heads.map(([, head]) => head).filter((head) => !returned.has(head));
    const read = await readMemoryRowsChunked(client, [...new Set(unread)], signal, asOf);
    return read.ok ? { ...read, heads } : { heads, rows: [], truncated: false };
}

/** What a call is told whose own read does not serve each of `targets`. A newest version is named only where a read of this call serves it, as `get` names it, and nothing is written to it. An id that the lookup does not resolve, a live id that no read serves, and an earlier id whose newest version is not served are told as one that never was. An id that was retired with no version in its place is told as taken out, also where no read served it before. `readsAsAsked` compares what the call states with the newest version as the read serves it, so a change whose stored text holds a masked secret is told as one that reads otherwise. `connection` is the one that the call's own read was served on; where another daemon answers behind it, nothing of the lookup is told. */
async function unservedText(
    client: KernelClient,
    missing: readonly string[],
    targets: readonly string[],
    readsAsAsked: (newest: ReadRow) => boolean,
    signal?: AbortSignal,
    connection = client.connectionIdentity(),
): Promise<string> {
    const same = () => client.connectionIdentity() === connection;
    const objectIds = same() ? missing.filter((id) => OBJECT_ID.test(id)) : [];
    const lookup = objectIds.length > 0 && (await client.chainEnds({ objectIds, signal }));
    const ends = new Map(lookup && isAvailable(lookup) && same() ? lookup.ends : []);
    const heads = [...ends].filter(([id, { head, live }]) => live && head !== id);
    const headIds = [...new Set(heads.map(([, { head }]) => head))];
    const found = await readMemoryRowsChunked(client, headIds, signal);
    if (!same()) ends.clear();
    const nowMs = Date.now();
    const rows = found.ok ? found.rows.filter((row) => isServedMemoryDecisionRow(row, nowMs)) : [];
    const newest = new Map<string, ReadRow>();
    for (const [id, { head }] of ends) {
        const row = rows.find(({ object }) => object.object_id === head);
        // The tool trims the ids that it takes, so advice to revise an id that is no plain word could reach another memory.
        if (row && head !== id && markableId(head) === head) newest.set(id, row);
    }
    // A served target has no entry in `newest`, which keeps a merge that names one from standing.
    const [survivor, ...others] = targets.map((id) => newest.get(id));
    const stands = !!survivor && others.every((row) => row === survivor) && readsAsAsked(survivor);
    const told = missing.map((id) => {
        const end = ends.get(id);
        if (end?.head === id && !end.live)
            return `${id} was taken out, as an archive or an erase does, and no version replaced it; nothing was written.`;
        const row = newest.get(id);
        if (!row) return undefined;
        const newestId = row.object.object_id;
        const earlier = `${id} is an earlier version of ${newestId}, which`;
        if (stands)
            return `${earlier} already reads as this call asks: the change stands, and nothing was written.`;
        const words = boundedText(row.decision?.payload.summary ?? "", MAX_RENDER_FIELD_BYTES);
        const now = `${earlier} now reads: ${words}. Nothing was written.`;
        const isKeptCapture = row.labeled && isCaptureRow(row);
        // A create can write for the whole project, so a memory that one person alone is given gets no advice to store its words again.
        if (isKeptCapture && row.decision?.payload.applies_to !== undefined) return now;
        const cure = isKeptCapture
            ? "To correct it, create a memory of your own, unless one with those words stands already."
            : `To change it, revise ${newestId}.`;
        return `${now} ${cure}`;
    });
    const untold = missing.filter((_, at) => told[at] === undefined);
    if (untold.length > 0)
        told.push(`memory not found or not visible from this project: ${untold.join(", ")}`);
    return told.filter((text) => text !== undefined).join(" ");
}

export async function executeEidnaraMemory(input: ExecuteEidnaraMemoryArgs): Promise<string> {
    const { client, action, actor, sourceKind, signal } = input;
    const { sessionId, toolCallId } = input.identity;
    const identity = { sessionId, toolCallId, projectRoot: client.projectRoot };
    const itsMemory = () => `its memory is \`${derivedId("mem", identity, 0)}\`: read it`;
    // Every action reads at least one optional string field with `.trim()`, and the wrappers pass raw arguments through when schema parsing fails, so the type check runs once here rather than per action; archive has no shape assertion of its own to carry it.
    assertEidnaraMemoryFieldTypes(input.args);
    // A later session's search prints a stored text as it stands, so the agent's own text under one of capture's labels would read as that speaker's words, or as a block that the user pasted. The check takes the content that the call states: a revise that states none keeps its predecessor's text, which can be one that capture wrote. `reason` and `evidence` are not checked, although the search prints them behind the text.
    if (action === "create" || action === "revise" || action === "merge") {
        const head = input.args.content?.trimStart();
        const label = (head?.match(CAPTURE_LABEL) ?? head?.match(PASTED_LABEL))?.[0].trimEnd();
        if (label !== undefined) {
            throw new MemoryInputError(
                `content cannot open with "${label}": memory capture puts those words ahead of what was said in a session, and a later session would read your text as that speaker's words. Nothing was written. State the fact in your own words; a rule of the user's is the user's to state, in a message of their own.`,
            );
        }
    }
    const args = withAntiMemoryExpiry(input.args);
    // A generated expiry drifts across UTC day boundaries, so a redelivered call renders a different expiry line under the same operation key; the replay probes compare such requests under the stored expiry instead.
    const generatedExpiry =
        args.antiMemory !== undefined && input.args.antiMemory?.expiresAt == null;
    const operationId = operationIdOf(identity);
    const mutation: MutationArgs = {
        actor,
        operationId,
        cause: identity.toolCallId,
        ...(signal ? { signal } : {}),
    };

    if (action === "dispute") {
        return executeDispute({
            client,
            args,
            operationId,
            toolCallId: identity.toolCallId,
            actor,
            ...(signal ? { signal } : {}),
        });
    }
    if (action === "candidates") {
        return executeCandidates({
            client,
            objectId: requireTarget(args),
            args,
            disputeAdmitted: input.disputeAdmitted,
            ...(signal ? { signal } : {}),
        });
    }
    if (action === "get" && !input.isHeld) return heldGet(input);
    if (action === "get") {
        const wanted = uniqueIds(args.objectIds);
        if (wanted.length === 0) {
            return "Error: 'objectIds' is required when action is 'get'.";
        }
        if (wanted.length > GET_MAX_CLAIMS) {
            throw new MemoryInputError(
                `get accepts at most ${GET_MAX_CLAIMS} objectIds; ${wanted.length} were given. Split the request.`,
            );
        }
        const connection = client.connectionIdentity();
        // A reply that the daemon cut for its size is read on in halves, so no live memory falls out for a row that is hidden below.
        const read = await readMemoryRowsChunked(client, wanted, signal);
        if (!read.ok) return renderEidnaraMemoryStateText(read.state, []);
        const returnedIds = new Set(read.rows.map((row) => row.object.object_id));
        const unread = wanted.filter((id) => !returnedIds.has(id));
        const newest = await readNewestVersions(
            client,
            unread,
            returnedIds,
            read.knownAsOf,
            signal,
        );
        read.truncated ||= newest.truncated;
        const rows = [...read.rows, ...newest.rows].filter((row) =>
            isServedMemoryDecisionRow(row, Date.now()),
        );
        const marks = await readMarks(client, rows, signal);
        const isCut = client.connectionIdentity() !== connection;
        // An expired anti-memory reads as missing, the same served-row rule list, search, and status apply, so `get` cannot resurface a rejected strategy past its horizon. The rule is applied behind the last read, to the rows of both reads at one instant.
        const nowMs = Date.now();
        const found = rows
            .filter((row) => isServedMemoryDecisionRow(row, nowMs))
            .map((row) => ({ ...row, marked: marks?.get(row.object.object_id) }));
        const foundIds = new Set(found.map((row) => row.object.object_id));
        if (signal?.aborted && wanted.some((id) => !foundIds.has(id)))
            return renderEidnaraMemoryStateText({ kind: "cancelled" }, []);
        const heads = newest.heads.filter(([, head]) => foundIds.has(head));
        const answered = new Set([...foundIds, ...heads.map(([id]) => id)]);
        const headNotes = heads.map(([id, head]) => earlierVersionText(id, head));
        const markNote = marks ? MARKED_NOTE : MARKS_UNREAD_NOTE;
        const firstNoted = found.findIndex((row) => (marks ? row.marked : row.labeled));
        const pack = (packedRows: readonly MarkedRow[], notes: string[]) => {
            const noteBytes = notes.length > 0 ? serializedBytes({ notes }) : 0;
            const budgetBytes = EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES - noteBytes;
            return { ...packMemoryViews(packedRows, memoryView, budgetBytes), notes, budgetBytes };
        };
        // Each named id serializes complete when it fits; ids past the response byte budget are elided by name so the caller can re-request them in smaller batches.
        let packed = pack(found, firstNoted < 0 ? headNotes : [...headNotes, markNote]);
        if (packed.views.length <= firstNoted) {
            // No row that the note speaks of found room beside it, so the rows ahead of the first one are packed without it, and none is cut for the note of a row that is elided. Where that one leads and has its mark, it is given without the note, since asked for alone it would find no more room.
            const ahead = Math.max(firstNoted, marks ? 1 : 0);
            packed = pack(found.slice(0, ahead), headNotes);
            packed.elidedRows.push(...found.slice(ahead));
        }
        const { notes, budgetBytes } = packed;
        // The one memory that was asked for finds room but for the note that its mark could not be read.
        const lacksNoteRoom =
            !marks &&
            found.length === 1 &&
            packed.views.length === 0 &&
            pack(found, headNotes).views[0];
        const elidedObjectIds = packed.elidedRows.map((row) => row.object.object_id);
        // Ids the read did not serve echo back as the caller wrote them. They are caller input the packer never measures and the daemon caps their count but not their length, so the echo shares the response budget with the packed views: each id is field-bounded, and ids past the remaining budget are counted instead of named.
        const notServed = wanted.filter((id) => !answered.has(id));
        // A truncated read cannot prove an absent id is missing — the daemon can leave its row out for its size — and over a connection that changed its newest version may not have been looked for, so such ids report as unresolved. An id the daemon did return and the served-row filter hid reports the same, so that no answer tells that it exists.
        read.truncated ||= isCut && notServed.length > 0;
        const remainingBytes =
            budgetBytes - packed.views.reduce((total, view) => total + serializedBytes(view), 0);
        const echoed = packEchoedIds(notServed, remainingBytes);
        const elidedRequestedIdCount = echoed.elidedCount;
        return JSON.stringify({
            action,
            knownAsOf: read.knownAsOf,
            memories: packed.views,
            ...(notes.length > 0 ? { notes } : {}),
            ...(elidedObjectIds.length > 0
                ? {
                      elidedObjectIds,
                      elisionNote: lacksNoteRoom
                          ? NO_NOTE_ROOM
                          : `response byte budget reached; re-request ${elidedObjectIds.length} elided id${elidedObjectIds.length === 1 ? "" : "s"} in smaller batches`,
                  }
                : {}),
            missingObjectIds: read.truncated ? [] : echoed.ids,
            ...(read.truncated ? { truncated: true, unresolvedObjectIds: echoed.ids } : {}),
            ...(elidedRequestedIdCount > 0
                ? {
                      elidedRequestedIdCount,
                      elidedRequestedIdNote: `${elidedRequestedIdCount} requested id${elidedRequestedIdCount === 1 ? "" : "s"} not served and too long to echo within the response budget`,
                  }
                : {}),
        });
    }
    if (action === "create") {
        // The executor is the last check before the kernel commits: the generic client accepts any decision kind, so taxonomy membership and positive/anti-memory exclusivity are enforced here regardless of which harness wrapper called.
        assertEidnaraMemoryWriteShape({ ...args, action: "create" });
        const category = args.category?.trim() ?? "";
        // The person whom the new memory is kept for is the first whom the session's route names while the call runs, unless the call says `forProject`; that holds also where the schema of this install shows no `forProject`. It is asked at the start, behind the read of the look for an equal memory, which can open the route, as a revise asks it behind its read, and behind the look. A create that is kept for a person is never widened to the project, and where the route has come to name another person than the one whom the create is kept for, at one of these places or at the commit, nothing is sent, since the note would be kept for that one.
        let owner: string | undefined;
        let isMoved = false;
        const keptForPerson = (): boolean => {
            const name = args.forProject === true ? undefined : client.person()?.name;
            isMoved ||= name !== undefined && owner !== undefined && name !== owner;
            owner ??= name;
            return owner !== undefined;
        };
        keptForPerson();
        const spec = decisionSpec(args, category, identity, {
            sourceId: EIDNARA_MEMORY_SOURCE_ID,
            sourceRevision: 1,
        });
        const createMutation = sourceKind === undefined ? mutation : { ...mutation, sourceKind };
        // A memory in plain words is compared with its white space folded, and a stored text that holds a mask is the same memory only where the call states that mask itself, since what the mask stands for is not served. A rejected approach is compared field by field: the stored one is read and rendered anew, under this call's expiry where the call states none and the stored one can have been generated, as `replayMatchesRow` compares a replay. An expiry that the call states has to be the stored one, and a stored text that does not read as a rejected approach is none.
        const text = args.antiMemory ? spec.payload.summary : foldedText(spec.payload.summary);
        const held = (row: ReadRow): boolean => {
            const stored = row.decision?.payload.summary ?? "";
            if (!args.antiMemory) return foldedText(stored) === text;
            try {
                const { expiresAt, ...fields } = parseAntiMemoryContent(stored);
                const wanted = args.antiMemory.expiresAt;
                if (!generatedExpiry && expiresAt !== wanted) return false;
                if (generatedExpiry && !plausiblyGeneratedExpiry(expiresAt, wanted)) return false;
                return renderAntiMemoryContent({ ...fields, expiresAt: wanted }) === text;
            } catch {
                return false;
            }
        };
        const equal = await findEqualMemory(client, spec, held, keptForPerson, signal);
        const isOwn = keptForPerson();
        if (isMoved) return MOVED_ROUTE;
        if (typeof equal === "object") {
            const wouldExpire = generatedExpiry ? args.antiMemory?.expiresAt : undefined;
            return renderStoredOutcome(client, action, equal, isOwn, wouldExpire);
        }
        if (isOwn) spec.principal_only = true;
        // The commit can open the route anew. It goes out only over a route that names the person whom the memory is kept for, or nobody where it is the project's because the route named nobody, as the user's mark goes out under the name that it was previewed under; a call that says `forProject` asks for no name. The executor sends the create's operation itself, since the client's `create` takes no such name.
        const expectedPerson = args.forProject === true ? undefined : { name: owner };
        const result = await client.commit({
            ...createMutation,
            operations: [{ op: "insert_decision", spec }],
            ...(expectedPerson && { expectedPerson }),
        });
        const isDiverged = stateKey(result.state) === "unavailable:snapshot_diverged";
        if (isDiverged && expectedPerson && client.person()?.name !== owner) return MOVED_ROUTE;
        const written = writtenMemory(client, spec);
        if (equal === "not_compared") written.note += NOT_COMPARED;
        // A redelivery of a generated-expiry create answers `operation_key_reused` because its digest drifted, and `outcome_unknown` where the client sent it again behind a lost answer. The object id derives from the same project root and identity, so a visible object under it proves the first delivery committed; answer the replay the daemon would have given. An object that an earlier build wrote stands under another id, so its create keeps the rejection.
        if (
            generatedExpiry &&
            !isAvailable(result) &&
            ["invalid:operation_key_reused", "unavailable:outcome_unknown"].includes(
                stateKey(result.state),
            )
        ) {
            const read = await readMemoryRows(client, signal, [spec.object_id]);
            const existing = read.ok
                ? read.rows.find((row) => row.object.object_id === spec.object_id)
                : undefined;
            if (existing) {
                // A row kept for another reader than this request names is another write.
                return isOwnRow(existing) === isOwn && replayMatchesRow(args, existing)
                    ? renderReplayedOutcome(action, existing, written)
                    : `${renderCommit(action, result, [])} ${unmatchedWriteText(spec.object_id)}`;
            }
        }
        const answer = renderCommit(action, result, [], written);
        // A create sent again as a new call stores a second memory where no look for an equal one was made or it could not compare, so the answer names the one that an earlier delivery would have stored.
        // A ranked search shows an own note to nobody, so its id alone tells whether it was stored, and a store's answer can be the second send's, behind a first one whose answer was lost. An unknown outcome is of this call itself, and `renderCommit` has named its id under that condition.
        const outcomeUnknown = stateKey(result.state) === "unavailable:outcome_unknown";
        return isOwn && result.state.kind === "unavailable" && !outcomeUnknown
            ? `${answer} If an earlier delivery of this call was stored, ${itsMemory()} before you send the call again.`
            : answer + earlierDeliveryText(result.state, itsMemory(), true);
    }

    const readsAsAsked = (newest: ReadRow) =>
        action !== "archive" &&
        (rowCategory(newest) === ANTI_MEMORY_CATEGORY ? args.content : args.antiMemory) == null &&
        replayMatchesSuccessor(args, newest, generatedExpiry);
    const unserved = (gone: readonly string[], targets: readonly string[], connection?: string) =>
        unservedText(client, gone, targets, readsAsAsked, signal, connection);

    if (action === "archive") {
        const target = requireTarget(args);
        refuseNamedFiles([target]);
        const read = await readMemoryRows(client, signal, [target]);
        // No read serves an archived memory, so the words name what a `get` shows of it and ask for no read.
        const archived = `\`${target}\` is archived, and a \`get\` lists it as missing: check that`;
        if (!read.ok) return notRead(read.state, [target], archived);
        // Ahead of the receipt probe below, which can go to another daemon than the read did.
        const connection = client.connectionIdentity();
        const archiveMutation = {
            actor,
            operationId,
            cause: archiveCause(identity, args.reason),
            ...(signal ? { signal } : {}),
        };
        const row = read.rows.find((served) => served.object.object_id === target);
        if (!row) {
            // A committed archive retired its target, so a redelivery's targeted read serves nothing and the visibility check alone would refuse the replay of an applied archive. The daemon answers a matching `(operation_key, request_digest)` from its receipt ledger before token validation, so resubmitting the identical retire operation replays the original commit; the operation bytes match `client.archive`'s, keeping the digest identical. The probe's token pins `known_as_of` to snapshot 0, which predates every commit, so a first-delivery envelope trips the token conflict before mutating anything and falls through to `unservedText`.
            const probe = await client.commit({
                ...archiveMutation,
                tokens: [{ object_id: target, known_as_of: 0 }],
                operations: [{ op: "retire_decision", object_id: target }],
            });
            if (isAvailable(probe) && probe.receipt.replayed) {
                return renderCommit(action, probe, []);
            }
            if (isRefusedBesideTransient(probe)) return renderCommit(action, probe, []);
            const refusal = isAvailable(probe) ? "available" : stateKey(probe.state);
            if (refusal === "invalid:admission_policy" || probe.state.kind === "unavailable") {
                // A route whose memory is off reads no row and refuses the probe ahead of the receipt ledger. A store that is busy or not open looks for no receipt either, and a probe that got no answer read none or lost it. So none of these answers tells of the target or of an earlier delivery.
                return `Error: The daemon did not answer whether ${target} is there or was archived by an earlier delivery of this call (${refusal}).`;
            }
            throw new MemoryInputError(await unserved([target], [target], connection));
        }
        refuseUnaskedProjectChange(client, args, [row]);
        return renderCommit(action, await client.archive(target, archiveMutation), [row]);
    }

    const writtenId = derivedId("mem", identity, 0);
    if (action === "revise") {
        const target = requireTarget(args);
        refuseNamedFiles([target]);
        // The successor id rides in the filter so redelivery recovery sees the row this identity already wrote in this project.
        const read = await readMemoryRowsChunked(
            client,
            [...new Set([target, derivedId("mem", identity, 0)])],
            signal,
        );
        if (!read.ok) return notRead(read.state, [target], itsMemory());
        // A truncated read cannot prove the target retired, so recovery only runs on a complete snapshot.
        const replayed = read.truncated
            ? null
            : redeliveredSuccessor(args, identity, read.rows, [target], generatedExpiry);
        if (replayed) {
            // Absence plus a matching successor only suggests a redelivery; the daemon's receipt ledger proves it. The probe resubmits the committed operation bytes rebuilt from the successor row: a digest match replays before token validation, while an identity reused with a different target hashes differently, answers `operation_key_reused`, and falls through to the ordinary visibility error.
            const spec = successorSpec(identity, replayed);
            const probe = await client.commit({
                ...mutation,
                tokens: [{ object_id: target, known_as_of: 0 }],
                operations: [
                    {
                        op: "supersede_decision",
                        replaced_object_id: target,
                        spec,
                    },
                ],
            });
            if (isAvailable(probe) && probe.receipt.replayed) {
                return renderCommit(action, probe, [], writtenMemory(client, spec));
            }
            if (tellsNothingOfTargets(probe)) return renderCommit(action, probe, []);
        }
        const predecessors = await requireVisible(read.rows, [target], writtenId, unserved);
        refuseCapturedRewrite(action, args, predecessors);
        refuseUnaskedProjectChange(client, args, predecessors);
        const merged = revisionArgs(args, predecessors);
        assertEidnaraMemoryWriteShape({ ...merged, action: "revise" });
        const category = merged.category?.trim();
        if (!category) {
            throw new MemoryInputError(`revise requires a category for ${target}`);
        }
        requireMatchingAntiArm(category, rowCategory(predecessors[0] as ReadRow), {
            toAnti: `revise cannot convert a positive memory into a ${ANTI_MEMORY_CATEGORY} memory; archive it and create the anti-memory instead`,
            toPositive: `revise cannot convert a ${ANTI_MEMORY_CATEGORY} memory into a positive memory; the negation would be lost. Archive it and create the memory instead`,
        });
        // A version of equal words would retire the id that the caller holds, and a stale or disputed mark would come off with it. The comparison is of what the call states with the text that the read serves, so a stated text that the kernel masks reads as another one and is written again. A rejected approach stated without an expiry takes a new one from this day, which is a change on a later day.
        if (replayMatchesSuccessor(args, predecessors[0] as ReadRow, false)) {
            const note = `${target} already reads as this call asks; nothing was written.`;
            return JSON.stringify({ action, outcome: "unchanged", objectId: target, note });
        }
        const lineage = successorLineage(predecessors);
        const spec: DecisionSpecInput = {
            ...decisionSpec(merged, category, identity, {
                sourceId: lineage.sourceId,
                sourceRevision: nextSourceRevision(predecessors),
            }),
            sensitivity: strictestSensitivity(predecessors),
        };
        if (predecessors.every(isOwnRow)) spec.principal_only = true;
        return renderCommit(
            action,
            await client.revise(target, spec, { ...mutation, sourceKind: lineage.sourceKind }),
            predecessors,
            writtenMemory(client, spec),
            input.captureOff,
            client.person() !== undefined,
        );
    }

    // The raw list's length is bounded before any per-element work so an oversized input (the schema-fallback path passes raw arguments through) is rejected without a scan, and blank entries count toward the cap because they were given. A duplicate id in the merge list is a caller-side bug; the duplicate check precedes arity validation so duplicate input cannot pass as a smaller merge after deduplication, and the error names the offending ids so the caller can fix its list.
    if (Array.isArray(args.objectIds) && args.objectIds.length > MERGE_MAX_TARGETS) {
        throw new MemoryInputError(
            `merge accepts at most ${MERGE_MAX_TARGETS} objectIds; ${args.objectIds.length} were given. Merge in smaller batches.`,
        );
    }
    const targets = uniqueIds(args.objectIds);
    refuseNamedFiles(targets);
    const supplied = (args.objectIds ?? []).map((id) => id.trim()).filter((id) => id.length > 0);
    const seen = new Set<string>();
    const duplicates = new Set<string>();
    for (const id of supplied) {
        if (seen.has(id)) {
            duplicates.add(id);
        } else {
            seen.add(id);
        }
    }
    if (duplicates.size > 0) {
        throw new MemoryInputError(
            `merge requires distinct objectIds; duplicated: ${[...duplicates].join(", ")}`,
        );
    }
    if (targets.length < 2) {
        throw new MemoryInputError("merge requires at least two objectIds");
    }
    // Revise may inherit its predecessor's payload, but a merge survivor that inherited only
    // `predecessors[0]` would retire every other target and silently discard their content.
    if (args.content == null && args.antiMemory == null) {
        throw new MemoryInputError(
            "merge requires content (with category) or antiMemory for the survivor; the targets' payloads are not combined automatically",
        );
    }
    // The successor id rides in the filter so redelivery recovery sees the row this identity already wrote in this project.
    const read = await readMemoryRowsChunked(
        client,
        [...new Set([...targets, derivedId("mem", identity, 0)])],
        signal,
    );
    if (!read.ok) return notRead(read.state, targets, itsMemory());
    const replayed = read.truncated
        ? null
        : redeliveredSuccessor(args, identity, read.rows, targets, generatedExpiry);
    if (replayed) {
        // The same digest proof as revise, with one supersede operation per target in list order: a reordered or substituted target list hashes differently and keeps the ordinary visibility error.
        const spec = successorSpec(identity, replayed);
        const probe = await client.commit({
            ...mutation,
            tokens: targets.map((id) => ({ object_id: id, known_as_of: 0 })),
            operations: targets.map((id) => ({
                op: "supersede_decision" as const,
                replaced_object_id: id,
                spec,
            })),
        });
        if (isAvailable(probe) && probe.receipt.replayed) {
            return renderCommit(action, probe, [], writtenMemory(client, spec));
        }
        if (tellsNothingOfTargets(probe)) return renderCommit(action, probe, []);
    }
    const predecessors = await requireVisible(read.rows, targets, writtenId, unserved);
    refuseCapturedRewrite(action, args, predecessors);
    const predecessorCategory = requireMergeableCategory(predecessors);
    // A survivor keeps at most its first target's evidence, so the others' would leave without a word of the caller's.
    const withEvidence = predecessors.filter((row) => row.decision?.payload.rationale).length;
    if (predecessorCategory === FINDING_CATEGORY && withEvidence > 1 && !args.evidence?.trim()) {
        throw new MemoryInputError(
            "merge of findings that each hold evidence requires 'evidence': state what shows the merged memory; the targets' evidence is not combined automatically",
        );
    }
    const merged = revisionArgs(args, predecessors);
    assertEidnaraMemoryWriteShape({ ...merged, action: "revise" });
    const category = merged.category?.trim();
    if (!category) throw new MemoryInputError("merge requires a category");
    requireMatchingAntiArm(category, predecessorCategory, {
        toAnti: "merge cannot fold positive memories into an anti-memory survivor",
        toPositive: `merge cannot fold ${ANTI_MEMORY_CATEGORY} memories into a positive survivor; the negation would be lost`,
    });
    const lineage = successorLineage(predecessors);
    // The store keeps a successor under its predecessor's scope. A route that names nobody is served no person's row.
    const person = client.person();
    if (person !== undefined && new Set(predecessors.map(isOwnRow)).size > 1) {
        throw new MemoryInputError(
            `merge targets are kept for different readers (for ${shownPersonName(person)} alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.`,
        );
    }
    // Behind the refusals of two lineages and of two readers, which the word does not lift.
    refuseUnaskedProjectChange(client, args, predecessors);
    const spec: DecisionSpecInput = {
        ...decisionSpec(merged, category, identity, {
            sourceId: lineage.sourceId,
            sourceRevision: nextSourceRevision(predecessors),
        }),
        sensitivity: strictestSensitivity(predecessors),
    };
    if (predecessors.every(isOwnRow)) spec.principal_only = true;
    return renderCommit(
        action,
        await client.merge(targets, spec, { ...mutation, sourceKind: lineage.sourceKind }),
        predecessors,
        writtenMemory(client, spec),
        input.captureOff,
        person !== undefined,
    );
}
