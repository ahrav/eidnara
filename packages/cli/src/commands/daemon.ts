import { parse } from "node:path";
import {
    createManagedLifecyclePolicy,
    type DaemonResultV1,
    type LifecycleCommand,
    resolveLifecycleDataRoot,
    sensitiveRootsFor,
} from "@eidnara/opencode/shared/host-lifecycle";
import { sanitizeDiagnosticText } from "@eidnara/opencode/shared/redaction";
import {
    formatAwsCredentialsHealth,
    UNKNOWN_AWS_CREDENTIALS,
} from "@eidnara/opencode/shared/source-health";
import { TERMINAL_CONTROL_CHARS } from "../lib/terminal-text";

const ACTIONS = new Set<LifecycleCommand>(["start", "stop", "restart", "status", "doctor"]);

/** Parent package this command reports to the managed lifecycle policy; the host release contract lists it under `packages.parents`. */
export const PARENT_PACKAGE_NAME = "@eidnara/cli";

/** Bounds redacted version text so a peer cannot flood the terminal or the JSON result. */
const MAX_VERSION_TEXT_LEN = 128;

interface DaemonPolicy {
    start(): Promise<DaemonResultV1>;
    stop(): Promise<DaemonResultV1>;
    restart(): Promise<DaemonResultV1>;
    status(): Promise<DaemonResultV1>;
    doctor(): Promise<DaemonResultV1>;
}

export interface DaemonCommandDependencies {
    createPolicy: (
        env: Record<string, string | undefined>,
        action: LifecycleCommand,
    ) => DaemonPolicy;
    stdout: (line: string) => void;
    stderr: (line: string) => void;
    env: Record<string, string | undefined>;
}

const defaultDependencies: DaemonCommandDependencies = {
    createPolicy: (env, action) =>
        createManagedLifecyclePolicy({
            mode: action === "status" || action === "doctor" ? "observational" : "mutating",
            declaringModuleUrl: import.meta.url,
            parentPackageName: PARENT_PACKAGE_NAME,
            env,
        }),
    stdout: (line) => console.log(line),
    stderr: (line) => console.error(line),
    env: process.env,
};

function usage(): string {
    return "Usage: eidnara daemon <start|stop|restart|status|doctor> [--json]";
}

function parseArgs(args: string[]): { action: LifecycleCommand; json: boolean } | null {
    if (args.length < 1 || args.length > 2) return null;
    const [action, option] = args;
    if (action === undefined || !ACTIONS.has(action as LifecycleCommand)) return null;
    if (option !== undefined && option !== "--json") return null;
    return { action: action as LifecycleCommand, json: option === "--json" };
}

async function invoke(policy: DaemonPolicy, action: LifecycleCommand): Promise<DaemonResultV1> {
    switch (action) {
        case "start":
            return policy.start();
        case "stop":
            return policy.stop();
        case "restart":
            return policy.restart();
        case "status":
            return policy.status();
        case "doctor":
            return policy.doctor();
    }
}

function redactResult(
    result: DaemonResultV1,
    env: Record<string, string | undefined>,
): DaemonResultV1 {
    const root = resolveLifecycleDataRoot(env);
    const sensitiveRoots = root.ok ? sensitiveRootsFor(root.root, env) : [];
    const redact = (value: string | null): string | null => {
        if (value === null) return null;
        try {
            // Version text may embed a sensitive root mid-string, so redaction replaces every occurrence.
            let redacted = value;
            for (const sensitiveRoot of sensitiveRoots) {
                // A filesystem root such as `/` names nothing private and would
                // match every separator, including the one in `eidnara-host/0.1.0`.
                if (parse(sensitiveRoot).root === sensitiveRoot) continue;
                redacted = redacted.split(sensitiveRoot).join("<data-root>");
            }
            redacted = sanitizeDiagnosticText(redacted).replace(TERMINAL_CONTROL_CHARS, " ");
            return redacted.length > MAX_VERSION_TEXT_LEN
                ? redacted.slice(0, MAX_VERSION_TEXT_LEN)
                : redacted;
        } catch {
            return "<REDACTED>";
        }
    };
    return {
        ...result,
        versions: {
            release: redact(result.versions.release),
            // Although `proof` is typed as a literal, it comes from peer data and must be redacted before casting.
            proof: redact(result.versions.proof) as DaemonResultV1["versions"]["proof"],
            daemon: redact(result.versions.daemon),
            context: redact(result.versions.context),
            local_embeddings: redact(result.versions.local_embeddings),
            model_execution: redact(result.versions.model_execution),
        },
    };
}

export function renderDaemonHuman(result: DaemonResultV1): string {
    const lines = [`Daemon ${result.command}: ${result.state} (${result.reason})`];
    if (result.remediation !== null) {
        lines.push(`Remediation: ${result.remediation}`);
    }
    if (result.effects !== null) {
        lines.push(
            `Effects: stop_committed=${result.effects.stop_committed} start_committed=${result.effects.start_committed}`,
        );
    }
    if (result.readiness !== null) {
        for (const component of ["transport", "storage", "local_embeddings"] as const) {
            const readiness = result.readiness[component];
            if (readiness !== undefined) {
                lines.push(`Readiness ${component}: ${readiness.state} (${readiness.reason})`);
            }
        }
        lines.push(
            `AWS credentials: ${formatAwsCredentialsHealth(result.aws_credentials ?? UNKNOWN_AWS_CREDENTIALS)}`,
        );
        // Unobserved kernel readiness renders as `unknown` so the line is never omitted.
        const kernel = result.readiness.kernel;
        lines.push(
            kernel === undefined
                ? "Readiness kernel: unknown"
                : `Readiness kernel: ${kernel.state} (${kernel.reason})`,
        );
    }
    for (const check of result.checks) {
        const remediation = check.remediation === null ? "" : ` remediation=${check.remediation}`;
        lines.push(`Check ${check.id}: ${check.status} (${check.reason})${remediation}`);
    }
    const versions = Object.entries(result.versions)
        .filter((entry): entry is [string, string] => entry[1] !== null)
        .map(([name, value]) => `${name}=${value}`);
    if (versions.length > 0) {
        lines.push(`Versions: ${versions.join(" ")}`);
    }
    return lines.join("\n");
}

export interface DaemonDoctorLine {
    status: "pass" | "info" | "warn" | "fail";
    message: string;
}

export function observeDaemon(
    env: Record<string, string | undefined> = process.env,
): Promise<DaemonResultV1> {
    return defaultDependencies.createPolicy(env, "doctor").doctor();
}

function benignDaemonVerdict(result: DaemonResultV1): boolean {
    return (
        result.reason === "not_running" ||
        result.reason === "starting" ||
        result.reason === "stopping" ||
        result.remediation === "wait_and_retry"
    );
}

export function daemonDoctorLines(result: DaemonResultV1): DaemonDoctorLine[] {
    const explained = result.checks.some((check) => check.status === "fail");
    const unexplained = !result.ok && !explained && !benignDaemonVerdict(result);
    const fix =
        unexplained && result.remediation !== null
            ? `; suggested fix: ${result.remediation.replaceAll("_", " ")}`
            : "";
    const lines: DaemonDoctorLine[] = [
        {
            status: result.ok ? "pass" : unexplained ? "fail" : "info",
            message: `Daemon: ${result.state} (${result.reason})${fix}`,
        },
    ];
    if (result.ok && result.state === "running" && result.readiness === null) {
        lines.push({ status: "warn", message: "Daemon readiness was not observed." });
    }
    for (const check of result.checks) {
        if (check.status !== "fail" && check.status !== "warn") continue;
        const fix =
            check.remediation === null
                ? ""
                : `; suggested fix: ${check.remediation.replaceAll("_", " ")}`;
        lines.push({
            status: check.status,
            message: `Daemon check ${check.id}: ${check.reason}${fix}`,
        });
    }
    return lines;
}

export async function runDaemonCommand(
    args: string[],
    dependencies: DaemonCommandDependencies = defaultDependencies,
): Promise<number> {
    const parsed = parseArgs(args);
    if (parsed === null) {
        dependencies.stderr(usage());
        return 2;
    }

    let result: DaemonResultV1;
    try {
        const policy = dependencies.createPolicy(dependencies.env, parsed.action);
        result = await invoke(policy, parsed.action);
    } catch {
        dependencies.stderr(
            `Daemon ${parsed.action} failed before a lifecycle result could be formed.`,
        );
        return 1;
    }

    let rendered: string;
    let ok: boolean;
    try {
        const redacted = redactResult(result, dependencies.env);
        rendered = parsed.json ? JSON.stringify(redacted) : renderDaemonHuman(redacted);
        ok = redacted.ok;
    } catch {
        dependencies.stderr(
            `Daemon ${parsed.action} produced a result that could not be rendered safely.`,
        );
        return 1;
    }
    dependencies.stdout(rendered);
    return ok ? 0 : 1;
}
