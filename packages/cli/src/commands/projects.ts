import { createHash } from "node:crypto";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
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

/** The words in the place of a path, for a project whose directory the caller named and the store keeps no path for. */
const FOUND =
    "found by its digest: the store holds no session of Pi or OpenCode for it, and so no path";

function projectLines(project: StoredProject, asked?: string): string[] {
    const { digest, path, directory, memories, retired, waiting } = project;
    const waits = [...new Set([...HARNESSES.keys(), ...Object.keys(waiting)])]
        .filter((name) => Object.hasOwn(waiting, name))
        .map((name) => `${waiting[name]} (${HARNESSES.get(name) ?? name})`);
    const named =
        path !== undefined
            ? `${path}  directory: ${directory === "present" ? "here" : "gone"}`
            : asked === undefined
              ? `project:${digest}  (no path is kept for it)`
              : `${asked}  (${FOUND})`;
    // A retirement with nothing in its place, as an agent's archive is, hides a memory from every read and leaves its text
    // in the store until an erase. A restatement that a correction retired beside its rule is counted here too.
    const archived = retired === undefined ? "" : `  retired, text kept: ${retired}`;
    const counts = `memories stored: ${memories}${archived}  waiting: ${waits.join(", ") || "none"}`;
    const lines = [escapeControls(`${named}  ${counts}`)];
    if (directory === "absent" && memories + (retired ?? 0) + waits.length > 0) lines.push(GONE);
    const drop = waiting.pi || waiting.opencode ? DROP : "";
    if (directory === "absent" && waits.length > 0) lines.push(GONE_WAITING + drop);
    return lines;
}

/** A folder stands behind the directory that holds it, and a project without a path behind all that have one. */
function place({ path, digest }: StoredProject): string {
    return path === undefined ? `~${digest}` : path.replaceAll("/", "\0");
}

/** Says which line a directory has, where a line names its project by a digest alone. */
const BY_DIRECTORY =
    "A line that begins with project: is of a project for which the store holds no session of Pi or OpenCode (none ran there, or each was deleted), or of a workspace of a host with tool access alone. `eidnara projects --directory <dir>` prints the line of the project that holds a directory.";

function listText(projects: StoredProject[], more: number): string {
    if (projects.length + more === 0) return "This data root holds memory for no project.";
    const lines = [...projects]
        .sort((left, right) => (place(left) < place(right) ? -1 : 1))
        .flatMap((project) => projectLines(project));
    if (projects.some(({ path }) => path === undefined)) lines.push(BY_DIRECTORY);
    if (more > 0)
        lines.push(`${more} more ${more === 1 ? "project is" : "projects are"} not shown.`);
    return lines.join("\n");
}

/**
 * The root of the project that holds `directory`, as a Bind with `existing_project` takes it (the Git worktree root, or
 * the directory itself outside a repository), and the digest by which the store names that project: the SHA-256 of the
 * root's path.
 */
function projectOf(directory: string): { root: string; digest: string } {
    const root = resolveProjectRootDirectory(directory);
    return { root, digest: createHash("sha256").update(root, "utf8").digest("hex") };
}

/** The one line of the project that holds a directory, or why there is none. */
function oneText(root: string, found: StoredProject | undefined, more: number): string {
    if (found !== undefined) return projectLines(found, root).join("\n");
    const none = `This data root holds no memory, no waiting message and no session root for the project of ${root}`;
    return escapeControls(
        more === 0
            ? `${none}.`
            : `${none} among the projects that the daemon listed; ${more} more ${more === 1 ? "is" : "are"} not shown, and it can be one of them.`,
    );
}

/** What the command prints, `body` with `--json` and `text` without; with `directory`, of that directory's project alone. */
async function answerOf(
    connection: ProjectsConnection,
    directory?: string,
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
    if (directory === undefined) {
        const body = { kind: "projects", projects, more };
        return { ok: true, body, text: listText(projects, more) };
    }
    const { root, digest } = projectOf(directory);
    const found = projects.find((project) => project.digest === digest);
    const body = { kind: "projects", projects: found ? [found] : [], more, root };
    // Where the list was cut and the project is not in it, the command does not know.
    return { ok: found !== undefined || more === 0, body, text: oneText(root, found, more) };
}

/** `--json` and `--directory <dir>`, each once and in either order; `null` for anything else. */
function parseArgs(args: string[]): { json: boolean; directory?: string } | null {
    let json = false;
    let directory: string | undefined;
    for (let at = 0; at < args.length; at++) {
        if (args[at] === "--json" && !json) json = true;
        else if (args[at] === "--directory" && directory === undefined && at + 1 < args.length)
            directory = args[++at];
        else return null;
    }
    return { json, ...(directory !== undefined && { directory }) };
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
    const asked = parseArgs(args);
    if (asked === null) {
        dependencies.stderr("Usage: eidnara projects [--json] [--directory <dir>]");
        return 2;
    }
    const { json, directory } = asked;
    const root = resolveLifecycleDataRoot(dependencies.env);
    if (!root.ok) {
        dependencies.stderr(rootFailureText("Projects", root.reason));
        return 1;
    }
    let connection: ProjectsConnection | undefined;
    try {
        connection = await dependencies.connect(connectionFilePath(root.root));
        const { ok, body, text } = await answerOf(connection, directory);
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
