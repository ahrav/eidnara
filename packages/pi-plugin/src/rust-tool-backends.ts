import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import {
    boundedCommandId,
    type RustNoteToolRequest,
} from "@eidnara/opencode/plugin/rust-tool-backends";
import { HOST_SDK_READ_TIMEOUT_MS } from "@eidnara/opencode/shared/with-timeout";
import {
    type SummarySearch,
    summariesCall,
} from "@eidnara/opencode/tools/eidnara-search/session-summaries";

/** Pi's daemon tool backends take the project root per invocation because a Pi process has no live-session map: `/cd` and multi-root sessions move the root between calls, and the daemon keys routes and lineage by `(session, root)`, where OpenCode pins the root by session instead. */
export interface PiRustReduceRequest {
    sessionId: string;
    projectRoot: string;
    drop: string;
    commandId: string;
    /** When supplied, the harness abort signal; the transport settles a cancelled call without waiting out its request budget. */
    signal?: AbortSignal;
}

export interface PiRustNoteToolRequest extends RustNoteToolRequest {
    projectRoot: string;
    /** The daemon facade stores the note under this project identity. */
    memoryProject: string;
    signal?: AbortSignal;
}

export interface PiRustTodosRequest {
    sessionId: string;
    projectRoot: string;
    callId: string;
    todos: readonly unknown[];
    signal?: AbortSignal;
}

export type PiRustToolBackends = {
    /** Asks the daemon about a list that the agent writes, and rejects where it does not keep the list. */
    todos?: (args: PiRustTodosRequest) => Promise<unknown>;
    reduce?: (args: PiRustReduceRequest) => Promise<unknown>;
    note?: (args: PiRustNoteToolRequest) => Promise<unknown>;
    summaries?: SummarySearch;
};

export function createPiRustToolBackends(moduleClient: RustModeModuleClient): PiRustToolBackends {
    return {
        summaries: (request) => moduleClient.call(summariesCall(request)),
        // A pass reads the list itself from the session, so nothing is stored here.
        todos: ({ sessionId, projectRoot, callId, todos, signal }) =>
            moduleClient.call({
                sessionId,
                projectRoot,
                method: "todo_state.set",
                body: {
                    method: "todo_state.set",
                    session_id: sessionId,
                    state_json: JSON.stringify(todos),
                    owner_message_id: boundedCommandId(callId),
                    only_asks: true,
                },
                timeoutMs: HOST_SDK_READ_TIMEOUT_MS,
                ...(signal ? { signal } : {}),
            }),
        reduce: ({ sessionId, projectRoot, drop, commandId, signal }) =>
            moduleClient.call({
                sessionId,
                projectRoot,
                method: "agent_drops.append",
                body: {
                    method: "agent_drops.append",
                    session_id: sessionId,
                    drop,
                    command_id: commandId,
                },
                ...(signal ? { signal } : {}),
            }),
        note: ({
            commandId,
            sessionId,
            projectRoot,
            memoryProject,
            action,
            content,
            surfaceCondition,
            filter,
            limit,
            offset,
            noteId,
            signal,
        }) =>
            moduleClient.call({
                sessionId,
                projectRoot,
                method: "eidnara_note",
                body: {
                    name: "eidnara_note",
                    arguments: {
                        ...(commandId ? { command_id: commandId } : {}),
                        action,
                        content,
                        memory_project: memoryProject,
                        surface_condition: surfaceCondition,
                        filter,
                        limit,
                        offset,
                        note_id: noteId,
                    },
                },
                ...(signal ? { signal } : {}),
            }),
    };
}
