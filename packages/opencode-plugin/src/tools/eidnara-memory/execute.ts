/**
 * The harness-neutral body of `eidnara_memory`: reads and writes project memory
 * through the kernel client and renders every outcome as tool text. The
 * OpenCode and Pi tool wrappers parse their own argument shapes and call
 * `executeEidnaraMemory`, so both harnesses produce byte-identical results.
 */

import { earlierVersionText, newestVersions } from "../../shared/earlier-version";
import {
    type CommitOperation,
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
    type ReadRow,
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
import { stableStringify } from "../../shared/stable-json";
import {
    MAX_RENDER_FIELD_BYTES,
    OBJECT_ID,
    TRUNCATION_MARKER,
    truncateUtf8Bytes,
} from "../eidnara-search/bounds";
import {
    CAPTURE_LABEL,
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

function memoryView(row: ReadRow): Record<string, unknown> {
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
        sensitivity: row.object.sensitivity,
        knownAsOf: row.token.known_as_of,
    };
}

function boundedText(text: string, fieldBytes: number): string {
    if (Buffer.byteLength(text, "utf8") <= fieldBytes) return text;
    return `${truncateUtf8Bytes(text, fieldBytes)}${TRUNCATION_MARKER}`;
}

function boundedMemoryView(row: ReadRow, fieldBytes: number): Record<string, unknown> {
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
    row: ReadRow,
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
    rows: readonly ReadRow[],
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
): { ids: string[]; elidedCount: number; usedBytes: number } {
    const echoed: string[] = [];
    let usedBytes = 0;
    for (const [index, id] of ids.entries()) {
        const bounded = boundedText(id, MAX_RENDER_FIELD_BYTES);
        const cost = Buffer.byteLength(JSON.stringify(bounded), "utf8") + 1;
        if (usedBytes + cost > remainingBytes) {
            return { ids: echoed, elidedCount: ids.length - index, usedBytes };
        }
        echoed.push(bounded);
        usedBytes += cost;
    }
    return { ids: echoed, elidedCount: 0, usedBytes };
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
 * no second object is minted. The daemon reports `replayed` where the call's
 * arguments are equal too (`statedDigest`). An object id is unique in the whole store, so two
 * projects whose sessions and calls have equal ids need two.
 * The root goes in as its digest, since a path may hold the field separator.
 *
 * A build that took its digest from the operations it derived holds another
 * digest under the same key. Where such a build delivered a call first and this
 * build delivers it again, the daemon answers `operation_key_reused` to the
 * create or to the look-up of the receipt and writes nothing, and the tool
 * answers a revise, a merge and an archive as for a call that is asked again
 * under a new call id (`unservedText`).
 *
 * A route that names a person keeps its receipts apart from the project's, so a call that was delivered on one and is
 * delivered again on the other finds no receipt: a create is refused for its id, which the registry holds, and the
 * other three answer by the state of their targets.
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

/** What a refusal adds where a row stands under the id that this tool call writes under and the daemon holds no receipt that answers this delivery. The id derives from the call, so the row proves a committed write. It does not prove that the write was this request: the receipt of that write is another reader's, of a route that names a person or of one that names none, or holds the digest of an earlier build or of other arguments. */
function unmatchedWriteText(objectId: string): string {
    return `A call with this tool-call id has already written ${objectId}. That write could not be matched with this request: it was sent with other arguments, under another name of the user's configuration, or by an earlier build. Read ${objectId} with eidnara_memory get before you write again.`;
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

/** What the answer to a create, a revise and a merge says of the memory it wrote: its id, where it is served, and on a route that names a person whom it is kept for. That goes by the `spec`, and never by the text. Called behind the commit, which can have opened the route. */
function writtenMemory(
    client: KernelClient,
    spec: Pick<DecisionSpecInput, "object_id" | "principal_only">,
): { objectId: string; served?: string; note: string } {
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
        rows: read.rows.filter(isMemoryDecisionRow),
        knownAsOf: read.known_as_of,
        truncated: read.truncated,
    };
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
        rows: read.rows.filter(isMemoryDecisionRow),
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

/**
 * The digest by which the daemon tells a call that is delivered again from another call under its tool-call id: over
 * the action and the arguments as the call states them, and nothing that a delivery derives or reads from the store.
 * So a call delivered again has the digest of its first delivery whatever has moved since: the day that a generated
 * expiry is taken from, the version that a revise inherits from, the row that an earlier delivery wrote. The gateway's
 * `write` takes its digest the same way, over the members of the contract alone.
 *
 * The word `forProject` is left out. To a revise, a merge and an archive it opens a change of the project's memory in
 * a session that names a person, and is no part of the change. On a create it says, on such a route alone, whom the
 * memory is kept for, and `isOwn` states that as the route decides it: so a create on a route that names nobody has
 * one digest whatever the word is.
 */
function statedDigest(action: EidnaraMemoryAction, args: EidnaraMemoryArgs, isOwn = false): string {
    const { forProject: _word, ...stated } = args;
    const call = { tool: "eidnara_memory", action, args: stated, ...(isOwn ? { own: true } : {}) };
    // A member that is `null` or `undefined` is left out: the tool reads a null as an omitted member.
    const text = JSON.stringify(call, (_key, value) => (value === null ? undefined : value));
    return sha256Hex(stableStringify(JSON.parse(text)));
}

/**
 * Asks the daemon whether an earlier delivery of this call took effect, and writes nothing. The daemon answers a
 * commit whose key and digest equal a stored receipt's from that receipt, ahead of every check of what the commit
 * names, so the answer is the first delivery's also where another call has since replaced or retired what it wrote.
 * Where the daemon holds no such receipt it judges the one operation, which names an id that no object has, under a
 * token of snapshot 0, and refuses it. The id is a digest of the call's identity as JSON, so a tool-call id that holds
 * the key's field separator names one as well.
 */
function earlierDelivery(
    client: KernelClient,
    mutation: MutationArgs,
    identity: RootedWriteIdentity,
): Promise<CommitResult> {
    const { projectRoot, sessionId, toolCallId } = identity;
    const digest = sha256Hex(JSON.stringify([projectRoot, sessionId, toolCallId]));
    const id = `ask_${digest.slice(0, 32)}`;
    return client.commit({
        ...mutation,
        tokens: [{ object_id: id, known_as_of: 0 }],
        operations: [{ op: "retire_decision", object_id: id }],
    });
}

/** Whether the daemon holds a receipt under this call's key with another digest: of other arguments, of an erased text, or of a build that took its digest from the operations it derived. */
function isKeySpent(result: CommitResult): boolean {
    return !isAvailable(result) && stateKey(result.state) === "invalid:operation_key_reused";
}

/**
 * The answer of the receipt that a build before `statedDigest` stored for this call, or `undefined`. Such a build
 * took its digest from the operations that it derived, so `operations` are the ones it sent, rebuilt, and the commit
 * goes without a digest of the caller's, as that build's did. It is sent only behind `isKeySpent`: the daemon then
 * either answers from the receipt, where the bytes are that build's, or refuses again, and writes nothing. It goes
 * out with the support of calls that such a build delivered.
 */
async function earlierBuildDelivery(
    client: KernelClient,
    { requestDigest: _stated, ...mutation }: MutationArgs,
    targets: readonly string[],
    operations: CommitOperation[],
): Promise<Extract<CommitResult, { state: { kind: "available" } }> | undefined> {
    const tokens = targets.map((id) => ({ object_id: id, known_as_of: 0 }));
    const probe = await client.commit({ ...mutation, tokens, operations });
    return isAvailable(probe) && probe.receipt.replayed ? probe : undefined;
}

/** The spec of the successor that an earlier build's revise or merge committed, rebuilt from the row that it wrote: the daemon stores every field of a spec as it came, and the digest fixes the order of the keys. */
function earlierBuildSpec(identity: RootedWriteIdentity, successor: ReadRow): DecisionSpecInput {
    const { object, decision } = successor;
    return {
        decision_id: derivedId("dec", identity, 0),
        object_id: object.object_id,
        domain_id: EIDNARA_MEMORY_DOMAIN_ID,
        decision_kind: decision?.decision_kind ?? object.object_kind,
        payload: {
            summary: decision?.payload.summary ?? "",
            rationale: decision?.payload.rationale ?? "",
        },
        source_id: object.source_id,
        source_revision: object.source_revision,
        sensitivity: object.sensitivity,
        ...(isOwnRow(successor) ? { principal_only: true } : {}),
    };
}

/** `mutation` under the source kind of `successor`: a revise and a merge commit under their record's kind, which the earlier build's digest covers. */
function ofKind(mutation: MutationArgs, successor: ReadRow): MutationArgs {
    return { ...mutation, sourceKind: successor.object.source_kind as SourceKind };
}

/** What the answer from the receipt of an earlier delivery says of the memory that the delivery wrote, where no read serves that memory any more. */
const EARLIER_NOTE =
    "An earlier delivery of this call wrote it, and this delivery wrote nothing. Another change has replaced it or taken it out since: read it with get, which names a newer version where one stands.";

/** What the answer from an earlier delivery's receipt says of the memory that the delivery wrote: what the first answer said where a row of `rows` still is that memory, and otherwise that it has been replaced or taken out since, which the receipt does not tell. */
function earlierWritten(client: KernelClient, rows: readonly ReadRow[], writtenId: string) {
    const row = rows.find(({ object }) => object.object_id === writtenId);
    if (!row) return { objectId: writtenId, note: EARLIER_NOTE };
    return writtenMemory(client, {
        object_id: writtenId,
        ...(isOwnRow(row) ? { principal_only: true } : {}),
    });
}

/** A caller-supplied anti-memory without an explicit expiry gets the default horizon: kernel writes have no lifecycle expiry, so the horizon rides in the rendered payload and the read sites filter on it. The expiry is day-aligned, as every stored one is; the commit's digest is of the call's own arguments (`statedDigest`), which hold no generated expiry. */
function withAntiMemoryExpiry(args: EidnaraMemoryArgs): EidnaraMemoryArgs {
    if (!args.antiMemory || args.antiMemory.expiresAt != null) return args;
    const expiresAt = Math.ceil((Date.now() + ANTI_MEMORY_DEFAULT_TTL_MS) / DAY_MS) * DAY_MS;
    return { ...args, antiMemory: { ...args.antiMemory, expiresAt } };
}

const DAY_MS = 24 * 60 * 60 * 1_000;

/** A stored row cannot reveal whether its expiry was generated or explicit, so `replayMatchesSuccessor` substitutes it only when it could have been generated: every generated expiry is UTC-day-aligned, and time moves forward, so an earlier call's generated expiry never exceeds the regenerated one of a call that asks again. An explicit expiry outside that envelope reads as another one. */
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

/** Whether a standing version reads as a revise or a merge asks, by the fields that the call states alone: an omitted category, content, or reason inherits from the predecessors, so it is consistent with whatever the version holds. A reason beside no evidence is not compared with a finding's rationale, which it did not replace. A generated anti-memory expiry is the one field that a call asked again on a later day states otherwise, so the comparison re-renders under the stored expiry when the stored value could have been generated. `unservedText` puts the question to the newest version behind a target that is not served, where the call is asked again under a new tool-call id and no receipt answers it, and a revise puts it to its own target with no expiry substituted. */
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
    // A generated expiry drifts across UTC day boundaries, so a call asked again on a later day renders a different expiry line; `unservedText` compares such a call under the stored expiry instead.
    const generatedExpiry =
        args.antiMemory !== undefined && input.args.antiMemory?.expiresAt == null;
    const operationId = operationIdOf(identity);
    const mutation: MutationArgs = {
        actor,
        operationId,
        cause: identity.toolCallId,
        requestDigest: statedDigest(action, input.args),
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
        const read = await readMemoryRows(client, signal, wanted);
        if (!read.ok) return renderEidnaraMemoryStateText(read.state, []);
        // Behind the read, which is sent again by itself where the connection changed under it.
        const connection = client.connectionIdentity();
        const returnedIds = new Set(read.rows.map((row) => row.object.object_id));
        const unread = wanted.filter((id) => !returnedIds.has(id));
        let newest = await readNewestVersions(client, unread, returnedIds, read.knownAsOf, signal);
        if (unread.length > 0 && signal?.aborted)
            return renderEidnaraMemoryStateText({ kind: "cancelled" }, []);
        if (client.connectionIdentity() !== connection)
            newest = { heads: [], rows: [], truncated: false };
        read.truncated ||= newest.truncated;
        for (const row of newest.rows) returnedIds.add(row.object.object_id);
        // An expired anti-memory reads as missing, the same served-row rule list, search, and status apply, so `get` cannot resurface a rejected strategy past its horizon. The rule is applied behind the last read, to the rows of both reads at one instant.
        const nowMs = Date.now();
        const found = [
            ...read.rows.filter((row) => wanted.includes(row.object.object_id)),
            ...newest.rows,
        ].filter((row) => isServedMemoryDecisionRow(row, nowMs));
        const foundIds = new Set(found.map((row) => row.object.object_id));
        const heads = newest.heads.filter(([, head]) => foundIds.has(head));
        const answered = new Set([...foundIds, ...heads.map(([id]) => id)]);
        const notes = heads.map(([id, head]) => earlierVersionText(id, head));
        const budgetBytes =
            EIDNARA_MEMORY_RESPONSE_BUDGET_BYTES -
            (notes.length > 0 ? serializedBytes({ notes }) : 0);
        // Each named id serializes complete when it fits; ids past the response byte budget are elided by name so the caller can re-request them in smaller batches.
        const packed = packMemoryViews(found, memoryView, budgetBytes);
        const elidedObjectIds = packed.elidedRows.map((row) => row.object.object_id);
        // Ids the read did not serve echo back as the caller wrote them. They are caller input the packer never measures and the daemon caps their count but not their length, so the echo shares the response budget with the packed views: each id is field-bounded, and ids past the remaining budget are counted instead of named.
        const notServed = wanted.filter((id) => !answered.has(id));
        // A truncated read cannot prove an absent id is missing — it can live beyond the daemon's row cap — so such ids report as unresolved. An id the daemon did return and the served-row filter hid is known missing even on a truncated read.
        const hidden = notServed.filter((id) => returnedIds.has(id));
        const absent = notServed.filter((id) => !returnedIds.has(id));
        let remainingBytes =
            budgetBytes - packed.views.reduce((total, view) => total + serializedBytes(view), 0);
        const missing = packEchoedIds(read.truncated ? hidden : notServed, remainingBytes);
        remainingBytes -= missing.usedBytes;
        const unresolved = read.truncated
            ? packEchoedIds(absent, remainingBytes)
            : { ids: [], elidedCount: 0, usedBytes: 0 };
        const elidedRequestedIdCount = missing.elidedCount + unresolved.elidedCount;
        return JSON.stringify({
            action,
            knownAsOf: read.knownAsOf,
            memories: packed.views,
            ...(notes.length > 0 ? { notes } : {}),
            ...(elidedObjectIds.length > 0
                ? {
                      elidedObjectIds,
                      elisionNote: `response byte budget reached; re-request ${elidedObjectIds.length} elided id${elidedObjectIds.length === 1 ? "" : "s"} in smaller batches`,
                  }
                : {}),
            missingObjectIds: missing.ids,
            ...(read.truncated ? { truncated: true, unresolvedObjectIds: unresolved.ids } : {}),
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
        // The session's route decides, also where the schema of this install shows no `forProject`.
        const isOwn = client.person() !== undefined && args.forProject !== true;
        const spec = decisionSpec(args, category, identity, {
            sourceId: EIDNARA_MEMORY_SOURCE_ID,
            sourceRevision: 1,
        });
        if (isOwn) spec.principal_only = true;
        const createMutation = {
            ...mutation,
            requestDigest: statedDigest(action, input.args, isOwn),
            ...(sourceKind === undefined ? {} : { sourceKind }),
        };
        const result = await client.create(spec, createMutation);
        const written = writtenMemory(client, spec);
        let answer = renderCommit(action, result, [], written);
        // The key is spent under another digest: other arguments, an earlier build's delivery, or a revise or a merge under this tool-call id. Where a row stands under the id that this call writes under, the refusal names it.
        if (isKeySpent(result)) {
            // A create derives nothing from the store, so an earlier build's create of these arguments sent this delivery's own operations: its receipt answers them also where another call has changed the memory since. A create of other arguments has other operations, and is refused again.
            const own: CommitOperation[] = [{ op: "insert_decision", spec }];
            const earlier = await earlierBuildDelivery(client, createMutation, [], own);
            if (earlier) return renderCommit(action, earlier, [], written);
            const read = await readMemoryRows(client, signal, [spec.object_id]);
            const row = read.ok
                ? read.rows.find(({ object }) => object.object_id === spec.object_id)
                : undefined;
            // Only an expiry that the earlier build generated on another day makes its operations other ones. The row that it wrote keeps that expiry: at revision 1, for the reader that this call names, with the words that this call states.
            if (
                generatedExpiry &&
                row?.decision &&
                row.object.source_revision === 1 &&
                isOwnRow(row) === isOwn &&
                row.decision.payload.rationale === rationaleOf(args) &&
                replayMatchesSuccessor(args, row, generatedExpiry)
            ) {
                const { summary, rationale } = row.decision.payload;
                const stored = { ...spec, payload: { summary, rationale } };
                const operations: CommitOperation[] = [{ op: "insert_decision", spec: stored }];
                const earlierDay = await earlierBuildDelivery(
                    client,
                    createMutation,
                    [],
                    operations,
                );
                if (earlierDay) return renderCommit(action, earlierDay, [], written);
            }
            if (row) answer = `${answer} ${unmatchedWriteText(spec.object_id)}`;
        }
        // A create sent again as a new call stores a second memory, so the answer names the one that an earlier delivery would have stored.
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
    // Whether the row that an earlier build's revise or merge wrote under this call's id holds what this call states: a call of other words under the id is another one, and is left to the refusal.
    const readsAsStated = (successor: ReadRow) =>
        replayMatchesSuccessor(args, successor, generatedExpiry);

    if (action === "archive") {
        const target = requireTarget(args);
        refuseNamedFiles([target]);
        const read = await readMemoryRows(client, signal, [target]);
        // No read serves an archived memory, so the words name what a `get` shows of it and ask for no read.
        const archived = `\`${target}\` is archived, and a \`get\` lists it as missing: check that`;
        if (!read.ok) return notRead(read.state, [target], archived);
        // Ahead of the receipt probe below, which can go to another daemon than the read did.
        const connection = client.connectionIdentity();
        const archiveMutation = { ...mutation, cause: archiveCause(identity, args.reason) };
        const row = read.rows.find((served) => served.object.object_id === target);
        if (!row) {
            // A committed archive retired its target, so a redelivery's targeted read serves nothing: the receipt tells whether an earlier delivery of this call was what retired it.
            const probe = await earlierDelivery(client, archiveMutation, identity);
            if (isAvailable(probe) && probe.receipt.replayed) {
                return renderCommit(action, probe, []);
            }
            if (isKeySpent(probe)) {
                const operations: CommitOperation[] = [
                    { op: "retire_decision", object_id: target },
                ];
                const earlier = await earlierBuildDelivery(
                    client,
                    archiveMutation,
                    [target],
                    operations,
                );
                if (earlier) return renderCommit(action, earlier, []);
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
        // The id that this call writes under rides in the filter, so a refusal can name the row that this identity already wrote in this project.
        const read = await readMemoryRowsChunked(
            client,
            [...new Set([target, derivedId("mem", identity, 0)])],
            signal,
        );
        if (!read.ok) return notRead(read.state, [target], itsMemory());
        // A committed revise retired its target, so where the read does not serve it, the receipt tells whether an earlier delivery of this call was what replaced it.
        if (!read.rows.some((row) => row.object.object_id === target)) {
            const probe = await earlierDelivery(client, mutation, identity);
            if (isAvailable(probe) && probe.receipt.replayed) {
                const written = earlierWritten(client, read.rows, writtenId);
                return renderCommit(action, probe, [], written);
            }
            const successor = read.rows.find((row) => row.object.object_id === writtenId);
            if (isKeySpent(probe) && successor && readsAsStated(successor)) {
                const spec = earlierBuildSpec(identity, successor);
                const operations: CommitOperation[] = [
                    { op: "supersede_decision", replaced_object_id: target, spec },
                ];
                const earlier = await earlierBuildDelivery(
                    client,
                    ofKind(mutation, successor),
                    [target],
                    operations,
                );
                if (earlier) return renderCommit(action, earlier, [], writtenMemory(client, spec));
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
    // The id that this call writes under rides in the filter, so a refusal can name the row that this identity already wrote in this project.
    const read = await readMemoryRowsChunked(
        client,
        [...new Set([...targets, derivedId("mem", identity, 0)])],
        signal,
    );
    if (!read.ok) return notRead(read.state, targets, itsMemory());
    // A committed merge retired every target, so where the read does not serve one, the receipt tells whether an earlier delivery of this call was what replaced them.
    const servedIds = new Set(read.rows.map((row) => row.object.object_id));
    if (targets.some((id) => !servedIds.has(id))) {
        const probe = await earlierDelivery(client, mutation, identity);
        if (isAvailable(probe) && probe.receipt.replayed) {
            return renderCommit(action, probe, [], earlierWritten(client, read.rows, writtenId));
        }
        const successor = read.rows.find((row) => row.object.object_id === writtenId);
        if (isKeySpent(probe) && successor && readsAsStated(successor)) {
            const spec = earlierBuildSpec(identity, successor);
            const operations: CommitOperation[] = targets.map((id) => ({
                op: "supersede_decision",
                replaced_object_id: id,
                spec,
            }));
            const earlier = await earlierBuildDelivery(
                client,
                ofKind(mutation, successor),
                targets,
                operations,
            );
            if (earlier) return renderCommit(action, earlier, [], writtenMemory(client, spec));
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
