import { createRequire } from "node:module";
import { isPromptCancelledError } from "./lib/prompts";

export interface CliDispatchDependencies {
    runDaemon: (args: string[]) => Promise<number>;
    runReview: (args: string[]) => Promise<number>;
    runProjects: (args: string[]) => Promise<number>;
    settleDefaults: () => Promise<void>;
    stdout: (line: string) => void;
    stderr: (line: string) => void;
}

const defaultDependencies: CliDispatchDependencies = {
    runDaemon: async (args) => {
        const { runDaemonCommand } = await import("./commands/daemon");
        return runDaemonCommand(args);
    },
    runReview: async (args) => {
        const { runReviewCommand } = await import("./commands/review");
        return runReviewCommand(args);
    },
    runProjects: async (args) => {
        const { runProjectsCommand } = await import("./commands/projects");
        return runProjectsCommand(args);
    },
    settleDefaults: async () => {
        const installation = await import("@eidnara/opencode/shared/earlier-installation");
        const { installedManifestDigest } = await import("@eidnara/opencode/shared/host-lifecycle");
        installation.goByInstallation(() =>
            installedManifestDigest(import.meta.url, "@eidnara/cli"),
        );
        installation.settleDefaults();
    },
    stdout: (line) => console.log(line),
    stderr: (line) => console.error(line),
};

function getVersion(): string {
    const req = createRequire(import.meta.url);
    for (const relPath of ["../../package.json", "../package.json"]) {
        try {
            const pkg = req(relPath) as { version?: unknown };
            if (typeof pkg.version === "string" && pkg.version.length > 0) {
                return pkg.version;
            }
        } catch {}
    }
    return "0.0.0";
}

export function usageText(): string {
    return [
        "",
        "  Eidnara CLI",
        "  -----------",
        "",
        "  Commands:",
        "    setup            Interactive setup wizard",
        "    doctor           Check and fix configuration issues",
        "    daemon start     Start the managed eidnara-host",
        "    daemon stop      Stop the managed eidnara-host",
        "    daemon restart   Restart the managed eidnara-host as one transaction",
        "    daemon status    Show lifecycle and readiness state without mutation",
        "    daemon doctor    Run read-only lifecycle diagnostics",
        "    review list      List completed MemoryReviewer outcomes for a project",
        "    review show      Show the proposal a completed outcome selected",
        "    review outcome   Show a decision's unretired serves and the serves disputed after",
        "    review status    Show host-wide MemoryReviewer counters",
        "    `eidnara projects [--json]`: show up to 256 projects of this data root, with their stored memory counts and what waits in each, and say how many more were not shown. It reads only and sends nothing to a model.",
        "",
        "  Daemon output:",
        "    --json            Emit one eidnara.daemon/v1 JSON object",
        "",
        "  Doctor options:",
        "    doctor --force   Repair configuration conflicts",
        "    doctor --issue   Write a redacted report, and post it as a public issue if you say so",
        "",
        "  Harness selection:",
        "    --harness opencode    Target OpenCode only",
        "    --harness pi          Target Pi only",
        "    (default: auto-detect, prompt if multiple installed)",
        "",
        "  Usage:",
        "    eidnara setup",
        "        # add --dry-run to preview the wizard without writing any files",
        "    eidnara doctor",
        "    eidnara doctor --issue",
        "    eidnara daemon status --json",
        "    eidnara review list --project /path/to/project",
        "    eidnara review show <causal-identity> --json",
        "",
    ].join("\n");
}

const HELP_FLAGS: ReadonlySet<string> = new Set(["--help", "-h"]);
const SETUP_FLAGS: ReadonlySet<string> = new Set(["--dry-run", ...HELP_FLAGS]);
const DOCTOR_FLAGS: ReadonlySet<string> = new Set(["--force", "--issue", ...HELP_FLAGS]);

function unknownArguments(argv: string[], allowed: ReadonlySet<string>): string[] {
    const unknown: string[] = [];
    let harnessSeen = false;
    for (let i = 0; i < argv.length; i++) {
        const token = argv[i];
        if (token === "--harness" && !harnessSeen) {
            harnessSeen = true;
            i++;
            continue;
        }
        if (!allowed.has(token)) unknown.push(token);
    }
    return unknown;
}

export async function dispatchCli(
    argv: string[] = process.argv.slice(2),
    dependencies: CliDispatchDependencies = defaultDependencies,
): Promise<number> {
    if (argv.length === 0 || argv[0] === "--help" || argv[0] === "-h" || argv[0] === "help") {
        dependencies.stdout(usageText());
        return 0;
    }

    if (argv[0] === "--version" || argv[0] === "-v") {
        dependencies.stdout(getVersion());
        return 0;
    }

    const command = argv[0];
    const rest = argv.slice(1);

    if (command === "setup" || command === "doctor") {
        // A removed action such as `doctor repair-db` must not run an ordinary check and exit 0.
        const unknown = unknownArguments(rest, command === "setup" ? SETUP_FLAGS : DOCTOR_FLAGS);
        if (unknown.length > 0) {
            const noun = unknown.length === 1 ? "argument" : "arguments";
            dependencies.stderr(`Unknown ${command} ${noun}: ${unknown.join(" ")}`);
            dependencies.stdout(usageText());
            return 1;
        }
        if (rest.some((token) => HELP_FLAGS.has(token))) {
            dependencies.stdout(usageText());
            return 0;
        }
    }

    try {
        if (command === "daemon") {
            // A daemon of this release would be taken for one that stood before.
            if (rest[0] === "start" || rest[0] === "restart") await dependencies.settleDefaults();
            return await dependencies.runDaemon(rest);
        }

        if (command === "review") {
            return await dependencies.runReview(rest);
        }

        if (command === "projects") {
            return await dependencies.runProjects(rest);
        }

        if (command === "setup") {
            const { runSetup } = await import("./commands/setup");
            return await runSetup(rest);
        }

        if (command === "doctor") {
            const { runDoctor } = await import("./commands/doctor");
            return await runDoctor({
                force: rest.includes("--force"),
                issue: rest.includes("--issue"),
                argv: rest,
            });
        }
    } catch (error) {
        // The command did not do what it was called for, so nothing that waits for its success goes on.
        if (isPromptCancelledError(error)) return 1;
        throw error;
    }

    dependencies.stderr(`Unknown command: ${command}`);
    dependencies.stdout(usageText());
    return 1;
}
