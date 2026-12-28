import {
    isAvailable,
    type KernelClient,
    type KernelMemorySnapshot,
    kernelMemorySnapshotFrom,
} from "./client";
import { leavesCanonicalRows, unavailable } from "./state";
import type { ReadRow } from "./wire";

/** When the gate preserves canonical rows, the snapshot pairs available ungated data with the gated state, and one daemon connection answers both reads: a connection that changed between them makes the snapshot `snapshot_diverged`, and the caller's next read asks the live connection. An unavailable ungated read supplies its own state. */
export async function readSearchMemorySnapshot(
    client: KernelClient,
    signal?: AbortSignal,
): Promise<KernelMemorySnapshot> {
    const options = signal ? { signal } : {};
    const connection = client.connectionIdentity();
    const gated = await client.read({ surface: "explicit_search", gated: true, ...options });
    if (!leavesCanonicalRows(gated.state)) return kernelMemorySnapshotFrom(gated);
    const canonical = kernelMemorySnapshotFrom(
        await client.read({ surface: "explicit_search", gated: false, ...options }),
    );
    if (canonical.state.kind !== "available") return canonical;
    if (client.connectionIdentity() !== connection) {
        return { state: unavailable("snapshot_diverged"), rows: [], knownAsOf: null };
    }
    return { ...canonical, state: gated.state };
}

/** The question for the stale marks only names and orders rows that are read already, so it holds an answer back for no longer than this. */
const STALE_MARKS_DEADLINE_MS = 2_000;

/** The ids of `rows`, at most 64 of them labeled, that a person marked stale; `undefined` where the daemon did not say. Only a labeled row can be stale, so without one nothing is asked. */
export async function readStaleMarks(
    client: KernelClient,
    rows: readonly ReadRow[],
    signal?: AbortSignal,
): Promise<ReadonlySet<string> | undefined> {
    const objectIds = rows.filter((row) => row.labeled).map((row) => row.object.object_id);
    if (objectIds.length === 0) return new Set();
    const marks = await client.staleMarks({
        objectIds,
        deadlineMs: STALE_MARKS_DEADLINE_MS,
        ...(signal ? { signal } : {}),
    });
    return isAvailable(marks) ? new Set(marks.stale) : undefined;
}
