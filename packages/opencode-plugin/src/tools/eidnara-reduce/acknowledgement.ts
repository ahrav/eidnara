import { EIDNARA_REDUCE_USER_TEXT_NOTE } from "./constants";

function formatRawDrop(rawDrop: string): string {
    return rawDrop
        .trim()
        .split(",")
        .map((token) => {
            const trimmed = token.trim();
            return /^\d+$/.test(trimmed) ? `§${trimmed}§` : trimmed;
        })
        .join(", ");
}

/** Consecutive tag numbers collapse into one `§a§-§b§` range so a large drop stays short. */
function formatAcceptedTags(accepted: readonly number[]): string {
    const sorted = [...new Set(accepted)].sort((a, b) => a - b);
    const runs: string[] = [];
    let index = 0;
    while (index < sorted.length) {
        const start = sorted[index] as number;
        let end = start;
        while (index + 1 < sorted.length && sorted[index + 1] === end + 1) {
            index += 1;
            end = sorted[index] as number;
        }
        runs.push(start === end ? `§${start}§` : `§${start}§-§${end}§`);
        index += 1;
    }
    return runs.join(", ");
}

function tagNumberList(record: Record<string, unknown>, key: string): number[] | undefined {
    const value = record[key];
    return Array.isArray(value)
        ? value.filter((entry): entry is number => typeof entry === "number")
        : undefined;
}

/**
 * The answer to an accepted `agent_drops.append`, for the OpenCode and the Pi tool. A daemon that
 * reports the accepted tags is authoritative; the raw request is echoed only when the response
 * carries no such list.
 */
export function acknowledgeReduce(record: Record<string, unknown>, rawDrop: string): string {
    const queued = typeof record.queued === "number" ? record.queued : 0;
    const accepted = tagNumberList(record, "accepted");
    const alreadyQueued = tagNumberList(record, "already_queued") ?? [];
    const unknown = tagNumberList(record, "unknown") ?? [];
    if (queued <= 0) {
        return unknown.length > 0
            ? `All known requested tags were already queued or processed. No new action is needed. Tags ${unknown.join(", ")} not found.`
            : "All requested tags were already queued or processed. No new action is needed.";
    }
    if (accepted === undefined) {
        return `Queued: drop ${formatRawDrop(rawDrop)}. ${EIDNARA_REDUCE_USER_TEXT_NOTE}`;
    }
    const details: string[] = [];
    if (alreadyQueued.length > 0) details.push(`tags ${alreadyQueued.join(", ")} already queued`);
    if (unknown.length > 0) details.push(`tags ${unknown.join(", ")} not found`);
    const pendingBefore = new Set(alreadyQueued);
    const newlyQueued = accepted.filter((tag) => !pendingBefore.has(tag));
    const targets = formatAcceptedTags(newlyQueued.length > 0 ? newlyQueued : accepted);
    return `Queued: ${[`drop ${targets}`, ...details].join("; ")}. ${EIDNARA_REDUCE_USER_TEXT_NOTE}`;
}
