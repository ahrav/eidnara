import type { HostClient, StoredProject } from "@eidnara/opencode/shared/host-client";
import {
    connectionFilePath,
    resolveLifecycleDataRoot,
} from "@eidnara/opencode/shared/host-lifecycle";
import { evaluateWire } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { OTHER_INSTALL_REMEDY } from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import { escapeControls } from "../lib/terminal-text";
import {
    defaultDependencies,
    failureText,
    type ReviewCommandDependencies,
    rootFailureText,
} from "./review";

/** The operations of the connection that the command uses. None opens a route. */
export type ProjectsConnection = Pick<
    HostClient,
    "authenticated" | "hostStatus" | "hostProjects" | "closeAsync"
>;

export interface ProjectsCommandDependencies
    extends Pick<ReviewCommandDependencies, "env" | "stdout" | "stderr"> {
    connect: (connectionFile: string) => Promise<ProjectsConnection>;
}

const HARNESSES = new Map([
    ["pi", "Pi"],
    ["opencode", "OpenCode"],
]);
const GONE =
    "An empty directory at that path, with no link on the way to it, reaches these memories again; where a directory above it holds a `.git`, put an empty `.git` into the new one. Making it can need rights that you do not have, as under another person's home.";
const GONE_WAITING =
    "While that directory is gone, no session that you open elsewhere on this machine sends what waits here.";
/** Only the harnesses that have the command are named with it. */
const DROP =
    " `/eidnara-memory-mark drop-waiting all`, typed in a session of the harness named, drops what still waits to be read for memory in every project of that harness under the same `principal`, or none.";

function projectLines(project: StoredProject): string[] {
    const { digest, path, directory, memories, waiting } = project;
    const waits = [...new Set([...HARNESSES.keys(), ...Object.keys(waiting)])]
        .filter((name) => Object.hasOwn(waiting, name))
        .map((name) => `${waiting[name]} (${HARNESSES.get(name) ?? name})`);
    const named =
        path === undefined
            ? `project:${digest}  (no path is kept for it)`
            : `${path}  directory: ${directory === "present" ? "here" : "gone"}`;
    const counts = `memories stored: ${memories}  waiting: ${waits.join(", ") || "none"}`;
    const lines = [escapeControls(`${named}  ${counts}`)];
    if (directory === "absent" && memories + waits.length > 0) lines.push(GONE);
    const drop = waiting.pi || waiting.opencode ? DROP : "";
    if (directory === "absent" && waits.length > 0) lines.push(GONE_WAITING + drop);
    return lines;
}

/** A folder stands behind the directory that holds it, and a project without a path behind all that have one. */
function place({ path, digest }: StoredProject): string {
    return path === undefined ? `~${digest}` : path.replaceAll("/", "\0");
}

function listText(projects: StoredProject[], more: number): string {
    if (projects.length + more === 0) return "This data root holds memory for no project.";
    const lines = [...projects]
        .sort((left, right) => (place(left) < place(right) ? -1 : 1))
        .flatMap(projectLines);
    if (more > 0)
        lines.push(`${more} more ${more === 1 ? "project is" : "projects are"} not shown.`);
    return lines.join("\n");
}

/** What the command prints, `body` with `--json` and `text` without. */
async function answerOf(
    connection: ProjectsConnection,
): Promise<{ ok: boolean; body: object; text: string }> {
    const expectedDaemonId = connection.authenticated?.daemonId;
    if (!expectedDaemonId) throw new Error("the daemon went before it was asked for its build");
    const { wireDigest } = await connection.hostStatus({ expectedDaemonId });
    if (!evaluateWire(wireDigest).ok) {
        const text = `The list of projects is unavailable: the running daemon is of another build. ${OTHER_INSTALL_REMEDY}`;
        const body = { kind: "incompatible", detail: "daemon of another build" };
        return { ok: false, body, text };
    }
    const answer = await connection.hostProjects({ expectedDaemonId });
    if (answer.state === "unavailable") {
        const text =
            "The daemon could not list the projects: its read failed or took more than one second. Run the command again; where it fails again, the daemon's log names the cause.";
        return { ok: false, body: { kind: "unavailable" }, text };
    }
    const { projects, more } = answer;
    const body = { kind: "projects", projects, more };
    return { ok: true, body, text: listText(projects, more) };
}

/** No daemon has published itself under the data root that was asked. */
function isAbsentConnectionFile(error: unknown): boolean {
    const { name, code } = (error ?? {}) as { name?: unknown; code?: unknown };
    return name === "ConnectionFileError" && code === "not_found";
}

export async function runProjectsCommand(
    args: string[],
    dependencies: ProjectsCommandDependencies = defaultDependencies,
): Promise<number> {
    const json = args[0] === "--json";
    if (args.length !== Number(json)) {
        dependencies.stderr("Usage: eidnara projects [--json]");
        return 2;
    }
    const root = resolveLifecycleDataRoot(dependencies.env);
    if (!root.ok) {
        dependencies.stderr(rootFailureText("Projects", root.reason));
        return 1;
    }
    let connection: ProjectsConnection | undefined;
    try {
        connection = await dependencies.connect(connectionFilePath(root.root));
        const { ok, body, text } = await answerOf(connection);
        // The answer names the data root that was asked: a shell with another data home than the harness has gets another list.
        const named = { ...body, data_root: root.root };
        const lines = `${escapeControls(`Data root: ${root.root}`)}\n${text}`;
        dependencies.stdout(json ? escapeControls(JSON.stringify(named)) : lines);
        return ok ? 0 : 1;
    } catch (error) {
        dependencies.stderr(
            isAbsentConnectionFile(error)
                ? escapeControls(
                      `Projects failed: the daemon connection file is absent under the data root ${root.root}. Where your harness has another XDG_DATA_HOME, set the same one; otherwise start the daemon first.`,
                  )
                : failureText("Projects", error),
        );
        return 1;
    } finally {
        await connection?.closeAsync().catch(() => {});
    }
}
