import { type ToolDefinition, tool } from "@opencode-ai/plugin";
import type { RustToolBackends } from "../../plugin/rust-tool-backends";
import {
    boundedCommandId,
    executionCallIdFromContext,
    isRustToolSessionDeletedError,
} from "../../plugin/rust-tool-backends";
import { getErrorMessage } from "../../shared/error-message";
import { unwrapImitatedReducedArgs } from "../unwrap-imitated-reduced-args";
import { acknowledgeReduce } from "./acknowledgement";
import { EIDNARA_REDUCE_DESCRIPTION } from "./constants";
import type { EidnaraReduceArgs } from "./types";

export { EIDNARA_REDUCE_LIGHT_DESCRIPTION } from "../light-descriptions";

export interface EidnaraReduceToolDeps {
    rustToolBackends: RustToolBackends;
}

const eidnaraReduceArgsShape = {
    drop: tool.schema
        .string()
        .optional()
        .describe("Tag IDs to drop entirely. Ranges: '3-5', '1,2,9'"),
};
// Accepts fields outside eidnaraReduceArgsShape.
const eidnaraReduceArgsSchema = tool.schema.object(eidnaraReduceArgsShape).passthrough();

function createEidnaraReduceTool(deps: EidnaraReduceToolDeps): ToolDefinition {
    return tool({
        description: EIDNARA_REDUCE_DESCRIPTION,
        args: eidnaraReduceArgsShape,
        async execute(rawArgs: EidnaraReduceArgs, toolContext) {
            const parsedArgs = eidnaraReduceArgsSchema.safeParse(rawArgs);
            let args = (parsedArgs.success ? parsedArgs.data : rawArgs) as EidnaraReduceArgs;
            args = unwrapImitatedReducedArgs(args, ["drop"], { drop: "string" });
            const sessionId = toolContext.sessionID;

            if (!args.drop) {
                return "Error: 'drop' must be provided.";
            }
            // The command id keys the daemon's reduce ledger, so a redelivered call replays instead
            // of queueing the same tags twice; only the host's tool-call id is stable across deliveries.
            const callId = executionCallIdFromContext(toolContext);
            if (!callId) {
                return "Error: eidnara_reduce requires a stable tool-call identity from the host; nothing was queued.";
            }

            const rustReduce = deps.rustToolBackends.reduce;
            if (!rustReduce) {
                return "Error: Failed to queue eidnara_reduce operations. The daemon backend is unavailable.";
            }
            try {
                const response = await rustReduce({
                    sessionId,
                    drop: args.drop,
                    commandId: boundedCommandId(`oc-${sessionId}-${callId}`),
                });
                const value =
                    response !== null && typeof response === "object" && "result" in response
                        ? (response as { result?: unknown }).result
                        : response;
                const record =
                    value !== null && typeof value === "object"
                        ? (value as Record<string, unknown>)
                        : null;
                if (record === null || record.ok !== true) {
                    const error =
                        record && "error" in record
                            ? (record as { error?: unknown }).error
                            : undefined;
                    const errorRecord =
                        error !== null && typeof error === "object"
                            ? (error as { message?: unknown })
                            : undefined;
                    const message =
                        (typeof error === "string" && error.trim() ? error : undefined) ??
                        (typeof errorRecord?.message === "string" && errorRecord.message.trim()
                            ? errorRecord.message
                            : undefined) ??
                        (typeof record?.message === "string" && record.message.trim()
                            ? record.message
                            : "module rejected agent_drops.append");
                    return `Error: Failed to queue eidnara_reduce operations. ${message}`;
                }
                return acknowledgeReduce(record, args.drop);
            } catch (error) {
                if (isRustToolSessionDeletedError(error)) {
                    return "Error: Session was deleted before eidnara_reduce could run; nothing was queued.";
                }
                return `Error: Failed to queue eidnara_reduce operations. ${getErrorMessage(error)}`;
            }
        },
    });
}

export function createEidnaraReduceTools(
    deps: EidnaraReduceToolDeps,
): Record<string, ToolDefinition> {
    return {
        eidnara_reduce: createEidnaraReduceTool(deps),
    };
}
