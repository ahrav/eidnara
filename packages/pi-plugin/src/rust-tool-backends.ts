import { askedAgainWhereUnknown } from "@eidnara/opencode/hooks/context/module-transport";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import type { RustNoteToolRequest } from "@eidnara/opencode/plugin/rust-tool-backends";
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

export type PiRustToolBackends = {
    reduce?: (args: PiRustReduceRequest) => Promise<unknown>;
    note?: (args: PiRustNoteToolRequest) => Promise<unknown>;
    summaries?: SummarySearch;
};

export function createPiRustToolBackends(moduleClient: RustModeModuleClient): PiRustToolBackends {
    return {
        summaries: (request) => moduleClient.call(summariesCall(request)),
        // The daemon queues one command once, so the same call again says whether a lost answer stood behind a queued drop.
        reduce: ({ sessionId, projectRoot, drop, commandId, signal }) =>
            askedAgainWhereUnknown(() =>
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
            ),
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
