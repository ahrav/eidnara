import { afterEach, describe, expect, it, setDefaultTimeout } from "bun:test";
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir, userInfo } from "node:os";
import { join } from "node:path";
import { NO_SETTINGS } from "./configuration-tier";
import {
    collectDiagnostics,
    type PiDiagnosticReport,
    piSessionIdFromFileName,
    renderDiagnosticsMarkdown,
    sanitizeString,
    sanitizeValue,
} from "./diagnostics-pi";
import { NO_TARGET } from "./paths";

setDefaultTimeout(15_000);

const tempRoots: string[] = [];
const originalHome = process.env.HOME;
const originalPiDir = process.env.PI_CODING_AGENT_DIR;
const originalDataHome = process.env.XDG_DATA_HOME;
const originalCacheHome = process.env.XDG_CACHE_HOME;
const originalConfigHome = process.env.XDG_CONFIG_HOME;
const originalLogPath = process.env.EIDNARA_LOG_PATH;
const originalPath = process.env.PATH;

function makeTempRoot(prefix = "eidnara-pi-diagnostics-"): string {
    const root = mkdtempSync(join(tmpdir(), prefix));
    tempRoots.push(root);
    return root;
}

afterEach(() => {
    if (originalHome === undefined) delete process.env.HOME;
    else process.env.HOME = originalHome;
    if (originalPiDir === undefined) delete process.env.PI_CODING_AGENT_DIR;
    else process.env.PI_CODING_AGENT_DIR = originalPiDir;
    if (originalDataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = originalDataHome;
    if (originalCacheHome === undefined) delete process.env.XDG_CACHE_HOME;
    else process.env.XDG_CACHE_HOME = originalCacheHome;
    if (originalConfigHome === undefined) delete process.env.XDG_CONFIG_HOME;
    else process.env.XDG_CONFIG_HOME = originalConfigHome;
    if (originalLogPath === undefined) delete process.env.EIDNARA_LOG_PATH;
    else process.env.EIDNARA_LOG_PATH = originalLogPath;
    if (originalPath === undefined) delete process.env.PATH;
    else process.env.PATH = originalPath;

    for (const root of tempRoots.splice(0)) {
        rmSync(root, { recursive: true, force: true });
    }
});

describe("sanitizeValue Pi diagnostics redaction", () => {
    it("redacts credentials embedded in package source URLs", () => {
        expect(
            sanitizeValue([
                "npm:@eidnara/pi",
                "https://service-user:s3cr3t@example.com/plugin.git",
                "git+ssh://git@github.com/example-org/eidnara.git",
                "https://example.com/plugin.tgz?token=abc123",
                "https://example.com/plugin.tgz?sig=abc123def",
            ]),
        ).toEqual([
            "npm:@eidnara/pi",
            "https://<REDACTED>@example.com/plugin.git",
            "git+ssh://<REDACTED>@github.com/example-org/eidnara.git",
            "https://example.com/plugin.tgz?<REDACTED:query>",
            "https://example.com/plugin.tgz?<REDACTED:query>",
        ]);
    });

    it("redacts digits alone behind another key, under a PIN, and behind a flag", () => {
        const digits = ["4815", "1623"].join("");
        for (const [input, expected] of [
            [`login failed: password=${digits}`, "login failed: password=<REDACTED:password>"],
            [`unlock --password ${digits}`, "unlock --password <REDACTED:password>"],
            [`{"pin": ${digits}, "retries": 3}`, '{"pin": <REDACTED:number>, "retries": 3}'],
        ]) {
            expect(sanitizeString(input), input).toBe(expected);
        }
        expect(sanitizeValue({ door: { pin: 1234, spare_pin: digits, pinned: 3 } })).toEqual({
            door: { pin: "<REDACTED>", spare_pin: "<REDACTED>", pinned: 3 },
        });
    });

    it("redacts a password in the forms that people type", () => {
        for (const [input, expected] of [
            ["**password:** hunter2", "**password:** <REDACTED>"],
            ["PGPASSWORD=hunter2 psql", "PGPASSWORD=<REDACTED> psql"],
            ["DB_PWD=hunter2", "DB_PWD=<REDACTED:db_pwd>"],
            ['{\\"password\\":\\"hunter2\\"}', '{\\"password\\":\\"<REDACTED:password>\\"}'],
        ]) {
            expect(sanitizeString(input), input).toBe(expected);
        }
        expect(sanitizeValue({ env: { db_pwd: "hunter2", PWD: "/srv/app" } })).toEqual({
            env: { db_pwd: "<REDACTED>", PWD: "/srv/app" },
        });
    });

    it("redacts string and numeric secrets under credential keys while keeping thresholds and token budgets", () => {
        expect(
            sanitizeValue({
                execute_threshold_tokens: 200000,
                timeout_ms: 30000,
                enabled: true,
                api_key: "sk-x",
                password: 123456,
            }),
        ).toEqual({
            execute_threshold_tokens: 200000,
            timeout_ms: 30000,
            enabled: true,
            api_key: "<REDACTED>",
            password: "<REDACTED>",
        });
        // Credential-shaped keys redact numeric values except `api_key`, whose numeric value is a token budget.
        expect(
            sanitizeValue({
                password: 123456,
                db_secret: 42,
                credential: 7,
                max_tokens: 4096,
                api_key: 4096,
                enabled: true,
            }),
        ).toEqual({
            password: "<REDACTED>",
            db_secret: "<REDACTED>",
            credential: "<REDACTED>",
            max_tokens: 4096,
            api_key: 4096,
            enabled: true,
        });
        expect(
            sanitizeValue({
                credential: "c",
                auth: "a",
                private_key: "p",
                access_key: "k",
                cookie: "session=abc",
                injection_budget_ms: 4000,
            }),
        ).toEqual({
            credential: "<REDACTED>",
            auth: "<REDACTED>",
            private_key: "<REDACTED>",
            access_key: "<REDACTED>",
            cookie: "<REDACTED>",
            injection_budget_ms: 4000,
        });
    });

    it("keeps only presence and length for prompt prose", () => {
        expect(
            sanitizeValue({
                history_summarizer: { prompt: "Summarize the last sprint", model: "claude" },
                context_researcher: { system_prompt: "Be terse" },
                command: { review: { template: "Review Bluebird" } },
                prompt_surface: {
                    default: "light",
                    tool_descriptions: { eidnara_search: "Find prior notes" },
                },
                system_prompt_injection: { skip_signatures: ["<!-- eidnara: skip -->", "secret"] },
            }),
        ).toEqual({
            history_summarizer: { prompt: "<REDACTED 25 chars>", model: "claude" },
            context_researcher: { system_prompt: "<REDACTED 8 chars>" },
            command: { review: { template: "<REDACTED 15 chars>" } },
            prompt_surface: {
                default: "light",
                tool_descriptions: { eidnara_search: "<REDACTED 16 chars>" },
            },
            system_prompt_injection: {
                skip_signatures: ["<REDACTED 22 chars>", "<REDACTED 6 chars>"],
            },
        });
    });
});

describe("sanitizeString home handling", () => {
    it("does not treat a root home directory as a redactable prefix", () => {
        process.env.HOME = "/";
        expect(sanitizeString("https://example.test/a/b")).toBe("https://example.test/a/b");
    });

    it("strips URL userinfo and matches Windows profile paths on any drive", () => {
        process.env.HOME = "/nonexistent/home";
        // Assembled at runtime so the fixture never appears as a credential in source.
        const userinfo = ["alice", "not-a-real-password"].join(":");
        expect(sanitizeString(`clone https://${userinfo}@example.test/repo.git`)).toBe(
            "clone https://<REDACTED>@example.test/repo.git",
        );
        expect(sanitizeString("https://opaque-private-token@example.test/repo")).toBe(
            "https://<REDACTED>@example.test/repo",
        );
        const atPassword = ["alice", "p@ss"].join(":");
        expect(sanitizeString(`https://${atPassword}@example.test/repo`)).toBe(
            "https://<REDACTED>@example.test/repo",
        );
        expect(sanitizeString("fetch //opaque-private-token@example.test/v1")).toBe(
            "fetch //<REDACTED>@example.test/v1",
        );
        expect(sanitizeString("d:/users/alice/project")).toBe("d:/Users/<USER>/project");
        expect(sanitizeString("profile at d:/users/alice")).toBe("profile at d:/Users/<USER>");
        expect(sanitizeString("home /home/alice and /Users/alice end")).toBe(
            "home /home/<USER> and /Users/<USER> end",
        );
        expect(
            sanitizeString("C:\\Users\\John Doe\\AppData\\x and /Users/John Doe/Documents/x"),
        ).toBe("C:\\Users\\<USER>\\AppData\\x and /Users/<USER>/Documents/x");
    });

    it("replaces the account name and home only at identifier boundaries", () => {
        process.env.HOME = "/nonexistent/home";
        const user = userInfo().username;
        expect(sanitizeString(`${user}x kept, ${user} redacted, x${user} kept`)).toBe(
            `${user}x kept, <USER> redacted, x${user} kept`,
        );
        expect(sanitizeString("/nonexistent/home2/x and /nonexistent/home/y")).toBe(
            "/nonexistent/home2/x and ~/y",
        );
    });

    it("redacts every Authorization scheme", () => {
        process.env.HOME = "/nonexistent/home";
        // Assembled at runtime so the fixture never appears as a credential in source.
        const basic = `Basic ${Buffer.from("alice:not-a-real-password").toString("base64")}`;
        expect(sanitizeString(`Authorization: ${basic}`)).toBe("Authorization: <REDACTED>");
        expect(sanitizeString("authorization=Token abc.def")).toBe("authorization=<REDACTED>");
        expect(
            sanitizeString(
                "Authorization: AWS4-HMAC-SHA256 Credential=x, SignedHeaders=y, Signature=z",
            ),
        ).toBe("Authorization: <REDACTED>");
        expect(sanitizeString("the Authorization header is missing")).toBe(
            "the Authorization header is missing",
        );
    });

    it("redacts credential headers and colon-delimited secrets in text", () => {
        process.env.HOME = "/nonexistent/home";
        expect(sanitizeString("X-API-Key: opaque-value")).toBe("X-API-Key: <REDACTED>");
        expect(sanitizeString("Cookie: sid=opaque; theme=dark")).toBe("Cookie: <REDACTED>");
        // An unquoted value has no delimiter, so the shared redactor takes the rest of the segment.
        expect(sanitizeString("password: hunter2 and token=abc")).toBe("password: <REDACTED>");
        // Every value is gone even though the shared redactor's plain scalar spans the middle pairs.
        expect(
            sanitizeString("client_secret: live access_key=live credential: live auth: live"),
        ).toBe("client_secret: <REDACTED> <REDACTED> auth: <REDACTED>");
        // `tokens` is a secret label in the shared vocabulary, so the plain scalar after it goes.
        expect(sanitizeString("execute_threshold_tokens: 200000 max_tokens=3 enabled: true")).toBe(
            "execute_threshold_tokens: <REDACTED> true",
        );
        expect(sanitizeString("at 2026-07-07T12:00:01.000Z see https://example.test/x")).toBe(
            "at 2026-07-07T12:00:01.000Z see https://example.test/x",
        );
        expect(sanitizeString('client_secret: "correct horse battery staple" done')).toBe(
            "client_secret: <REDACTED>",
        );
        expect(sanitizeString('client_secret: "prefix\\" LIVE suffix" done')).toBe(
            "client_secret: <REDACTED>",
        );
        // A quoted key inside a JSON literal is still a key.
        expect(sanitizeString('{"password":123456,"timeout_ms":30000}')).toBe(
            '{"password":"<REDACTED>","timeout_ms":30000}',
        );
        expect(sanitizeString('{"api key": 123456, "retries": 3}')).toBe(
            '{"api key": "<REDACTED>", "retries": 3}',
        );
        // The key is classified after its JSON escapes are decoded.
        expect(sanitizeString('{"\\u0070assword":123456}')).toBe('{"\\u0070assword":"<REDACTED>"}');
        expect(sanitizeString("{'\\u0070assword': 123456}")).toBe(
            "{'\\u0070assword': '<REDACTED>'}",
        );
        expect(sanitizeString("{'\\x70assword': 123456}")).toBe("{'\\x70assword': '<REDACTED>'}");
        expect(sanitizeString("{'pa\\ssword': 123456}")).toBe("{'pa\\ssword': '<REDACTED>'}");
        expect(sanitizeString("{'\\u{70}assword': 123456}")).toBe(
            "{'\\u{70}assword': '<REDACTED>'}",
        );
        // A backslash line continuation joins the key across lines.
        expect(sanitizeString("{'pa\\\nssword':123456}")).toBe("{'pa\\\nssword':'<REDACTED>'}");
        expect(sanitizeString('{"pa\\\r\nssword":123456}')).toBe('{"pa\\\r\nssword":"<REDACTED>"}');
        // A quoted value continued across lines is replaced whole.
        expect(sanitizeString("{'password':'opaque\\\nsecret'}")).toBe("{'password':'<REDACTED>'}");
        // A structured value under a secret key is redacted whole, even when numeric-only.
        expect(sanitizeString('{"credentials": { "value": "opaque-live-value" }}')).toBe(
            '{"credentials": "<REDACTED>"}',
        );
        expect(sanitizeString('{"credentials":[123456]}')).toBe('{"credentials":"<REDACTED>"}');
        expect(sanitizeString('{"credentials":{"pin":123456}, "retries": 3}')).toBe(
            '{"credentials":"<REDACTED>", "retries": 3}',
        );
        expect(sanitizeString('{"credentials":{"pin":"}]"}, "retries": 3}')).toBe(
            '{"credentials":"<REDACTED>", "retries": 3}',
        );
        expect(
            sanitizeString('{"credentials":{"value": `}` ,"other":"opaque-live"}, "retries": 3}'),
        ).toBe('{"credentials":"<REDACTED>", "retries": 3}');
        // An unclosed bracket redacts only to the end of its line.
        expect(sanitizeString('{"credentials": {"pin": 1\n"retries": 3')).toBe(
            '{"credentials": "<REDACTED>"\n"retries": 3',
        );
        expect(sanitizeString('{"credentials": [1, 2\r\n"retries": 3')).toBe(
            '{"credentials": "<REDACTED>"\r\n"retries": 3',
        );
        // A non-secret outer key still exposes its nested keys to classification.
        expect(sanitizeString('{"config": {"password": 123456, "retries": 3}}')).toBe(
            '{"config": {"password": "<REDACTED>", "retries": 3}}',
        );
        // A bare `key=` is an assignment, so its value goes even when numeric; `key:` stays prose.
        expect(sanitizeString("key=123456 and press any key: continue")).toBe(
            "key=<REDACTED> and press any key: continue",
        );
        expect(sanitizeString("bearer opaque-live-token and BEARER x.y")).toBe(
            "Bearer <REDACTED> and Bearer <REDACTED>",
        );
        // Assembled at runtime so the fixture never appears as a key block in source.
        const pem = [
            "-----BEGIN",
            "PRIVATE KEY-----\nMIIE\nvQIB\n-----END",
            "PRIVATE KEY-----",
        ].join(" ");
        expect(sanitizeString(`${pem} tail`)).toBe("<PRIVATE_KEY_REDACTED> tail");
    });

    it("sanitizes dynamic record keys as well as values", () => {
        process.env.HOME = "/nonexistent/home";
        expect(
            sanitizeValue({
                permission: { bash: { "curl -H 'X-API-Key: live' https://h": "allow" } },
                prompt_surface: { tool_descriptions: { "X-API-Key: live": "desc" } },
            }),
        ).toEqual({
            // A key that names a credential is itself secret, so its value is dropped too.
            permission: { bash: { "curl -H 'X-API-Key: <REDACTED>": "<REDACTED>" } },
            prompt_surface: {
                tool_descriptions: { "X-API-Key: <REDACTED>": "<REDACTED 4 chars>" },
            },
        });
    });
});

describe("piSessionIdFromFileName", () => {
    it("strips Pi's timestamp prefix and the .jsonl suffix but keeps the rest of the stem", () => {
        const cases: [string, string][] = [
            [
                "2026-08-07T06-17-24-707Z_019fdade-87e3-7657-9ce7-65bee79b08e3.jsonl",
                "019fdade-87e3-7657-9ce7-65bee79b08e3",
            ],
            // Underscores inside a caller-chosen id are not a second prefix separator.
            ["2026-08-07T06-17-24-707Z_my_session.jsonl", "my_session"],
            ["customsession.jsonl", "customsession"],
        ];
        for (const [fileName, sessionId] of cases) {
            expect(piSessionIdFromFileName(fileName), fileName).toBe(sessionId);
        }
    });
});

describe("renderDiagnosticsMarkdown", () => {
    it("keeps warnings and parse errors on one line and reports an installed Pi without a version", () => {
        const report: PiDiagnosticReport = {
            timestamp: "2026-07-07T12:00:00.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: "/usr/bin/pi",
            piVersion: null,
            settings: {
                path: "/x/settings.json",
                exists: false,
                hasEidnaraPackage: false,
                packages: [],
            },
            configPaths: { agentDir: "/x", userConfig: "/x/u.jsonc", projectConfig: "/x/p.jsonc" },
            userConfig: {
                path: "/x/u.jsonc",
                exists: true,
                parseError: "bad\n## Log (last",
                shown: NO_SETTINGS,
                flags: {},
            },
            projectConfig: { path: "/x/p.jsonc", exists: false, shown: NO_SETTINGS, flags: {} },
            loadedConfigPaths: [],
            loadWarnings: ["model key\n## Log (last\nunknown", "lone\r## Log (last"],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: "/x/eidnara.log", exists: false, sizeKb: 0 },
            recentSessions: [],
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: "/x/legacy", count: 0, recent: [] },
            },
        };

        const markdown = renderDiagnosticsMarkdown(report);

        expect(markdown).toContain("- User config parse error: bad ## Log (last");
        expect(markdown).toContain("- model key ## Log (last unknown");
        expect(markdown).toContain("- lone ## Log (last");
        expect(markdown.match(/(^|\r)## Log \(last/gm)).toBeNull();
        expect(markdown).toContain("- Pi installed: true");
    });

    it("includes sanitized history_summarizer dump metadata", () => {
        const home = process.env.HOME ?? "/home/tester";
        const report: PiDiagnosticReport = {
            timestamp: "2026-07-07T12:00:00.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: "/usr/bin/pi",
            piVersion: "1.10.0",
            settings: {
                path: "/x/settings.json",
                exists: true,
                hasEidnaraPackage: true,
                packages: [],
            },
            configPaths: { agentDir: "/x", userConfig: "/x/u.jsonc", projectConfig: "/x/p.jsonc" },
            userConfig: { path: "/x/u.jsonc", exists: false, shown: NO_SETTINGS, flags: {} },
            projectConfig: { path: "/x/p.jsonc", exists: false, shown: NO_SETTINGS, flags: {} },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: "/x/eidnara.log", exists: false, sizeKb: 0 },
            recentSessions: [],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [
                    {
                        directory: `${home}/private-project`,
                        primarySessionId: "ses_1",
                        sessionIds: ["ses_1"],
                        count: 1,
                        recent: [
                            {
                                name: "dump-1.xml",
                                ageMinutes: 5,
                                sizeKb: 12,
                                parseError: `unexpected close tag in ${home}/private-project/dump-1.xml`,
                            },
                        ],
                    },
                ],
                legacyDumps: { dir: `${home}/legacy`, count: 0, recent: [] },
            },
        };

        const markdown = renderDiagnosticsMarkdown(report);

        expect(markdown).toContain("### HistorySummarizer dumps");
        expect(markdown).toContain('"count": 1');
        expect(markdown).toContain('"name": "dump-1.xml"');
        expect(markdown).not.toContain(home);
    });
});

interface IsolatedEnv {
    home: string;
    cwd: string;
    agentDir: string;
    configHome: string;
}

function isolateEnv(): IsolatedEnv {
    const root = makeTempRoot();
    const home = join(root, "home");
    const cwd = join(root, "workspace");
    const agentDir = join(root, "isolated", "agent");
    const configHome = join(home, ".config");
    process.env.HOME = home;
    process.env.PI_CODING_AGENT_DIR = agentDir;
    process.env.XDG_DATA_HOME = join(root, "data");
    process.env.XDG_CACHE_HOME = join(root, "cache");
    process.env.XDG_CONFIG_HOME = configHome;

    mkdirSync(join(cwd, ".eidnara"), { recursive: true });
    mkdirSync(agentDir, { recursive: true });
    mkdirSync(join(configHome, "eidnara"), { recursive: true });
    writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
    return { home, cwd, agentDir, configHome };
}

describe("collectDiagnostics Pi path resolution", () => {
    it("reads recent sessions from PI_CODING_AGENT_DIR instead of HOME/.pi/agent", async () => {
        const { home, cwd, agentDir, configHome } = isolateEnv();
        writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), JSON.stringify({}));
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({}));

        const customProject = "/tmp/eidnaradiagnosticproject";
        // The file name carries a timestamp prefix; the reported id is Pi's bare id.
        const customSessionId = "customsession";
        const customSlugDir = join(agentDir, "sessions", "--tmp-eidnaradiagnosticproject--");
        mkdirSync(customSlugDir, { recursive: true });
        writeFileSync(
            join(customSlugDir, `2026-07-07T12-00-00-000Z_${customSessionId}.jsonl`),
            `${JSON.stringify({ type: "session", cwd: customProject })}\n`,
        );

        const homeFallbackSlugDir = join(
            home,
            ".pi",
            "agent",
            "sessions",
            "--tmp-homefallbackproject--",
        );
        mkdirSync(homeFallbackSlugDir, { recursive: true });
        writeFileSync(
            join(homeFallbackSlugDir, "2026-07-07T12-00-00-000Z_homesession.jsonl"),
            '{"type":"session"}\n',
        );

        const report = await collectDiagnostics(cwd);

        expect(report.configPaths.agentDir).toBe(agentDir);
        expect(report.recentSessions).toEqual([
            {
                sessionId: customSessionId,
                directory: customProject,
                lastActiveAt: report.recentSessions[0]?.lastActiveAt,
            },
        ]);
    });

    it("takes the project directory from the session header instead of the lossy slug", async () => {
        const { cwd, agentDir } = isolateEnv();
        const slugDir = join(agentDir, "sessions", "--tmp-my-project--");
        mkdirSync(slugDir, { recursive: true });
        writeFileSync(
            join(slugDir, "2026-07-07T12-00-00-000Z_hyphenated.jsonl"),
            `${JSON.stringify({ type: "session", cwd: "/tmp/my-project" })}\n{"type":"message"}\n`,
        );

        const report = await collectDiagnostics(cwd);

        expect(report.recentSessions.map((session) => session.directory)).toEqual([
            "/tmp/my-project",
        ]);
    });

    it("keeps a session launched from the filesystem root and ignores a non-regular log", async () => {
        const { cwd, agentDir } = isolateEnv();
        const rootSlugDir = join(agentDir, "sessions", "----");
        mkdirSync(rootSlugDir, { recursive: true });
        writeFileSync(
            join(rootSlugDir, "2026-07-07T12-00-00-000Z_root.jsonl"),
            '{"type":"session"}\n',
        );
        writeFileSync(join(rootSlugDir, ".jsonl"), '{"type":"session"}\n');
        const logDir = join(cwd, "log-as-directory");
        mkdirSync(logDir);
        process.env.EIDNARA_LOG_PATH = logDir;

        const report = await collectDiagnostics(cwd);

        // The timestamp prefix is file naming, not part of Pi's session id; a header
        // without `cwd` leaves the raw slug as the label, and no project is scanned for it.
        expect(report.recentSessions.map((session) => session.sessionId)).toEqual(["root"]);
        expect(report.recentSessions.map((session) => session.directory)).toEqual(["----"]);
        expect(report.history_summarizerDumps.byProject).toEqual([]);
        expect(report.logFile).toEqual({ path: logDir, exists: false, sizeKb: 0 });
    });

    it("diagnoses the .json config the Pi loader selects, sanitizes its parse error, and reports discovery unavailable without a sessions directory", async () => {
        const { home, cwd, configHome } = isolateEnv();
        const userJson = join(configHome, "eidnara", "eidnara.json");
        writeFileSync(userJson, "{ not json");

        const report = await collectDiagnostics(cwd);

        expect(report.userConfig?.path).toBe(userJson);
        expect(report.userConfig?.exists).toBe(true);
        expect(report.userConfig?.parseError).toContain("~/.config/eidnara/eidnara.json");
        expect(report.userConfig?.parseError).not.toContain(home);
        expect(report.projectConfig.path).toBe(join(cwd, ".eidnara", "eidnara.jsonc"));
        expect(report.projectConfig.exists).toBe(false);
        // "unavailable" rather than an empty "ok": the append-only log may still hold
        // records that no session directory can attribute, so the issue flow must ask first.
        expect(report.recentSessions).toEqual([]);
        expect(report.sessionDiscovery).toBe("unavailable");
    });

    it("names a link without a target as the file that counts, also beside a .json that reads", async () => {
        const { cwd, configHome } = isolateEnv();
        const user = join(configHome, "eidnara", "eidnara.jsonc");
        symlinkSync("gone", user);
        writeFileSync(join(configHome, "eidnara", "eidnara.json"), '{ "enabled": true }');

        const report = await collectDiagnostics(cwd);

        expect(report.userConfig).toEqual({
            path: user,
            exists: true,
            parseError: NO_TARGET,
            refusal: "unreadable",
            shown: { settings: [], unknown: 0 },
            flags: {},
        });
        expect(report.loadWarnings.join("\n")).toContain("failed to load config: ENOENT");
        expect(report.projectConfig.exists).toBe(false);
        expect(report.projectConfig.parseError).toBeUndefined();
    });

    it("keeps the raw slug as the label when a session file has no header", async () => {
        const { cwd, agentDir } = isolateEnv();
        const slugDir = join(agentDir, "sessions", "--tmp-plainproject--");
        mkdirSync(slugDir, { recursive: true });
        writeFileSync(join(slugDir, "2026-07-07T12-00-00-000Z_headerless.jsonl"), "not json\n");

        const report = await collectDiagnostics(cwd);

        expect(report.recentSessions).toEqual([
            {
                sessionId: "headerless",
                directory: "--tmp-plainproject--",
                lastActiveAt: report.recentSessions[0]?.lastActiveAt,
            },
        ]);
        expect(report.sessionDiscovery).toBe("ok");
    });

    it("reports a local checkout as the registered package and normalizes the Pi version", async () => {
        const { home, cwd, agentDir } = isolateEnv();
        const root = join(agentDir, "..", "..");
        const checkout = join(root, "eidnara-pi-checkout");
        mkdirSync(checkout, { recursive: true });
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        writeFileSync(
            join(agentDir, "settings.json"),
            JSON.stringify({
                packages: ["./../../eidnara-pi-checkout", "npm:other-pi-extension"],
            }),
        );
        const binDir = join(root, "bin");
        mkdirSync(binDir, { recursive: true });
        const pi = join(binDir, "pi");
        writeFileSync(
            pi,
            `#!/bin/sh\necho "warning: config at ${home}/.pi/agent token=abc123"\necho 1.10.0\n`,
        );
        chmodSync(pi, 0o755);
        process.env.PATH = binDir;

        const report = await collectDiagnostics(cwd);

        expect(report.settings.hasEidnaraPackage).toBe(true);
        expect(report.conflicts.otherPiExtensions).toEqual(["npm:other-pi-extension"]);
        expect(report.piVersion).toBe("1.10.0");
        expect(renderDiagnosticsMarkdown(report)).not.toContain("abc123");
    });

    it.if(process.platform !== "win32")(
        "skips the Pi config loader instead of blocking on a FIFO config",
        async () => {
            const { cwd, configHome } = isolateEnv();
            const fifo = join(configHome, "eidnara", "eidnara.jsonc");
            execFileSync("mkfifo", [fifo]);

            const started = performance.now();
            const report = await collectDiagnostics(cwd);

            expect(performance.now() - started).toBeLessThan(5_000);
            expect(report.loadedConfigPaths).toEqual([]);
            expect(report.loadWarnings.some((w) => w.includes("not a regular file"))).toBe(true);
            expect(report.userConfig?.parseError).toContain("not a regular file");
        },
    );

    it.if(process.platform !== "win32")(
        "ignores a non-regular sibling the Pi loader would never select",
        async () => {
            const { cwd, configHome } = isolateEnv();
            writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), JSON.stringify({}));
            execFileSync("mkfifo", [join(configHome, "eidnara", "eidnara.json")]);

            const report = await collectDiagnostics(cwd);

            expect(report.loadedConfigPaths.some((p) => p.endsWith("eidnara.jsonc"))).toBe(true);
            expect(report.loadWarnings.some((w) => w.includes("not a regular file"))).toBe(false);
        },
    );

    it("reports a configuration that does not load among its warnings", async () => {
        const { cwd, configHome } = isolateEnv();
        const userConfig = join(configHome, "eidnara", "eidnara.jsonc");
        writeFileSync(userConfig, JSON.stringify({ no_such_key: true }));

        const report = await collectDiagnostics(cwd);

        expect(report.loadedConfigPaths).toEqual([]);
        expect(report.loadWarnings.join("\n")).toContain("Unknown Eidnara configuration key");
        expect(report.userConfig?.exists).toBe(true);
    });

    it("counts an npm source of the Eidnara package neither as registered nor among the other extensions", async () => {
        const { cwd, agentDir } = isolateEnv();
        writeFileSync(
            join(agentDir, "settings.json"),
            JSON.stringify({ packages: ["npm:@eidnara/pi@0.1.0", "npm:@eidnara/pi-extras"] }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.settings.hasEidnaraPackage).toBe(false);
        expect(report.conflicts.otherPiExtensions).toEqual(["npm:@eidnara/pi-extras"]);
    });

    it("reports discovery as unavailable when every session directory is unreadable", async () => {
        if (typeof process.getuid === "function" && process.getuid() === 0) return;
        const { cwd, agentDir } = isolateEnv();
        const slugDir = join(agentDir, "sessions", "--tmp-lockedproject--");
        mkdirSync(slugDir, { recursive: true });
        writeFileSync(join(slugDir, "2026-07-07T12-00-00-000Z_hidden.jsonl"), "{}\n");
        chmodSync(slugDir, 0o000);

        try {
            const report = await collectDiagnostics(cwd);
            expect(report.recentSessions).toEqual([]);
            expect(report.sessionDiscovery).toBe("unavailable");
        } finally {
            chmodSync(slugDir, 0o755);
        }
    });

    it("drops a session whose header cannot be read and reports partial discovery", async () => {
        if (typeof process.getuid === "function" && process.getuid() === 0) return;
        const { cwd, agentDir } = isolateEnv();
        const slugDir = join(agentDir, "sessions", "--tmp-my-project--");
        mkdirSync(slugDir, { recursive: true });
        const readable = join(slugDir, "2026-07-07T12-00-00-000Z_visible.jsonl");
        const locked = join(slugDir, "2026-07-07T13-00-00-000Z_hidden.jsonl");
        writeFileSync(readable, `${JSON.stringify({ type: "session", cwd: "/tmp/my-project" })}\n`);
        writeFileSync(locked, `${JSON.stringify({ type: "session", cwd: "/tmp/my-project" })}\n`);
        chmodSync(locked, 0o000);

        try {
            const report = await collectDiagnostics(cwd);
            expect(report.recentSessions.map((session) => session.sessionId)).toEqual(["visible"]);
            expect(report.sessionDiscovery).toBe("partial");
        } finally {
            chmodSync(locked, 0o644);
        }
    });

    it("reports discovery as partial when some session directories are unreadable", async () => {
        if (typeof process.getuid === "function" && process.getuid() === 0) return;
        const { cwd, agentDir } = isolateEnv();
        const readable = join(agentDir, "sessions", "--tmp-openproject--");
        const locked = join(agentDir, "sessions", "--tmp-lockedproject--");
        mkdirSync(readable, { recursive: true });
        mkdirSync(locked, { recursive: true });
        writeFileSync(join(readable, "2026-07-07T12-00-00-000Z_visible.jsonl"), "{}\n");
        writeFileSync(join(locked, "2026-07-07T12-00-00-000Z_hidden.jsonl"), "{}\n");
        chmodSync(locked, 0o000);

        try {
            const report = await collectDiagnostics(cwd);
            expect(report.recentSessions.map((session) => session.sessionId)).toEqual(["visible"]);
            expect(report.sessionDiscovery).toBe("partial");
        } finally {
            chmodSync(locked, 0o755);
        }
    });
});
