import { afterEach, describe, expect, it, spyOn } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadPluginConfigDetailed } from "../config";
import {
    CONFLICT_WARNING_HEADER,
    type ConflictWarning,
    formatConflictShort,
} from "./conflict-detector";
import {
    AUTHORITY_PENDING_WARNING,
    foldAuthorityStatus,
    formatFoldAuthorityLines,
    type PluginFoldAuthority,
    parseDaemonFoldAuthority,
    pluginFoldAuthority,
    publishOnChange,
    RESTART_OTHER_INSTANCES_STEP,
    ROOT_MISMATCH_WARNING,
    reportFoldAuthority,
    withDiskAuthority,
} from "./fold-authority-status";

const STATUS_FIXTURE = JSON.parse(
    readFileSync(join(import.meta.dir, "__fixtures__", "fold-authority-status.json"), "utf-8"),
) as {
    pending: Array<{ reason: string; segment: string; step: string }>;
    stalled_applied: string;
};
const USER_CONFIG = "/home/u/.config/eidnara/eidnara.jsonc";
const TAIL =
    "session ses (last active 0s ago): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: idle, publish failures: 0, surface inactive";

function summary(authority: string, path = USER_CONFIG, tail = TAIL): string {
    return `fold authority ${authority}; user config ${path}; ${tail}`;
}

function plugin(overrides: Partial<PluginFoldAuthority> = {}): PluginFoldAuthority {
    return {
        startup: { kind: "eidnara", reason: "summarizer chain: test/model" },
        userConfigPath: USER_CONFIG,
        readDisk: () => ({ kind: "eidnara", reason: "summarizer chain: test/model" }),
        publish: () => {},
        ...overrides,
    };
}

describe("parseDaemonFoldAuthority", () => {
    it("reads an older summary without the prefix as unknown with no path", () => {
        expect(parseDaemonFoldAuthority(TAIL)).toEqual({ applied: "unknown", stalled: false });
        expect(parseDaemonFoldAuthority(undefined)).toEqual({ applied: "unknown", stalled: false });
    });

    it("reads the applied authority and the user-tier path", () => {
        expect(parseDaemonFoldAuthority(summary("native"))).toEqual({
            applied: "native",
            pending: undefined,
            userConfigPath: USER_CONFIG,
            stalled: false,
        });
        expect(parseDaemonFoldAuthority(summary("unadopted (intent eidnara)")).applied).toBe(
            "unadopted",
        );
    });

    it("reads a pending target and its reason", () => {
        const parsed = parseDaemonFoldAuthority(
            summary(
                "eidnara; fold authority pending native: another binding is open on this session",
            ),
        );
        expect(parsed.applied).toBe("eidnara");
        expect(parsed.pending).toEqual({
            target: "native",
            reason: "another binding is open on this session",
        });
    });

    it("decodes a marked path and reads an unmarked one literally", () => {
        const path = (text: string) =>
            parseDaemonFoldAuthority(summary("native", text)).userConfigPath;
        expect(path("none")).toBeUndefined();
        expect(path("encoded:/Users/a%20b/eidnara.jsonc")).toBe("/Users/a b/eidnara.jsonc");
        expect(path("encoded:/Users/%E0%A4%A/eidnara.jsonc")).toBeUndefined();
        expect(path("/Users/a%20b/eidnara.jsonc")).toBe("/Users/a%20b/eidnara.jsonc");
        expect(path("/Users/a b/eidnara.jsonc")).toBeUndefined();
        // A decoded control character would reach the status text the daemon sanitized.
        expect(path("encoded:/Users/a%1B%5B31mb/eidnara.jsonc")).toBeUndefined();
        expect(path("encoded:/Users/a%0Ab/eidnara.jsonc")).toBeUndefined();
    });

    it("reads a stalled summarizer from the authority prefix", () => {
        const stalled = summary("eidnara, summarizer stalled (no models at the last pass)");
        expect(parseDaemonFoldAuthority(stalled)).toEqual({
            applied: "eidnara",
            pending: undefined,
            userConfigPath: USER_CONFIG,
            stalled: true,
        });
        const noModelsTail = TAIL.replace(
            "last history_summarizer: idle",
            "last history_summarizer: no fire: no_models",
        );
        expect(parseDaemonFoldAuthority(summary("native", USER_CONFIG, noModelsTail)).stalled).toBe(
            false,
        );
        expect(
            parseDaemonFoldAuthority(summary("eidnara", USER_CONFIG, noModelsTail)).stalled,
        ).toBe(true);
    });

    it("says what the user's file has to do with a stall", () => {
        for (const [why, words] of [
            ["no models", "its last pass found no summarizer model"],
            ["Eidnara off", "enabled is off in the user's file, so it makes no new summary"],
            [
                "compaction off",
                "compaction.enabled is off in the user's file, so it makes no new summary",
            ],
            ["the harness compacts", "another compaction is on, so it makes no new summary"],
            [
                "configuration unread",
                "the user's file cannot be read or holds an unknown key, so no new summary is made until it is right",
            ],
        ]) {
            const said = summary(`eidnara, summarizer stalled (${why} at the last pass)`);
            const status = foldAuthorityStatus(plugin({}), said);
            expect(status.stalled).toBe(true);
            expect(formatFoldAuthorityLines(status)).toContain(
                `- Summarizer stalled: the session folds with Eidnara, and ${words}`,
            );
        }
    });

    it("keeps the prefix when the daemon truncates the summary inside the tail", () => {
        const long = `/home/u/${"deep/".repeat(90)}eidnara.jsonc`;
        const truncated = summary(
            "eidnara, summarizer stalled (no models at the last pass); fold authority pending native: another binding is open on this session",
            long,
        ).slice(0, 500);
        const parsed = parseDaemonFoldAuthority(truncated);
        expect(parsed.stalled).toBe(true);
        expect(parsed.pending?.target).toBe("native");
        expect(parsed.userConfigPath).toBeUndefined();
    });
});

describe("foldAuthorityStatus", () => {
    it("raises the pending warning with the restart step", () => {
        const status = foldAuthorityStatus(
            plugin(),
            summary(
                "native; fold authority pending eidnara: another binding is open on this session",
            ),
        );
        expect(status.warnings).toHaveLength(1);
        expect(status.warnings[0]?.startsWith(AUTHORITY_PENDING_WARNING)).toBe(true);
        expect(status.label).toBe(
            `fold authority pending eidnara: ${RESTART_OTHER_INSTANCES_STEP}`,
        );
    });

    it("raises the root mismatch naming both paths and the daemon restart", () => {
        const status = foldAuthorityStatus(
            plugin(),
            summary("eidnara", "/root/.config/eidnara/eidnara.jsonc"),
        );
        expect(status.warnings).toEqual([
            `${ROOT_MISMATCH_WARNING}: the daemon reads /root/.config/eidnara/eidnara.jsonc and this plugin reads ${USER_CONFIG}; run \`eidnara daemon restart\`.`,
        ]);
        expect(status.label).toBe(`${ROOT_MISMATCH_WARNING}: run \`eidnara daemon restart\``);
    });

    it("raises nothing for an identical or an absent path", () => {
        expect(foldAuthorityStatus(plugin(), summary("eidnara")).warnings).toEqual([]);
        const absent = foldAuthorityStatus(plugin(), summary("eidnara", "none"));
        expect(absent.warnings).toEqual([]);
        expect(absent.daemon_user_config).toBeUndefined();
        expect(formatFoldAuthorityLines(absent)).toContain(
            `- User config: daemon unknown, plugin ${USER_CONFIG}`,
        );
        expect(foldAuthorityStatus(plugin(), TAIL).warnings).toEqual([]);
    });

    it("labels a stalled summarizer apart from a native authority and a pending change", () => {
        const stalled = foldAuthorityStatus(
            plugin(),
            summary("eidnara, summarizer stalled (no models at the last pass)"),
        );
        expect(stalled.label).toBe("summarizer stalled at the last pass: no summarizer model");
        expect(stalled.warnings).toEqual([]);
        expect(foldAuthorityStatus(plugin(), summary("native")).label).toBeUndefined();
        const both = foldAuthorityStatus(
            plugin(),
            summary(
                "eidnara, summarizer stalled (no models at the last pass); fold authority pending native: another binding is open on this session",
            ),
        );
        expect(both.label).toBe(
            `fold authority pending native: ${RESTART_OTHER_INSTANCES_STEP} · summarizer stalled at the last pass: no summarizer model`,
        );
    });

    it("says who compacts where the agent has its drops alone, and not where a summarizer was named since", () => {
        const said =
            "Eidnara makes no summary here; the agent can drop tool output, and OpenCode compacts.";
        const none = { kind: "native", reason: "no summarizer" } as const;
        const editsAlone = { editsAlone: true, readDisk: () => none };
        // A pass of an earlier configuration left the stall of the last one.
        const left = "eidnara; last history_summarizer: no fire: no_models";
        for (const applied of ["eidnara", "unadopted (intent eidnara)", left]) {
            const status = foldAuthorityStatus(plugin(editsAlone), summary(applied));
            expect(status.label).toBe(said);
            const lines = formatFoldAuthorityLines(status);
            expect(lines).toContain(`- ${said}`);
            expect(lines.join("\n")).not.toMatch(/Daemon applied|stalled/);
        }
        const named = { kind: "eidnara", reason: "summarizer chain: test/model" } as const;
        const since = { ...editsAlone, readDisk: () => named };
        const stall = "eidnara, summarizer stalled (no models at the last pass)";
        for (const [authority, applied, label] of [
            [since, "eidnara", undefined],
            [editsAlone, stall, "summarizer stalled at the last pass: no summarizer model"],
        ] as const) {
            const status = foldAuthorityStatus(plugin(authority), summary(applied));
            expect(status.label).toBe(label);
            expect(formatFoldAuthorityLines(status)).toContain(
                "- Daemon applied (session.status): Eidnara folds",
            );
        }
        // The harness's own array goes out there, or nobody knows what does.
        for (const applied of ["native", "unadopted (intent native)", undefined]) {
            const summarized = applied === undefined ? TAIL : summary(applied);
            const status = foldAuthorityStatus(plugin(editsAlone), summarized);
            expect(status.label).toBeUndefined();
            expect(formatFoldAuthorityLines(status).join("\n")).toContain("- Daemon applied");
        }
    });

    it("parses every daemon segment in the shared status fixture and names its step", () => {
        expect(STATUS_FIXTURE.pending.map((row) => row.reason)).toEqual([
            "sibling_bound",
            "not_quiescent",
            "later_bind",
        ]);
        for (const row of STATUS_FIXTURE.pending) {
            const status = foldAuthorityStatus(plugin(), summary(`native; ${row.segment}`));
            expect(status.pending).toEqual({
                target: "eidnara",
                reason: row.segment.slice(row.segment.indexOf(": ") + 2),
                step: row.step,
            });
        }
        expect(STATUS_FIXTURE.pending[0]?.step).toBe(RESTART_OTHER_INSTANCES_STEP);
        const stalled = parseDaemonFoldAuthority(summary(STATUS_FIXTURE.stalled_applied));
        expect(stalled).toMatchObject({ applied: "eidnara", stalled: true });
    });

    it("compares configuration roots from the daemon's encoded path, not file names", () => {
        const jsonFile = foldAuthorityStatus(
            plugin({ userConfigPath: "/home/u/.config/eidnara/eidnara.json" }),
            summary("eidnara"),
        );
        expect(jsonFile.warnings).toEqual([]);
        const spacedRoot = "/home/a  b;c/.config/eidnara/eidnara.jsonc";
        const same = foldAuthorityStatus(
            plugin({ userConfigPath: spacedRoot }),
            summary("eidnara", "encoded:/home/a%20%20b%3Bc/.config/eidnara/eidnara.jsonc"),
        );
        expect(same.daemon_user_config).toBe(spacedRoot);
        expect(same.warnings).toEqual([]);
        const distinct = foldAuthorityStatus(
            plugin({ userConfigPath: "/home/a b;c/.config/eidnara/eidnara.jsonc" }),
            summary("eidnara", "encoded:/home/a%20%20b%3Bc/.config/eidnara/eidnara.jsonc"),
        );
        expect(distinct.warnings[0]).toStartWith(ROOT_MISMATCH_WARNING);
    });

    it("compares configuration roots after normalizing each path", () => {
        const daemonPaths = [
            "encoded:/home/u//.config/eidnara/eidnara.jsonc",
            "encoded:/home/u/.config/./eidnara/eidnara.jsonc",
            "/home/u/.config/eidnara//eidnara.jsonc",
        ];
        for (const path of daemonPaths) {
            expect(foldAuthorityStatus(plugin(), summary("eidnara", path)).warnings).toEqual([]);
        }
        expect(
            foldAuthorityStatus(
                plugin({ userConfigPath: "/home/u//.config/eidnara/eidnara.jsonc" }),
                summary("eidnara"),
            ).warnings,
        ).toEqual([]);
    });

    // The daemon names the file by the home as it is spelled. Rejects a comparison that folds `link/..` to the link's directory.
    // The directory is made under the resolved temporary directory, so a link on the way to it adds no second spelling.
    it("takes a home with `..` behind a link for the directory it leads to", () => {
        const dir = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-fold-root-"));
        try {
            mkdirSync(join(dir, "real", "deep"), { recursive: true });
            symlinkSync(join("real", "deep"), join(dir, "link"));
            const daemon = summary("eidnara", `${dir}/link/../cfg/eidnara/eidnara.jsonc`);
            const warnings = (home: string) =>
                foldAuthorityStatus(
                    plugin({ userConfigPath: join(dir, home, "cfg/eidnara/eidnara.jsonc") }),
                    daemon,
                ).warnings;
            expect(warnings("real")).toEqual([]);
            expect(warnings(".")[0]).toStartWith(ROOT_MISMATCH_WARNING);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    // A plugin follows the links ahead of a `..`, and the daemon names its file by the home as it is spelled. Rejects a
    // comparison of the spellings, and one that takes every root below one link for the same.
    it("takes one directory under two spellings for one root, and two directories for two", () => {
        const dir = mkdtempSync(join(tmpdir(), "eidnara-fold-linked-"));
        try {
            mkdirSync(join(dir, "store", "cfg", "eidnara"), { recursive: true });
            mkdirSync(join(dir, "store", "other", "eidnara"), { recursive: true });
            symlinkSync("store", join(dir, "one"));
            symlinkSync("store", join(dir, "two"));
            const daemon = summary("eidnara", `${dir}/one/cfg/eidnara/eidnara.jsonc`);
            const warnings = (home: string) =>
                foldAuthorityStatus(
                    plugin({ userConfigPath: join(dir, home, "eidnara/eidnara.jsonc") }),
                    daemon,
                ).warnings;
            expect(warnings("two/cfg")).toEqual([]);
            expect(warnings("two/other")[0]).toStartWith(ROOT_MISMATCH_WARNING);
            const looks = spyOn(realpathSync, "native");
            try {
                expect(warnings("one/cfg")).toEqual([]);
                expect(looks).not.toHaveBeenCalled();
                expect(warnings("two/cfg")).toEqual([]);
                expect(looks).toHaveBeenCalled();
            } finally {
                looks.mockRestore();
            }
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it("reads the configuration on disk only for the surfaces that show it", () => {
        let reads = 0;
        const counted = plugin({
            readDisk: () => {
                reads += 1;
                return { kind: "native", reason: "no summarizer model is configured" };
            },
        });
        const status = foldAuthorityStatus(counted, summary("eidnara"));
        expect(reads).toBe(0);
        expect(status.disk).toBeUndefined();
        expect(formatFoldAuthorityLines(status).some((line) => line.startsWith("- On disk"))).toBe(
            false,
        );
        expect(withDiskAuthority(status, counted).disk).toBe(
            "OpenCode's native compaction folds (no summarizer model is configured)",
        );
        expect(reads).toBe(1);
    });

    it("shows the disk, startup, and applied authorities with their sources", () => {
        const withNativeDisk = plugin({
            readDisk: () => ({ kind: "native", reason: "no summarizer model is configured" }),
        });
        const status = withDiskAuthority(
            foldAuthorityStatus(
                withNativeDisk,
                summary(
                    "eidnara; fold authority pending native: it applies at the next bind while the session is quiescent",
                ),
            ),
            withNativeDisk,
        );
        expect(formatFoldAuthorityLines(status)).toEqual([
            "### Fold Authority",
            "- On disk: OpenCode's native compaction folds (no summarizer model is configured)",
            "- Plugin startup: Eidnara folds (summarizer chain: test/model)",
            "- Daemon applied (session.status): Eidnara folds",
            "- Pending: native (it applies at the next bind while the session is quiescent); keep other OpenCode instances on this session closed, then restart this one so it binds the session again",
            `- User config: daemon ${USER_CONFIG}, plugin ${USER_CONFIG}`,
            `- ⚠ ${status.warnings[0]}`,
        ]);
    });

    it("renders a project key with Markdown punctuation as literal text in the Markdown lines only", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-fold-markdown-"));
        try {
            mkdirSync(join(directory, ".eidnara"));
            const configPath = join(directory, ".eidnara", "eidnara.jsonc");
            writeFileSync(configPath, JSON.stringify({ "**future**[x](y)``z": 1 }));
            const disk = pluginFoldAuthority(
                directory,
                { config: {}, admission: { status: "admitted" } },
                () => {},
            );
            const status = withDiskAuthority(foldAuthorityStatus(disk, summary("eidnara")), disk);
            const reason =
                'unresolved (Unknown Eidnara configuration key "**future**[x](y)``z" in ' +
                `${configPath}. Remove or rename the key, or update Eidnara to a version that recognizes it.)`;

            expect(formatFoldAuthorityLines(status)[1]).toBe(`- On disk: ${reason}`);
            expect(formatFoldAuthorityLines(status, { markdown: true })[1]).toBe(
                `- On disk: \`\`\` ${reason} \`\`\``,
            );
        } finally {
            rmSync(directory, { recursive: true, force: true });
        }
    });

    it("shows user config paths in display form", () => {
        const raw = "/srv/cfg/\u001b]52;c;x\u0007/eidnara.jsonc";
        const status = foldAuthorityStatus(plugin({ userConfigPath: raw }), summary("eidnara"));
        expect(
            formatFoldAuthorityLines(status).find((line) => line.startsWith("- User config:")),
        ).toBe(
            `- User config: daemon ${USER_CONFIG}, plugin /srv/cfg/\\u001b]52;c;x\\u0007/eidnara.jsonc`,
        );
    });

    it("publishes a warn conflict that formats under the warning header, and a clear state", () => {
        const published: Array<[ConflictWarning | undefined, string]> = [];
        const publish = (warning: ConflictWarning | undefined, sessionId: string) =>
            published.push([warning, sessionId]);
        const status = reportFoldAuthority(
            plugin({ publish }),
            summary(
                "native; fold authority pending eidnara: another binding is open on this session",
            ),
            "ses_pending",
        );
        const [[warning]] = published as [[ConflictWarning, string]];
        expect(published).toEqual([
            [{ disposition: "warn", reasons: status.warnings, unresolved: [] }, "ses_pending"],
        ]);
        expect(formatConflictShort(warning).startsWith(CONFLICT_WARNING_HEADER)).toBe(true);
        reportFoldAuthority(plugin({ publish }), summary("eidnara"), "ses_pending");
        expect(published[1]).toEqual([undefined, "ses_pending"]);
    });
});

describe("publishOnChange", () => {
    const pending: ConflictWarning = {
        disposition: "warn",
        reasons: [`${AUTHORITY_PENDING_WARNING}. first`],
        unresolved: [],
    };
    const changed: ConflictWarning = {
        ...pending,
        reasons: [`${AUTHORITY_PENDING_WARNING}. second`],
    };

    it("forwards a session's first state and every change, and nothing else", () => {
        const delivered: Array<[ConflictWarning | undefined, string]> = [];
        const publish = publishOnChange(async (warning, sessionId) => {
            delivered.push([warning, sessionId]);
            return true;
        }, 8);

        publish(undefined, "ses_a");
        publish(undefined, "ses_a");
        publish(pending, "ses_a");
        publish(pending, "ses_a");
        publish(changed, "ses_a");
        publish(undefined, "ses_a");
        publish(pending, "ses_b");

        expect(delivered).toEqual([
            [undefined, "ses_a"],
            [pending, "ses_a"],
            [changed, "ses_a"],
            [undefined, "ses_a"],
            [pending, "ses_b"],
        ]);
    });

    it("forwards an unchanged state again after a delivery that failed or threw", async () => {
        const outcomes = [Promise.resolve(false), Promise.reject(new Error("prompt down"))];
        let delivered = 0;
        const publish = publishOnChange(() => {
            delivered += 1;
            return outcomes.shift() ?? Promise.resolve(true);
        }, 8);

        publish(pending, "ses_a");
        await Promise.resolve();
        publish(pending, "ses_a");
        await Promise.resolve();
        publish(pending, "ses_a");
        await Promise.resolve();
        publish(pending, "ses_a");

        expect(delivered).toBe(3);
    });
});

describe("pluginFoldAuthority", () => {
    const origXdg = process.env.XDG_CONFIG_HOME;
    const dirs: string[] = [];
    afterEach(() => {
        if (origXdg === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = origXdg;
        for (const dir of dirs.splice(0)) rmSync(dir, { recursive: true, force: true });
    });

    it("keeps the startup authority while the disk authority follows the file", () => {
        const xdg = mkdtempSync(join(tmpdir(), "eidnara-fold-status-"));
        const project = mkdtempSync(join(tmpdir(), "eidnara-fold-project-"));
        dirs.push(xdg, project);
        process.env.XDG_CONFIG_HOME = xdg;
        const file = join(xdg, "eidnara", "eidnara.jsonc");
        mkdirSync(join(xdg, "eidnara"), { recursive: true });
        writeFileSync(file, JSON.stringify({ history_summarizer: { model: "prov/model" } }));

        const authority = pluginFoldAuthority(project, loadPluginConfigDetailed(project), () => {});
        writeFileSync(file, JSON.stringify({}));

        expect(authority.userConfigPath).toBe(file);
        expect(authority.startup.kind).toBe("eidnara");
        expect(authority.readDisk().kind).toBe("native");

        writeFileSync(file, JSON.stringify({ not_a_key: true }));
        const refused = authority.readDisk();
        expect(refused.kind).toBe("unresolved");
    });

    // Rejects a status that has Eidnara fold where OpenCode does, and one that hides the agent's own drops there.
    it("gives the folds to OpenCode where its own compaction is on, and keeps the agent's drops", () => {
        const project = mkdtempSync(join(tmpdir(), "eidnara-fold-project-"));
        dirs.push(project);
        writeFileSync(join(project, "opencode.json"), '{"compaction":{"auto":true}}');
        process.env.XDG_CONFIG_HOME = join(project, "xdg");
        mkdirSync(join(project, "xdg", "eidnara"), { recursive: true });
        const user = { history_summarizer: { model: "prov/model" }, compaction: { edits: true } };
        writeFileSync(join(project, "xdg/eidnara/eidnara.jsonc"), JSON.stringify(user));
        const authority = pluginFoldAuthority(project, loadPluginConfigDetailed(project), () => {});
        expect([authority.startup.kind, authority.editsAlone]).toEqual(["eidnara", false]);
        authority.judge();
        const reason = "OpenCode auto-compaction is enabled (compaction.auto=true)";
        expect(authority.startup).toEqual({ kind: "native", reason, disabled: true });
        expect(authority.editsAlone).toBe(true);
        expect(authority.readDisk()).toEqual(authority.startup);
    });
});
