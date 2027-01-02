/**
 * What a status says of the model calls of Eidnara and the tokens they took, by `model_usage` of `session.status`: the
 * numbers that came with the answers, since the daemon started, and those of the session's summaries also from before. It names no price and adds up the rows of one kind
 * alone, and where nobody counted it says so in place of a zero.
 */

type Row = Record<string, unknown>;

const isRow = (value: unknown): value is Row =>
    value !== null && typeof value === "object" && !Array.isArray(value);
export const isTokenCount = (value: unknown): value is number =>
    Number.isSafeInteger(value) && (value as number) >= 0;
const countOf = (value: unknown): number => (isTokenCount(value) ? value : 0);
const shown = (count: number): string => count.toLocaleString("en-US");
const some = (count: number, one: string, more: string): string =>
    `${shown(count)} ${count === 1 ? one : more}`;
/** A time as each line of a status shows it. */
export const timeOf = (ms: unknown): string | undefined =>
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
    ["extraction", "Reading of messages for memory, as reported by harnesses"],
]);

/** A review by the owner's recorded approval is sent past the calls that the daemon counts. */
const NO_RECORDED_REVIEW = "- Reviews under the recorded approval are not counted.";

interface Tokens {
    readonly read: number;
    /** How many of those read came from the cache. */
    readonly cached: number;
    /** With what the model thought, as each harness counts it. So these are not the tokens that it wrote. */
    readonly output: number;
}

/** The tokens of `row`, or `undefined` where a count is missing or none: a wrong number is worse than none. */
function tokensOf(row: Row): Tokens | undefined {
    const { input, output, cache_read: cached, cache_write: stored } = row;
    if (![input, output, cached, stored].every(isTokenCount)) return undefined;
    const read = Number(input) + Number(cached) + Number(stored);
    if (!Number.isSafeInteger(read)) return undefined;
    return { read, cached: Number(cached), output: Number(output) };
}

function shownTokens({ read, cached, output }: Tokens): string {
    const fromCache = cached === 0 ? "" : ` (${shown(cached)} of them from the cache)`;
    const written = some(output, "output token", "output tokens");
    return `${shown(read)} tokens read${fromCache}, ${written}, with the model's reasoning`;
}

/** What is said of one row: its calls, and below them how many of the answers were of no use and a start of its own. */
function linesOf(row: Row, scope: string, since: unknown): string[] {
    const { kind } = row;
    const calls = countOf(row.calls);
    if (typeof kind !== "string" || calls === 0) return [];
    // A name of the wire's own shape. Anything else could hold a line of its own.
    const name =
        NAMES.get(kind) ?? (/^[a-z_]{1,40}$/.test(kind) ? kind.replaceAll("_", " ") : "Other");
    const tokens = tokensOf(row);
    // A harness fills a count that it did not get with a zero, and each call has a prompt and an answer.
    const isFilled = tokens?.read === 0 || tokens?.output === 0;
    const unreported = isFilled ? calls : Math.min(countOf(row.unreported), calls);
    const refused = Math.min(countOf(row.refused), calls);
    // Beside a report the counts are gone only where their sum was no exact number any more.
    const untoldTokens = unreported === calls ? "usage not reported" : "token counts not available";
    const counts = tokens && unreported < calls ? shownTokens(tokens) : untoldTokens;
    const untold =
        unreported === calls || unreported === 0
            ? ""
            : ` ${shown(unreported)} of them reported no usage.`;
    const began = row.since_ms === since ? undefined : timeOf(row.since_ms);
    // A count of summaries begins with the session's first and outlives the daemon. Any other that begins late lacks calls.
    const isOlder = countOf(row.since_ms) < countOf(since);
    const from =
        kind !== "summary" ? " alone" : isOlder ? ", by earlier daemons as well" : undefined;
    return [
        `- ${name}${scope}: ${some(calls, "call", "calls")}, ${counts}.${untold}`,
        ...(refused === 0
            ? []
            : [`  - Answers among them that Eidnara could not use: ${shown(refused)}.`]),
        ...(began === undefined || from === undefined
            ? []
            : [`  - Counted since ${began}${from}.`]),
    ];
}

/** The four token counts of a row, in the order in which Pi names its own: input, output, cache read, cache write. */
export const COUNTS = ["input", "output", "cache_read", "cache_write"] as const;

/**
 * One row a kind: a session has a `summary` row for each model, and a status says their sum. A row with a reported call
 * tells its counts, and the sum has counts where each such row has them. The sum has the beginning of the first row, which
 * is the earliest: the daemon gives a session's oldest count first, and a project's rows began together.
 */
function summed(rows: Row[]): Row[] {
    const sums = new Map<unknown, Row>();
    for (const row of rows) {
        const sum = sums.get(row.kind);
        if (!sum) {
            sums.set(row.kind, { ...row });
            continue;
        }
        const told = [sum, row].filter((part) => countOf(part.unreported) < countOf(part.calls));
        const isTold = told.length > 0 && told.every((part) => tokensOf(part) !== undefined);
        for (const count of COUNTS)
            sum[count] = isTold ? told.reduce((all, part) => all + Number(part[count]), 0) : null;
        for (const count of ["calls", "unreported", "refused"])
            sum[count] = countOf(sum[count]) + countOf(row[count]);
    }
    return [...sums.values()];
}

/**
 * Nothing where the daemon gives neither member, as one of an earlier build or one that has seen no call. The word on the
 * recorded approval stands without a row too: it says of no review that it was made. Without `isProjectKnown` the rows
 * of the project are left out: the daemon was asked for a folder that need not be the session's.
 */
export function modelUsageLines(status: unknown, isProjectKnown: boolean): string[] {
    if (!isRow(status)) return [];
    const usage = isRow(status.model_usage) ? status.model_usage : {};
    const { since_ms: since } = usage;
    const all = (rows: unknown, scope: string): string[] =>
        summed((Array.isArray(rows) ? rows : []).filter(isRow)).flatMap((row) =>
            linesOf(row, scope, since),
        );
    const lines = [
        ...(usage.session_unread === true
            ? [
                  "- Summaries of this session: some can be missing here, since their store did not answer.",
              ]
            : []),
        ...all(usage.session, " of this session"),
        ...(isProjectKnown ? all(usage.project, ", for the whole project") : []),
    ];
    const excluded = status.recorded_review_usage_excluded === true ? [NO_RECORDED_REVIEW] : [];
    const heading = "### Model calls of Eidnara";
    if (lines.length === 0) return excluded.length === 0 ? [] : [heading, ...excluded];
    const from = timeOf(since);
    return [
        `${heading} since its daemon started${from === undefined ? "" : `, ${from}`}`,
        ...lines,
        ...excluded,
        "- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more " +
            "than one request, since a harness tries a failed request again, and a call or a report can be missing, so " +
            "this is no bill.",
    ];
}
