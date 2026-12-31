import { afterEach, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { plain } from "@eidnara/opencode/testing/plain";
import { NO_SETTINGS } from "./configuration-tier";
import { type DiagnosticReport, renderDiagnosticsMarkdown } from "./diagnostics-opencode";
import { EXCLUDE_SESSION_RECORDS } from "./log-records";
import { hasLinesAhead, readLogTailLines, TRUNCATED_RECORD_MARKER } from "./log-tail";
import { bundleIssueReport, sanitizeLogContent } from "./logs-opencode";

const tempDirs: string[] = [];

afterEach(() => {
    for (const path of tempDirs.splice(0)) rmSync(path, { recursive: true, force: true });
});

function makeReport(root: string, overrides: Partial<DiagnosticReport> = {}): DiagnosticReport {
    return {
        timestamp: "2026-05-11T12:00:00.000Z",
        platform: "darwin",
        arch: "arm64",
        nodeVersion: "v24.0.0",
        pluginVersion: "0.18.0",
        opencodeInstalled: true,
        opencodeVersion: "1.0.0",
        opencodeInstallKind: "cli",
        opencodeInstallations: [
            {
                path: join(root, "opencode"),
                source: "PATH",
                kind: "cli",
                version: "1.0.0",
                active: true,
            },
        ],
        configPaths: {
            configDir: join(root, ".config", "opencode"),
            opencodeConfig: join(root, ".config", "opencode", "opencode.jsonc"),
            opencodeConfigFormat: "jsonc",
            eidnaraConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
            tuiConfig: join(root, ".config", "opencode", "tui.jsonc"),
            tuiConfigFormat: "jsonc",
            omoConfig: null,
        },
        opencodeConfigHasPlugin: true,
        pluginRegisteredInLoadedLayers: true,
        tuiConfigHasPlugin: true,
        projectDirectory: root,
        projectOpencodeConfig: { paths: [], hasPlugin: false, parseErrors: [] },
        eidnaraConfig: {
            path: join(root, ".config", "eidnara", "eidnara.jsonc"),
            exists: false,
            shown: NO_SETTINGS,
            flags: {},
        },
        projectConfig: {
            path: join(root, ".eidnara", "eidnara.jsonc"),
            exists: false,
            shown: NO_SETTINGS,
            flags: {},
        },
        conflicts: {
            disposition: "none",
            reasons: [],
            found: [],
            eidnaraEnabled: true,
            compactionEnabled: true,
            foldAuthority: { kind: "eidnara", reason: "summarizer chain: test/model" },
            nativeCompaction: { auto: false, prune: false },
        },
        logFile: { path: join(root, "missing.log"), exists: false, sizeKb: 0 },
        recentSessions: [],
        sessionDiscovery: "ok",
        history_summarizerDumps: {
            byProject: [],
            legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
        },
        ...overrides,
    };
}

/** What a report on `sessionFilter` tells, with a daemon that tells nothing. */
async function bundleBody(
    root: string,
    report: DiagnosticReport,
    sessionFilter: string | null = null,
): Promise<string> {
    const { path } = await bundleIssueReport(report, "description", "title", {
        daemon: { chain: [] },
        sessionFilter,
        directory: root,
    });
    return readFileSync(path, "utf-8");
}

describe("readLogTailLines", () => {
    it.if(process.platform !== "win32")("rejects a FIFO instead of blocking on it", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const fifo = join(root, "eidnara.log");
        execFileSync("mkfifo", [fifo]);
        expect(() => readLogTailLines(fifo)).toThrow("not a regular file");
    });

    it.if(process.platform !== "win32")("refuses a symlink instead of reading its target", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const target = join(root, "private.txt");
        writeFileSync(target, "secret line\n");
        const link = join(root, "eidnara.log");
        symlinkSync(target, link);
        expect(() => readLogTailLines(link, 1024)).toThrow();
    });

    it("rejects a directory as not a regular file", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        expect(() => readLogTailLines(root, 1024)).toThrow("not a regular file");
    });

    it("returns every line of a file smaller than the byte cap", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const path = join(root, "eidnara.log");
        writeFileSync(path, "one\ntwo\nthree\n");
        expect(readLogTailLines(path, 1024)).toEqual(["one", "two", "three", ""]);
    });

    it("goes on into the log that was set aside where the new one is short", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const path = join(root, "eidnara.log");
        writeFileSync(path, "three\nfour\n");
        writeFileSync(`${path}.1`, "one\ntwo\n");
        expect(readLogTailLines(path, 1024)).toEqual(["one", "two", "three", "four", ""]);
        // Eleven bytes are the log itself, and four more are the last line of the older one.
        expect(readLogTailLines(path, 15)).toEqual(["two", "three", "four", ""]);
        expect(readLogTailLines(path, 11)).toEqual(["three", "four", ""]);
        // The two hold nineteen bytes: a read of fewer leaves lines ahead of it, and a report has to say so.
        expect([1024, 19, 18, 11].map((bytes) => hasLinesAhead(path, bytes))).toEqual([
            false,
            false,
            true,
            true,
        ]);
        // One that is no file is left alone.
        rmSync(`${path}.1`);
        mkdirSync(`${path}.1`);
        expect(readLogTailLines(path, 1024)).toEqual(["three", "four", ""]);
        expect([11, 10].map((bytes) => hasLinesAhead(path, bytes))).toEqual([false, true]);
    });

    it("reads only the final bytes of a large file and drops the partial first line", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const path = join(root, "eidnara.log");
        const lines = Array.from(
            { length: 10_000 },
            (_, i) => `[2026-05-11T12:00:00.000Z] line ${i}`,
        );
        writeFileSync(path, `${lines.join("\n")}\n`);
        const tail = readLogTailLines(path, 2048);
        expect(tail.length).toBeLessThan(100);
        expect(tail.at(-2)).toBe("[2026-05-11T12:00:00.000Z] line 9999");
        // A cut inside a record must not surface as a truncated line.
        for (const line of tail.slice(0, -1)) expect(line).toMatch(/^\[2026-/);
    });

    it("does not split a multi-byte character at the cut", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const path = join(root, "eidnara.log");
        const line = "[2026-05-11T12:00:00.000Z] ééééééééééééééééééééé";
        writeFileSync(path, `${Array.from({ length: 50 }, () => line).join("\n")}\n`);
        const tail = readLogTailLines(path, 101);
        expect(tail.join("\n")).not.toContain("\uFFFD");
        for (const entry of tail.slice(0, -1)) expect(entry).toBe(line);
    });

    it("keeps a record that starts exactly at the window boundary", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const path = join(root, "eidnara.log");
        writeFileSync(path, "one\ntwo\nthree\n");
        // The final 10 bytes are "two\nthree\n", which opens on a record boundary.
        expect(readLogTailLines(path, 10)).toEqual(["two", "three", ""]);
        // The final 9 bytes are "wo\nthree\n": the partial "wo" is dropped.
        expect(readLogTailLines(path, 9)).toEqual(["three", ""]);
    });

    it("keeps a marked suffix when the newest record alone exceeds the window", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-log-tail-"));
        tempDirs.push(root);
        const path = join(root, "eidnara.log");
        const huge = `[2026-05-11T12:00:00.000Z] payload ${"é".repeat(5000)} END`;
        writeFileSync(path, `[2026-05-11T11:00:00.000Z] earlier\n${huge}\n`);
        const tail = readLogTailLines(path, 512);
        expect(tail[0]).toStartWith(TRUNCATED_RECORD_MARKER);
        expect(tail[0]).not.toContain("\uFFFD");
        expect(tail[0]).toEndWith(" END");
        expect(tail).toHaveLength(2);
    });
});

describe("bundleIssueReport output path", () => {
    it.if(process.platform !== "win32")("creates the bundle owner-only", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-mode-"));
        tempDirs.push(root);
        const { path } = await bundleIssueReport(makeReport(root), "description", "title", {
            daemon: { chain: [] },
            directory: root,
        });
        expect(statSync(path).mode & 0o777).toBe(0o600);
    });

    it("does not overwrite a bundle written in the same second", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-collide-"));
        tempDirs.push(root);
        const options = {
            daemon: { chain: [] },
            directory: root,
            now: new Date(2026, 6, 7, 12, 0, 0),
        };
        const first = await bundleIssueReport(makeReport(root), "first", "title", options);
        const second = await bundleIssueReport(makeReport(root), "second", "title", options);
        expect(first.path).toBe(join(root, "eidnara-issue-20260707-120000.md"));
        expect(second.path).toBe(join(root, "eidnara-issue-20260707-120000-2.md"));
        expect(readFileSync(first.path, "utf-8")).toContain("first");
        expect(readFileSync(second.path, "utf-8")).toContain("second");
    });
});

describe("bundleIssueReport log read failures", () => {
    it("still writes the bundle when the log vanished", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-logread-"));
        tempDirs.push(root);
        const missing = join(root, "home", "alice", "eidnara.log");
        const body = await bundleBody(
            root,
            makeReport(root, { logFile: { path: missing, exists: true, sizeKb: 12 } }),
        );
        expect(body).toContain("## Log\n- a file that cannot be read\n");
        expect(await bundleBody(root, makeReport(root))).toContain("## Log\n- no file\n");
    });
});

describe("bundleIssueReport environment line", () => {
    it("reports a Desktop-only install as installed with an unknown version, and a missing one as such", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-desktop-"));
        tempDirs.push(root);
        const desktop = makeReport(root, { opencodeInstallKind: "desktop", opencodeVersion: null });
        expect(await bundleBody(root, desktop)).toContain(
            "- OpenCode: unknown version [desktop]\n",
        );
        const none = makeReport(root, {
            opencodeInstalled: false,
            opencodeInstallKind: "none",
            opencodeVersion: null,
            opencodeInstallations: [],
        });
        expect(await bundleBody(root, none)).toContain("- OpenCode: not installed\n");
    });
});

describe("bundleIssueReport session filter", () => {
    const LOG = [
        "    at leadingFrame (/srv/app/x.ts:1:1)",
        "[2026-05-11T12:00:00.000Z] [eidnara][ses_keepme0001] history_summarizer ran",
        "[2026-05-11T12:00:01.000Z] [eidnara][ses_other00002] history_summarizer failure: boom",
        "Error: boom",
        "    at otherFrame (/srv/app/other.ts:1:1)",
        "[2026-05-11T12:00:02.000Z] [eidnara] daemon connect failed: ECONNREFUSED",
        "[2026-05-11T12:00:03.000Z] [eidnara][ses_keepme0001] Error: mine",
        "    at mineFrame (/srv/app/mine.ts:2:2)",
        "",
    ];

    it.each([
        // Its two records and the frame behind the second. An untagged record belongs to nobody, and so does what stands ahead of the first.
        ["ses_keepme0001", 3],
        ["ses_other00002", 3],
        [EXCLUDE_SESSION_RECORDS, 0],
        [null, 8],
    ] as const)("counts the lines that a report on %s is on", async (sessionFilter, count) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-session-"));
        tempDirs.push(root);
        const logPath = join(root, "eidnara.log");
        writeFileSync(logPath, LOG.join("\n"));
        const report = makeReport(root, { logFile: { path: logPath, exists: true, sizeKb: 1 } });
        const body = await bundleBody(root, report, sessionFilter);
        expect(body).toContain("- lines read from its end: 8\n");
        expect(body).toContain(`- ${count} lines of free text, `);
    });
});

describe("renderDiagnosticsMarkdown conflict detection failure", () => {
    it("reports a detection error alongside the default no-conflict verdict", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-render-conflicts-"));
        tempDirs.push(root);
        const markdown = renderDiagnosticsMarkdown(
            makeReport(root, {
                conflicts: {
                    disposition: "none",
                    reasons: [],
                    found: [],
                    eidnaraEnabled: true,
                    compactionEnabled: true,
                    foldAuthority: { kind: "eidnara", reason: "summarizer chain: test/model" },
                    nativeCompaction: { auto: false, prune: false },
                    detectionError: "uv_os_homedir returned ENOENT at /home/alice/.omo",
                },
            }),
        );
        expect(markdown).toContain(
            "- Conflicts detected: none (detection failed: uv_os_homedir returned ENOENT at /home/<USER>/.omo)",
        );
    });
});

describe("renderDiagnosticsMarkdown sanitization", () => {
    it("sanitizes version-probe output in the summary line and installation table", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-render-version-"));
        tempDirs.push(root);
        const noisyVersion =
            "1.2.3\nwarning: shim at /home/alice/.local/bin/opencode token=abc123\r\n";
        const markdown = renderDiagnosticsMarkdown(
            makeReport(root, {
                opencodeVersion: noisyVersion,
                opencodeInstallations: [
                    {
                        path: "/home/alice/a",
                        source: "PATH",
                        kind: "cli",
                        version: noisyVersion,
                        active: true,
                    },
                    {
                        path: "/home/alice/b",
                        source: "app",
                        kind: "desktop",
                        version: "unknown",
                        active: false,
                    },
                ],
            }),
        );
        expect(markdown).toContain(
            "(1.2.3 warning: shim at /home/<USER>/.local/bin/opencode token=<REDACTED:token>)",
        );
        expect(markdown).toContain(
            "| 1.2.3 warning: shim at /home/<USER>/.local/bin/opencode token=<REDACTED:token> | PATH |",
        );
        expect(markdown).not.toContain("alice");
        expect(markdown).not.toContain("abc123");
    });

    it("sanitizes history_summarizer dump parse errors and host-config parse errors", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-render-"));
        tempDirs.push(root);
        const markdown = renderDiagnosticsMarkdown(
            makeReport(root, {
                opencodeConfigParseError:
                    "EACCES: permission denied, open '/home/alice/.config/opencode/opencode.jsonc'",
                tuiConfigParseError: "Unexpected token } in JSON at position 12",
                history_summarizerDumps: {
                    byProject: [],
                    legacyDumps: {
                        dir: join(root, "dumps"),
                        count: 1,
                        recent: [
                            {
                                name: "history_summarizer-1.xml",
                                ageMinutes: 5,
                                sizeKb: 3,
                                parseError:
                                    "EACCES: permission denied, open '/home/alice/.eidnara/context/history_summarizer/history_summarizer-1.xml'",
                            },
                        ],
                    },
                },
            }),
        );
        expect(markdown).toContain(
            "- opencode config parse error: EACCES: permission denied, open '/home/<USER>/.config/opencode/opencode.jsonc'",
        );
        expect(markdown).toContain(
            "- tui config parse error: Unexpected token } in JSON at position 12",
        );
        expect(markdown).toContain(
            "/home/<USER>/.eidnara/context/history_summarizer/history_summarizer-1.xml",
        );
        expect(markdown).not.toContain("alice");
    });
});

describe("sanitizeLogContent — secret token redaction (council finding #9)", () => {
    it("redacts provider token shapes the shared redaction fixture does not enumerate", () => {
        const githubTokens = [
            "ghp_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789",
            "gho_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789",
            "ghs_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789",
            "ghu_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789",
            "ghr_AbCdEfGhIjKlMnOpQrStUvWxYz0123456789",
        ];
        for (const token of githubTokens) {
            // The keyed `Token:` rule claims the value; a bare token falls to the provider rule.
            expect(sanitizeLogContent(`Token: ${token}`)).toBe("Token: <REDACTED:token>");
            const bare = sanitizeLogContent(`saw ${token} in output`);
            expect(bare, token).toContain("<GITHUB_TOKEN_REDACTED>");
            expect(bare, token).not.toContain(token.slice(0, 12));
        }
        expect(sanitizeLogContent("Using temp creds ASIAIOSFODNN7EXAMPLE for STS")).toContain(
            "<AWS_ACCESS_KEY_ID_REDACTED>",
        );
        for (const prefix of ["xoxp", "xoxr", "xoxs", "xoxa"]) {
            const sanitized = sanitizeLogContent(
                `using ${prefix}-1234567890-abcdefghij-ABCDEFG12345 for slack`,
            );
            expect(sanitized, prefix).toContain("<SLACK_TOKEN_REDACTED>");
            expect(sanitized, prefix).not.toContain(`${prefix}-1234`);
        }
        expect(sanitizeLogContent("authorization: bearer abcdefghij1234567890")).toContain(
            "<REDACTED:bearer>",
        );
    });

    it("derives the redaction label from the assigned env-var name", () => {
        const cases: [string, string][] = [
            ["MY_CUSTOM_API_KEY=abcdef12345", "MY_CUSTOM_API_KEY=<REDACTED:api_key>"],
            ["DATABASE_TOKEN=tokenvaluehere", "DATABASE_TOKEN=<REDACTED:database_token>"],
            ["MY_SECRET=mysecretvalue", "MY_SECRET=<REDACTED:secret>"],
            ["DB_PASSWORD=hunter2", "DB_PASSWORD=<REDACTED:db_password>"],
            ["AUTH_CREDENTIAL=abcdef", "AUTH_CREDENTIAL=<REDACTED:auth_credential>"],
            ["MY_PRIVATE_KEY=mykey-data", "MY_PRIVATE_KEY=<REDACTED:private_key>"],
        ];
        for (const [input, expected] of cases) {
            expect(sanitizeLogContent(input), input).toBe(expected);
        }
        const syntheticKey = "wJalrXUtnFEMI/" + "K7MDENG/bPxRfiCYEXAMPLEKEY"; // gitleaks:allow redaction-test fixture
        const sanitized = sanitizeLogContent(`aws_secret_access_key=${syntheticKey}`);
        expect(sanitized).toContain("aws_secret_access_key=<REDACTED:aws_secret_access_key>");
        expect(sanitized).not.toContain("wJalrXUtnFEMI");
    });

    it("keeps non-secret env vars, model names, and dotted digests without a JWT prefix", () => {
        const sanitized = sanitizeLogContent("OPENCODE_VERSION=1.4.0\nNODE_ENV=production");
        expect(sanitized).toContain("OPENCODE_VERSION=1.4.0");
        expect(sanitized).toContain("NODE_ENV=production");
        expect(
            sanitizeLogContent("Using model anthropic/claude-haiku-4-5 for history_summarizer"),
        ).toContain("anthropic/claude-haiku-4-5");
        const digest = sanitizeLogContent("computed digest: abcdefgh.ijklmnop.qrstuvwx");
        expect(digest).toContain("abcdefgh.ijklmnop.qrstuvwx");
        expect(digest).not.toContain("<JWT_REDACTED>");
    });

    it("handles a realistic log line with both path and token", () => {
        const log =
            "[2026-04-28] /Users/alice/.config/opencode using sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYzZ12345678901234567890";
        const sanitized = sanitizeLogContent(log);
        expect(sanitized).toContain("/Users/<USER>/");
        expect(sanitized).toContain("<ANTHROPIC_API_KEY_REDACTED>");
        expect(sanitized).not.toContain("alice");
        expect(sanitized).not.toContain("sk-ant-api03-AbCd");
    });

    it("handles multiline log content", () => {
        const log = [
            "Loading config from /Users/alice/.config/eidnara/eidnara.jsonc",
            "ANTHROPIC_API_KEY=sk-ant-api03-AbCdEfGhIjKlMnOpQrStUvWxYzZ12345678901234567890",
            'Spawning subagent with {"api_key":"superdupersecret"}',
            "Done.",
        ].join("\n");
        const sanitized = sanitizeLogContent(log);
        expect(sanitized).toContain("/Users/<USER>/");
        expect(sanitized).toContain("ANTHROPIC_API_KEY=<REDACTED:anthropic_api_key>");
        expect(sanitized).toContain('"api_key":"<REDACTED:api_key>"');
        expect(sanitized).toContain("Done.");
    });
});

describe("bundleIssueReport title and description", () => {
    it("masks a secret, a user's name and the directory of a project in what the user typed", async () => {
        const digits = ["4815", "1623"].join("");
        const root = mkdtempSync(join(tmpdir(), "eidnara-issue-typed-"));
        tempDirs.push(root);
        const redwing = join(root, "acme", "redwing");
        // Each has a `.git` of its own, so no checkout that this machine has around them is their project.
        for (const project of [root, redwing])
            mkdirSync(join(project, ".git"), { recursive: true });
        const report = makeReport(root, {
            recentSessions: [
                {
                    sessionId: "ses_1",
                    title: "Problem",
                    directory: redwing,
                    lastActiveAt: "2026-05-11T12:00:00.000Z",
                },
            ],
        });

        const bundled = await bundleIssueReport(
            report,
            plain(
                `In /Users/alice/private it says "login failed: password¦=${digits}" for bob\nIt ran mysql -p¦'left part'right db\n\nmax_tokens¦: 4096\nIt went on in ${redwing}\n\nServer=db;Pwd¦=/left part;Database=app`,
            ),
            plain(` unlock fails in ${redwing} with --pin ${digits} token¦=abc123 `),
            { daemon: { chain: [] }, directory: root },
        );

        expect(bundled.bodyMarkdown).toStartWith(
            "## Title\nunlock fails in [project 2] with --pin <REDACTED>\n",
        );
        expect(bundled.bodyMarkdown).toContain(
            plain(
                '\n## Description\nIn /Users/<USER>/private it says "login failed: password¦=<REDACTED>\n\nmax_tokens¦: 4096\nIt went on in [project 2]\n\nServer=db;Pwd¦=<REDACTED>\n\nCut out of the title and the description, each from the sign of a secret on: 3.\n',
            ),
        );
        for (const secret of [digits, "alice", "left", "right", "abc123", "acme"])
            expect(bundled.bodyMarkdown).not.toContain(secret);
    });
});
