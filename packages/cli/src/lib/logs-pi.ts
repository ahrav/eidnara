import { tmpdir } from "node:os";
import { dirname } from "node:path";

import { type PiDiagnosticReport, sanitizeString } from "./diagnostics-pi";
import { hideProjectDirectories } from "./issue-projects";
import { filterLogRecords } from "./log-records";
import { readLogTailLines } from "./log-tail";
import {
    type BundledIssueReport,
    configurationSections,
    type DaemonFacts,
    daemonSection,
    environmentSection,
    line,
    logSection,
    oneOf,
    type ReportLine,
    type ReportSection,
    told,
    versionOf,
    writePublicReport,
} from "./public-report";

const TAG_PATTERN = /\[eidnara\]\[([^\]]+)\]/g;

/**
 * Tags that belong to no session and survive every session filter.
 * `[eidnara][pi]` and `[eidnara][pi-status]` are not listed: the plugin writes
 * per-session command output under them, so they fail closed with the
 * session-tagged records.
 */
const NON_SESSION_TAGS: ReadonlySet<string> = new Set(["global"]);

/**
 * A record survives only when it carries tags and every tag is the picked
 * session or a non-session tag. An untagged record cannot be attributed, and
 * the plugin writes some per-session failures without a tag, so it fails
 * closed. `sessionId` may end with `_<uuid>` because log tags carry the bare
 * id while a session file name carries a timestamp prefix. Continuation lines
 * keep the preceding record's decision.
 */
function filterLogLinesBySession(lines: string[], sessionId: string | null): string[] {
    if (!sessionId) return lines;
    const isWanted = (tag: string) =>
        tag === sessionId || sessionId.endsWith(`_${tag}`) || NON_SESSION_TAGS.has(tag);
    return filterLogRecords(lines, (firstLine) => {
        const tags = [...firstLine.matchAll(TAG_PATTERN)].map((match) => match[1] ?? "");
        return tags.length > 0 && tags.every(isWanted);
    });
}

/** The plugin writes the directory of each start, also of one too long ago for the list of sessions. */
const STARTED_IN_PATTERN = /\bharness=pi \| project=\S* \| dir=(.+)$/;

/** The directories that the title and the description can name. */
function projectDirectories(report: PiDiagnosticReport, logLines: readonly string[]): string[] {
    const started = logLines.flatMap((text) => STARTED_IN_PATTERN.exec(text)?.[1] ?? []);
    return [
        dirname(dirname(report.configPaths.projectConfig)),
        ...report.recentSessions.map((session) => session.directory),
        ...report.history_summarizerDumps.byProject.map((bucket) => bucket.directory),
        ...new Set(started),
    ];
}

/** `null` where there is no log, or one that cannot be read. */
function readLog(report: PiDiagnosticReport): string[] | null {
    if (!report.logFile.exists) return null;
    try {
        return readLogTailLines(report.logFile.path).filter((text) => text !== "");
    } catch {
        return null;
    }
}

function harnessLine(report: PiDiagnosticReport): ReportLine {
    return report.piInstalled
        ? line`- Pi: ${versionOf(report.piVersion)}`
        : line`- Pi: not installed`;
}

function stateSection(report: PiDiagnosticReport): ReportSection {
    const { settings } = report;
    const reads = settings.parseError === undefined;
    return {
        heading: line`Pi`,
        lines: [
            line`- settings.json exists: ${settings.exists}`,
            line`- settings.json reads: ${reads}`,
            line`- a package of Eidnara that loads: ${told(settings.hasEidnaraPackage, reads)}`,
            line`- other packages: ${reads ? report.conflicts.otherPiExtensions.length : line`unknown`}`,
            line`- configuration files that were loaded: ${report.loadedConfigPaths.length}`,
            line`- warnings of the configuration: ${report.loadWarnings.length}`,
            line`- list of sessions: ${oneOf(["ok", "partial", "unavailable"], report.sessionDiscovery)}`,
        ],
    };
}

export async function bundleIssueReport(
    report: PiDiagnosticReport,
    description: string,
    title: string,
    options: {
        readonly daemon: DaemonFacts;
        readonly sessionFilter?: string | null;
        /** Where the report was asked for. `report` can be of another project. */
        readonly startedIn?: string;
        readonly directory?: string;
        readonly now?: Date;
    },
): Promise<BundledIssueReport> {
    const sessionFilter = options.sessionFilter ?? null;
    const lines = readLog(report);
    const directories = [
        ...(options.startedIn === undefined ? [] : [options.startedIn]),
        ...projectDirectories(report, lines ?? []),
    ];
    const typed = (text: string) =>
        hideProjectDirectories(sanitizeString(text), directories, sanitizeString);
    const counts = lines && {
        read: lines.length,
        ofReport: filterLogLinesBySession(lines, sessionFilter).length,
    };
    return writePublicReport(
        { title: `[pi] ${typed(title)}`, description: typed(description) },
        [
            environmentSection(report, harnessLine(report)),
            ...configurationSections(report.userConfig, report.projectConfig),
            stateSection(report),
            daemonSection(options.daemon, sessionFilter === null),
            logSection(report.logFile, counts),
        ],
        {
            // Not the project, where the next `git add -A` would take the report along.
            directory: options.directory ?? tmpdir(),
            name: "eidnara-pi-issue",
            now: options.now ?? new Date(),
        },
    );
}
