/**
 * The `eidnara_memory` `dispute` action: a model-filed `mark_disputed` or
 * `contradict` that cites evidence. It runs the shared `/eidnara-memory-mark`
 * runner, so the daemon validates the evidence exactly as it does for the
 * command, under the tool's actor, the `assistant` source kind, and the
 * `(session, tool-call id)` identity every tool write uses. The runner's
 * preview supplies whether served visibility changes; the action asks for no confirmation of its own;
 * a `permission` rule of OpenCode may put a question before it.
 */

import { type KernelClient, renderToolStateText, stateKey } from "../../shared/kernel-client";
import { UNSENT_WRITE_STATES } from "../../shared/kernel-client/state";
import { runMemoryMarkCommand } from "../../shared/memory-mark-command";
import { EIDNARA_MEMORY_DISPUTE_EVENTS, type EidnaraMemoryArgs } from "./types";

const DISPUTE_USAGE =
    "Error: dispute needs objectId, event (mark_disputed or contradict), and evidenceId, or path with gitObjectId, or both.";

export interface ExecuteDisputeArgs {
    client: KernelClient;
    args: EidnaraMemoryArgs;
    /** The `(session, tool-call id)` key every tool write commits under. */
    operationId: string;
    toolCallId: string;
    actor: string;
    signal?: AbortSignal;
}

function isDisputeEvent(value: unknown): value is (typeof EIDNARA_MEMORY_DISPUTE_EVENTS)[number] {
    return (EIDNARA_MEMORY_DISPUTE_EVENTS as readonly unknown[]).includes(value);
}

/** What a dispute adds to an answer whose text says that nothing was written, where its preview read no receipt: the mark of an earlier delivery can stand. A read names no `mark_disputed`: a memory with that mark is labeled, as one that a tool wrote is without it. A contradicted memory is listed as missing. */
function earlierMarkText({ event }: EidnaraMemoryArgs, objectId: string): string {
    const unseen = event === "contradict" ? "A" : "No read names that mark, and a";
    return ` An earlier delivery of this call may have put its mark on \`${objectId}\`. ${unseen} dispute sent as a new call is recorded a second time.`;
}

export async function executeDispute(input: ExecuteDisputeArgs): Promise<string> {
    const { args } = input;
    const objectId = args.objectId?.trim();
    // An empty evidence value is absent: the route refuses it as invalid_input, so the usage check answers first.
    const evidenceId = args.evidenceId || undefined;
    const path = args.path || undefined;
    const gitObjectId = args.gitObjectId || undefined;
    if (!objectId) return DISPUTE_USAGE;
    if (!isDisputeEvent(args.event)) {
        return `Error: dispute event '${String(args.event)}' is not supported; use mark_disputed or contradict.`;
    }
    if ((path === undefined) !== (gitObjectId === undefined)) return DISPUTE_USAGE;
    const evidenceRef =
        path !== undefined && gitObjectId !== undefined
            ? { path, git_object_id: gitObjectId }
            : undefined;
    if (evidenceId === undefined && evidenceRef === undefined) return DISPUTE_USAGE;
    const outcome = await runMemoryMarkCommand({
        client: input.client,
        operationId: input.operationId,
        actor: input.actor,
        cause: `eidnara_memory dispute ${input.toolCallId}`,
        sourceKind: "assistant",
        ...(input.signal ? { signal: input.signal } : {}),
        args: {
            event: args.event,
            objectId,
            ...(evidenceId === undefined ? {} : { evidenceId }),
            ...(evidenceRef === undefined ? {} : { evidenceRef }),
            confirmed: true,
        },
    });
    switch (outcome.kind) {
        case "applied":
        case "denied":
            return JSON.stringify({
                action: "dispute",
                outcome: outcome.kind,
                objectId: outcome.result.object_id,
                event: outcome.result.event,
                previousDisposition: outcome.result.previous_disposition,
                disposition: outcome.result.disposition,
                ...(outcome.kind === "applied"
                    ? {
                          commitSeq: outcome.commitSeq,
                          replayed: outcome.replayed,
                          ...(outcome.visibilityChanged === undefined
                              ? {}
                              : { visibilityChanged: outcome.visibilityChanged }),
                      }
                    : {}),
            });
        case "refused": {
            const key = stateKey(outcome.state);
            // The preview saw the receipt of this dispute, and the send for its verdict found no place, or no answer in time.
            if (outcome.open === "sent" && UNSENT_WRITE_STATES.has(key))
                return `Error: dispute refused at commit: The mark is recorded, and the daemon does not say what it did. (${key})`;
            const isUnwritten = key !== "unavailable:lane_full" && UNSENT_WRITE_STATES.has(key);
            const mayStand = outcome.step === "preview" && isUnwritten;
            const note = mayStand ? earlierMarkText(args, objectId) : "";
            return `Error: dispute refused at ${outcome.step}: ${renderToolStateText(outcome.state)}${note} (${key})`;
        }
        default:
            // `confirmed: true` means the runner never stops for confirmation.
            return `Error: dispute stopped at ${outcome.kind}; nothing was written.`;
    }
}
