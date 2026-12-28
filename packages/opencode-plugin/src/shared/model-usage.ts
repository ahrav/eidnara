/**
 * What a status says of the model calls of Eidnara's daemon and the tokens they took, by `model_usage` of
 * `session.status`: the numbers that came with the answers, since the daemon started. It names no price and adds no lines
 * up, and where nobody counted it says so in place of a zero.
 */

type Row = Record<string, unknown>;

const isRow = (value: unknown): value is Row =>
    value !== null && typeof value === "object" && !Array.isArray(value);
const isTokenCount = (value: unknown): value is number =>
    Number.isSafeInteger(value) && (value as number) >= 0;
const countOf = (value: unknown): number => (isTokenCount(value) ? value : 0);
const shown = (count: number): string => count.toLocaleString("en-US");
const some = (count: number, one: string, more: string): string =>
    `${shown(count)} ${count === 1 ? one : more}`;
const timeOf = (ms: unknown): string | undefined =>
    countOf(ms) > 0
        ? new Date(ms as number).toLocaleString(undefined, {
              dateStyle: "medium",
              timeStyle: "short",
          })
        : undefined;

/** The kinds that the daemon counts. One that a newer daemon adds stands under its own word. */
const NAMES: ReadonlyMap<string, string> = new Map([
    ["summary", "Summaries"],
    ["sorting", "Sorting of memories"],
    ["review", "Review of memories"],
]);

/** A review by the owner's recorded approval is sent past the calls that the daemon counts. */
const NO_RECORDED_REVIEW = "- Reviews under the recorded approval are not counted.";

/**
 * The tokens of `row`, or `undefined` where a count is missing or none, or nothing was written: the daemon takes no such
 * report, and a wrong number is worse than none.
 */
function tokensOf(row: Row): string | undefined {
    const { input, output, cache_read: cached, cache_write: stored } = row;
    if (![input, output, cached, stored].every(isTokenCount)) return undefined;
    const read = Number(input) + Number(cached) + Number(stored);
    if (!Number.isSafeInteger(read) || output === 0) return undefined;
    const fromCache = cached === 0 ? "" : ` (${shown(Number(cached))} of them from the cache)`;
    return `${shown(read)} tokens read${fromCache}, ${shown(Number(output))} written`;
}

/** What is said of one row: its calls, and below them how many of the answers were of no use and a start of its own. */
function linesOf(row: Row, scope: string, since: unknown): string[] {
    const { kind } = row;
    const calls = countOf(row.calls);
    if (typeof kind !== "string" || calls === 0) return [];
    // A name of the wire's own shape. Anything else could hold a line of its own.
    const name =
        NAMES.get(kind) ?? (/^[a-z_]{1,40}$/.test(kind) ? kind.replaceAll("_", " ") : "Other");
    const unreported = Math.min(countOf(row.unreported), calls);
    const refused = Math.min(countOf(row.refused), calls);
    const tokens = unreported === calls ? undefined : tokensOf(row);
    // Beside a report the counts are gone only where their sum was no exact number any more.
    const untoldTokens = unreported === calls ? "usage not reported" : "token counts not available";
    const untold =
        unreported === calls || unreported === 0
            ? ""
            : ` ${shown(unreported)} of them reported no usage.`;
    const from = row.since_ms === since ? undefined : timeOf(row.since_ms);
    return [
        `- ${name}${scope}: ${some(calls, "call", "calls")}, ${tokens ?? untoldTokens}.${untold}`,
        ...(refused === 0
            ? []
            : [`  - Answers among them that Eidnara could not use: ${shown(refused)}.`]),
        ...(from === undefined ? [] : [`  - Counted since ${from} alone.`]),
    ];
}

/**
 * Nothing where the daemon gives neither member, as one of an earlier build or one that has seen no call. The word on the
 * recorded approval stands without a row too: it says of no review that it was made.
 */
export function modelUsageLines(status: unknown): string[] {
    if (!isRow(status)) return [];
    const usage = isRow(status.model_usage) ? status.model_usage : {};
    const { since_ms: since } = usage;
    const all = (rows: unknown, scope: string): string[] =>
        (Array.isArray(rows) ? rows : [])
            .filter(isRow)
            .flatMap((row) => linesOf(row, scope, since));
    const lines = [
        ...all(usage.session, " of this session"),
        ...all(usage.project, ", for the whole project"),
    ];
    const excluded = status.recorded_review_usage_excluded === true ? [NO_RECORDED_REVIEW] : [];
    const heading = "### Model calls of Eidnara's daemon";
    if (lines.length === 0) return excluded.length === 0 ? [] : [heading, ...excluded];
    const from = timeOf(since);
    return [
        `${heading} since it started${from === undefined ? "" : `, ${from}`}`,
        ...lines,
        ...excluded,
        "- Not counted: what your harness calls itself, to read your messages for memory and for /eidnara-aug. " +
            "A call or a report can be missing, so this is no bill.",
    ];
}
