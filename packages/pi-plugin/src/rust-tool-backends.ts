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

/** The ids of the messages that the stored summaries of a session end on, newest first. */
export type SummaryEnds = (request: {
    sessionId: string;
    projectRoot: string;
    signal?: AbortSignal;
}) => Promise<string[]>;

/** The answer to one question waits for the ends no longer than this, for all pages together. */
const SUMMARY_ENDS_TIMEOUT_MS = 2_000;

export type PiRustToolBackends = {
    reduce?: (args: PiRustReduceRequest) => Promise<unknown>;
    note?: (args: PiRustNoteToolRequest) => Promise<unknown>;
    summaries?: SummarySearch;
    summaryEnds?: SummaryEnds;
};

export function createPiRustToolBackends(moduleClient: RustModeModuleClient): PiRustToolBackends {
    return {
        summaries: (request) => moduleClient.call(summariesCall(request)),
        // `transform.boundary` lists the end of each stored summary, newest first, a page at a time; an empty page ends
        // the walk (docs/host-wire-protocol.md, 7.10.2). A page that is no list throws, so that nothing is taken for all.
        summaryEnds: async ({ sessionId, projectRoot, signal }) => {
            const until = Date.now() + SUMMARY_ENDS_TIMEOUT_MS;
            const ends: string[] = [];
            for (let before: number | undefined; ; ) {
                const reply = (await moduleClient.call({
                    sessionId,
                    projectRoot,
                    method: "transform.boundary",
                    body: {
                        method: "transform.boundary",
                        session_id: sessionId,
                        ...(before === undefined ? {} : { before_sequence: before }),
                    },
                    timeoutMs: Math.max(1, until - Date.now()),
                    ...(signal ? { signal } : {}),
                })) as { anchors?: unknown } | undefined;
                if (!Array.isArray(reply?.anchors)) throw new Error("no list of anchors");
                const page = reply.anchors as { mid?: unknown; sequence?: unknown }[];
                const last = page.at(-1)?.sequence;
                if (page.length === 0) return ends;
                if (typeof last !== "number" || (before !== undefined && last >= before))
                    throw new Error("a page of anchors that does not go on");
                for (const { mid } of page) if (typeof mid === "string") ends.push(mid);
                before = last;
            }
        },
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
