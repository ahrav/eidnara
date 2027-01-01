import { type Api, calculateCost, type Model } from "@earendil-works/pi-ai";
import type { UsageRecord } from "@earendil-works/pi-coding-agent";
import { isTokenCount } from "@eidnara/opencode/shared/model-usage";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";

/** The `kind` of the usage entries that hold the daemon's summaries of a session in Pi's own totals. */
export const SUMMARY_KIND = "eidnara_summary";

const COUNTS = ["input", "output", "cache_read", "cache_write"] as const;

/**
 * What Pi's totals lack of the session's summaries, by `model_usage` of `session.status`: for each `summary` row that
 * names a model, what each of its four counts has above the sum of the usage entries among `held` with this kind, the
 * row's note, and the two parts of the row's `model` at its first `/`, as the daemon writes them. The note names the
 * session and the start of the count, the row's own `since_ms` or else `model_usage`'s, so a fork, a daemon that started
 * again and a count that began anew each find none of the entries of before. A row without `model` has no price and
 * adds nothing.
 *
 * `listed` is the model of this Pi that a row's name means, for the price alone; without one the tokens cost nothing.
 * A difference of one call has the price of that request. One that can hold several, since the row reports more calls
 * than entries stand for it, has the model's base price, and never the tier for one long request.
 *
 * Two Pi processes on one session that both read the file ahead of either's append add a difference twice. A session
 * that two projects count under one start has two rows for one note, and what the second has below the first is not
 * added.
 */
export function unbookedSummaries(
    usage: unknown,
    sessionId: string,
    held: readonly unknown[],
    listed: (model: string) => Model<Api> | undefined,
): UsageRecord[] {
    const records: UsageRecord[] = [];
    const { since_ms: since, session } = isRecord(usage) ? usage : {};
    for (const row of Array.isArray(session) ? session.filter(isRecord) : []) {
        const name = row.kind === "summary" && typeof row.model === "string" ? row.model : "";
        const slash = name.indexOf("/");
        const began = isTokenCount(row.since_ms) ? row.since_ms : since;
        const start = new Date(isTokenCount(began) ? began : Number.NaN);
        const left = COUNTS.map((count) => row[count]);
        if (slash < 1 || Number.isNaN(start.getTime()) || !left.every(isTokenCount)) continue;
        const [provider, model] = [name.slice(0, slash), name.slice(slash + 1)];
        const note = `session ${sessionId}, counted since ${start.toISOString()}`;
        let entries = 0;
        for (const entry of held) {
            if (!isRecord(entry) || entry.type !== "usage" || entry.kind !== SUMMARY_KIND) continue;
            if (entry.note !== note || entry.provider !== provider || entry.model !== model)
                continue;
            entries += 1;
            const { input, output, cacheRead, cacheWrite } = isRecord(entry.usage)
                ? entry.usage
                : {};
            for (const [at, count] of [input, output, cacheRead, cacheWrite].entries())
                left[at] -= isTokenCount(count) ? count : 0;
        }
        const [input, output, cacheRead, cacheWrite] = left.map((count) => Math.max(0, count));
        const totalTokens = input + output + cacheRead + cacheWrite;
        if (totalTokens === 0) continue;
        const cost = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };
        const spent = { input, output, cacheRead, cacheWrite, totalTokens, cost };
        const priced = listed(name);
        const isOneCall = Number(row.calls) - Number(row.unreported) - entries <= 1;
        if (priced)
            calculateCost(
                isOneCall ? priced : { ...priced, cost: { ...priced.cost, tiers: undefined } },
                spent,
            );
        records.push({ kind: SUMMARY_KIND, provider, model, usage: spent, note });
    }
    return records;
}
