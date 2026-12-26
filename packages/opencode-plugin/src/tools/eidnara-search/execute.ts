/**
 * The harness-neutral body of `eidnara_search`. The OpenCode and Pi tool wrappers
 * parse their own argument shapes and call `executeEidnaraSearch`, so both
 * harnesses rank, pack, and word the states of daemon-served memories the
 * same way.
 */

import { resolveProjectRootDirectory } from "../../features/context/project-identity";
import { getErrorMessage } from "../../shared/error-message";
import { Deadline } from "../../shared/host-client";
import {
    type KernelClient,
    leavesCanonicalRows,
    type MemoryState,
    type ReadRow,
    renderToolStateText,
} from "../../shared/kernel-client";
import {
    boundDynamicField,
    describeQueryBoundsViolation,
    type ExplicitQueryPreparation,
    normalizeSearchResultLimit,
} from "./bounds";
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
import type { EidnaraSearchArgs, EidnaraSearchSource, EidnaraSearchToolDeps } from "./types";

const VALID_SOURCES: ReadonlySet<EidnaraSearchSource> = new Set(["memory"]);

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
function normalizeSources(sources?: string[]): EidnaraSearchSource[] | undefined {
    if (sources === undefined) return undefined;
    const result: EidnaraSearchSource[] = [];
    const seen = new Set<EidnaraSearchSource>();
    for (const source of sources) {
        if (VALID_SOURCES.has(source as EidnaraSearchSource)) {
            const typed = source as EidnaraSearchSource;
            if (!seen.has(typed)) {
                seen.add(typed);
                result.push(typed);
            }
        }
    }
    return result;
}

/** Unknown source names echoed back in the validation error; the rest are counted. */
const MAX_ECHOED_UNKNOWN_SOURCES = 3;

/** The wrappers fall back to raw arguments when schema parsing fails, so `sources` is validated as an array of supported names before any iteration: a non-array would throw an unhandled TypeError, and a misspelled name silently dropped would search nothing and report a misleading "no results". The raw array is caller-controlled, so the error names at most `MAX_ECHOED_UNKNOWN_SOURCES` field-bounded values and counts the rest rather than repeating arbitrarily long input. Answers the error text or `null` when valid. */
function invalidSourcesError(sources: unknown): string | null {
    if (sources === undefined) return null;
    if (!Array.isArray(sources)) {
        return "Error: 'sources' must be an array of source names.";
    }
    const unknown = sources.filter(
        (source) => typeof source !== "string" || !VALID_SOURCES.has(source as EidnaraSearchSource),
    );
    if (unknown.length > 0) {
        const echoed = unknown
            .slice(0, MAX_ECHOED_UNKNOWN_SOURCES)
            .map((source) =>
                typeof source === "string"
                    ? JSON.stringify(boundDynamicField(source))
                    : boundDynamicField(JSON.stringify(source) ?? String(source)),
            );
        const elided = unknown.length - echoed.length;
        const more = elided > 0 ? `, and ${elided} more` : "";
        return `Error: unknown source${unknown.length === 1 ? "" : "s"}: ${echoed.join(", ")}${more}. Supported sources: ${[...VALID_SOURCES].join(", ")}.`;
    }
    return null;
}

export interface EidnaraSearchCallContext {
    sessionID: string;
    directory: string;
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
    const sourcesError = invalidSourcesError((rawArgs as { sources?: unknown }).sources);
    if (sourcesError) {
        return { status: "invalid", text: sourcesError };
    }

    const directory = deps.resolveSessionDirectory
        ? await deps.resolveSessionDirectory(toolContext.sessionID, toolContext.directory)
        : toolContext.directory;
    const projectPath = deps.resolveProjectPath(directory);
    if (!projectPath) {
        return { status: "invalid", text: "Error: Could not resolve project identity for search." };
    }
    const projectRoot = resolveProjectRootDirectory(directory);

    const completeFrom = (
        results: KernelMemorySearchResult[],
        memoryNote?: string,
    ): EidnaraSearchExecution => {
        let packed: PackedSearchResults;
        try {
            packed = packSearchResults(query, results, memoryNote);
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

    // An explicit `sources: []` names no source, so the search completes empty without a daemon round trip.
    const requestedSources = normalizeSources(args.sources);
    if (requestedSources !== undefined && !requestedSources.includes("memory")) {
        return completeFrom([]);
    }

    const client = deps.kernelClient({
        sessionId: toolContext.sessionID,
        projectRoot,
    });
    const limit = normalizeSearchResultLimit(args.limit);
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
    const first = await searchPass(pass);
    if (first.status === "invalid" && client.connectionIdentity() !== connection) {
        return await searchPass(pass);
    }
    return first;
}

/** What one pass of a search reads with. Both passes of a search rank inside `routeDeadline`; a pass that falls back to the snapshot scan starts that scan's own budget, as a search of one pass does. */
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
    ) => EidnaraSearchExecution;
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
    const hits = searchKernelMemoryRows({ rows: memoryRows, query: snapshotQuery, limit }) ?? [];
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
