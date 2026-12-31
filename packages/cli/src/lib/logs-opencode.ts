import { tmpdir } from "node:os";
import { sanitizePublicText } from "@eidnara/opencode/shared/public-text";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import { CONFLICT_NAMES, type DiagnosticReport } from "./diagnostics-opencode";
import { hideProjectDirectories } from "./issue-projects";
import { filterLogRecords } from "./log-records";
import { hasLinesAhead, readLogTailLines } from "./log-tail";
import {
    type BundledIssueReport,
    configurationSections,
    type DaemonFacts,
    daemonSection,
    environmentSection,
    line,
    oneOf,
    type ReportLine,
    type ReportSection,
    told,
    versionOf,
    writePublicReport,
} from "./public-report";
import { type LogContent, logContent, logSection } from "./report-log";

export function sanitizeLogContent(content: string): string {
    return sanitizeDiagnosticText(content);
}

/**
 * With a session selected, only records whose first line names that session
 * survive. An untagged record cannot be attributed, and the plugin writes some
 * per-session failures without a tag, so it fails closed. Stack frames following
 * an `Error` record have no session tag and inherit that record's decision.
 */
function filterLogLinesBySession(lines: string[], sessionId: string | null): string[] {
    if (!sessionId) return lines;
    // Word boundaries prevent matching `ses_` embedded in longer identifiers.
    const sessionPattern = /\bses_[A-Za-z0-9]{8,32}\b/g;
    return filterLogRecords(lines, (firstLine) => {
        const matches = firstLine.match(sessionPattern);
        if (!matches) return false;
        return matches.every((id) => id === sessionId);
    });
}

/** A Desktop install reports no version, so absence is decided by the install kind, not the version. */
function harnessLine(report: DiagnosticReport): ReportLine {
    if (!report.opencodeInstalled) return line`- OpenCode: not installed`;
    const kind = oneOf(["cli", "desktop"], report.opencodeInstallKind);
    return line`- OpenCode: ${versionOf(report.opencodeVersion)} [${kind}]`;
}

function stateSection(report: DiagnosticReport): ReportSection {
    const { conflicts, projectOpencodeConfig: project } = report;
    const authority = oneOf(["eidnara", "native", "unresolved"], conflicts.foldAuthority.kind);
    const discovery = oneOf(["ok", "unavailable"], report.sessionDiscovery);
    const userReads = report.opencodeConfigParseError === undefined;
    const tuiReads = report.tuiConfigParseError === undefined;
    const looked = conflicts.detectionError === undefined;
    return {
        heading: line`OpenCode`,
        lines: [
            line`- installations found: ${report.opencodeInstallations.length}`,
            line`- plugin registered in a configuration that OpenCode loads: ${report.pluginRegisteredInLoadedLayers}`,
            line`- plugin registered in the user's opencode.json: ${told(report.opencodeConfigHasPlugin, userReads)}`,
            line`- plugin registered in the user's tui.json: ${told(report.tuiConfigHasPlugin, tuiReads)}`,
            line`- plugin registered in the project's opencode.json: ${told(project.hasPlugin, project.parseErrors.length === 0)}`,
            line`- the user's opencode.json reads: ${userReads}`,
            line`- the user's tui.json reads: ${tuiReads}`,
            line`- files of the project's opencode.json that do not read: ${project.parseErrors.length}`,
            line`- Eidnara enabled: ${conflicts.eidnaraEnabled ?? line`unknown`}`,
            line`- fold authority: ${authority}`,
            looked
                ? line`- OpenCode's own compaction: auto ${conflicts.nativeCompaction.auto}, prune ${conflicts.nativeCompaction.prune}`
                : line`- OpenCode's own compaction: unknown`,
            line`- conflicts looked for: ${looked}`,
            ...conflicts.found.map((name) => line`- conflict: ${oneOf(CONFLICT_NAMES, name)}`),
            line`- list of sessions: ${discovery}`,
        ],
    };
}

/** `null` where there is no log, or one that cannot be read. */
function readLog(report: DiagnosticReport, sessionFilter: string | null): LogContent | null {
    if (!report.logFile.exists) return null;
    try {
        // A log statted during diagnostics can become unreadable before bundling.
        const lines = readLogTailLines(report.logFile.path).filter((text) => text !== "");
        const ofReport = filterLogLinesBySession(lines, sessionFilter);
        return logContent(
            lines,
            ofReport,
            sessionFilter === null ? null : (session) => session === sessionFilter,
            hasLinesAhead(report.logFile.path),
        );
    } catch {
        return null;
    }
}

export async function bundleIssueReport(
    report: DiagnosticReport,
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
    const typed = (text: string, beside: string) =>
        hideProjectDirectories(
            sanitizePublicText(text, beside),
            [
                ...(options.startedIn === undefined ? [] : [options.startedIn]),
                report.projectDirectory,
                ...report.recentSessions.map((session) => session.directory),
                ...report.history_summarizerDumps.byProject.map((bucket) => bucket.directory),
            ],
            sanitizePublicText,
        );
    return writePublicReport(
        { title: typed(title, description).trim(), description: typed(description, title) },
        [
            environmentSection(report, harnessLine(report)),
            ...configurationSections(report.eidnaraConfig, report.projectConfig),
            stateSection(report),
            daemonSection(options.daemon, sessionFilter === null),
            logSection(report.logFile, readLog(report, sessionFilter)),
        ],
        {
            // Not the project, where the next `git add -A` would take the report along.
            directory: options.directory ?? tmpdir(),
            name: "eidnara-issue",
            now: options.now ?? new Date(),
        },
    );
}
