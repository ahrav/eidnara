// Builds the report of `eidnara doctor --issue` for Pi as the command builds it, into a directory of the seat's own,
// and prints its section on the log. It takes the command's first two steps alone, `collectDiagnostics` and
// `bundleIssueReport`: nothing here asks for `gh`, so nothing can be posted. Research rig of the outside seat h397.
// Usage, with one organization's environment and its project as the working directory:
//   H397_REPORT_DIR=<dir> bun issue-report.ts <checkout>
import { join } from "node:path";

const checkout = process.argv[2] ?? "";
const directory = process.env.H397_REPORT_DIR ?? "";
if (!checkout.startsWith("/") || !directory.startsWith("/")) {
    console.error("usage: H397_REPORT_DIR=<dir> bun issue-report.ts <checkout>");
    process.exit(2);
}
const { collectDiagnostics } = await import(join(checkout, "packages/cli/src/lib/diagnostics-pi.ts"));
const { bundleIssueReport } = await import(join(checkout, "packages/cli/src/lib/logs-pi.ts"));

const report = await collectDiagnostics(process.cwd());
// As the command chooses it where one session is found: the most recent one.
const sessionFilter: string | null = report.recentSessions[0]?.sessionId ?? null;
const bundled = await bundleIssueReport(report, "The agent forgot a rule.", "A rule was not given", {
    directory,
    now: new Date(),
    sessionFilter,
    startedIn: process.cwd(),
    daemon: { storage: undefined, chain: undefined, lastFailedRun: undefined },
});
const body: string = bundled.bodyMarkdown;
const log = body.split("\n## ").find((section) => section.startsWith("Log")) ?? "(no section on the log)";
console.log(
    JSON.stringify({
        sessions: report.recentSessions.length,
        sessionFilter,
        logFile: report.logFile.path,
        bytes: Buffer.byteLength(body),
        log,
    }),
);
