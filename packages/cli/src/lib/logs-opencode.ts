import { tmpdir } from "node:os";
import { join } from "node:path";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import {
    type DiagnosticReport,
    describeProbeText,
    renderDiagnosticsMarkdown,
} from "./diagnostics-opencode";
import { writeNewFile } from "./fs-utils";
import { scopeDumpBucketsToSession } from "./history_summarizer-dumps";
import { capBodyToGithubLimit, codeFenceFor, extractRecentErrors } from "./issue-body";
import { hideProjectDirectories } from "./issue-projects";
import { filterLogRecords } from "./log-records";
import { readLogTailLines } from "./log-tail";

/**
 *
 *      twice.
 */
export function sanitizeLogContent(content: string): string {
    return sanitizeDiagnosticText(content);
}

/**
 * A Desktop install reports no version, so absence is decided by the install kind, not the version.
 * The version text is external process output and is sanitized like any other probe result.
 */
function describeOpenCodeInstall(report: DiagnosticReport): string {
    if (!report.opencodeInstalled) return "not installed";
    const version = report.opencodeVersion ? describeProbeText(report.opencodeVersion) : null;
    return `${version ?? "unknown version"} [${report.opencodeInstallKind}]`;
}

function formatTimestamp(date: Date): string {
    const pad = (value: number) => String(value).padStart(2, "0");
    return [
        String(date.getFullYear()),
        pad(date.getMonth() + 1),
        pad(date.getDate()),
        "-",
        pad(date.getHours()),
        pad(date.getMinutes()),
        pad(date.getSeconds()),
    ].join("");
}

export interface BundledIssueReport {
    path: string;
    /** The title for the public issue. */
    title: string;
    bodyMarkdown: string;
}

/**
 * With a session selected, only records whose first line names that session
 * survive. An untagged record cannot be attributed, and the plugin writes some
 * per-session failures without a tag, so it fails closed rather than into the
 * bundle. Stack frames following an `Error` record have no session tag and
 * inherit that record's decision.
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

function scopeReportToSession(
    report: DiagnosticReport,
    sessionId: string | null,
): DiagnosticReport {
    if (!sessionId) return report;
    return {
        ...report,
        recentSessions: report.recentSessions.filter((session) => session.sessionId === sessionId),
        history_summarizerDumps: {
            ...report.history_summarizerDumps,
            byProject: scopeDumpBucketsToSession(
                report.history_summarizerDumps.byProject,
                sessionId,
            ),
        },
    };
}

/**
 * `summarizerFailure` is what `eidnara doctor` says of the summarizer's models; `undefined` where the daemon named none.
 * The daemon tells it of all sessions together, so only a report on all of them holds it.
 */
export async function bundleIssueReport(
    report: DiagnosticReport,
    description: string,
    title: string,
    sessionFilter: string | null = null,
    summarizerFailure?: string,
    // Not the project, where the next `git add -A` would take the report along.
    directory: string = tmpdir(),
): Promise<BundledIssueReport> {
    const LOG_TAIL_LINES = 400;
    const hideProjects = (text: string) =>
        hideProjectDirectories(
            text,
            [
                report.projectDirectory,
                ...report.recentSessions.map((session) => session.directory),
                ...report.history_summarizerDumps.byProject.map((bucket) => bucket.directory),
            ],
            sanitizeDiagnosticText,
        );
    const scopedReport = scopeReportToSession(report, sessionFilter);
    // A log statted during diagnostics can become unreadable before bundling.
    let allLogLines: string[] = [];
    let logReadError: string | null = null;
    if (report.logFile.exists) {
        try {
            allLogLines = readLogTailLines(report.logFile.path);
        } catch (error) {
            logReadError = sanitizeDiagnosticText(
                error instanceof Error ? error.message : String(error),
            );
        }
    }
    const logLines = filterLogLinesBySession(allLogLines, sessionFilter);
    const recentLog = sanitizeLogContent(logLines.slice(-LOG_TAIL_LINES).join("\n")).trim();

    // The 4,000-line window includes errors outside the 400-line log tail.
    const errorScanWindow = sanitizeLogContent(logLines.slice(-4000).join("\n"));
    const recentErrorLines = extractRecentErrors(errorScanWindow, 20);

    const sanitizedUserConfigPath = sanitizeDiagnosticText(report.eidnaraConfig.path);
    const sanitizedProjectConfigPath = sanitizeDiagnosticText(report.projectConfig.path);
    const sanitizedDescription = sanitizeDiagnosticText(description);
    const sanitizedTitle = sanitizeDiagnosticText(title).trim();
    const errorBlock = recentErrorLines.join("\n");
    const fence = codeFenceFor(errorBlock, recentLog);

    const rawBodyMarkdown = [
        ...(sanitizedTitle ? ["## Title", sanitizedTitle, ""] : []),
        "## Description",
        sanitizedDescription,
        "",
        "## Environment",
        `- Plugin: v${report.pluginVersion}`,
        `- OS: ${report.platform} ${report.arch}`,
        `- Node: ${report.nodeVersion}`,
        `- OpenCode: ${describeOpenCodeInstall(report)}`,
        "",
        "## Configuration",
        `User config from \`${sanitizedUserConfigPath}\`${report.eidnaraConfig.exists ? "" : " (missing)"}`,
        `Project config from \`${sanitizedProjectConfigPath}\`${report.projectConfig.exists ? "" : " (missing)"}`,
        "Sanitized flags for both tiers are listed under Diagnostics.",
        "",
        "## Diagnostics",
        renderDiagnosticsMarkdown(scopedReport),
        "",
        "## Summarizer",
        sessionFilter !== null
            ? "_Left out: the daemon's report covers every session, and this one does not. `/eidnara-status` in a session says why it has no summary._"
            : summarizerFailure === undefined
              ? "_Nothing to tell: the daemon names no failed model or gave no report, `host.connection_file` names a daemon that the doctor does not ask, or the configuration names no model to summarize with._"
              : sanitizeDiagnosticText(summarizerFailure),
        "",
        "## Recent errors (last 20, sanitized)",
        recentErrorLines.length === 0
            ? "_No error-shaped log lines found in recent history._"
            : [fence, errorBlock, fence].join("\n"),
        "",
        `## Log (last ${LOG_TAIL_LINES} lines, sanitized)`,
        ...(logReadError ? [`_Log could not be read: ${logReadError}_`] : []),
        fence,
        recentLog || "<no log output>",
        fence,
    ].join("\n");

    const bodyMarkdown = capBodyToGithubLimit(hideProjects(rawBodyMarkdown));

    const path = writeNewFile(
        join(directory, `eidnara-issue-${formatTimestamp(new Date())}`),
        `${bodyMarkdown}\n`,
    );
    return { path, title: hideProjects(sanitizedTitle), bodyMarkdown };
}
