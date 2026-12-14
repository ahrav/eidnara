import type { ToolDefinition } from "@earendil-works/pi-coding-agent";
import { EIDNARA_SEARCH_DESCRIPTION } from "@eidnara/opencode/tools/eidnara-search/constants";
import { executeEidnaraSearch } from "@eidnara/opencode/tools/eidnara-search/execute";
import { normalizeEidnaraSearchArgs } from "@eidnara/opencode/tools/eidnara-search/query-input";
import type { EidnaraSearchToolDeps } from "@eidnara/opencode/tools/eidnara-search/types";
import { type Static, Type } from "typebox";

const ParamsSchema = Type.Object(
    {
        query: Type.Optional(
            Type.String({
                description:
                    "Search query. Matches project memories served by the memory daemon. A query made only of memory object ids (mem_<32hex>) resolves those memories directly.",
            }),
        ),
        limit: Type.Optional(
            Type.Number({
                description: "Maximum results to return (default: 10)",
            }),
        ),
        sources: Type.Optional(
            Type.Array(Type.Union([Type.Literal("memory")]), {
                description:
                    'Optional. Restrict to specific sources. ["memory"] searches the project memories served by the memory daemon. Omit for all enabled sources; pass [] to search no sources.',
            }),
        ),
    },
    { additionalProperties: true },
);

type EidnaraSearchParams = Static<typeof ParamsSchema>;

/**
 * Pi's tool reads project memory only. Pi may keep the conversations themselves in its
 * session files, though a session run without one (`--no-session`) leaves none and a file
 * can be removed. This sentence says so, conditionally, so an agent asked what it said in
 * an earlier session is not told that memory is the whole record.
 */
export const PI_SESSION_RECORD_SENTENCE =
    "This tool does not search conversation transcripts. If Pi saved an earlier session in this working directory, that session's file may hold what was said there, your own replies included.";

/** The Pi description: the shared one, then {@link PI_SESSION_RECORD_SENTENCE}. */
export const PI_EIDNARA_SEARCH_DESCRIPTION = `${EIDNARA_SEARCH_DESCRIPTION}\n\n${PI_SESSION_RECORD_SENTENCE}`;

export type { EidnaraSearchToolDeps };

export function createEidnaraSearchTool(
    deps: EidnaraSearchToolDeps,
): ToolDefinition<typeof ParamsSchema> {
    return {
        name: "eidnara_search",
        label: "Eidnara: Search",
        description: PI_EIDNARA_SEARCH_DESCRIPTION,
        parameters: ParamsSchema,
        async execute(_toolCallId, params: EidnaraSearchParams, signal, _onUpdate, ctx) {
            params = normalizeEidnaraSearchArgs(params);
            const execution = await executeEidnaraSearch(deps, params, {
                sessionID: ctx.sessionManager.getSessionId(),
                directory: ctx.cwd,
                ...(signal ? { abort: signal } : {}),
            });
            return {
                content: [{ type: "text", text: execution.text }],
                details: undefined,
                ...(execution.status === "invalid" ? { isError: true } : {}),
            };
        },
    };
}
