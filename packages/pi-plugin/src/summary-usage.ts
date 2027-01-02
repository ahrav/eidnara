import { type Api, calculateCost, type Model, type Usage } from "@earendil-works/pi-ai";
import type { UsageRecord } from "@earendil-works/pi-coding-agent";
import { COUNTS, isTokenCount } from "@eidnara/opencode/shared/model-usage";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";

/** The `kind` of the usage entries that hold the daemon's summaries of a session in Pi's own totals. */
export const SUMMARY_KIND = "eidnara_summary";
/** What an entry names for the row whose models the daemon does not name. Its note says so too, and no price is looked up. */
const UNNAMED = "eidnara/unnamed-model";

/**
 * A copy of `usage` with a cost that Pi's totals can add, which read `cost.total` unasked: its own where that total is
 * a sum, else the price that Pi lists for `model`, and no cost where Pi lists none or lists the model without rates.
 */
export function withCost(
    usage: Omit<Usage, "cost"> & { cost?: Usage["cost"] },
    model?: Model<Api>,
): Usage {
    const none = { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 };
    const isSum = (total?: number) => Number.isFinite(total) && (total ?? -1) >= 0;
    if (isSum(usage.cost?.total)) return { ...usage, cost: { ...none, ...usage.cost } };
    const spent = { ...usage, cost: { ...none } };
    // An extension can list a model without rates.
    if (model?.cost) calculateCost(model, spent);
    return isSum(spent.cost.total) ? spent : { ...usage, cost: none };
}

/**
 * What Pi's totals lack of the session's summaries, by `model_usage` of `session.status`: for each `summary` row, what
 * each of its four counts has above the sum of the usage entries among `held` with this kind, the row's note, and the
 * two parts of the row's `model` at its first `/`, as the daemon writes them. The note names the session and the start
 * of the count, the row's own `since_ms`, which no other count of the session's id has: a fork, another project that
 * the session went on in and a count that began anew each find none of the entries of another.
 *
 * `listed` is the model of this Pi that a row's name means, for the price alone; without one the tokens cost nothing.
 * A difference of one call has the price of that request. One that can hold several, since the row reports more calls
 * than entries stand for it, has the model's base price, and never the tier for one long request. So has one call
 * behind an entry that held several: what an entry held is not on file.
 *
 * Two Pi processes on one session that both read the file ahead of either's append add a difference twice.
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
        const { kind, model: told = UNNAMED } = row;
        const name = kind === "summary" && typeof told === "string" ? told : "";
        const slash = name.indexOf("/");
        const began = isTokenCount(row.since_ms) ? row.since_ms : since;
        const start = new Date(isTokenCount(began) ? began : Number.NaN);
        const left = COUNTS.map((count) => row[count]);
        if (slash < 1 || Number.isNaN(start.getTime()) || !left.every(isTokenCount)) continue;
        const [provider, model] = [name.slice(0, slash), name.slice(slash + 1)];
        const isNamed = row.model !== undefined;
        const note = `session ${sessionId}, counted since ${start.toISOString()}${isNamed ? "" : ", models not named"}`;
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
        const priced = isNamed ? listed(name) : undefined;
        const isOneCall = Number(row.calls) - Number(row.unreported) - entries <= 1;
        const rates =
            isOneCall || !priced
                ? priced
                : { ...priced, cost: { ...priced.cost, tiers: undefined } };
        const spent = withCost({ input, output, cacheRead, cacheWrite, totalTokens }, rates);
        records.push({ kind: SUMMARY_KIND, provider, model, usage: spent, note });
    }
    return records;
}
