import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { plain } from "@eidnara/opencode/testing/plain";
import { NO_SETTINGS } from "./configuration-tier";
import { type PiDiagnosticReport, piSessionIdFromFileName } from "./diagnostics-pi";
import { bundleIssueReport } from "./logs-pi";

const tempRoots: string[] = [];

function makeTempRoot(): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-logs-"));
    tempRoots.push(root);
    return root;
}

afterEach(() => {
    for (const root of tempRoots.splice(0)) {
        rmSync(root, { recursive: true, force: true });
    }
});

function reportWithLog(logPath: string): PiDiagnosticReport {
    return {
        timestamp: "2026-07-07T12:00:00.000Z",
        platform: "linux",
        arch: "x64",
        nodeVersion: "v24.0.0",
        pluginVersion: "0.1.0",
        piInstalled: false,
        piPath: null,
        piVersion: null,
        settings: {
            path: "/x/settings.json",
            exists: false,
            hasEidnaraPackage: false,
            packages: [],
        },
        configPaths: {
            agentDir: "/x/agent",
            userConfig: "/x/user.jsonc",
            projectConfig: "/x/p.jsonc",
        },
        userConfig: { path: "/x/user.jsonc", exists: false, shown: NO_SETTINGS, flags: {} },
        projectConfig: { path: "/x/p.jsonc", exists: false, shown: NO_SETTINGS, flags: {} },
        loadedConfigPaths: [],
        loadWarnings: [],
        conflicts: { knownConflicts: [], otherPiExtensions: [] },
        logFile: { path: logPath, exists: true, sizeKb: 0 },
        recentSessions: [],
        sessionDiscovery: "ok",
        history_summarizerDumps: {
            byProject: [],
            legacyDumps: { dir: "/x/legacy", count: 0, recent: [] },
        },
    };
}

describe("bundleIssueReport log read failures", () => {
    it("reports an unreadable log instead of aborting the bundle", async () => {
        const root = makeTempRoot();
        const logDir = join(root, "eidnara.log");
        mkdirSync(logDir);

        const { bodyMarkdown } = await bundleIssueReport(reportWithLog(logDir), "desc", "title", {
            daemon: { chain: [] },
            directory: root,
        });

        expect(bodyMarkdown).toContain("## Log\n- a file that cannot be read\n");
    });
});

describe("bundleIssueReport environment line", () => {
    it("distinguishes an installed Pi without a version from an absent Pi", async () => {
        const root = makeTempRoot();
        const absent = reportWithLog(join(root, "missing.log"));
        const options = { daemon: { chain: [] }, directory: root };
        const lines = async (report: PiDiagnosticReport) =>
            (await bundleIssueReport(report, "desc", "title", options)).bodyMarkdown.split("\n");

        expect(await lines(absent)).toContain("- Pi: not installed");
        expect(await lines({ ...absent, piInstalled: true, piPath: "/usr/bin/pi" })).toContain(
            "- Pi: unknown version",
        );
    });
});

describe("bundleIssueReport title and description", () => {
    it("masks a secret and the directory of each project that the report or the log knows", async () => {
        const root = makeTempRoot();
        const logPath = join(root, "eidnara.log");
        // Each has a `.git` of its own, so no checkout that this machine has around them is their project.
        const [bluebird, redwing, longAgo] = ["bluebird", "redwing", "long-ago"].map((name) => {
            const project = join(root, "acme", name);
            mkdirSync(join(project, ".git"), { recursive: true });
            return project;
        }) as [string, string, string];
        writeFileSync(
            logPath,
            `[2026-07-07T12:00:00.000Z] [eidnara][global] loaded | harness=pi | project=git:abc | dir=${longAgo}\n`,
        );
        const base = reportWithLog(logPath);
        const report: PiDiagnosticReport = {
            ...base,
            configPaths: {
                ...base.configPaths,
                projectConfig: `${bluebird}/.eidnara/eidnara.jsonc`,
            },
            recentSessions: [{ sessionId: "s", directory: redwing, lastActiveAt: base.timestamp }],
        };

        const bundled = await bundleIssueReport(
            report,
            plain(
                `It fails in ${bluebird} and ${longAgo} with max_tokens¦: 4096\nIt had token¦=abc123x for bob\n\nThe end`,
            ),
            // Only the description names it.
            `In ${redwing} with abc123x`,
            { daemon: { chain: [] }, directory: root },
        );

        expect(bundled.bodyMarkdown).toStartWith(
            plain(
                "## Title\n[pi] In [project 2] with <REDACTED>\n\n## Description\nIt fails in [project] and [project 3] with max_tokens¦: 4096\nIt had token¦=<REDACTED>\n\nThe end\n\nCut out of the title and the description, each from the sign of a secret on: 2.\n",
            ),
        );
        expect(bundled.bodyMarkdown).not.toContain("acme");
    });
});

describe("bundleIssueReport file naming", () => {
    it("does not overwrite a bundle written in the same second and creates each bundle owner-only", async () => {
        const root = makeTempRoot();
        const logPath = join(root, "eidnara.log");
        writeFileSync(logPath, "[2026-07-07T12:00:00.000Z] one\n");
        const now = new Date(2026, 6, 7, 12, 0, 0);

        const first = await bundleIssueReport(reportWithLog(logPath), "first", "t", {
            daemon: { chain: [] },
            directory: root,
            now,
        });
        const second = await bundleIssueReport(reportWithLog(logPath), "second", "t", {
            daemon: { chain: [] },
            directory: root,
            now,
        });

        expect(first.path).toBe(join(root, "eidnara-pi-issue-20260707-120000.md"));
        expect(second.path).toBe(join(root, "eidnara-pi-issue-20260707-120000-2.md"));
        expect(readFileSync(first.path, "utf-8")).toContain("first");
        expect(readFileSync(second.path, "utf-8")).toContain("second");
        if (process.platform !== "win32") {
            expect(statSync(first.path).mode & 0o777).toBe(0o600);
            expect(statSync(second.path).mode & 0o777).toBe(0o600);
        }
    });
});

const SELECTED = "019fdade-87e3-7657-9ce7-65bee79b08e3";
const OTHER_UUID = "019fdade-0000-7657-9ce7-65bee79b08e3";
const OTHER_CUSTOM = "my_session";

/** How many lines of `log`, which holds no fact, a report on `sessionFilter` counts. */
async function linesOfReport(log: string, sessionFilter: string | null): Promise<number> {
    const root = makeTempRoot();
    const logPath = join(root, "eidnara.log");
    writeFileSync(logPath, log);
    const { bodyMarkdown } = await bundleIssueReport(reportWithLog(logPath), "desc", "title", {
        daemon: { chain: [] },
        directory: root,
        sessionFilter,
    });
    return Number(/- (\d+) lines of free text/.exec(bodyMarkdown)?.[1]);
}

describe("bundleIssueReport session filtering by tag class", () => {
    const record = (tag: string, text = "text") => `[2026-05-11T12:00:00.000Z] ${tag}${text}`;

    it("takes the selected session and the global label; no other tag and no untagged record", async () => {
        for (const [tag, count] of [
            [`[eidnara][${SELECTED}] `, 1],
            ["[eidnara][global] ", 1],
            [`[eidnara][${OTHER_UUID}] `, 0],
            [`[eidnara][${OTHER_CUSTOM}] `, 0],
            // The plugin writes the output of a session's commands under these two.
            ["[eidnara][pi-status] ", 0],
            ["[eidnara][pi] ", 0],
            ["[eidnara][pi-session-1a2b3c4d] ", 0],
            ["", 0],
        ] as const) {
            expect(await linesOfReport(`${record(tag)}\n`, SELECTED), tag).toBe(count);
            expect(await linesOfReport(`${record(tag)}\n`, null), tag).toBe(1);
        }
    });

    it("compares the tag whole: no fact and no line of `notes` stands in a report on `work_notes`", async () => {
        const root = makeTempRoot();
        const logPath = join(root, "eidnara.log");
        const mine = "[eidnara][work_notes] ";
        const others = ["[eidnara][notes] ", "[eidnara][my_work_notes] ", "[eidnara][work] "];
        writeFileSync(
            logPath,
            [
                record(mine, 'fact error {"class":"TypeError"}'),
                record(mine),
                ...others.flatMap((tag) => [
                    record(tag, 'fact error {"class":"RangeError"}'),
                    record(tag),
                    "its next line",
                ]),
            ].join("\n"),
        );
        // The doctor names a session by its file, without the time ahead of the id.
        const sessionFilter = piSessionIdFromFileName("2026-05-11T12-00-00-000Z_work_notes.jsonl");
        const { bodyMarkdown } = await bundleIssueReport(reportWithLog(logPath), "desc", "title", {
            daemon: { chain: [] },
            directory: root,
            sessionFilter,
        });
        expect(bodyMarkdown).toContain("- lines read from its end: 11\n- 1 lines of free text");
        expect(bodyMarkdown).toContain("\n- error, class TypeError: once, 2026-05-11 12:00\n");
        expect(bodyMarkdown).toContain(", session 1: error, class TypeError\n");
        expect(bodyMarkdown).not.toContain("RangeError");
    });

    it("takes the untagged lines behind a record with it, and none ahead of the first", async () => {
        const log = [
            "    at leading-fragment-frame (/work/b/file.ts:1:1)",
            record(`[eidnara][${OTHER_UUID}] `, "failed: boom"),
            "Error: boom",
            record(`[eidnara][${SELECTED}] `, "failed: mine"),
            "Error: mine",
            "    at selected-session-frame (/work/a/file.ts:1:1)",
            record("", "untagged record"),
            "    continuation of the untagged record",
        ].join("\n");
        expect(await linesOfReport(log, SELECTED)).toBe(3);
        expect(await linesOfReport(log, null)).toBe(8);
    });
});

describe("bundleIssueReport log reading", () => {
    it("reads only the tail of a large log", async () => {
        // 5,000 lines of 2 KiB each is ~10 MiB, larger than the 4 MiB tail window.
        const filler = Array.from(
            { length: 5000 },
            (_, i) => `[2026-05-11T12:00:00.000Z] filler ${i} ${"x".repeat(2000)}`,
        );
        const count = await linesOfReport(`${filler.join("\n")}\n`, null);
        expect(count).toBeGreaterThan(2000);
        expect(count).toBeLessThan(2100);
    });
});
