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
    const options = { cacheTokens: false, ...(signal ? { signal } : {}) } as const;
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

/**
 * The rows that an explicit search serves this project, in the state that `readSearchRows` gives them, and which of the newest
 * `STALE_MARKS_ROWS` labeled ones are marked stale. That question waits behind the rows for `STALE_MARKS_DEADLINE_MS` at
 * most, and for less where the rows took more than half of `STATUS_DEADLINE_MS`. Where it gets no answer, or another daemon
 * can have given it, the rows and their state stand and `markedStale` is `null`.
 */
export async function readSearchMemorySnapshot(
    client: KernelClient,
    signal?: AbortSignal,
): Promise<KernelMemorySnapshot> {
    const connection = client.connectionIdentity();
    const response = client.startDeadline(STATUS_DEADLINE_MS);
    const snapshot = await readSearchRows(client, signal);
    const now = Date.now();
    const labeled = snapshot.rows.filter(
        (row) => row.labeled && isServedMemoryDecisionRow(row, now),
    );
    if (labeled.length === 0) return snapshot;
    const asked = labeled.slice(0, STALE_MARKS_ROWS);
    const ids = await readStaleMarks(client, asked, signal, response.remainingMs());
    const isKnown = ids !== undefined && client.connectionIdentity() === connection;
    const markedStale = isKnown ? { ids, atLeast: asked.length < labeled.length } : null;
    return { ...snapshot, markedStale };
}

/** The question for the stale marks only names and orders rows that are read already, so it holds an answer back for no longer than this. */
const STALE_MARKS_DEADLINE_MS = 2_000;
/** The terminal gives up on a status after five seconds. Behind this much no question for the marks is under way; the reads of the rows have a longer deadline of their own. */
const STATUS_DEADLINE_MS = 4_000;
/** The ids that one `kernel.chain` takes. */
const CHAIN_IDS = 64;
/** A working value: four lists of ids for one snapshot. A list that the client sends again, over a route opened anew or behind a lost answer, is not counted. */
const STALE_MARKS_ROWS = 4 * CHAIN_IDS;

/** The mark that the daemon holds for a labeled row: the word a read's answer gives beside it. */
export type MemoryMark = "stale" | "disputed";

/** The ids of `rows` that a person marked stale; `undefined` where one daemon did not say it of all of them. Only a labeled row can be stale, so without one nothing is asked. One deadline bounds the calls together, and `leftMs` can shorten it. They go out one after another, so another call of the session waits for one of them and not for all. Each is answered at the tip of its own time, so of more than `CHAIN_IDS` rows the set can be one that held at no single time. */
export async function readStaleMarks(
    client: KernelClient,
    rows: readonly ReadRow[],
    signal?: AbortSignal,
    leftMs = STALE_MARKS_DEADLINE_MS,
): Promise<ReadonlySet<string> | undefined> {
    const marks = await readMarks(client, rows, signal, leftMs);
    return marks && new Set([...marks].filter(([, mark]) => mark === "stale").map(([id]) => id));
}

/** The mark of each of `rows` that the daemon holds as marked stale or as disputed, by its id; `undefined` where one daemon did not say it of all of them. The words are the tip's, as those of `readStaleMarks`. */
export async function readMarks(
    client: KernelClient,
    rows: readonly ReadRow[],
    signal?: AbortSignal,
    leftMs = STALE_MARKS_DEADLINE_MS,
): Promise<ReadonlyMap<string, MemoryMark> | undefined> {
    const objectIds = rows.filter((row) => row.labeled).map((row) => row.object.object_id);
    const found = new Map<string, MemoryMark>();
    if (objectIds.length === 0) return found;
    const connection = client.connectionIdentity();
    const deadline = client.startDeadline(Math.min(leftMs, STALE_MARKS_DEADLINE_MS));
    for (let from = 0; from < objectIds.length; from += CHAIN_IDS) {
        const marks = await client.staleMarks({
            objectIds: objectIds.slice(from, from + CHAIN_IDS),
            deadlineMs: deadline.remainingMs(),
            ...(signal ? { signal } : {}),
        });
        if (!isAvailable(marks) || client.connectionIdentity() !== connection) return undefined;
        for (const id of marks.stale) found.set(id, "stale");
        for (const id of marks.disputed) found.set(id, "disputed");
    }
    return found;
}
