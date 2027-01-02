import { type ToolDefinition, tool } from "@opencode-ai/plugin";
import { CONTEXT_RESEARCHER_AGENT } from "../../agents/context-researcher";
import { EIDNARA_SEARCH_DESCRIPTION, EIDNARA_SEARCH_TOOL_NAME, searchArguments } from "./constants";
import { executeEidnaraSearch } from "./execute";
import type { EidnaraSearchArgs, EidnaraSearchToolDeps } from "./types";

export { EIDNARA_SEARCH_LIGHT_DESCRIPTION } from "../light-descriptions";
export {
    type EidnaraSearchCallContext,
    type EidnaraSearchExecution,
    executeEidnaraSearch,
} from "./execute";

function argsShape(offersToolOutput: boolean) {
    const { values, query, limit, sources } = searchArguments(offersToolOutput);
    return {
        query: tool.schema.string().optional().describe(query),
        limit: tool.schema.number().optional().describe(limit),
        sources: tool.schema.array(tool.schema.enum(values)).optional().describe(sources),
    };
}
// The tool definition exposes only the documented argument shape to the model
// Callers may still send extra arguments.
// `passthrough()` lets `execute()` receive fields that the model cannot see in the argument schema.
function createEidnaraSearchTool(
    deps: EidnaraSearchToolDeps,
    offersToolOutput: boolean,
): ToolDefinition {
    const args = argsShape(offersToolOutput);
    const schema = tool.schema.object(args).passthrough();
    return tool({
        description: EIDNARA_SEARCH_DESCRIPTION,
        args,
        async execute(rawArgs: EidnaraSearchArgs, toolContext) {
            const parsedArgs = schema.safeParse(rawArgs);
            const args = (parsedArgs.success ? parsedArgs.data : rawArgs) as EidnaraSearchArgs;
            const isResearcher = toolContext.agent === CONTEXT_RESEARCHER_AGENT;
            // The researcher asks models of its own, and its answer goes into the user's message. OpenCode has one
            // definition of a tool for all agents, so the source is offered to it too.
            const withheld = () => (offersToolOutput ? ("withheld" as const) : undefined);
            const ofCaller = {
                ...deps,
                hasGet: () => !isResearcher,
                toolOutput: isResearcher ? withheld : deps.toolOutput,
            };
            const execution = await executeEidnaraSearch(ofCaller, args, toolContext);
            return execution.text;
        },
    });
}

export function createEidnaraSearchTools(
    deps: EidnaraSearchToolDeps,
    offersToolOutput = false,
): Record<string, ToolDefinition> {
    return {
        [EIDNARA_SEARCH_TOOL_NAME]: createEidnaraSearchTool(deps, offersToolOutput),
    };
}
