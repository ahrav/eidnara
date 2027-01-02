/**
 * The harness-neutral body of `eidnara_search`. The OpenCode and Pi tool wrappers
 * parse their own argument shapes and call `executeEidnaraSearch`, so both
 * harnesses rank, pack, and word the states of daemon-served memories the
 * same way.
 */

import { resolveProjectRootDirectory } from "../../features/context/project-identity";
import { earlierVersionText, newestVersions } from "../../shared/earlier-version";
import { getErrorMessage } from "../../shared/error-message";
import { Deadline } from "../../shared/host-client";
import {
    type KernelClient,
    leavesCanonicalRows,
    type MemoryState,
    type ReadRow,
    readStaleMarks,
    renderToolStateText,
} from "../../shared/kernel-client";
import { searchProjectLead } from "../../shared/memory-project";
import { estimateTokens } from "../../shared/token-estimator";
import {
    boundDynamicField,
    continueLines,
    describeQueryBoundsViolation,
    type ExplicitQueryPreparation,
    MAX_RENDERED_RESULT_TOKENS,
    normalizeSearchResultLimit,
} from "./bounds";
import { SEARCH_SOURCES, TOOL_OUTPUT_SOURCE } from "./constants";
import {
    type KernelMemorySearchResult,
    prepareSnapshotWords,
    readObjectRowsChunked,
    resolveContests,
    type SnapshotWords,
    scanSnapshotForLexicalSearch,
    searchKernelMemoryRows,
} from "./kernel-memory-search";
import { normalizeEidnaraSearchArgs, prepareQueryFromNormalizedArgs } from "./query-input";
import { type ExplicitDeliveryReason, type PackedSearchResults, packSearchResults } from "./render";
import { ROUTE_SEARCH_DEADLINE_MS, searchThroughRoute } from "./route-search";
import {
    type AnswerPart,
    findSummaries,
    MAX_SUMMARIES,
    NO_PART,
    renderPart,
    SUMMARIES,
} from "./session-summaries";
import { findToolOutput, SWITCH_NOT_ON, TOOL_OUTPUT } from "./tool-output";
import type { EidnaraSearchArgs, EidnaraSearchSource, EidnaraSearchToolDeps } from "./types";

/** Refusing keeps `MAX_QUERY_TOKENS` and `MAX_RENDERED_RESULT_TOKENS` enforced when the counter cannot run. */
function tokenCountingUnavailable(error: unknown): EidnaraSearchExecution {
    return {
        status: "invalid",
        text: `Error: eidnara_search cannot bound its query or output because native token counting is unavailable; no results were returned. ${getErrorMessage(error)}`,
    };
}

/**
 * `undefined` means `sources` was omitted; preserve [] so the search reads no sources.
 * */
function normalizeSources(
    sources: string[] | undefined,
    valid: readonly string[],
): EidnaraSearchSource[] | undefined {
    if (sources === undefined) return undefined;
    const result: EidnaraSearchSource[] = [];
    const seen = new Set<EidnaraSearchSource>();
    for (const source of sources) {
        if (valid.includes(source)) {
            const typed = source as EidnaraSearchSource;
            if (!seen.has(typed)) {
                seen.add(typed);
                result.push(typed);
            }
        }
    }
    return result;
}

/** The blank line between two parts of an answer, at most, where no blank stands ahead of it. */
const SEPARATOR_TOKENS = 2;

/** Unknown source names echoed back in the validation error; the rest are counted. */
const MAX_ECHOED_UNKNOWN_SOURCES = 3;

/** The wrappers fall back to raw arguments when schema parsing fails, so `sources` is validated as an array of supported names before any iteration: a non-array would throw an unhandled TypeError, and a misspelled name silently dropped would search nothing and report a misleading "no results". The raw array is caller-controlled, so the error names at most `MAX_ECHOED_UNKNOWN_SOURCES` field-bounded values and counts the rest rather than repeating arbitrarily long input. Answers the error text or `null` when valid. */
function invalidSourcesError(sources: unknown, valid: readonly string[]): string | null {
    if (sources === undefined) return null;
    if (!Array.isArray(sources)) {
        return "Error: 'sources' must be an array of source names.";
    }
    const unknown = sources.filter(
        (source) => typeof source !== "string" || !valid.includes(source),
    );
    if (unknown.length > 0) {
        const echoed = unknown
            .slice(0, MAX_ECHOED_UNKNOWN_SOURCES)
            .map((source) =>
                typeof source === "string"
                    ? JSON.stringify(boundDynamicField(source))
                    : boundDynamicField(JSON.stringify(source) ?? String(source)),
            )
            .map((source) => continueLines(source, " "));
        const elided = unknown.length - echoed.length;
        const more = elided > 0 ? `, and ${elided} more` : "";
        return `Error: unknown source${unknown.length === 1 ? "" : "s"}: ${echoed.join(", ")}${more}. Supported sources: ${valid.join(", ")}.`;
    }
    return null;
}

export interface EidnaraSearchCallContext {
    sessionID: string;
    directory: string;
    /** Set by Pi, whose block, capture and list go by the root of the checkout as the search does, so no second root is named. */
    hasOneRoot?: boolean;
    /** The host tool call's abort signal, forwarded into the kernel read. */
    abort?: AbortSignal;
}

/**
 * `complete` includes rendered text, the pre-pack ranking, and results whose blocks survived packing.
 * Search failures throw instead of returning an empty ranking.
 */
export type EidnaraSearchExecution =
    | { status: "invalid"; text: string }
    | {
          status: "complete";
          text: string;
          prePack: KernelMemorySearchResult[];
          delivered: KernelMemorySearchResult[];
          tokenCount: number;
          omittedCount: number;
          reason: ExplicitDeliveryReason;
      };

/** Stands behind a search that found nothing, the same for each query, so it tells nothing of what a withheld result said. */
const RESULTS_WITHHELD =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";

/** What an answer without a memory in it says of the memories. */
const NO_MEMORIES = {
    status: "complete",
    prePack: [],
    delivered: [],
    omittedCount: 0,
    reason: "empty-results",
} as const satisfies Partial<EidnaraSearchExecution>;

/** What each of `parts` takes at the least, with the blank line ahead of it. It is kept free, so no loss goes unsaid. */
function leastTokens(parts: readonly AnswerPart[]): number {
    const tokens = parts.map((part) => estimateTokens(renderPart(part, 0, 0).text));
    return tokens.reduce((sum, least) => sum + SEPARATOR_TOKENS + least, 0);
}

const hasHit = (parts: readonly AnswerPart[]) => parts.some(({ hits }) => hits.length > 0);

/** One memory read for the search: the rows it returned, or the state that refused it. */
type MemoryRead =
    | {
          rows: ReadRow[];
          truncated: boolean;
          unresolvedObjectIds: string[];
          /** The store state the rows were read at. */
          knownAsOf: number | null;
          state: null;
      }
    | { state: MemoryState };

export async function executeEidnaraSearch(
    deps: EidnaraSearchToolDeps,
    rawArgs: EidnaraSearchArgs,
    toolContext: EidnaraSearchCallContext,
): Promise<EidnaraSearchExecution> {
    const args = normalizeEidnaraSearchArgs(rawArgs);
    // Non-string model-supplied `query` values are treated as missing rather than throwing.
    let preflight: ExplicitQueryPreparation;
    try {
        preflight = prepareQueryFromNormalizedArgs(args);
    } catch (error) {
        return tokenCountingUnavailable(error);
    }
    if (!preflight.ok) {
        return { status: "invalid", text: `Error: ${describeQueryBoundsViolation(preflight)}` };
    }
    const query = preflight.query;
    if (!query) {
        return { status: "invalid", text: "Error: 'query' is required." };
    }

    const directory = deps.resolveSessionDirectory
        ? await deps.resolveSessionDirectory(toolContext.sessionID, toolContext.directory, true)
        : toolContext.directory;
    const projectPath = deps.resolveProjectPath(directory);
    if (!projectPath) {
        return { status: "invalid", text: "Error: Could not resolve project identity for search." };
    }
    const projectRoot = resolveProjectRootDirectory(directory);
    const toolOutput = deps.toolOutput?.(projectRoot);
    const isOffered = toolOutput === "on" || toolOutput === "withheld";
    const valid = isOffered ? [...SEARCH_SOURCES, TOOL_OUTPUT_SOURCE] : SEARCH_SOURCES;
    const { sources: named } = rawArgs as { sources?: unknown };
    const sourcesError = invalidSourcesError(named, valid);
    if (sourcesError) {
        return { status: "invalid", text: sourcesError };
    }
    // A non-refused response can exceed `MAX_RENDERED_RESULT_TOKENS` when `lead` adds tokens.
    const lead = toolContext.hasOneRoot ? "" : searchProjectLead(directory, projectRoot);

    const requestedSources = normalizeSources(args.sources, valid);
    const asks = (source: EidnaraSearchSource) =>
        requestedSources === undefined || requestedSources.includes(source);
    const limit = normalizeSearchResultLimit(args.limit);
    // A caller that names no limit gets the memories of the default one, and behind them as many of each other source.
    const namesLimit = Number.isFinite(args.limit);
    const places = namesLimit ? limit : MAX_SUMMARIES;
    const looksThroughOutput = toolOutput === "on" && asks(TOOL_OUTPUT_SOURCE);
    const clientOf = () => deps.kernelClient({ sessionId: toolContext.sessionID, projectRoot });
    const asked = {
        sessionId: toolContext.sessionID,
        query,
        ...(toolContext.abort ? { signal: toolContext.abort } : {}),
    };
    // The id of a memory is in no summary, and no tool's output is asked for by one. All summaries that an answer can hold
    // are asked for, so that a short one can stand in for a long one that finds no room.
    const byWords = preflight.ids === null;
    /** What stands behind the memories, in this order, each part that has something to say. */
    const behind: Promise<AnswerPart[]> = Promise.all([
        deps.summaries && asks("session") && byWords
            ? findSummaries(deps.summaries, { ...asked, projectRoot, limit: MAX_SUMMARIES })
            : NO_PART,
        looksThroughOutput && byWords ? findToolOutput(clientOf(), asked) : NO_PART,
    ]).then((parts) => parts.filter((part) => renderPart(part, 0, 0).text !== ""));
    /** `ahead` with `parts` behind it, in the tokens that it leaves and at most `left` hits where the caller names a limit. */
    const withBehind = (ahead: string, tokens: number, parts: AnswerPart[], left: number) => {
        const texts = ahead === "" ? [] : [ahead];
        let room = MAX_RENDERED_RESULT_TOKENS - tokens;
        for (const [at, part] of parts.entries()) {
            const kept = SEPARATOR_TOKENS + leastTokens(parts.slice(at + 1));
            const { text, shown } = renderPart(part, room - kept, left);
            texts.push(text);
            room -= SEPARATOR_TOKENS + estimateTokens(text);
            if (namesLimit) left -= shown;
        }
        return texts.join("\n\n");
    };
    const completeFrom = async (
        results: KernelMemorySearchResult[],
        memoryNote?: string,
    ): Promise<EidnaraSearchExecution> => {
        const parts = await behind;
        const hasGet = deps.hasGet?.();
        let packed: PackedSearchResults;
        try {
            const budget = MAX_RENDERED_RESULT_TOKENS - leastTokens(parts);
            packed = packSearchResults(query, results, projectRoot, memoryNote, budget, hasGet);
            const text = lead + packed.text;
            if (lead !== "") packed = { ...packed, text, tokenCount: estimateTokens(text) };
        } catch (error) {
            return tokenCountingUnavailable(error);
        }
        return {
            status: "complete",
            text: packed.text,
            prePack: results,
            delivered: packed.delivered,
            tokenCount: packed.tokenCount,
            omittedCount: packed.omittedCount,
            reason: packed.reason,
        };
    };
    /**
     * `execution` with what the other sources have behind it. Where they have nothing, it stays as it is. A memory that is
     * off or gave no answer says so ahead of the hits, and the search is no failure then. Without a hit it is, and says what
     * each source has to say.
     */
    const withParts = async (
        execution: EidnaraSearchExecution,
    ): Promise<EidnaraSearchExecution> => {
        const parts = await behind;
        const isRefused = execution.status !== "complete";
        if (parts.length === 0 || (isRefused && toolContext.abort?.aborted)) return execution;
        try {
            // Blanks at its end would grow into more tokens with the blank line.
            const ahead = execution.text.trimEnd();
            const budgeted = estimateTokens(isRefused ? ahead : ahead.slice(lead.length));
            const memories = isRefused || !namesLimit ? 0 : execution.delivered.length;
            const text = withBehind(ahead, budgeted, parts, places - memories);
            const tokenCount = estimateTokens(text);
            if (!isRefused) return { ...execution, text, tokenCount };
            return hasHit(parts) ? { ...NO_MEMORIES, text, tokenCount } : { ...execution, text };
        } catch (error) {
            return tokenCountingUnavailable(error);
        }
    };
    const isOff = toolOutput === "off" && byWords && requestedSources === undefined;
    const behindNothing = [
        ...(deps.withholdsResults?.(projectRoot) ? [`\n${RESULTS_WITHHELD}`] : []),
        ...(isOff ? [`\n${SWITCH_NOT_ON}`] : []),
    ].join("");
    if (!asks("memory")) {
        const parts = await behind;
        const searchable = [
            ...(asks("session") ? [SUMMARIES] : []),
            ...(looksThroughOutput ? [TOOL_OUTPUT] : []),
        ];
        const failures = parts.flatMap(({ failure, advice }) =>
            failure ? [advice ?? failure] : [],
        );
        if (failures.length > 0 && failures.length === searchable.length)
            return { status: "invalid", text: `Error: ${failures.join(" ")}` };
        const searched = searchable.filter(
            (place) => !parts.some((one) => one.unsearched === place),
        );
        const inThem = searched.length > 0 ? ` in ${searched.join(" and ")}` : "";
        try {
            const ahead =
                searchable.length === 0
                    ? `No results found: ${asks(TOOL_OUTPUT_SOURCE) ? "this agent is given nothing of what tools printed" : "no source was named"}, so nothing was searched.`
                    : hasHit(parts)
                      ? ""
                      : `No results found for "${continueLines(boundDynamicField(query), " ")}"${inThem}.${behindNothing}`;
            const text = withBehind(ahead, estimateTokens(ahead), parts, places);
            return { ...NO_MEMORIES, text, tokenCount: estimateTokens(text) };
        } catch (error) {
            return tokenCountingUnavailable(error);
        }
    }

    const client = clientOf();
    const pass: SearchPass = {
        client,
        query,
        ids: preflight.ids,
        snapshotQuery: preflight.ids === null ? prepareSnapshotWords(query) : query,
        snapshotOnly: preflight.snapshotOnly,
        limit,
        toolContext,
        completeFrom,
        routeDeadline: Deadline.start(ROUTE_SEARCH_DEADLINE_MS),
    };
    // A search only reads. A daemon connection that another request's failure replaced during a pass leaves that pass with requests answered by two connections, or by none, and the pass is refused. The search then runs once more, on the live connection.
    const connection = client.connectionIdentity();
    let answer = await searchPass(pass);
    if (answer.status === "invalid" && client.connectionIdentity() !== connection) {
        answer = await searchPass(pass);
    }
    const full = await withParts(await withNewestVersions(pass, answer));
    // A hit that has no room in the answer is a hit too. A source that was not searched has none: its line stands ahead of
    // the sentence.
    const isFound = full.status !== "complete" || full.prePack.length > 0 || hasHit(await behind);
    if (!behindNothing || isFound) return full;
    const text = full.text + behindNothing;
    try {
        return { ...full, text, tokenCount: estimateTokens(text) };
    } catch (error) {
        return tokenCountingUnavailable(error);
    }
}

/** What one pass of a search reads with. Every pass of a search ranks inside `routeDeadline`; a pass that falls back to the snapshot scan starts that scan's own budget, as a search of one pass does. */
interface SearchPass {
    client: KernelClient;
    query: string;
    ids: readonly string[] | null;
    snapshotQuery: string | SnapshotWords;
    snapshotOnly: boolean;
    limit: number;
    toolContext: EidnaraSearchCallContext;
    completeFrom: (
        results: KernelMemorySearchResult[],
        memoryNote?: string,
    ) => Promise<EidnaraSearchExecution>;
    routeDeadline: Deadline;
}

/** Short queries and ids try the fused route first; longer prose goes directly to the bounded snapshot scan. */
async function searchPass(pass: SearchPass): Promise<EidnaraSearchExecution> {
    const { client, query, ids, snapshotQuery, limit, toolContext, completeFrom } = pass;
    // The route's answer, the rows, and the contest read after them are one pass: the daemon connection they are read under is the same one.
    const connection = client.connectionIdentity();
    const diverged: EidnaraSearchExecution = {
        status: "invalid",
        text: `Error: ${renderToolStateText({ kind: "unavailable", reason: "snapshot_diverged" })}`,
    };
    const routed = pass.snapshotOnly
        ? undefined
        : await searchThroughRoute({
              client,
              query,
              limit,
              deadline: pass.routeDeadline,
              ...(toolContext.abort ? { signal: toolContext.abort } : {}),
          });
    if (routed?.kind === "refused") return { status: "invalid", text: routed.text };
    if (routed?.kind === "ranked") {
        return completeFrom(
            routed.results,
            routed.notes.length > 0 ? routed.notes.join("\n") : undefined,
        );
    }

    // The scan cannot cross a connection turnover, including one during an earlier route call.
    if (client.connectionIdentity() !== connection) return diverged;
    // The snapshot read is gated on freshness. A consumer that serves search can report `stale`, but
    // the canonical tip already has that commit, so the scan may read it ungated and note the lag.
    // An id query filters the read so even objects beyond the daemon's row cap can resolve.
    // A deployment with none of those consumers registered (no admitted search projection)
    // answers `no_required_consumer`: it has no derived state that can lag behind the canonical
    // rows this read returns, so the same read is repeated ungated and the result says that
    // freshness was not judged, instead of the search failing for the deployment's lifetime.
    const readMemory = async (gated: boolean): Promise<MemoryRead> => {
        const signal = toolContext.abort ? { signal: toolContext.abort } : {};
        if (ids !== null) {
            const read = await readObjectRowsChunked({
                client,
                surface: "explicit_search",
                gated,
                objectIds: ids,
                ...signal,
            });
            return read.ok
                ? {
                      rows: read.rows,
                      truncated: false,
                      unresolvedObjectIds: read.unresolvedObjectIds,
                      knownAsOf: read.knownAsOf,
                      state: null,
                  }
                : { state: read.state };
        }
        const read = await scanSnapshotForLexicalSearch({
            client,
            surface: "explicit_search",
            gated,
            query: snapshotQuery,
            limit,
            ...signal,
        });
        return read.ok
            ? {
                  rows: read.rows,
                  truncated: read.truncated,
                  unresolvedObjectIds: [],
                  knownAsOf: read.knownAsOf,
                  state: null,
              }
            : { state: read.state };
    };
    let memory = await readMemory(true);
    // A lagging consumer and an empty consumer set both leave the canonical rows complete.
    const freshnessNote = memory.state ? canonicalTipNote(memory.state) : undefined;
    if (freshnessNote) {
        memory = await readMemory(false);
    }
    if (memory.state) {
        return { status: "invalid", text: `Error: ${renderToolStateText(memory.state)}` };
    }
    const { rows: memoryRows, truncated: memoryTruncated, unresolvedObjectIds } = memory;
    const notes: string[] = [];
    if (routed?.kind === "fallback") {
        notes.push(
            routed.reason === "disabled"
                ? "Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off."
                : routed.reason === "no_manifest"
                  ? "Memory: ranked search is not set up on this installation, or the daemon has just started; this answer reads the stored rows."
                  : `Memory: the fused search route is unavailable (${routed.reason}); results come from the legacy snapshot scan.`,
        );
    }
    if (typeof snapshotQuery !== "string" && snapshotQuery.total > snapshotQuery.terms.length) {
        notes.push(
            `Memory: searched ${snapshotQuery.terms.length} of ${snapshotQuery.total} words; ask again with fewer words for the rest.`,
        );
    }
    if (freshnessNote) notes.push(freshnessNote);
    if (unresolvedObjectIds.length > 0) {
        notes.push(
            `Memory: unresolved object id${unresolvedObjectIds.length === 1 ? "" : "s"} (the daemon read stayed truncated): ${unresolvedObjectIds.join(", ")}`,
        );
    }
    // The truncation note marks results as partial because unread memories may contain lexical matches.
    if (memoryTruncated) {
        notes.push("Memory: the memory read was truncated; older memories were not searched.");
    }
    // The scan keeps no more labeled rows than the ids that one request takes. A row that was unlabeled when it was read is not asked about, so a mark that lands on it meanwhile counts from the next search on.
    const scanned = ids === null ? memoryRows : [];
    const stale = await readStaleMarks(client, scanned, toolContext.abort);
    if (stale === undefined) {
        notes.push(
            "Memory: the daemon did not say which memories are marked stale, so one that is can stand ahead of the others.",
        );
    }
    const hits =
        searchKernelMemoryRows({ rows: memoryRows, query: snapshotQuery, ids, limit, stale }) ?? [];
    const contestNote = await resolveContests({
        client,
        results: hits,
        rows: memoryRows,
        asOf: memory.knownAsOf,
        ...(toolContext.abort ? { signal: toolContext.abort } : {}),
    });
    if (client.connectionIdentity() !== connection) return diverged;
    if (contestNote) notes.push(contestNote);
    return completeFrom(hits, notes.length > 0 ? notes.join("\n") : undefined);
}

/** The note for a gated read's state that leaves the canonical rows complete, so the scan may read them ungated: a consumer a search serves from lags, or none of them is registered. `undefined` for every other state, which the search reports as an error. */
function canonicalTipNote(state: MemoryState): string | undefined {
    if (!leavesCanonicalRows(state)) return undefined;
    if (state.kind === "stale") {
        return "Memory: a search consumer is behind recent changes. These results are read from the canonical tip and include them.";
    }
    return `Memory: ${renderToolStateText(state)} Results are read from the canonical tip.`;
}

/**
 * For a query of ids that names earlier versions, further passes read the newest versions in their place. A pass's `note`
 * can reveal an omitted newest version, so the pass includes `note` only when it serves every requested replacement.
 */
async function withNewestVersions(
    pass: SearchPass,
    answer: EidnaraSearchExecution,
): Promise<EidnaraSearchExecution> {
    const { client, ids, limit } = pass;
    if (ids === null || answer.status !== "complete") return answer;
    const found = idsOf(answer.prePack);
    const unfound = ids.filter((id) => !found.has(id));
    const deadlineMs = pass.routeDeadline.remainingMs();
    const signal = pass.toolContext.abort;
    const connection = client.connectionIdentity();
    let asked = [...(await newestVersions(client, unfound, { signal, deadlineMs }))];
    let best = answer;
    while (asked.length > 0 && client.connectionIdentity() === connection) {
        const heads = new Map(asked);
        const newestIds = [...new Set(ids.map((id) => heads.get(id) ?? id))];
        const query = newestIds.map((id) => `id:${JSON.stringify(id)}`).join(" ");
        // `kept` stays empty where the pass is refused.
        let kept: typeof asked = [];
        let isNewestShown = false;
        const newest = await searchPass({
            ...pass,
            query,
            ids: newestIds,
            snapshotQuery: query,
            // The pass reads every id, and `places` applies the caller's limit to the served ones.
            limit: Math.max(limit, newestIds.length),
            completeFrom: (results, note) => {
                const served = idsOf(results);
                kept = asked.filter(([, head]) => served.has(head));
                const places = new Set(newestIds.filter((id) => served.has(id)).slice(0, limit));
                const notes = kept
                    .filter(([, head]) => places.has(head))
                    .map(([id, head]) => earlierVersionText(id, head));
                isNewestShown = notes.length > 0;
                if (note && kept.length === asked.length) notes.push(note);
                const shown = results.filter(({ objectId }) => places.has(objectId));
                return pass.completeFrom(shown, notes.join("\n"));
            },
        });
        if (newest.status === "complete") best = isNewestShown ? newest : answer;
        if (kept.length === asked.length) break;
        asked = kept;
    }
    if (unfound.length > 0 && signal?.aborted)
        return { status: "invalid", text: `Error: ${renderToolStateText({ kind: "cancelled" })}` };
    return best;
}

function idsOf(results: readonly KernelMemorySearchResult[]): ReadonlySet<string> {
    return new Set(results.map((result) => result.objectId));
}
