import { SESSION_OUTDATED } from "../shared/host-lifecycle/unconfirmed-daemon";
import { formatMemoryStatus, type SidebarSnapshot } from "../shared/rpc-types";

/** What the summarizer does, and whether that is a warning. A remembered answer leaves it open, whatever it says of the last try. */
export function summarizerState(snapshot: SidebarSnapshot) {
    if (snapshot.history_summarizerRunning === undefined) return { label: "unknown", warns: false };
    if (snapshot.history_summarizerRunning) return { label: "comparting ⟳", warns: true };
    if (snapshot.summarizerNotice?.unasked) return { label: "no summaries", warns: true };
    if (snapshot.summarizerNotice?.short) return { label: "last try failed", warns: true };
    return { label: "idle", warns: false };
}

/** What the sidebar says of a session. Without an answer of the server it says so: a zero there would read as a count. */
export function sidebarValues(snapshot: SidebarSnapshot | null) {
    if (!snapshot) {
        const unknown = "unknown";
        return { summarizer: unknown, segments: unknown, memories: unknown, status: unknown };
    }
    return {
        summarizer: summarizerState(snapshot).label,
        segments: String(snapshot.history_segmentCount),
        memories: formatMemoryStatus(snapshot),
        status: `C:${snapshot.history_segmentCount} Q:${snapshot.pendingOpsCount}`,
    };
}

/** The one row that takes the place of the values where Eidnara was updated while the session was open. */
export function offRow(answer: SidebarSnapshot | string | null): string | undefined {
    return answer === SESSION_OUTDATED
        ? "Eidnara is off: close and open this harness again"
        : undefined;
}

/** The rows under the count of the memories: the root it is of, and the root of the block where that is another one. */
export function memoryRootRows(snapshot: SidebarSnapshot | null) {
    return [
        { label: "Count of", root: snapshot?.memoryRoot },
        { label: "Block of", root: snapshot?.blockRoot },
    ].flatMap(({ label, root }) => (root === undefined ? [] : [{ label, root }]));
}

/** The part of the input that the count of the history leaves. OpenCode's plugin measures no other part of it. */
export const EVERYTHING_ELSE = "Everything else*";
export const EVERYTHING_ELSE_NOTE =
    "* System prompt, tools, memory and conversation, not measured apart. Hygiene excludes reasoning.";
