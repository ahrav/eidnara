import { spawnSync } from "node:child_process";
import { existsSync, realpathSync, renameSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { ensurePiInstall, pinnedOpencodeOnPath } from "../bedrock-peer/harness-runtime";
import type { ArmSpec } from "./arms";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");

/** The namespace options every arm runs under; the availability probe creates the same namespaces. */
const UNSHARE_ARGS = ["--mount", "--pid", "--fork", "--mount-proc", "--propagation", "private"];

/** Paths reach the generated shell script unquoted, so each must be one plain word. */
const PLAIN_PATH = /^\/[A-Za-z0-9._@+/-]*$/;

export function plainPath(path: string): string {
    if (!PLAIN_PATH.test(path)) {
        throw new Error(`sandbox path ${JSON.stringify(path)} must match ${PLAIN_PATH}`);
    }
    return path;
}

function within(path: string, dir: string): boolean {
    return path === dir || path.startsWith(dir.endsWith("/") ? dir : `${dir}/`);
}

/**
 * The sandbox masks `/tmp`, the invoking user's home, and the run root with empty tmpfs mounts.
 * The list omits a path inside another listed path, since the outer mount already covers it.
 */
export function maskedPaths(runRoot: string): string[] {
    const candidates = [...new Set(["/tmp", realpathSync(homedir()), runRoot])].sort(
        (a, b) => a.length - b.length,
    );
    const masked: string[] = [];
    for (const path of candidates) {
        if (!masked.some((outer) => within(path, outer))) masked.push(path);
    }
    return masked;
}

/** The sandbox restores kept paths after masking, so a run root inside one would stay readable. */
export function assertRunRootMaskable(runRoot: string, shared: readonly string[]): void {
    const keeper = shared.find((path) => within(runRoot, path));
    if (keeper !== undefined) {
        throw new Error(
            `the run directory ${runRoot} is inside ${keeper}, which every sandboxed arm can read; pass --out outside it`,
        );
    }
}

/** `out` with its existing ancestor resolved through symlinks, as the sandbox will see it once it exists. */
export function realRunRoot(out: string): string {
    const missing: string[] = [];
    let dir = out;
    while (!existsSync(dir)) {
        missing.unshift(basename(dir));
        dir = dirname(dir);
    }
    return join(realpathSync(dir), ...missing);
}

/**
 * Throws where the sandbox cannot hide the run root `out` from arms that keep `keep`, or cannot name a path. It
 * checks the root before it exists, so a refused location leaves nothing behind.
 */
export function checkRunRoot(out: string, keep: readonly string[]): void {
    const runRoot = realRunRoot(out);
    assertRunRootMaskable(runRoot, keep);
    // The launcher takes every path as one plain word; a path it cannot name fails here.
    for (const path of [...keep, resolve(out), runRoot]) plainPath(path);
}

/** Whether the sandbox hides the file at `path`, which stands outside a run's root, from arms that keep `keep`. */
export function isHidden(path: string, keep: readonly string[]): boolean {
    const real = realpathSync(path);
    const holds = (dir: string) => within(real, dir);
    return maskedPaths("/tmp").some(holds) && !keep.map((dir) => realpathSync(dir)).some(holds);
}

/**
 * The namespace's procfs exposes processes in the arm's PID namespace. Namespace PID 1 accepts
 * SIGTERM from an ancestor PID namespace only if PID 1 has installed a SIGTERM handler. dash runs
 * the last command of a `-c` script through `exec`, so the trailing `exit 0` keeps `setpriv` a
 * child of the shell. A sudoers file can set `HOME` as it sets `PATH`, so the script restores both. The
 * directory it was started in lies on the mounts from before the masks, where `..` reaches the other
 * arms, so it enters that directory again. Exec preserves ignored signal dispositions, so `env --default-signal`
 * restores SIGINT and SIGTERM defaults for the harness. With a non-root invoking UID,
 * `--no-new-privs` keeps `sudo` unprivileged across exec.
 */
function sandboxScript(hidden: readonly string[]): string {
    const mounts = hidden
        .map((dir) => `mount -t tmpfs -o mode=1777 tmpfs ${plainPath(dir)}`)
        .join("\n");
    return `#!/bin/sh
AB_PATH="$PATH" AB_HOME="$HOME" exec sudo -n --preserve-env unshare ${UNSHARE_ARGS.join(" ")} /bin/sh -c '
set -e
keep=""
while [ "$1" != "--" ]; do keep="$keep $1"; shift; done
shift
st=$(mktemp -d /dev/shm/abst.XXXXXX)
for p in $keep; do mkdir -p "$st$p"; mount --rbind "$p" "$st$p"; done
${mounts}
for p in $keep; do mkdir -p "$p"; mount --rbind "$st$p" "$p"; done
cd "$PWD"
for p in $keep; do umount -R "$st$p" || true; done
find "$st" -depth -type d -empty -delete || true
export PATH="$AB_PATH"
[ -z "$AB_HOME" ] || export HOME="$AB_HOME"
setpriv --reuid=${process.getuid?.() ?? 0} --regid=${process.getgid?.() ?? 0} --init-groups --no-new-privs --inh-caps=-all --bounding-set=-all -- env --default-signal=INT,TERM "$@"
exit 0' sh "$@"
`;
}

/** One POSIX shell word for `path`, whatever characters it holds. */
export function shellQuote(path: string): string {
    return `'${path.replace(/'/g, "'\\''")}'`;
}

export function nodeRoot(): string {
    return resolve(realpathSync(Bun.which("node") as string), "../..");
}

/** The pinned OpenCode binary the preflight hashed, so the arms execute that file itself. */
export function opencodeBinary(): string {
    const pinned = pinnedOpencodeOnPath();
    if (!pinned.ok) throw new Error(pinned.reason);
    return pinned.binary;
}

/**
 * An npm-installed OpenCode is a launcher in `node_modules/opencode-ai/bin` that runs the platform
 * package beside it, so the keep root is that `node_modules`; a standalone binary keeps only its
 * own directory.
 */
export function opencodeKeepRoot(binary: string): string {
    const dir = dirname(binary);
    for (let up = dir; up !== dirname(up); up = dirname(up)) {
        if (basename(up) === "node_modules") return up;
    }
    return dir;
}

/** Whether the arm loads the plugin and starts a host, its memory on or off. */
export function runsEidnara({ memory }: Pick<ArmSpec, "memory">): boolean {
    return memory === "eidnara" || memory === "eidnara_off";
}

/** A Pi arm runs Pi under Node, and an Eidnara arm's harness closures hold the Node runtime. */
function launchesNode(spec: ArmSpec): boolean {
    return runsEidnara(spec) || spec.harness === "pi";
}

/**
 * The paths the selected arms need visible: the repository, the Node runtime and the pinned Pi
 * install for arms that launch Node, the OpenCode install for OpenCode arms, both for an Eidnara
 * arm, whose harness closures hold both, and the directory of the driver's Bun for a keyed arm,
 * whose tool server it runs. `own` holds those of a harness that its file alone describes.
 * Every kept path lies beside or below the masked paths; one that contains a masked path would
 * expose it.
 */
export function sharedKeep(specs: readonly ArmSpec[], own: readonly string[] = []): string[] {
    const keep = [REPO_ROOT, ...own];
    if (specs.some(launchesNode)) keep.push(nodeRoot(), ensurePiInstall());
    if (specs.some((spec) => runsEidnara(spec) || spec.harness === "opencode")) {
        keep.push(opencodeKeepRoot(opencodeBinary()));
    }
    if (specs.some((spec) => spec.memory === "keyed")) keep.push(dirname(process.execPath));
    const masked = ["/tmp", realpathSync(homedir())];
    const broad = keep.find((path) => masked.some((hidden) => within(hidden, path)));
    if (broad !== undefined) {
        throw new Error(`kept path ${broad} contains a masked path; every arm could read it`);
    }
    return keep;
}

export function sandboxKeep(spec: ArmSpec, armRoot: string, own?: readonly string[]): string[] {
    return [...sharedKeep([spec], own), armRoot].map(plainPath);
}

/**
 * The directory of `program`, and the one of the file that a link there names. A directory comes ahead of one in it:
 * the script binds them in this order, and would else unmount the wrong one.
 */
export function programDirs(program: string): string[] {
    return [dirname(program), dirname(realpathSync(program))].sort();
}

/**
 * The PATH inside an arm's sandbox, one for every arm of a harness, so that a command a task runs finds the same
 * programs with each memory means: Pi runs under Node, and OpenCode needs none on its PATH, with or without Eidnara.
 */
export function sandboxPath({ harness }: Pick<ArmSpec, "harness">): string {
    const system = ["/usr/local/bin", "/usr/bin", "/bin"];
    return (harness === "pi" ? [join(nodeRoot(), "bin"), ...system] : system).join(":");
}

/**
 * The launcher is replaced by rename, so an arm that is between exec and the shell's read of the
 * script keeps the inode it opened while another arm's session writes a fresh one.
 */
export function ensureSandboxScript(runRoot: string): string {
    const root = realpathSync(runRoot);
    const path = join(root, "sandbox.sh");
    const staged = `${path}.${process.pid}.${Date.now()}`;
    writeFileSync(staged, sandboxScript(maskedPaths(root)), { mode: 0o755 });
    renameSync(staged, path);
    return path;
}

/**
 * Passwordless `sudo` runs the launcher's exact command shape here: environment preserved, namespaces
 * created. The launcher hands the arm its `PATH` through the preserved environment, so the probe
 * passes only when a variable set here reaches the command inside the namespaces.
 */
export function sandboxAvailable(): boolean {
    const probe = spawnSync(
        "sudo",
        [
            "-n",
            "--preserve-env",
            "unshare",
            ...UNSHARE_ARGS,
            "/bin/sh",
            "-c",
            '[ "$AB_SANDBOX_PROBE" = preserved ]',
        ],
        { env: { ...process.env, AB_SANDBOX_PROBE: "preserved" } },
    );
    return probe.status === 0;
}
