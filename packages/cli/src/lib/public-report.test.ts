import { afterEach, describe, expect, it, mock, setDefaultTimeout } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import * as os from "node:os";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { shownSettings } from "@eidnara/opencode/config/schema/shown-settings";
import { LOG_FACTS } from "@eidnara/opencode/shared/log-facts";
import { plain } from "@eidnara/opencode/testing/plain";
import schema from "../../../../assets/eidnara.schema.json";
import { NO_SETTINGS } from "./configuration-tier";
import * as opencodeDiagnostics from "./diagnostics-opencode";
import * as piDiagnostics from "./diagnostics-pi";
import { confirmPublicIssue, MAX_GITHUB_BODY_BYTES, publicIssueArguments } from "./issue-body";
import * as opencodeLogs from "./logs-opencode";
import * as piLogs from "./logs-pi";
import type { PromptLog } from "./prompts";
import { type DaemonFacts, daemonSection, modelOf, versionOf } from "./public-report";

setDefaultTimeout(15_000);

const roots: string[] = [];
const ENV_KEYS = [
    "HOME",
    "PATH",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "OPENCODE_CONFIG_DIR",
    "PI_CODING_AGENT_DIR",
    "EIDNARA_LOG_PATH",
] as const;
const originalEnv = Object.fromEntries(ENV_KEYS.map((key) => [key, process.env[key]]));
const realOs = { ...os, homedir: os.homedir };

afterEach(() => {
    mock.module("node:os", () => realOs);
    for (const key of ENV_KEYS) {
        const value = originalEnv[key];
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

/** A word that no list of ours holds, another one each time. */
let marks = 0;
const mark = () => `kanarie${(marks += 1)}`;

/** `value` with a marked word in place of each of its strings, and in each list that is empty. */
function marked(value: unknown): unknown {
    if (typeof value === "string") return mark();
    if (Array.isArray(value)) return value.length === 0 ? [mark()] : value.map(marked);
    if (typeof value !== "object" || value === null) return value;
    return Object.fromEntries(Object.entries(value).map(([key, member]) => [key, marked(member)]));
}

/** A configuration that sets every key of the schema, with a marked word for each text, choice and name of the user's own. */
function markedConfiguration(): Record<string, unknown> {
    type Node = {
        type?: string;
        properties?: Record<string, Node>;
        additionalProperties?: Node | false;
        anyOf?: Node[];
    };
    const fill = (node: Node): unknown => {
        const form = node.anyOf?.find((each) => each.type === "object") ?? node.anyOf?.[0] ?? node;
        if (form.type === "boolean") return true;
        if (form.type === "number" || form.type === "integer") return 7;
        if (form.type === "array") return [mark()];
        if (form.type !== "object") return mark();
        const known = Object.entries(form.properties ?? {}).map(([key, child]) => [
            key,
            fill(child),
        ]);
        return Object.fromEntries([...known, [mark(), mark()]]);
    };
    return fill(schema as Node) as Record<string, unknown>;
}

const markedDaemon = (): DaemonFacts => ({
    storage: { status: mark(), reason: mark() },
    chain: [`${mark()}/${mark()}`, `anthropic/${mark()}`, `anthropic/claude-haiku-4-5-${mark()}`],
    lastFailedRun: { models: [{ position: 1, cause: mark() }], isConfiguredChain: false },
});

/** A home, a project and a log of marked words, each at a marked path. */
function markedPlace() {
    const root = mkdtempSync(join(tmpdir(), `eidnara-${mark()}-`));
    roots.push(root);
    const place = { root, project: join(root, "work", mark()), log: join(root, mark(), "e.log") };
    process.env.HOME = join(root, "home");
    process.env.PATH = join(root, "bin");
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    process.env.XDG_CACHE_HOME = join(root, "cache");
    process.env.OPENCODE_CONFIG_DIR = join(root, "config", "opencode");
    process.env.PI_CODING_AGENT_DIR = join(root, "agent");
    process.env.EIDNARA_LOG_PATH = place.log;
    const files = {
        [join(root, "config", "eidnara", "eidnara.jsonc")]: JSON.stringify(markedConfiguration()),
        [join(place.project, ".eidnara", "eidnara.jsonc")]: JSON.stringify(markedConfiguration()),
        [join(root, "config", "opencode", "opencode.json")]: `{ "${mark()}": ${mark()} }`,
        [join(place.project, "opencode.json")]: `{ "${mark()}": ${mark()} }`,
        [join(root, "config", "opencode", "tui.json")]: `{ "${mark()}": ${mark()} }`,
        [join(root, "agent", "settings.json")]: JSON.stringify({ packages: [mark()] }),
        [place.log]: [
            `[2026-05-11T11:59:59.000Z] [eidnara][ses_${mark()}] fact pass {"decision":"${mark()}","${mark()}":1,"applied":true}`,
            `[2026-05-11T11:59:59.000Z] [eidnara][s] fact pass {"decision":"HARD","declined":"${mark()}"}`,
            `[2026-05-11T11:59:59.000Z] fact ${mark()} {"reason":"${mark()}"}`,
            `[2026-05-11T11:59:59.000Z] fact error {"class":"${mark()}","code":"${mark()}"}`,
            `[2026-05-11T12:00:00.000Z] [eidnara][ses_${mark()}] ${mark()} failed: ${mark()}`,
            `Error: ${mark()}`,
            `    at ${mark()} (/srv/${mark()}/a.ts:1:1)`,
            `[2026-05-11T12:00:01.000Z] [eidnara][global] loaded | harness=pi | project=git:${mark()} | dir=/srv/${mark()}`,
        ].join("\n"),
    };
    for (const [path, text] of Object.entries(files)) {
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, text);
    }
    return place;
}

const dump = { name: "a.xml", ageMinutes: 1, sizeKb: 1, parseError: "no" };
const session = { sessionId: "s", title: "t", directory: "/d", lastActiveAt: "2026" };
const bucket = {
    directory: "/d",
    primarySessionId: "s",
    sessionIds: ["s"],
    count: 1,
    recent: [dump],
};
const listed = {
    recentSessions: [session],
    history_summarizerDumps: {
        byProject: [bucket],
        legacyDumps: { dir: "/d", count: 1, recent: [dump] },
    },
};

const harnesses = {
    OpenCode: {
        async report(project: string) {
            const collected = await opencodeDiagnostics.collectDiagnostics(project);
            const installation = {
                path: "/o",
                source: "PATH",
                kind: "cli",
                version: "1",
                active: true,
            };
            const { conflicts } = collected;
            return {
                ...collected,
                ...listed,
                opencodeInstalled: true,
                opencodeVersion: "1",
                opencodeInstallations: [installation],
                conflicts: { ...conflicts, detectionError: "no" },
            };
        },
        bundle: opencodeLogs.bundleIssueReport as unknown as typeof piLogs.bundleIssueReport,
    },
    Pi: {
        async report(project: string) {
            const collected = await piDiagnostics.collectDiagnostics(project);
            return { ...collected, ...listed, piInstalled: true, piPath: "/p", piVersion: "1" };
        },
        bundle: piLogs.bundleIssueReport,
    },
};

describe.each(["OpenCode", "Pi"] as const)("the public report of %s", (harness) => {
    it.each([
        null,
        "s",
    ])("holds no text of a file, a log or a program (session: %s)", async (sessionFilter) => {
        const { root, project, log } = markedPlace();
        const collected = await harnesses[harness].report(project);
        // The files were read: what follows is not told of a report without anything in it.
        expect(JSON.stringify(collected)).toContain("kanarie");
        const report = marked(collected) as typeof collected;
        // What is shown of the configuration was made from the marked files, and the log keeps its place.
        const tiers = (report: unknown) => {
            const { userConfig, eidnaraConfig, projectConfig } = report as Record<
                string,
                { shown: unknown }
            >;
            return [userConfig ?? eidnaraConfig, projectConfig];
        };
        const [user, ofProject] = tiers(collected);
        for (const [at, tier] of tiers(report).entries())
            Object.assign(tier ?? {}, { shown: [user, ofProject][at]?.shown });
        report.logFile.path = log;
        const [title, description] = [mark(), mark()];

        const bundled = await harnesses[harness].bundle(report as never, description, title, {
            daemon: markedDaemon(),
            sessionFilter,
            directory: root,
        });

        const written = readFileSync(bundled.path, "utf-8");
        const at = written.indexOf("\n## Environment\n");
        expect(written.slice(0, at)).toContain(title);
        expect(written.slice(0, at)).toContain(description);
        expect(written.slice(at)).not.toMatch(/kanarie/i);
        expect(written.slice(at)).toContain("- lines read from its end: 8");
        expect(written.slice(at)).toMatch(
            /- 2026-05-11 11:59, session [12]: pass, decision HARD, declined other\n/,
        );
        // An error whose line names no session can be one of another session.
        const error = "- 2026-05-11 11:59: error, class other, code other";
        if (sessionFilter === null) expect(written.slice(at)).toContain(error);
        else expect(written.slice(at)).not.toContain(": error, ");
        // Each key of the schema is named, also where its value is not.
        expect(written.slice(at)).toContain("- `history_summarizer.model` is set");
        expect(written.slice(at)).toContain("- `compaction.enabled`: true");
        expect(written.slice(at)).toMatch(/- keys that the schema does not know: [1-9]/);

        // A title that the user took out of the file while the question stood is sent by no road.
        let questions = 0;
        const agreed = await confirmPublicIssue(
            {
                log: { warn: () => undefined } as unknown as PromptLog,
                async confirm() {
                    questions += 1;
                    if (questions === 1)
                        writeFileSync(bundled.path, written.replace(title, "another"));
                    return true;
                },
            },
            bundled,
        );
        expect(questions).toBe(2);
        const sent = [...publicIssueArguments(agreed?.title ?? ""), agreed?.body.toString("utf8")];
        expect(sent.filter((each) => each?.includes("another"))).toHaveLength(2);
        expect(sent.join("\n")).toContain(description);
        expect(sent.join("\n")).not.toContain(title);
    });

    it("hides a home outside of `/home` in what the user typed", async () => {
        const { root, project } = markedPlace();
        const report = await harnesses[harness].report(project);
        // Bun reads `HOME` at its start alone.
        mock.module("node:os", () => ({ ...realOs, homedir: () => "/srv/zed" }));
        const title = "Crash in /srv/zed/private";
        const description = "Is it /srv/zed? It was /srv/zed.";

        const { path } = await harnesses[harness].bundle(report as never, description, title, {
            daemon: markedDaemon(),
            directory: root,
        });

        const written = readFileSync(path, "utf-8");
        expect(written).toContain("Crash in ~/private\n");
        expect(written).toContain("\nIs it ~? It was ~.\n");
    });
});

const DAEMON: DaemonFacts = {
    storage: { status: "fail", reason: "storage_unavailable" },
    chain: ["anthropic/claude-haiku-4-5", "acme/summarizer-7b"],
    lastFailedRun: {
        models: [
            { position: 1, cause: "credential_refused" },
            { position: 2, cause: "provider_unsupported" },
        ],
        isConfiguredChain: true,
    },
};
const NOW = new Date(2026, 6, 7, 12, 0, 0);

function plainPlace() {
    const root = mkdtempSync(join(tmpdir(), "eidnara-report-"));
    roots.push(root);
    const log = join(root, "eidnara.log");
    writeFileSync(log, "[2026-05-11T12:00:00.000Z] one\n[2026-05-11T12:00:01.000Z] two\n");
    const user = {
        path: join(root, "eidnara.jsonc"),
        exists: true,
        shown: shownSettings({
            enabled: true,
            history_summarizer: { model: "anthropic/x" },
            modle: "openai/y",
        }),
        flags: {},
    };
    const project = {
        path: join(root, "p", "eidnara.jsonc"),
        exists: false,
        shown: NO_SETTINGS,
        flags: {},
    };
    const common = {
        timestamp: "2026-07-07T12:00:00.000Z",
        platform: "linux",
        arch: "x64",
        nodeVersion: "v24.15.0",
        pluginVersion: "0.1.0",
        logFile: { path: log, exists: true, sizeKb: 1 },
        recentSessions: [],
        sessionDiscovery: "ok" as const,
        history_summarizerDumps: {
            byProject: [],
            legacyDumps: { dir: root, count: 0, recent: [] },
        },
    };
    return { root, user, project, common };
}

const ENDING =
    "Below the description stand numbers, times, switches and names from Eidnara's own lists, and no text of a file or a log.";

describe("the public report", () => {
    it("tells the facts of OpenCode", async () => {
        const { root, user, project, common } = plainPlace();
        const report: opencodeDiagnostics.DiagnosticReport = {
            ...common,
            opencodeInstalled: true,
            opencodeInstallKind: "cli",
            opencodeVersion: "1.18.0",
            opencodeInstallations: [
                {
                    path: "/usr/bin/opencode",
                    source: "PATH",
                    kind: "cli",
                    version: "1.18.0",
                    active: true,
                },
            ],
            configPaths: {
                configDir: root,
                opencodeConfig: join(root, "opencode.json"),
                opencodeConfigFormat: "json",
                eidnaraConfig: user.path,
                tuiConfig: join(root, "tui.json"),
                tuiConfigFormat: "json",
                omoConfig: null,
            },
            projectDirectory: join(root, "p"),
            opencodeConfigHasPlugin: true,
            pluginRegisteredInLoadedLayers: true,
            tuiConfigHasPlugin: false,
            tuiConfigParseError: "Unexpected token",
            projectOpencodeConfig: { paths: [], hasPlugin: false, parseErrors: [] },
            eidnaraConfig: user,
            projectConfig: project,
            conflicts: {
                disposition: "disable",
                reasons: ["DCP"],
                found: ["dcpPlugin"],
                eidnaraEnabled: true,
                compactionEnabled: true,
                foldAuthority: { kind: "eidnara", reason: "summarizer chain: anthropic/x" },
                nativeCompaction: { auto: false, prune: true },
            },
        };
        const { bodyMarkdown } = await opencodeLogs.bundleIssueReport(
            report,
            "It fails",
            "No summary",
            {
                daemon: DAEMON,
                directory: root,
                now: NOW,
            },
        );
        expect(bodyMarkdown.split("\n")).toEqual([
            "## Title",
            "No summary",
            "",
            "## Description",
            "It fails",
            "",
            "## Environment",
            "- Eidnara: 0.1.0",
            "- OpenCode: 1.18.0 [cli]",
            "- OS: linux x64",
            "- Node: 24.15.0",
            "",
            "## User configuration",
            "- `enabled`: true",
            "- `history_summarizer.model` is set",
            "- keys that the schema does not know: 1",
            "",
            "## Project configuration",
            "- no file",
            "",
            "## OpenCode",
            "- installations found: 1",
            "- plugin registered in a configuration that OpenCode loads: true",
            "- plugin registered in the user's opencode.json: true",
            "- plugin registered in the user's tui.json: unknown",
            "- plugin registered in the project's opencode.json: false",
            "- the user's opencode.json reads: true",
            "- the user's tui.json reads: false",
            "- files of the project's opencode.json that do not read: 0",
            "- Eidnara enabled: true",
            plain("- fold authority¦: eidnara"),
            "- OpenCode's own compaction: auto false, prune true",
            "- conflicts looked for: true",
            "- conflict: dcpPlugin",
            "- list of sessions: ok",
            "",
            "## Daemon",
            "- storage: fail (storage_unavailable)",
            "- model 1 of the summarizer: anthropic, claude-haiku-4-5",
            "- model 2 of the summarizer: another provider, another model",
            "- last failed summary, model 1: credential_refused",
            "- last failed summary, model 2: provider_unsupported",
            "",
            "## Log",
            "- a file of 1 KB",
            "- lines read from its end: 2",
            "- 2 lines of free text, as each line of an earlier version is, are not in this report",
            "",
            ENDING,
        ]);
    });

    it("tells the facts of Pi, and for one session nothing that can be of another", async () => {
        const { root, project, common } = plainPlace();
        const report: piDiagnostics.PiDiagnosticReport = {
            ...common,
            piInstalled: true,
            piPath: "/usr/bin/pi",
            piVersion: null,
            settings: {
                path: join(root, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi", "npm:@acme/tools"],
            },
            configPaths: { agentDir: root, userConfig: null, projectConfig: project.path },
            userConfig: null,
            projectConfig: { ...project, exists: true, parseError: "bad", refusal: "syntax" },
            loadedConfigPaths: [],
            loadWarnings: ["one"],
            conflicts: { knownConflicts: [], otherPiExtensions: ["npm:@acme/tools"] },
            sessionDiscovery: "partial",
        };
        const { bodyMarkdown } = await piLogs.bundleIssueReport(report, "It fails", "No summary", {
            daemon: DAEMON,
            sessionFilter: "s",
            directory: root,
            now: NOW,
        });
        expect(bodyMarkdown.split("\n")).toEqual([
            "## Title",
            "[pi] No summary",
            "",
            "## Description",
            "It fails",
            "",
            "## Environment",
            "- Eidnara: 0.1.0",
            "- Pi: unknown version",
            "- OS: linux x64",
            "- Node: 24.15.0",
            "",
            "## User configuration",
            "- no place for it: the environment names no home",
            "",
            "## Project configuration",
            "- a file that holds no valid JSONC object",
            "",
            "## Pi",
            "- settings.json exists: true",
            "- settings.json reads: true",
            "- a package of Eidnara that loads: true",
            "- other packages: 1",
            "- configuration files that were loaded: 0",
            "- warnings of the configuration: 1",
            "- list of sessions: partial",
            "",
            "## Daemon",
            "- storage: fail (storage_unavailable)",
            "- model 1 of the summarizer: anthropic, claude-haiku-4-5",
            "- model 2 of the summarizer: another provider, another model",
            "- last failed summary: left out, since it can be of another session",
            "",
            "## Log",
            "- a file of 1 KB",
            "- lines read from its end: 2",
            "- 0 lines of free text, as each line of an earlier version is, are not in this report",
            // The log's two lines are of no session, so none is of the one that the report is on.
            "- no line of the session of this report stands among those that were read",
            "",
            ENDING,
        ]);
    });
});

describe.each([
    "OpenCode",
    "Pi",
] as const)("a report of %s that is made from the files", (harness) => {
    const { collectDiagnostics } = harness === "OpenCode" ? opencodeDiagnostics : piDiagnostics;
    function place() {
        const { root, project, log } = markedPlace();
        const user = join(root, "config", "eidnara", "eidnara.jsonc");
        writeFileSync(user, "{}");
        writeFileSync(join(project, ".eidnara", "eidnara.jsonc"), "{}");
        const report = async () => {
            const { bodyMarkdown } = await harnesses[harness].bundle(
                (await collectDiagnostics(project)) as never,
                "It fails",
                "No summary",
                { daemon: { chain: [] }, directory: root },
            );
            return (heading: string) =>
                bodyMarkdown.split(`\n## ${heading}\n`)[1]?.split("\n\n## ")[0]?.split("\n\n")[0];
        };
        return { root, project, user, log, report };
    }

    it("shows a number as it is written, and refuses what the loaders refuse", async () => {
        const { user, project, report } = place();
        const settings = { execute_threshold_tokens: { default: 90_000, "acme/a": 70_000 } };
        const shown = plain(
            "- `execute_threshold_tokens.default¦`: 90000\n- `execute_threshold_tokens` is set",
        );
        const unread = "- a file that cannot be opened or read, or that is larger than 1 MiB";
        const noObject = "- a file that holds no valid JSONC object";
        const padded = (bytes: number) => JSON.stringify(settings).padEnd(bytes);
        const files = [
            { file: user, heading: "User configuration" },
            { file: join(project, ".eidnara", "eidnara.jsonc"), heading: "Project configuration" },
        ];
        for (const { file, heading } of files)
            for (const [text, expected] of [
                [JSON.stringify(settings), shown],
                [padded(1 << 20), shown],
                [padded((1 << 20) + 1), unread],
                [`[${JSON.stringify(settings)}]`, noObject],
                ["null", noObject],
                ["{ ", noObject],
                ["{}", "- a file that sets nothing"],
            ] as const) {
                writeFileSync(file, text);
                expect((await report())(heading), text.slice(0, 40)).toBe(expected);
            }
        rmSync(user);
        expect((await report())("User configuration")).toBe("- no file");
    });

    // Rejects a report that shows the settings of a file which no reader read as the user's.
    it("shows no setting of a file under a home that was not decoded", async () => {
        const { root, report } = place();
        const saved = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = join(root, "home-\uFFFD");
        try {
            const tier = join(process.env.XDG_CONFIG_HOME, "eidnara");
            mkdirSync(tier, { recursive: true });
            writeFileSync(join(tier, "eidnara.jsonc"), '{ "memory": { "enabled": true } }');
            expect((await report())("User configuration")).toBe(
                "- a file that cannot be opened or read, or that is larger than 1 MiB",
            );
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
        }
    });

    // One report for each look of its run at the variable, with the link made or taken away at that look. The file at the
    // folded place is the user's at no moment: with the link the file behind it is read, and without it none. Rejects a
    // report that shows a setting of the folded file: one that asks for the fault alone, by a path that was made while
    // the link was not there. The report with no change is the control.
    it.each([
        "comes",
        "goes away",
    ])("shows no setting of the file at the folded place where a link %s at any look of a run at the home", async (what) => {
        const { root, report } = place();
        const saved = process.env.XDG_CONFIG_HOME;
        mkdirSync(join(root, "real", "deep"), { recursive: true });
        for (const [home, text] of [
            ["cfg", '{ "memory": { "enabled": false } }'],
            [join("real", "cfg"), '{ "memory": { "auto_capture": false } }'],
        ]) {
            mkdirSync(join(root, home, "eidnara"), { recursive: true });
            writeFileSync(join(root, home, "eidnara", "eidnara.jsonc"), text);
        }
        const makeLink = () => symlinkSync(join("real", "deep"), join(root, "link"));
        const given = process.env;
        try {
            let looks = 0;
            for (let changesAt = 0; changesAt <= looks; changesAt++) {
                rmSync(join(root, "link"), { force: true });
                if (what === "goes away") makeLink();
                process.env.XDG_CONFIG_HOME = `${root}/link/../cfg`;
                let reads = 0;
                process.env = new Proxy(given, {
                    get(env, name) {
                        if (name === "XDG_CONFIG_HOME" && ++reads === changesAt) {
                            if (what === "comes") makeLink();
                            else rmSync(join(root, "link"));
                        }
                        return env[name as string];
                    },
                });
                const shown = (await report())("User configuration") ?? "";
                process.env = given;
                looks = Math.max(looks, reads);
                const folded = shown.includes("`memory.enabled`");
                expect({ changesAt, folded }).toEqual({ changesAt, folded: false });
                if (changesAt > 0) continue;
                expect(shown).toBe(
                    what === "comes"
                        ? "- a file that cannot be opened or read, or that is larger than 1 MiB"
                        : "- `memory.auto_capture`: false",
                );
            }
            // The variable was read through the stand-in, so the reports behind the first had their change.
            expect(looks).toBeGreaterThan(0);
        } finally {
            process.env = given;
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
        }
    });

    it("tells the size of the log, and of a link in its place nothing that is behind it", async () => {
        const { root, log, report } = place();
        rmSync(log);
        expect((await report())("Log")).toBe("- no file");
        writeFileSync(log, "x".repeat(50 * 1024));
        expect((await report())("Log")).toStartWith("- a file of 50 KB\n");
        rmSync(log);
        const target = join(root, "private.txt");
        symlinkSync(target, log);
        const dangling = (await report())("Log");
        writeFileSync(target, "kanarie\n".repeat(50 * 1024));
        expect((await report())("Log")).toBe(dangling);
        expect(dangling).toBe(harness === "Pi" ? "- no file" : "- a file that cannot be read");
    });
});

describe("the size of the public report", () => {
    const write = async (title: string, description: string, much?: { log: string[] }) => {
        const { root, user, project, common } = plainPlace();
        if (much) {
            for (const tier of [user, project])
                Object.assign(tier, { exists: true, shown: shownSettings(markedConfiguration()) });
            writeFileSync(common.logFile.path, much.log.join("\n"));
        }
        const report = {
            ...common,
            piInstalled: true,
            piPath: null,
            piVersion: "1.10.0",
            settings: { path: null, exists: false, hasEidnaraPackage: false, packages: [] },
            configPaths: { agentDir: root, userConfig: user.path, projectConfig: project.path },
            userConfig: user,
            projectConfig: project,
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
        } as piDiagnostics.PiDiagnosticReport;
        const chain = Array.from({ length: 1_500 }, (_, at) => `acme/summarizer-${at}`);
        const daemon = much ? { ...DAEMON, chain } : DAEMON;
        const options = { daemon, directory: root, now: NOW };
        const { bodyMarkdown } = await piLogs.bundleIssueReport(
            report,
            description,
            title,
            options,
        );
        expect(Buffer.byteLength(bodyMarkdown)).toBeLessThanOrEqual(MAX_GITHUB_BODY_BYTES);
        return bodyMarkdown;
    };
    const factsOf = (body: string) => body.slice(body.lastIndexOf("\n\n## Environment\n"));

    it("cuts the text of the user and none of the facts", async () => {
        const short = await write("No summary", "It fails");
        expect(short).not.toContain("[truncated");
        const pasted = `## Environment\n- pasted\n${"€".repeat(40_000)}`;
        for (const [title, description] of [
            ["No summary", `It fails\n\`\`\`\n${pasted}`],
            ["€".repeat(40_000), "It fails"],
        ] as const) {
            const long = await write(title, description);
            expect(factsOf(long)).toBe(factsOf(short));
            expect(long.endsWith(ENDING)).toBe(true);
            expect(long).toContain("€\n");
            expect(long).toContain("\n[truncated for GitHub 64KB limit]\n");
            expect(long).not.toContain("\u{fffd}");
            // An open fence would take the facts for a part of the pasted text.
            expect(long.split("\n").filter((line) => line.startsWith("```")).length % 2).toBe(0);
        }
    });

    it("leaves room for the text of the user beside the most that each list of facts can hold", async () => {
        // Every key of the schema in both files, more models than are named, and more facts than are told, each a long one.
        const { decision, declined, no_summary: reasons } = LOG_FACTS.pass;
        const log = declined.flatMap((reason, at) =>
            reasons.map((no_summary, other) => {
                const fields = {
                    decision: decision[at % decision.length],
                    declined: reason,
                    served_from: "last_applied",
                    applied: false,
                    summary_begun: false,
                    no_summary,
                    elapsed_ms: 86_399_999,
                    daemon_ms: 86_399_999,
                    messages: 9_999_000 + other,
                };
                return `[2026-05-11T12:00:00.000Z] [eidnara][s${at}] fact pass ${JSON.stringify(fields)}`;
            }),
        );
        const description = "It stops here. ".repeat(500);
        const body = await write("No summary", description, { log });
        expect(body).toStartWith(`## Title\n[pi] No summary\n\n## Description\n${description}\n`);
        expect(body).not.toContain("[truncated");
        const models = body
            .split("\n")
            .filter((text) => /\bmodels? .*of the summarizer/.test(text));
        expect(models).toHaveLength(21);
        expect(models.slice(-2)).toEqual([
            "- model 20 of the summarizer: another provider, another model",
            "- models of the summarizer that are not named here: 1480",
        ]);
        expect(body).toContain("\nThe last 40 of these in their order:\n");
        expect(body).toContain(`messages ${9_998_999 + reasons.length}\n\nBelow the description`);
        expect(body).toEndWith(ENDING);
    });

    it("names each of twenty models of the summarizer, and says of more how many there are", () => {
        const modelsOf = (length: number) => {
            const chain = Array.from({ length }, () => "anthropic/claude-haiku-4-5");
            const lines: readonly string[] = daemonSection({ chain }, false).lines;
            return lines.filter((text) => /\bmodels? /.test(text));
        };
        const last = "- model 20 of the summarizer: anthropic, claude-haiku-4-5";
        expect([modelsOf(20).length, modelsOf(20).at(-1)]).toEqual([20, last]);
        expect([modelsOf(21).length, ...modelsOf(21).slice(-2)]).toEqual([
            21,
            last,
            "- models of the summarizer that are not named here: 1",
        ]);
    });
});

describe("versionOf", () => {
    it("writes a version anew from its numbers, and nothing that stands beside them", () => {
        const shown = {
            "1.18.0": "1.18.0",
            "v24.15.0": "24.15.0",
            "1.2.3.4": "1.2.3.4",
            "0.1.0-rc.2": "0.1.0-rc.2",
            "0.1.0-beta3\n": "0.1.0-beta.3",
            "01.2.3": "1.2.3",
        };
        for (const [text, version] of Object.entries(shown))
            expect(versionOf(text) as string, text).toBe(version);
        for (const text of [
            "1.2.3-acme",
            "1.2.3+acme",
            "1.2.3-rc.acme",
            "1.2.3 at /home/a",
            "1.2.3\nacme",
            "1.2",
            "1.2.3.4.5",
            "1.2.1234567",
            "",
        ])
            expect(versionOf(text) as string, text).toBe("another version");
        expect(versionOf(null) as string).toBe("unknown version");
    });
});

describe("modelOf", () => {
    it("names a provider of our list, and a model whose pieces are all known", () => {
        const shown = {
            "anthropic/claude-haiku-4-5": ["anthropic", "claude-haiku-4-5"],
            "openai/gpt-5.6-mini": ["openai", "gpt-5.6-mini"],
            "openai-codex/gpt-5.6-codex": ["openai-codex", "gpt-5.6-codex"],
            "google/gemini-2.5-flash-preview-09-2025": [
                "google",
                "gemini-2.5-flash-preview-09-2025",
            ],
            "amazon-bedrock/eu.anthropic.claude-haiku-4-5-20251001-v1:0": [
                "amazon-bedrock",
                "eu.anthropic.claude-haiku-4-5-20251001-v1:0",
            ],
            "acme/claude-haiku-4-5": ["another provider", "another model"],
        };
        for (const [reference, [provider, model]] of Object.entries(shown))
            expect(modelOf(reference), reference).toEqual({ provider, model } as never);
        for (const reference of [
            "anthropic/claude-haiku-4-5-acme",
            "anthropic/Claude-Haiku-4-5",
            "anthropic/claude_haiku",
            "anthropic/claude haiku",
            "anthropic/claude/haiku",
            "anthropic/claude--haiku",
            "anthropic/claude-123456789012",
            "anthropic/4-5",
            "anthropic/claude-1-2-3-4-5-6-7-8-9-10",
            "anthropic/",
            `amazon-bedrock/${["arn", "aws", "bedrock", "us-east-1", "123456789012", "inference-profile/claude"].join(":")}`,
        ])
            expect(modelOf(reference).model as string, reference).toBe("another model");
        expect(modelOf("claude-haiku-4-5")).toEqual(modelOf("acme/claude-haiku-4-5"));
    });
});
