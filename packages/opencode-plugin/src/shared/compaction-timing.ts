/**
 * Reads a `session.status` payload's summarizer timeline, counters, and pass ring into the compaction-timing view both `/eidnara-status` readers render. Everything here is derived at read: the daemon stores stamps and counts, never durations, ratios, or tallies.
 */

import { BoundedSessionMap } from "./bounded-session-map";
import { isRecord } from "./record-type-guard";

const TIMELINE_CLOCK = "daemon_wall_ms";

export interface CompactionFiring {
    firingSeq?: number;
    source: string;
    /** `activated` once a pass rendered it, `pending` while published and unrendered, `superseded` when a revert removed its unrendered segment or it published none, otherwise the outcome kind. */
    state:
        | "activated"
        | "pending"
        | "superseded"
        | "abandoned"
        | "in_flight"
        | "reattach_connect_failed";
    abandonClass?: string;
    /** Eligibility to fire: time a run could not start. */
    executionDelayMs?: number;
    /** Fire to publish: the producer's run. */
    fireToPublishMs?: number;
    /** Publish to activation: time the summary waited unrendered. */
    publishToActivationMs?: number;
    /** The daemon's `activated_by_first_fold`: the activation delay does not measure scheduling. */
    firstFold?: true;
}

export interface CompactionCounters {
    /** Committed with the transition they count. */
    exact: { firings: number; published: number; supersededBeforeActivation: number };
    /** Written after the failure; a crash in between loses one. */
    bestEffort: { validationRejected: number; invalidated: number; connectFailed: number };
    /** A count fell since the previous read of this session under this project root by either status reader in this process: the session was reset, so no delta across this read is meaningful. */
    resetSincePreviousRead: boolean;
}

export interface CacheReadShare {
    /** Pooled `read / (read + write)` over the responses that followed passes with this action. */
    ratio: number;
    samples: number;
}

export interface CompactionTiming {
    firings: CompactionFiring[];
    counters?: CompactionCounters;
    /** First folds are excluded from publish-to-activation. */
    publishToActivation: { maxMs?: number; n: number; orderedMs: number[]; censored: number };
    /** Plugin requests by the served `ACTION reason`; an Emergency95 rerun counts with its request. */
    passesByReason: Record<string, number>;
    /** Plugin requests the scheduler served as Emergency95, whether or not they waited. */
    emergencyPasses: number;
    cacheReadShareAfter: Record<string, CacheReadShare>;
}

type Json = Record<string, unknown>;

/** Keyed like the status poll caches: the daemon keys session state by `(session, project_root)`, so one id under two roots holds two independent counter sets. */
const previousCounters = new BoundedSessionMap<number[]>(64);

function record(value: unknown): Json | undefined {
    return isRecord(value) ? value : undefined;
}

function stamp(value: unknown): number | undefined {
    return typeof value === "number" && Number.isFinite(value) ? value : undefined;
}

function count(value: Json, key: string): number {
    return stamp(value[key]) ?? 0;
}

/** Unknown unless both stamps exist, come from the timeline clock, and run forward. */
function duration(from: unknown, to: unknown, clock: unknown): number | undefined {
    const start = stamp(from);
    const end = stamp(to);
    if (clock !== TIMELINE_CLOCK || start === undefined || end === undefined || end < start) {
        return undefined;
    }
    return end - start;
}

function firingState(entry: Json, outcome: Json | undefined): CompactionFiring["state"] {
    switch (outcome?.kind) {
        case "published":
            if (stamp(entry.activated_at_ms) !== undefined) return "activated";
            return stamp(outcome.sequence) === undefined ? "superseded" : "pending";
        case "abandoned":
            return "abandoned";
        case "reattach_connect_failed":
            return "reattach_connect_failed";
        default:
            return "in_flight";
    }
}

function readFiring(entry: Json): CompactionFiring {
    const outcome = record(entry.outcome);
    const clock = entry.clock;
    const state = firingState(entry, outcome);
    return {
        ...(stamp(entry.firing_seq) !== undefined ? { firingSeq: stamp(entry.firing_seq) } : {}),
        source: typeof entry.source === "string" ? entry.source : "unknown",
        state,
        ...(typeof outcome?.class === "string" ? { abandonClass: outcome.class } : {}),
        executionDelayMs: duration(entry.eligible_at_ms, entry.fired_at_ms, clock),
        fireToPublishMs: duration(entry.fired_at_ms, entry.published_at_ms, clock),
        publishToActivationMs: duration(entry.published_at_ms, entry.activated_at_ms, clock),
        ...(entry.activated_by_first_fold === true ? { firstFold: true as const } : {}),
    };
}

function readCounters(statusKey: string, value: Json): CompactionCounters {
    const exact = {
        firings: count(value, "firings"),
        published: count(value, "published"),
        supersededBeforeActivation: count(value, "superseded_before_activation"),
    };
    const bestEffort = {
        validationRejected: count(value, "validation_rejected"),
        invalidated: count(value, "invalidated"),
        connectFailed: count(value, "connect_failed"),
    };
    const current = [...Object.values(exact), ...Object.values(bestEffort)];
    const previous = previousCounters.get(statusKey);
    previousCounters.set(statusKey, current);
    return {
        exact,
        bestEffort,
        resetSincePreviousRead:
            previous !== undefined &&
            current.some((value, index) => value < (previous[index] ?? 0)),
    };
}

interface RingEntry {
    clock?: number;
    decision?: string;
    action?: string;
    reason?: string;
    cache?: { read: number; write: number };
}

function readRing(value: unknown): RingEntry[] {
    if (!Array.isArray(value)) return [];
    return value.flatMap((raw) => {
        const entry = record(raw);
        if (!entry) return [];
        const clock = stamp(entry.timestamp_ms);
        const cache = record(entry.prev_response_cache);
        const read = cache && stamp(cache.cache_read_tokens);
        const write = cache && stamp(cache.cache_write_tokens);
        return [
            {
                ...(clock !== undefined ? { clock } : {}),
                ...(typeof entry.scheduler_decision === "string"
                    ? { decision: entry.scheduler_decision }
                    : {}),
                ...(typeof entry.action === "string" ? { action: entry.action } : {}),
                ...(typeof entry.materialize_reason === "string"
                    ? { reason: entry.materialize_reason }
                    : {}),
                ...(read !== undefined && write !== undefined ? { cache: { read, write } } : {}),
            },
        ];
    });
}

/** Adjacent entries with one pass clock are one request: every rerun repeats the request's `timestamp_ms`. The ring carries no other request identity, so two requests of one session stamped in the same wall millisecond read as one. */
function groupByRequest(ring: RingEntry[]): RingEntry[][] {
    const requests: RingEntry[][] = [];
    for (const entry of ring) {
        const last = requests.at(-1);
        const clock = last?.[0]?.clock;
        if (last && clock !== undefined && entry.clock === clock) last.push(entry);
        else requests.push([entry]);
    }
    return requests;
}

/** The cache sample on a request's first entry describes the response to the previous request, so it scores that request's served action. */
function cacheReadShareAfter(ring: RingEntry[]): Record<string, CacheReadShare> {
    const pooled: Record<string, { read: number; total: number; samples: number }> = {};
    const requests = groupByRequest(ring);
    for (let index = 0; index + 1 < requests.length; index += 1) {
        const action = requests[index]?.at(-1)?.action;
        const sample = requests[index + 1]?.[0]?.cache;
        if (!action || !sample || sample.read + sample.write === 0) continue;
        const slot = pooled[action] ?? { read: 0, total: 0, samples: 0 };
        slot.read += sample.read;
        slot.total += sample.read + sample.write;
        slot.samples += 1;
        pooled[action] = slot;
    }
    return Object.fromEntries(
        Object.entries(pooled).map(([action, slot]) => [
            action,
            { ratio: slot.read / slot.total, samples: slot.samples },
        ]),
    );
}

/** Longer than a firing takes. One that has no outcome by then was left behind by a daemon that stopped. */
const FIRING_MAX_AGE_MS = 60 * 60 * 1000;

/** Whether the daemon makes a summary for the session: in a wrapup, or in a firing without an outcome. */
export function summarizerRunning(status: unknown, now = Date.now()): boolean {
    const value = record(status);
    if (value?.wrapup_active === true) return true;
    const firings = record(value?.history_summarizer)?.recent_firings;
    const last = Array.isArray(firings) ? record(firings.at(-1)) : undefined;
    const firedAt = stamp(last?.fired_at_ms);
    if (!last || firedAt === undefined || now - firedAt > FIRING_MAX_AGE_MS) return false;
    return firingState(last, record(last.outcome)) === "in_flight";
}

/** `undefined` when the payload carries no summarizer timeline, so an older daemon's status renders unchanged. */
export function summarizeCompactionTiming(
    sessionId: string,
    projectRoot: string,
    status: unknown,
): CompactionTiming | undefined {
    const summarizer = record(record(status)?.history_summarizer);
    const rawFirings = summarizer?.recent_firings;
    const rawCounters = record(summarizer?.counters);
    if (!Array.isArray(rawFirings) && !rawCounters) return undefined;
    const firings = (Array.isArray(rawFirings) ? rawFirings : []).flatMap((raw) => {
        const entry = record(raw);
        return entry ? [readFiring(entry)] : [];
    });
    const counters = rawCounters
        ? readCounters(`${sessionId}\u001f${projectRoot}`, rawCounters)
        : undefined;
    // With no boundary, the next pass folds every pending publication as a first fold.
    const foldsNext = record(status)?.boundary_present === false;
    const measured = firings.filter(
        (firing) => !firing.firstFold && !(foldsNext && firing.state === "pending"),
    );
    const orderedMs = measured
        .flatMap((firing) =>
            firing.publishToActivationMs === undefined ? [] : [firing.publishToActivationMs],
        )
        .sort((a, b) => a - b);
    const ring = readRing(record(record(status)?.pass_trace)?.scheduler_history);
    const passesByReason: Record<string, number> = {};
    const requests = groupByRequest(ring);
    for (const request of requests) {
        const served = request.at(-1);
        if (!served?.action) continue;
        const key = `${served.action} ${served.reason ?? "-"}`;
        passesByReason[key] = (passesByReason[key] ?? 0) + 1;
    }
    return {
        firings,
        ...(counters ? { counters } : {}),
        publishToActivation: {
            ...(orderedMs.length > 0 ? { maxMs: orderedMs.at(-1) } : {}),
            n: orderedMs.length,
            orderedMs,
            censored: measured.filter((firing) => firing.state === "pending").length,
        },
        passesByReason,
        emergencyPasses: requests.filter((request) => request[0]?.decision === "Emergency95")
            .length,
        cacheReadShareAfter: cacheReadShareAfter(ring),
    };
}

function ms(value: number | undefined): string {
    return value === undefined ? "unknown" : `${(value / 1000).toFixed(1)}s`;
}

/** The lines both readers show; empty when nothing was recorded. */
export function formatCompactionTimingLines(timing: CompactionTiming | undefined): string[] {
    if (!timing) return [];
    const lines: string[] = [];
    const last = timing.firings.at(-1);
    if (last) {
        const state =
            last.state === "abandoned" && last.abandonClass
                ? `abandoned (${last.abandonClass})`
                : last.state === "pending"
                  ? "published, not yet activated"
                  : last.state === "superseded"
                    ? "published, superseded before activation"
                    : last.state.replaceAll("_", " ");
        lines.push(
            `- Last summary #${last.firingSeq ?? "unknown"} (${last.source.replaceAll("_", " ")}): ${state}`,
            `- Waited to start ${ms(last.executionDelayMs)}, ran ${ms(last.fireToPublishMs)}, sat unactivated ${last.state === "pending" ? "still" : ms(last.publishToActivationMs)}`,
        );
    }
    const activation = timing.publishToActivation;
    if (activation.n > 0 || activation.censored > 0) {
        lines.push(
            `- Publish to activation: max ${ms(activation.maxMs)} over ${activation.n} (${activation.orderedMs.map((value) => ms(value)).join(", ") || "none"}), ${activation.censored} pending`,
        );
    }
    const counters = timing.counters;
    if (counters) {
        const { exact, bestEffort } = counters;
        lines.push(
            `- Firings ${exact.firings}, published ${exact.published}, superseded before activation ${exact.supersededBeforeActivation}`,
            `- Best effort: validation rejected ${bestEffort.validationRejected}, invalidated ${bestEffort.invalidated}, connect failed ${bestEffort.connectFailed}`,
        );
        if (counters.resetSincePreviousRead) lines.push("- Counts reset since the last read");
    }
    const reasons = Object.entries(timing.passesByReason).sort(([a], [b]) => a.localeCompare(b));
    if (reasons.length > 0) {
        lines.push(`- Pass reasons: ${reasons.map(([key, n]) => `${key} ×${n}`).join(", ")}`);
    }
    const shares = Object.entries(timing.cacheReadShareAfter).sort(([a], [b]) =>
        a.localeCompare(b),
    );
    if (shares.length > 0) {
        lines.push(
            `- Cache read share after: ${shares.map(([action, share]) => `${action} ${(share.ratio * 100).toFixed(0)}% (${share.samples})`).join(", ")}`,
        );
    }
    return lines.length > 0 ? ["### Compaction Timing", ...lines] : [];
}
