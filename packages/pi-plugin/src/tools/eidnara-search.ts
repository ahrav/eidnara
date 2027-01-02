import type { ToolDefinition } from "@earendil-works/pi-coding-agent";
import {
    EIDNARA_SEARCH_DESCRIPTION,
    searchArguments,
} from "@eidnara/opencode/tools/eidnara-search/constants";
import { executeEidnaraSearch } from "@eidnara/opencode/tools/eidnara-search/execute";
import { normalizeEidnaraSearchArgs } from "@eidnara/opencode/tools/eidnara-search/query-input";
import type {
    EidnaraSearchSource,
    EidnaraSearchToolDeps,
} from "@eidnara/opencode/tools/eidnara-search/types";
import { type Static, Type } from "typebox";

function paramsSchema(offersToolOutput: boolean) {
    const { values, query, limit, sources } = searchArguments(offersToolOutput);
    const SourceSchema = Type.Unsafe<EidnaraSearchSource>(
        Type.Union(values.map((source) => Type.Literal(source))),
    );
    return Type.Object(
        {
            query: Type.Optional(Type.String({ description: query })),
            limit: Type.Optional(Type.Number({ description: limit })),
            sources: Type.Optional(Type.Array(SourceSchema, { description: sources })),
        },
        { additionalProperties: true },
    );
}

type ParamsSchema = ReturnType<typeof paramsSchema>;
type EidnaraSearchParams = Static<ParamsSchema>;

export type { EidnaraSearchToolDeps };

export function createEidnaraSearchTool(
    deps: EidnaraSearchToolDeps,
    offersToolOutput = false,
): ToolDefinition<ParamsSchema> {
    return {
        name: "eidnara_search",
        label: "Eidnara: Search",
        description: EIDNARA_SEARCH_DESCRIPTION,
        parameters: paramsSchema(offersToolOutput),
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
