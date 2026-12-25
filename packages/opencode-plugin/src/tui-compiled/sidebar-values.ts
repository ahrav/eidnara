import { formatMemoryStatus, type SidebarSnapshot } from "../shared/rpc-types";

/** What the sidebar says of a session. Without an answer of the server it says so: a zero there would read as a count. */
export function sidebarValues(snapshot: SidebarSnapshot | null) {
    if (!snapshot) {
        const unknown = "unknown";
        return { summarizer: unknown, segments: unknown, memories: unknown, status: unknown };
    }
    return {
        summarizer: snapshot.history_summarizerRunning ? "comparting ⟳" : "idle",
        segments: String(snapshot.history_segmentCount),
        memories: formatMemoryStatus(snapshot),
        status: `C:${snapshot.history_segmentCount} Q:${snapshot.pendingOpsCount}`,
    };
}

/** The part of the input that the count of the history leaves. OpenCode's plugin measures no other part of it. */
export const EVERYTHING_ELSE = "Everything else*";
export const EVERYTHING_ELSE_NOTE =
    "* System prompt, tools, memory and conversation, not measured apart. Hygiene excludes reasoning.";
