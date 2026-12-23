import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, lstatSync } from "node:fs";
import { createRequire } from "node:module";
import { basename, join } from "node:path";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
} from "@eidnara/opencode/config/config-paths";
import { detectConfigFile } from "@eidnara/opencode/shared/jsonc-parser";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import { loadPiConfig } from "@eidnara/pi/config";
import { collectPiHistorySummarizerDumps, collectPiRecentSessions } from "../lib/diagnostics-pi";
import { displayedProjectPath } from "../lib/eidnara-modes";
import { writeNewFile } from "../lib/fs-utils";
import { describeHistorySummarizerDumps } from "../lib/history_summarizer-dumps";
import { capBodyToGithubLimit } from "../lib/issue-body";
import { readJsoncLenient } from "../lib/jsonc-config";
import {
    detectOmpBinary,
    getOmpSetting,
    getOmpVersion,
    OMP_UNSUPPORTED,
    type OmpBinaryInfo,
} from "../lib/omp-helpers";
import {
    getEidnaraLogPath,
    getOmpConfigPath,
    getOmpNonGlobalConfigSources,
    getOmpPackageDir,
    getOmpPluginsLockPath,
    getOmpSessionsRoot,
    hasHomeDir,
} from "../lib/paths";
import { type PromptIO, promptIO } from "../lib/prompts";
import { printableLine } from "../lib/terminal-text";
import {
    type DaemonStorageCheck,
    type DaemonStorageObservation,
    harnessStorageCheck,
    observeDaemonStorage,
} from "./daemon";

const LOADER_WARNING_MAX_LENGTH = 600;
type Status = "pass" | "warn" | "fail" | "info";
interface CheckResult {
    status: Status;
    message: string;
}
interface HealthReport {
    results: CheckResult[];
    pass: number;
    warn: number;
    fail: number;
}
interface DoctorDeps {
    prompts: PromptIO;
    detectOmpBinary: () => OmpBinaryInfo | null;
    getOmpVersion: typeof getOmpVersion;
    getOmpSetting: typeof getOmpSetting;
    now: () => Date;
    execFileSync: typeof execFileSync;
    spawnSync: typeof spawnSync;
}

export interface RunOmpDoctorOptions {
    issue?: boolean;
    cwd?: string;
    prompts?: PromptIO;
    deps?: Partial<DoctorDeps>;
    daemonStorage?: DaemonStorageObservation;
}

const DEFAULT_DEPS: DoctorDeps = {
    prompts: promptIO,
    detectOmpBinary,
    getOmpVersion,
    getOmpSetting,
    now: () => new Date(),
    execFileSync,
    spawnSync,
};

function add(results: CheckResult[], status: Status, message: string): void {
    results.push({ status, message });
}

function printResult(prompts: PromptIO, result: CheckResult): void {
    const line = `${result.status.toUpperCase()} ${result.message}`;
    if (result.status === "pass") prompts.log.success(line);
    else if (result.status === "warn") prompts.log.warn(line);
    else if (result.status === "info") prompts.log.info(line);
    else prompts.log.error(line);
}

function selfVersion(): string {
    const req = createRequire(import.meta.url);
    for (const path of ["../../package.json", "../package.json"]) {
        try {
            const value = req(path) as { version?: unknown };
            if (typeof value.version === "string") return value.version;
        } catch {
            // `req` throws for a candidate path with no readable package.json.
        }
    }
    return "unknown";
}

async function runHealthChecks(options: {
    cwd: string;
    prompts: PromptIO;
    deps: DoctorDeps;
    quiet?: boolean;
    storage?: DaemonStorageCheck;
}): Promise<HealthReport> {
    const results: CheckResult[] = [];
    const userConfigBase = eidnaraUserConfigBasePath();
    const loaded = loadPiConfig({ cwd: options.cwd });
    // OMP's config root hangs off the home directory; without one the derived paths would be
    // relative to the working directory, so they are neither reported nor scanned.
    const ompPathsAvailable = hasHomeDir();
    const omp = options.deps.detectOmpBinary();
    if (!omp) {
        add(results, "fail", "OMP binary not found on PATH or in standard user bin directories");
    } else {
        const version = options.deps.getOmpVersion(omp.path);
        if (!version) add(results, "fail", `OMP at ${omp.path} could not report its version`);
        else add(results, "pass", `OMP ${version} detected at ${omp.path}`);
        // Setup of an earlier release may have turned these off for the plugin; doctor names the way back and changes nothing.
        if (options.deps.getOmpSetting(omp.path, "compaction.enabled") === false) {
            add(
                results,
                "warn",
                "OMP native compaction is off. If an earlier Eidnara setup turned it off, turn it on again with `omp config set compaction.enabled true`",
            );
        }
        if (options.deps.getOmpSetting(omp.path, "memory.backend") === "off") {
            add(
                results,
                "info",
                "OMP automatic memory is off, as OMP has it by default. If you had it on ahead of an earlier Eidnara setup, set your backend again with `omp config set memory.backend <backend>`",
            );
        }
    }
    add(results, "fail", OMP_UNSUPPORTED);

    const projectConfig = detectConfigFile(eidnaraProjectConfigBasePath(options.cwd));
    if (userConfigBase === undefined) {
        // No absolute `HOME` or `XDG_CONFIG_HOME`: there is no user tier to check or create.
        add(
            results,
            "fail",
            "No user Eidnara config path: HOME and XDG_CONFIG_HOME are unset or not absolute",
        );
    }
    for (const [label, detected, required] of [
        ...(userConfigBase === undefined
            ? []
            : [["user", detectConfigFile(userConfigBase), true] as const]),
        ["project", projectConfig, false] as const,
    ]) {
        if (detected.format === "none") {
            if (required) {
                add(results, "warn", `No Eidnara user config at ${detected.path}`);
            } else {
                add(results, "info", `No project Eidnara config at ${detected.path}`);
            }
            continue;
        }
        // The runtime loader downgrades a malformed file to a warning and runs
        // on defaults, so the parse result is checked here to surface it as a failure.
        // A project file is repository content, so its failure line carries a fixed reason.
        const parsed = readJsoncLenient(detected.path);
        if (parsed.parseError && label === "project") {
            add(
                results,
                "fail",
                `Invalid Eidnara project config ${displayedProjectPath(detected.path)}: the file is unreadable, is not a JSONC object, or holds a reserved key such as constructor`,
            );
        } else if (parsed.parseError) {
            add(results, "fail", `Invalid Eidnara ${label} config: ${parsed.parseError}`);
        } else {
            add(results, "pass", `Eidnara ${label} config parses: ${basename(detected.path)}`);
        }
    }
    if (loaded.warnings.length === 0)
        add(results, "pass", "Eidnara runtime config loads successfully");
    else
        for (const warning of loaded.warnings.slice(0, 5)) {
            add(results, "warn", printableLine(warning, LOADER_WARNING_MAX_LENGTH));
        }

    if (!ompPathsAvailable) {
        add(results, "fail", "OMP user-level paths are unavailable: HOME is unset or not absolute");
    } else {
        add(results, "info", `OMP config: ${getOmpConfigPath()}`);
        add(results, "info", `OMP plugin lock: ${getOmpPluginsLockPath()}`);
        add(results, "info", `OMP sessions: ${getOmpSessionsRoot()}`);
    }
    const packageDir = getOmpPackageDir();
    if (packageDir) add(results, "info", `OMP package override: ${packageDir}`);
    for (const source of getOmpNonGlobalConfigSources(options.cwd)) {
        add(results, "info", `OMP non-global config: ${source}`);
    }
    const logPath = getEidnaraLogPath("pi");
    if (existsSync(logPath)) {
        // The shared logger drops records it cannot append, so a directory or FIFO named by
        // EIDNARA_LOG_PATH is broken logging, not an informational path.
        try {
            // `lstat` sees a symlink as a link, which the runtime logger refuses, so it fails here too.
            const stat = lstatSync(logPath);
            if (!stat.isFile()) throw new Error("not a regular file");
            add(
                results,
                "info",
                `Pi-compatible runtime log: ${logPath} (${(stat.size / 1024).toFixed(0)} KB)`,
            );
        } catch (error) {
            add(
                results,
                "fail",
                `Pi-compatible runtime log ${logPath} exists but could not be read: ${error instanceof Error ? error.message : String(error)}`,
            );
        }
    } else {
        add(results, "info", `Pi-compatible runtime log: ${logPath} (not created yet)`);
    }

    if (ompPathsAvailable) {
        const sessions = collectPiRecentSessions(getOmpSessionsRoot());
        if (sessions.status !== "ok") {
            add(
                results,
                "warn",
                `Some OMP session directories under ${getOmpSessionsRoot()} could not be read`,
            );
        }
        for (const line of describeHistorySummarizerDumps(
            collectPiHistorySummarizerDumps(sessions.sessions),
        )) {
            add(results, line.status, line.message);
        }
    }

    if (options.storage !== undefined)
        add(results, options.storage.status, options.storage.message);

    if (!options.quiet) for (const result of results) printResult(options.prompts, result);
    return {
        results,
        pass: results.filter((result) => result.status === "pass").length,
        warn: results.filter((result) => result.status === "warn").length,
        fail: results.filter((result) => result.status === "fail").length,
    };
}

function timestamp(date: Date): string {
    return date
        .toISOString()
        .replace(/[-:]/g, "")
        .replace(/\.\d{3}Z$/, "Z");
}

async function runIssueFlow(options: {
    cwd: string;
    prompts: PromptIO;
    deps: DoctorDeps;
    storage: DaemonStorageCheck | undefined;
}): Promise<number> {
    const title = await options.prompts.text("Issue title", {
        placeholder: "Short summary of the OMP problem",
        validate: (value) => (value.trim() ? undefined : "Title is required"),
    });
    const description = await options.prompts.text("Issue description", {
        placeholder: "What happened, expected behavior, and reproduction steps",
        validate: (value) => (value.trim() ? undefined : "Description is required"),
    });
    const report = await runHealthChecks({ ...options, quiet: true });
    const body = [
        "## Description",
        sanitizeDiagnosticText(description),
        "",
        "## OMP diagnostics",
        `- Eidnara CLI: ${selfVersion()}`,
        ...report.results.map(
            (result) =>
                `- ${result.status.toUpperCase()}: ${sanitizeDiagnosticText(result.message)}`,
        ),
    ].join("\n");
    const path = writeNewFile(
        join(options.cwd, `eidnara-omp-issue-${timestamp(options.deps.now())}`),
        `${capBodyToGithubLimit(body)}\n`,
    );
    options.prompts.log.success(`Sanitized report written to ${path}`);
    try {
        options.deps.execFileSync("gh", ["--version"], { stdio: "ignore" });
    } catch {
        options.prompts.log.info("gh CLI unavailable; submit the generated report manually");
        return 0;
    }
    try {
        options.deps.execFileSync("gh", ["auth", "status"], { stdio: "ignore" });
    } catch {
        options.prompts.log.info(
            "gh CLI is installed but not authenticated; submit the generated report manually",
        );
        return 0;
    }
    if (await options.prompts.confirm("Submit this issue on GitHub now?", false)) {
        const result = options.deps.spawnSync(
            "gh",
            [
                "issue",
                "create",
                "-R",
                "ahrav/eidnara",
                "--title",
                `[omp] ${sanitizeDiagnosticText(title)}`,
                "--body-file",
                path,
            ],
            { encoding: "utf-8", stdio: ["ignore", "pipe", "pipe"] },
        );
        if (result.status === 0) options.prompts.log.success(String(result.stdout).trim());
        else options.prompts.log.warn(String(result.stderr).trim());
    }
    return 0;
}

export async function runDoctor(options: RunOmpDoctorOptions = {}): Promise<number> {
    const deps: DoctorDeps = {
        ...DEFAULT_DEPS,
        prompts: options.prompts ?? DEFAULT_DEPS.prompts,
        ...options.deps,
    };
    const prompts = options.prompts ?? deps.prompts;
    const cwd = options.cwd ?? process.cwd();
    const storage = await harnessStorageCheck(
        options.daemonStorage ?? observeDaemonStorage(),
        loadPiConfig({ cwd }).config.host?.connection_file,
    );
    if (options.issue) return runIssueFlow({ cwd, prompts, deps, storage });

    prompts.intro("Eidnara for Oh My Pi (OMP) Doctor");
    const report = await runHealthChecks({ cwd, prompts, deps, storage });
    prompts.log.message(`Summary: PASS ${report.pass} / WARN ${report.warn} / FAIL ${report.fail}`);
    return report.fail === 0 ? 0 : 1;
}
