import { Deadline } from "../../shared/host-client";
import {
    cancelled,
    isAvailable,
    isMemoryDecisionRow,
    type KernelClient,
    type LaneStatus,
    type MemoryState,
    type ReadRow,
    ROUTE_LANES,
    type RouteCausality,
    type RouteLane,
    renderToolStateText,
    unavailable,
} from "../../shared/kernel-client";
import { antiMemoryExpired } from "../../shared/kernel-client/anti-memory";
import { keptFor } from "../../shared/named-person";
import { namedMemoryIds, parseObjectIdQuery } from "./bounds";
import {
    antiMemoryPayloadOfRow,
    CHAIN_IDS,
    contestMemoryId,
    type KernelMemoryMatchType,
    type KernelMemorySearchResult,
    memoryResultFromRow,
    prepareSnapshotWords,
    readObjectRowsChunked,
    resolveContests,
    type SnapshotWords,
    scanSnapshotForLexicalSearch,
    searchKernelMemoryRows,
    shareOfWords,
} from "./kernel-memory-search";

export const ROUTE_MAX_SELECTORS = 16;
export const ROUTE_SEARCH_DEADLINE_MS = 10_000;

export type RouteSearch =
    | { kind: "ranked"; results: KernelMemorySearchResult[]; notes: string[] }
    | { kind: "fallback"; reason: string }
    | { kind: "refused"; text: string };

export function routeQueryText(query: string): { ok: boolean; text: string } {
    const ids = parseObjectIdQuery(query);
    if (ids === null) return { ok: true, text: query };
    if (ids.length > ROUTE_MAX_SELECTORS) {
        return {
            ok: false,
            text: `Error: query names ${ids.length} memory ids; the search resolves at most ${ROUTE_MAX_SELECTORS} at once.`,
        };
    }
    return { ok: true, text: ids.map((id) => `id:${id}`).join(" ") };
}

interface RankedDecision {
    objectId: string;
    revision: number;
    lanes: Set<RouteLane>;
    labeled: boolean;
    conflicting: boolean;
    causality: RouteCausality;
}

function refusedState(state: MemoryState): RouteSearch {
    return { kind: "refused", text: `Error: ${renderToolStateText(state)}` };
}

function servesRevision(row: ReadRow, revision: number): boolean {
    return (
        isMemoryDecisionRow(row) &&
        row.object.source_revision === revision &&
        row.object.invalidated_commit_seq === null
    );
}

function degradedNote(lanes: Record<string, LaneStatus>): string {
    const affected = Object.entries(lanes)
        .filter(([, lane]) => lane.status !== "complete" && lane.status !== "undeclared")
        .map(([name, lane]) => {
            const bounds = lane.reason === null ? lane.also : [lane.reason, ...lane.also];
            return `${name} ${lane.status}${bounds.length > 0 ? ` (${bounds.join(", ")})` : ""}`;
        });
    return `Memory: the fused ranking is degraded: ${affected.join(", ")}.`;
}

/** What a question asks for: the memories that it names by their ids, and the words of its prose. */
interface Asked {
    ids: readonly string[];
    words: SnapshotWords;
}

/** The rows that the scan for the person's own memories keeps of each group: sixteen questions whether they still stand. */
const OWN_ROWS = 16 * CHAIN_IDS;
/** What the reads of those rows leave of the time for these questions. */
const CHECKS_DEADLINE_MS = 2_000;

interface Weighed {
    result: KernelMemorySearchResult;
    share: number;
}

/** Puts beside each of `results` the share of the question's words that the text of its row holds, or the whole where the question names its id. */
function weighed(
    results: readonly KernelMemorySearchResult[],
    rows: readonly ReadRow[],
    { ids, words }: Asked,
): Weighed[] {
    const byId = new Map(rows.map((row) => [row.object.object_id, row]));
    return results.map((result) => {
        const row = byId.get(result.objectId) as ReadRow;
        const isNamed = ids.includes(result.objectId);
        return { result, share: isNamed ? 1 : shareOfWords(row, words.terms) };
    });
}

/**
 * Searches what the index of the ranking leaves out: the memories that are kept for the person of the session's route alone.
 * They are found by the ids that the question names, and by its words as a search of the stored rows finds them, and those
 * whose text holds most of the words come first. Each is then read once more: it is returned as an explicit search is served
 * it at that time, and only where the daemon says that it is no stale one. What the time or the daemon left unread is
 * missing, and a note says so.
 */
async function searchOwnMemories(
    args: RouteSearchArgs,
    asked: Asked,
    deadline: Deadline,
): Promise<{ own: Weighed[]; rows: ReadRow[]; asOf: number | null; notes: string[] }> {
    const { client, limit, signal } = args;
    const { ids, words } = asked;
    const read = { client, surface: "explicit_search", gated: false, signal } as const;
    const isOwn = (row: ReadRow) => keptFor(row) === "person";
    const finding = deadline.stage(Math.max(0, deadline.remainingMs() - CHECKS_DEADLINE_MS));
    const found: Weighed[] = [];
    const find = (rows: ReadRow[], of: readonly string[] | null) => {
        const all = { rows, query: words, ids: of, limit: rows.length, nowMs: args.nowMs };
        found.push(...weighed(searchKernelMemoryRows(all) ?? [], rows, asked));
    };
    let isWhole = true;
    let dropped = false;
    if (ids.length > 0) {
        const named = await readObjectRowsChunked({ ...read, deadline: finding, objectIds: ids });
        isWhole = named.ok && named.unresolvedObjectIds.length === 0;
        if (named.ok) find(named.rows.filter(isOwn), ids);
    }
    if (words.terms.length > 0) {
        const scan = await scanSnapshotForLexicalSearch({
            ...read,
            deadline: finding,
            query: words,
            limit,
            keeps: (row) => isOwn(row) && !ids.includes(row.object.object_id),
            room: OWN_ROWS,
        });
        isWhole &&= scan.ok && !scan.truncated;
        if (scan.ok) {
            find(scan.rows, null);
            dropped = scan.dropped === true;
        }
    }
    found.sort((left, right) => right.share - left.share);

    const own: Weighed[] = [];
    const rows: ReadRow[] = [];
    let asOf: number | null = null;
    let isTold = true;
    let next = 0;
    const checking = deadline.stage(CHECKS_DEADLINE_MS);
    while (next < found.length && own.length < limit) {
        const candidates = found.slice(next, next + CHAIN_IDS);
        next += candidates.length;
        const objectIds = candidates.map(({ result }) => result.objectId);
        const deadlineMs = checking.remainingMs();
        const marks = await client.contestMarks({ objectIds, deadlineMs, signal });
        // A chain does not tell a memory that was rejected from one that stands, and a read does.
        const now = await readObjectRowsChunked({ ...read, deadline: checking, objectIds });
        if (!isAvailable(marks) || !now.ok || checking.isExpired()) {
            isTold = false;
            break;
        }
        const nowMs = args.nowMs ?? Date.now();
        asOf = now.knownAsOf;
        for (const { result, share } of candidates) {
            if (own.length >= limit) break;
            const { objectId, matchType } = result;
            if (marks.marked.includes(objectId) && !marks.disputed.includes(objectId)) continue;
            const row = now.rows.find(({ object }) => object.object_id === objectId);
            if (row === undefined || marks.unread.includes(objectId)) {
                isTold = false;
                continue;
            }
            const antiMemory = antiMemoryPayloadOfRow(row);
            if (antiMemory && antiMemoryExpired(antiMemory, nowMs)) continue;
            const matched = matchType as KernelMemoryMatchType;
            own.push({ result: memoryResultFromRow(row, share, matched, antiMemory), share });
            rows.push(row);
        }
    }
    const notes: string[] = [];
    // A row that found no room ranks behind as many of its group, so it can be missing only where those were all asked about.
    if (!isWhole || (dropped && next >= OWN_ROWS)) {
        notes.push(
            "Memory: not all memories were read, so one that is kept for you alone can be missing here.",
        );
    }
    if (!isTold) {
        notes.push(
            "Memory: some memories that are kept for you alone are left out here, since their state could not be read or changed meanwhile.",
        );
    }
    return { own, rows, asOf, notes };
}

/**
 * Lays the person's own memories, best first, among the ranked ones, whose order stands. The next one of hers goes ahead of
 * the next ranked one where it holds more of the question's words, and at as many they take turns, the ranked one first. Two
 * of hers never stand side by side while a ranked one waits.
 */
function laidAmong(
    ranked: readonly Weighed[],
    own: readonly Weighed[],
    limit: number,
): KernelMemorySearchResult[] {
    const laid: Weighed[] = [];
    let taken = 0;
    for (const [index, entry] of ranked.entries()) {
        const next = own[taken];
        if (next && (next.share > entry.share || (next.share === entry.share && index > 0))) {
            laid.push(next);
            taken += 1;
        }
        laid.push(entry);
    }
    return [...laid, ...own.slice(taken)]
        .slice(0, limit)
        .map(({ result }, index) => ({ ...result, score: 1 / (index + 1) }));
}

interface RouteSearchArgs {
    client: KernelClient;
    query: string;
    limit: number;
    signal?: AbortSignal;
    nowMs?: number;
    /** The budget a caller that runs several passes of one search gives them together; absent, the pass starts its own. */
    deadline?: Deadline;
}

export async function searchThroughRoute(args: RouteSearchArgs): Promise<RouteSearch> {
    const translated = routeQueryText(args.query);
    if (!translated.ok) return { kind: "refused", text: translated.text };
    const deadline = args.deadline ?? Deadline.start(ROUTE_SEARCH_DEADLINE_MS);
    const connection = args.client.connectionIdentity();
    const ranked = await args.client.query({
        query: translated.text,
        destination: "local",
        deadlineMs: deadline.remainingMs(),
        signal: args.signal,
    });
    if (!isAvailable(ranked)) return refusedState(ranked.state);
    if (ranked.kind === "terminal") {
        if (ranked.terminal === "disabled" || ranked.terminal === "lane_unavailable") {
            return { kind: "fallback", reason: ranked.reason ?? ranked.terminal };
        }
        return {
            kind: "refused",
            text: `Error: the memory search route answered ${ranked.terminal}; no results were returned.`,
        };
    }
    const decisions = new Map<string, RankedDecision>();
    for (const entry of ranked.entries) {
        const reference = entry.canonical;
        if (reference === null) continue;
        const known = decisions.get(reference.decision_object_id);
        if (known) {
            for (const lane of entry.lanes) known.lanes.add(lane);
            known.labeled ||= reference.visibility === "labeled";
            known.conflicting ||=
                known.revision !== reference.source_revision ||
                known.causality !== reference.causality;
            continue;
        }
        decisions.set(reference.decision_object_id, {
            objectId: reference.decision_object_id,
            revision: reference.source_revision,
            lanes: new Set(entry.lanes),
            labeled: reference.visibility === "labeled",
            conflicting: false,
            causality: reference.causality,
        });
    }
    const ranking = [...decisions.values()];
    const notes: string[] = [];
    if (ranked.entries.length > 0 && decisions.size === 0) {
        notes.push("Memory: the fused ranking matched no current memory decisions.");
    }
    if (ranked.degraded) notes.push(degradedNote(ranked.lanes));
    if (ranked.truncated) {
        notes.push("Memory: the fused ranking was truncated at the route's result bound.");
    }

    // The limit counts memory decisions the read's store state holds. A ranked decision of another domain, such as the statement record that approves a memory and repeats its text, takes no place. A ranked decision whose row the read does not return takes no place either: that store state no longer serves it, its domain is unknown, and the search reports it as changed after ranking. Each read names as many of the next ranked decisions as places remain, and every read after the first reads the store state the first one answered at, so a commit between two reads changes nothing the search renders.
    let results: KernelMemorySearchResult[] = [];
    const stale: string[] = [];
    const unresolvedObjectIds: string[] = [];
    // A whole number of places, so each pass names at least one decision.
    let places = Math.floor(args.limit);
    let snapshot: number | null = null;
    const hydrated: ReadRow[] = [];
    for (let next = 0; places > 0 && next < ranking.length; ) {
        const selected = ranking.slice(next, next + places);
        if (selected.length === 0) break;
        next += selected.length;
        const read = await readObjectRowsChunked({
            client: args.client,
            surface: "explicit_search",
            gated: false,
            objectIds: selected.map((decision) => decision.objectId),
            signal: args.signal,
            deadline,
            asOf: snapshot,
        });
        if (!read.ok) return refusedState(read.state);
        if (
            args.client.connectionIdentity() !== connection ||
            (snapshot !== null && read.knownAsOf !== snapshot)
        ) {
            return refusedState(unavailable("snapshot_diverged"));
        }
        snapshot = read.knownAsOf;
        const nowMs = args.nowMs ?? Date.now();
        hydrated.push(...read.rows);
        unresolvedObjectIds.push(...read.unresolvedObjectIds);
        const rows = new Map(read.rows.map((row) => [row.object.object_id, row]));
        const unresolved = new Set(read.unresolvedObjectIds);
        for (const decision of selected) {
            if (unresolved.has(decision.objectId)) {
                places -= 1;
                continue;
            }
            const row = rows.get(decision.objectId);
            if (row === undefined) {
                stale.push(decision.objectId);
                continue;
            }
            if (!isMemoryDecisionRow(row)) continue;
            places -= 1;
            if (decision.conflicting || !servesRevision(row, decision.revision)) {
                stale.push(decision.objectId);
                continue;
            }
            const antiMemory = antiMemoryPayloadOfRow(row);
            if (antiMemory && antiMemoryExpired(antiMemory, nowMs)) continue;
            const result = memoryResultFromRow(row, 1 / (results.length + 1), "fused", antiMemory);
            results.push({
                ...result,
                lanes: ROUTE_LANES.filter((lane) => decision.lanes.has(lane)),
                ...(decision.labeled ? { policyLabel: "labeled" } : {}),
                provenance: decision.causality,
            });
        }
    }
    let groups = [{ results, rows: hydrated, asOf: snapshot }];
    // What is kept for the person is read behind the ranked memories and in half of the time that is left: so these stand
    // without it as they do without her name, and the reads behind it have their time.
    if (args.client.person() !== undefined) {
        const { ids, prose } = namedMemoryIds(args.query);
        const asked = { ids, words: prepareSnapshotWords(prose) };
        const half = deadline.stage(deadline.remainingMs() / 2);
        const { own, notes: ownNotes, ...read } = await searchOwnMemories(args, asked, half);
        results = laidAmong(weighed(results, hydrated, asked), own, args.limit);
        notes.push(...ownNotes);
        const isOwn = ({ objectId }: KernelMemorySearchResult) =>
            own.some(({ result }) => result.objectId === objectId);
        groups = [
            { ...groups[0], results: results.filter((result) => !isOwn(result)) },
            { ...read, results: results.filter(isOwn) },
        ];
    }
    const contestNotes = new Set<string | undefined>();
    for (const group of groups) {
        const read = {
            client: args.client,
            ...(args.signal ? { signal: args.signal } : {}),
            deadline,
        };
        contestNotes.add(await resolveContests({ ...read, ...group }));
    }
    // A failed read of the person's own memories or of a contest leaves the search standing, so a caller that cancelled it is told here.
    if (args.signal?.aborted) return refusedState(cancelled());
    // These are reads of the search too: a daemon connection that changed since the ranking refuses the search, as it does for the hydration reads.
    if (args.client.connectionIdentity() !== connection) {
        return refusedState(unavailable("snapshot_diverged"));
    }
    for (const note of contestNotes) if (note) notes.push(note);
    if (stale.length > 0) {
        notes.push(
            `Memory: ${stale.length} ranked ${stale.length === 1 ? "memory" : "memories"} changed or became unreadable after ranking and ${stale.length === 1 ? "was" : "were"} not rendered.`,
        );
    }
    if (unresolvedObjectIds.length > 0) {
        notes.push(
            `Memory: unresolved ranked memory ids: ${unresolvedObjectIds.map(contestMemoryId).join(", ")}`,
        );
    }
    return { kind: "ranked", results, notes };
}
