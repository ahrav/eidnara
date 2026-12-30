import type { ToolDefinition } from "@earendil-works/pi-coding-agent";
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

export function createEidnaraSearchTool(
    deps: EidnaraSearchToolDeps,
): ToolDefinition<typeof ParamsSchema> {
    return {
        name: "eidnara_search",
        label: "Eidnara: Search",
        description: EIDNARA_SEARCH_DESCRIPTION,
        // A search changes nothing: a permission extension that goes by Pi's tool hints asks for no approval of it.
        annotations: { readOnlyHint: true },
        parameters: ParamsSchema,
        async execute(_toolCallId, params: EidnaraSearchParams, signal, _onUpdate, ctx) {
            params = normalizeEidnaraSearchArgs(params);
            const execution = await executeEidnaraSearch(deps, params, {
                sessionID: ctx.sessionManager.getSessionId(),
                directory: ctx.cwd,
                hasOneRoot: true,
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
