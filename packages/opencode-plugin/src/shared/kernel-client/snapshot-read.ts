import { Deadline } from "../host-client";
import {
    isAvailable,
    type KernelClient,
    type KernelMemorySnapshot,
    kernelMemorySnapshotFrom,
} from "./client";
import { isServedMemoryDecisionRow } from "./render";
import { leavesCanonicalRows, unavailable } from "./state";
import type { ReadRow } from "./wire";

/** When the gate preserves canonical rows, the snapshot pairs available ungated data with the gated state, and one daemon connection answers both reads: a connection that changed between them makes the snapshot `snapshot_diverged`, and the caller's next read asks the live connection. An unavailable ungated read supplies its own state. */
async function readSearchRows(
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

/** The rows that an explicit search serves this project, with those among them that are marked stale. */
export async function readSearchMemorySnapshot(
    client: KernelClient,
    signal?: AbortSignal,
): Promise<KernelMemorySnapshot> {
    const snapshot = await readSearchRows(client, signal);
    if (snapshot.rows.length === 0) return snapshot;
    const now = Date.now();
    const labeled = snapshot.rows.filter(
        (row) => row.labeled && isServedMemoryDecisionRow(row, now),
    );
    const ids = await readStaleMarks(client, labeled, signal);
    if (ids === undefined) return snapshot;
    return { ...snapshot, markedStale: { ids, atLeast: labeled.length > STALE_MARKS_ROWS } };
}

/** The question for the stale marks only names and orders rows that are read already, so it holds an answer back for no longer than this. */
const STALE_MARKS_DEADLINE_MS = 2_000;
/** The ids that one `kernel.chain` takes. */
const CHAIN_IDS = 64;
/** A working value: four calls for one snapshot. */
const STALE_MARKS_ROWS = 4 * CHAIN_IDS;

/** The ids of the first `STALE_MARKS_ROWS` labeled ones of `rows` that a person marked stale; `undefined` where the daemon did not say it of all of them. Only a labeled row can be stale, so without one nothing is asked. One deadline bounds the calls together: the terminal gives up on a status after five seconds. They go out one after another, so another call of the session waits for one of them and not for all. */
export async function readStaleMarks(
    client: KernelClient,
    rows: readonly ReadRow[],
    signal?: AbortSignal,
): Promise<ReadonlySet<string> | undefined> {
    const asked = rows.filter((row) => row.labeled).slice(0, STALE_MARKS_ROWS);
    const objectIds = asked.map((row) => row.object.object_id);
    const deadline = Deadline.start(STALE_MARKS_DEADLINE_MS);
    const stale = new Set<string>();
    for (let from = 0; from < objectIds.length; from += CHAIN_IDS) {
        const marks = await client.staleMarks({
            objectIds: objectIds.slice(from, from + CHAIN_IDS),
            deadlineMs: deadline.remainingMs(),
            ...(signal ? { signal } : {}),
        });
        if (!isAvailable(marks)) return undefined;
        for (const id of marks.stale) stale.add(id);
    }
    return stale;
}
