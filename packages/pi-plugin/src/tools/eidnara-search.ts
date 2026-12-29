import type { ToolDefinition } from "@earendil-works/pi-coding-agent";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import {
    EIDNARA_SEARCH_DESCRIPTION,
    LIMIT_DESCRIPTION,
    SEARCH_SOURCES,
} from "@eidnara/opencode/tools/eidnara-search/constants";
import { executeEidnaraSearch } from "@eidnara/opencode/tools/eidnara-search/execute";
import { normalizeEidnaraSearchArgs } from "@eidnara/opencode/tools/eidnara-search/query-input";
import type {
    EidnaraSearchSource,
    EidnaraSearchToolDeps,
} from "@eidnara/opencode/tools/eidnara-search/types";
import { type Static, Type } from "typebox";

import type { SummaryEnds } from "../rust-tool-backends";
import {
    MAX_OWN_MESSAGES,
    type OwnEntry,
    renderOwnMessages,
    searchOwnMessages,
} from "./own-messages";

const SourceSchema = Type.Unsafe<EidnaraSearchSource>(
    Type.Union(SEARCH_SOURCES.map((source) => Type.Literal(source))),
);

const ParamsSchema = Type.Object(
    {
        query: Type.Optional(
            Type.String({
                description:
                    "Search query. Matches project memories served by the memory daemon and summaries of this session. A query made only of memory object ids (mem_<32hex>) resolves those memories directly.",
            }),
        ),
        limit: Type.Optional(
            Type.Number({
                description: LIMIT_DESCRIPTION,
            }),
        ),
        sources: Type.Optional(
            Type.Array(SourceSchema, {
                description:
                    'Optional. Restrict to specific sources. ["memory"] searches the project memories served by the memory daemon, ["session"] the summaries of this session. Omit for all enabled sources; pass [] to search no sources.',
            }),
        ),
    },
    { additionalProperties: true },
);

type EidnaraSearchParams = Static<typeof ParamsSchema>;

export type { EidnaraSearchToolDeps };

/** A question that names memories by their ids alone, which no message is searched for. */
const IDS_ALONE = /^(?:\s*mem_[0-9a-f]{32})+\s*$/;

/**
 * What the session's own file holds of `params.query`, as a part of the answer: the messages on the branch that Pi no
 * longer sends and that no stored summary stands for. Empty where the session is not asked, and where nothing is
 * found. Outside seat h281's prototype: the daemon's summaries are gone behind a reset and were never there in a fork,
 * and the file still holds the words. Where the daemon does not say what its summaries end on, each message that Pi
 * no longer sends is looked through: a hit that a summary gives as well costs less than a turn that nothing finds.
 */
async function ownMessages(
    params: EidnaraSearchParams,
    branch: unknown,
    ends: () => Promise<string[]>,
): Promise<string> {
    const { query, sources } = params;
    if (typeof query !== "string" || IDS_ALONE.test(query)) return "";
    if (sources !== undefined && !sources.includes("session")) return "";
    if (!Array.isArray(branch)) return "";
    const stored = await ends().catch(() => undefined);
    return renderOwnMessages(
        searchOwnMessages(branch as OwnEntry[], query, MAX_OWN_MESSAGES, stored),
    );
}

export function createEidnaraSearchTool(
    deps: EidnaraSearchToolDeps,
    summaryEnds?: SummaryEnds,
): ToolDefinition<typeof ParamsSchema> {
    return {
        name: "eidnara_search",
        label: "Eidnara: Search",
        description: EIDNARA_SEARCH_DESCRIPTION,
        parameters: ParamsSchema,
        async execute(_toolCallId, params: EidnaraSearchParams, signal, _onUpdate, ctx) {
            params = normalizeEidnaraSearchArgs(params);
            const execution = await executeEidnaraSearch(deps, params, {
                sessionID: ctx.sessionManager.getSessionId(),
                directory: ctx.cwd,
                hasOneRoot: true,
                ...(signal ? { abort: signal } : {}),
            });
            const sessionId = ctx.sessionManager.getSessionId();
            const own =
                execution.status === "complete"
                    ? await ownMessages(params, ctx.sessionManager.getBranch(), () =>
                          summaryEnds
                              ? summaryEnds({
                                    sessionId,
                                    // The root that the search itself asks the summaries under.
                                    projectRoot: resolveProjectRootDirectory(ctx.cwd),
                                    ...(signal ? { signal } : {}),
                                })
                              : Promise.reject(new Error("no daemon to ask")),
                      )
                    : "";
            return {
                content: [
                    {
                        type: "text",
                        text: own === "" ? execution.text : `${execution.text}\n\n${own}`,
                    },
                ],
                details: undefined,
                ...(execution.status === "invalid" ? { isError: true } : {}),
            };
        },
    };
}
