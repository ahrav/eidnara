import {
    type FactFields,
    type LogFactKind,
    type LoggedFact,
    readFact,
} from "@eidnara/opencode/shared/log-facts";

import { EXCLUDE_SESSION_RECORDS } from "./log-records";
import {
    type Fact,
    line,
    listed,
    type OwnName,
    type ReportLine,
    type ReportSection,
} from "./public-report";

/** How many facts a report tells one by one: the newest. */
const LAST_FACTS = 40;
/** How many groups of facts it tells: those with the newest facts. */
const MAX_GROUPS = 60;

/** What a report takes from the lines of a log. */
export interface LogContent {
    readonly read: number;
    readonly facts: readonly LoggedFact[];
    /** How many lines of the report's sessions hold no fact, as every line of an earlier version. */
    readonly others: number;
    /** Whether the log holds lines ahead of those that were read. */
    readonly hasLinesAhead: boolean;
    /** Whether a line of the report's one session was read; `null` where the report is on all sessions. */
    readonly holdsItsSession: boolean | null;
}

/** The tags of a line of the log: a session each, or the word for the whole process. */
const TAG = /\[eidnara\]\[([^\]]+)\]/g;

/**
 * The kinds that tell of the process and of no session. A fact of any other kind without a session is of one that its
 * writer did not name, and can be another than the report's.
 */
const OF_THE_PROCESS: ReadonlySet<LogFactKind> = new Set([
    "configuration",
    "fold_authority",
    "start_refused",
    "connection_let_go",
]);

/**
 * `ofReport` holds those of `lines` that the report is on, and `isOfReport` says it of the session that a fact is tagged
 * with; `null` where the report is on all sessions. `hasLinesAhead` says that the log is longer than what `lines` holds.
 */
export function logContent(
    lines: readonly string[],
    ofReport: readonly string[],
    isOfReport: ((session: string) => boolean) | null,
    hasLinesAhead = false,
): LogContent {
    return {
        read: lines.length,
        hasLinesAhead,
        // A report that leaves every session out has none of its own.
        holdsItsSession:
            isOfReport === null || isOfReport(EXCLUDE_SESSION_RECORDS)
                ? null
                : ofReport.some((text) =>
                      [...text.matchAll(TAG)].some(([, tag]) => isOfReport(tag ?? "")),
                  ),
        facts: lines
            .flatMap((text) => readFact(text) ?? [])
            .filter(
                ({ session, kind }) =>
                    isOfReport === null ||
                    (session === undefined ? OF_THE_PROCESS.has(kind) : isOfReport(session)),
            )
            // Each process that shares the log stamps a line when it is written and appends it with the next batch.
            .sort((one, other) => one.at.getTime() - other.at.getTime()),
        others: ofReport.filter((text) => readFact(text) === undefined).length,
    };
}

/** A time to the minute, written anew from the instant. */
function minute(at: Date): ReportLine {
    const two = (value: number) => (value < 10 ? line`0${value}` : line`${value}`);
    const day = line`${at.getUTCFullYear()}-${two(at.getUTCMonth() + 1)}-${two(at.getUTCDate())}`;
    return line`${day} ${two(at.getUTCHours())}:${two(at.getUTCMinutes())}`;
}

/** The kinds and the names of the fields stand in `LOG_FACTS`, and so does each text among the values. */
function told(kind: string, fields: FactFields): ReportLine {
    const values = Object.entries(fields).map(
        ([name, value]) => line`${name as OwnName} ${value as Fact}`,
    );
    return listed([line`${kind as OwnName}`, ...values]);
}

/** Facts that differ in their numbers and in their session alone. */
interface Group {
    readonly said: ReportLine;
    readonly first: Date;
    last: Date;
    count: number;
    /** The largest of each number. */
    most: Record<string, number>;
}

function groupsOf(facts: readonly LoggedFact[]): Group[] {
    const groups = new Map<string, Group>();
    for (const { at, kind, fields } of facts) {
        const isNumber = ([, value]: [string, unknown]) => typeof value === "number";
        const entries = Object.entries(fields);
        const numbers = Object.fromEntries(entries.filter(isNumber)) as Record<string, number>;
        const said = told(kind, Object.fromEntries(entries.filter((entry) => !isNumber(entry))));
        const group = groups.get(said) ?? { said, first: at, last: at, count: 0, most: {} };
        group.last = at;
        group.count += 1;
        for (const [name, value] of Object.entries(numbers))
            group.most[name] = Math.max(value, group.most[name] ?? value);
        // The group with the newest fact stands last.
        groups.delete(said);
        groups.set(said, group);
    }
    return [...groups.values()];
}

function groupLine({ said, first, last, count, most }: Group): ReportLine {
    const when =
        count === 1
            ? line`once, ${minute(last)}`
            : line`${count} times, ${minute(first)} to ${minute(last)}`;
    const numbers = Object.entries(most).map(
        ([name, value]) => line`${name as OwnName} ${value} at most`,
    );
    return line`- ${said}: ${listed([when, ...numbers])}`;
}

function factLines(facts: readonly LoggedFact[]): ReportLine[] {
    if (facts.length === 0) return [];
    const groups = groupsOf(facts);
    const left = groups.length - MAX_GROUPS;
    const numbers = new Map<string, number>();
    const last = facts.slice(-LAST_FACTS).map(({ at, session, kind, fields }) => {
        if (session === undefined) return line`- ${minute(at)}: ${told(kind, fields)}`;
        const number = numbers.get(session) ?? numbers.size + 1;
        numbers.set(session, number);
        return line`- ${minute(at)}, session ${number}: ${told(kind, fields)}`;
    });
    return [
        line``,
        line`What stands in it, by kind, in UTC:`,
        ...(left > 0 ? [line`- kinds that are left out here, all of them older: ${left}`] : []),
        ...groups.slice(-MAX_GROUPS).map(groupLine),
        line``,
        line`The last ${last.length} of these in their order:`,
        ...last,
    ];
}

/** `content` is `null` where the log cannot be read. Its size is left out then: it can be that of no log. */
export function logSection(
    log: { readonly exists: boolean; readonly sizeKb: number },
    content: LogContent | null,
): ReportSection {
    const heading = line`Log`;
    if (!log.exists) return { heading, lines: [line`- no file`] };
    if (content === null) return { heading, lines: [line`- a file that cannot be read`] };
    return {
        heading,
        lines: [
            line`- a file of ${log.sizeKb} KB`,
            line`- lines read from its end: ${content.read}`,
            ...(content.hasLinesAhead
                ? [line`- older lines stand ahead of these in the log and were not read`]
                : []),
            line`- ${content.others} lines of free text, as each line of an earlier version is, are not in this report`,
            ...(content.holdsItsSession === false
                ? [line`- no line of the session of this report stands among those that were read`]
                : []),
            ...factLines(content.facts),
        ],
    };
}
