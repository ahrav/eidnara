import { spawnSync } from "node:child_process";
import { realpathSync, renameSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { realDirectory } from "../atomic-publish";
import { piInstallRoot, pinnedOpencodeOnPath } from "../bedrock-peer/harness-runtime";
import type { ArmSpec } from "./arms";

const REPO_ROOT = resolve(import.meta.dir, "../../../..");

/**
 * Where the launcher finds `sudo` and what the script starts ahead of its drop of rights: in no directory that an arm
 * can write. A test puts its stand-ins there; no harness file can.
 */
export const launcher = { path: "/usr/sbin:/usr/bin:/sbin:/bin" };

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

/**
 * Throws where the sandbox cannot hide the run root `out` from arms that keep `keep`, or cannot name a path. It
 * checks the root before it exists, so a refused location leaves nothing behind.
 */
export function checkRunRoot(out: string, keep: readonly string[]): void {
    const runRoot = realDirectory(out);
    // A kept directory can be a link, and the launcher binds what it names.
    const real = keep.map(realKept);
    assertRunRootMaskable(runRoot, real);
    // The launcher takes every path as one plain word; a path it cannot name fails here.
    for (const path of [...keep, ...real, resolve(out), runRoot]) plainPath(path);
}

/**
 * Whether the sandbox hides what stands or will stand at `path`, by its masks of `/tmp` and the home alone, from arms
 * that keep `keep`.
 */
export function isHidden(path: string, keep: readonly string[]): boolean {
    const real = realDirectory(path);
    const holds = (dir: string) => within(real, dir);
    return maskedPaths("/tmp").some(holds) && !keep.map(realKept).some(holds);
}

/**
 * The namespace's procfs exposes processes in the arm's PID namespace. Namespace PID 1 accepts
 * SIGTERM from an ancestor PID namespace only if PID 1 has installed a SIGTERM handler. dash runs
 * the last command of a `-c` script through `exec`, so the trailing `exit 0` keeps `setpriv` a
 * child of the shell. A sudoers file can set `HOME` as it sets `PATH`, so the script restores both. The
 * directory it was started in lies on the mounts from before the masks, where `..` reaches the other
 * arms, so it enters that directory again. An arm runs as the user who owns the checkout and the tools, so
 * each kept path but the arm's own root, the first argument, is read-only with every mount below it.
 * The mount table names real paths, so each kept directory is bound once and by its real path, which is
 * read ahead of the masks, and a directory ahead of each one in it, whatever names led to them. No bind
 * then covers another. A name that a mask cut off from its directory becomes a link to it.
 * The harness gets the PATH and the HOME of its caller and none of the names that the launcher and `sudo`
 * add. Exec preserves ignored signal dispositions, so `env --default-signal`
 * restores SIGINT and SIGTERM defaults for the harness. With a non-root invoking UID,
 * `--no-new-privs` keeps `sudo` unprivileged across exec.
 */
function sandboxScript(hidden: readonly string[]): string {
    const mounts = hidden
        .map((dir) => `mount -t tmpfs -o mode=1777 tmpfs ${plainPath(dir)}`)
        .join("\n");
    const path = `export PATH=${launcher.path}`;
    return `#!/bin/sh
export AB_PATH="$PATH" AB_HOME="$HOME"
${path}
exec sudo -n --preserve-env unshare ${UNSHARE_ARGS.join(" ")} /bin/sh -c '
set -e
${path}
own="$1"
shift
keep=""
while [ "$1" != "--" ]; do keep="$keep $1"; shift; done
shift
names=$(for p in $keep; do echo "$p $(readlink -f "$p")"; done)
keep=$(echo "$names" | cut -d" " -f2 | LC_ALL=C sort -u)
st=$(mktemp -d /dev/shm/abst.XXXXXX)
n=0
for p in "$own" $keep; do n=$((n + 1)); mkdir "$st/$n"; mount --rbind "$p" "$st/$n"; done
${mounts}
n=1
for p in $keep; do n=$((n + 1)); mkdir -p "$p"; mount --rbind "$st/$n" "$p"; done
while read -r _ _ _ _ at _; do
for p in $keep; do case "$at/" in "$p"/*) mount -o remount,bind,ro "$at"; break;; esac; done
done < /proc/self/mountinfo
mkdir -p "$(readlink -m "$own")"
mount --rbind "$st/1" "$own"
echo "$names" | while read -r p to; do echo "$(readlink -m "$p") $to"; done | LC_ALL=C sort | while read -r p to; do [ -z "$p" ] || [ "$p" -ef "$to" ] || { mkdir -p "$(dirname "$p")"; ln -sT "$to" "$p"; }; done
cd "$PWD"
for p in "$st"/*; do umount -R "$p" || true; done
rmdir "$st"/* "$st" || true
home="HOME=$AB_HOME"
[ -n "$AB_HOME" ] || home=-uHOME
setpriv --reuid=${process.getuid?.() ?? 0} --regid=${process.getgid?.() ?? 0} --init-groups --no-new-privs --inh-caps=-all --bounding-set=-all -- env --default-signal=INT,TERM -u AB_PATH -u AB_HOME -u SUDO_COMMAND -u SUDO_USER -u SUDO_UID -u SUDO_GID "$home" PATH="$AB_PATH" "$@"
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
    return memory.startsWith("eidnara");
}

/** Whether such an arm's Eidnara keeps memory, be it with a default changed. */
export function keepsMemory({ memory }: Pick<ArmSpec, "memory">): boolean {
    return runsEidnara({ memory }) && memory !== "eidnara_off";
}

/** Whether the arm's harness has Eidnara's three tools and no plugin of it, so that nothing there is captured. */
export function isByTools({ harness, memory }: Pick<ArmSpec, "harness" | "memory">): boolean {
    return harness === "command" && runsEidnara({ memory });
}

/** Whether the arm's harness loads Eidnara's plugin, its memory on or off. */
export const hasPlugin = (spec: ArmSpec) => runsEidnara(spec) && !isByTools(spec);

/** A Pi arm runs Pi under Node, and the harness closures of an arm with Eidnara's plugin hold the Node runtime. */
export function launchesNode(spec: ArmSpec): boolean {
    return hasPlugin(spec) || spec.harness === "pi";
}

/** The directory that a kept path names; one that is not there throws. Pi can be still to install. */
function realKept(path: string): string {
    return path === piInstallRoot() ? path : realpathSync(path);
}

/**
 * The paths the selected arms need visible: the repository, the Node runtime and the pinned Pi
 * install for arms that launch Node, the OpenCode install for OpenCode arms, both for an arm with
 * Eidnara's plugin, whose harness closures hold both, and the directory of the driver's Bun for a keyed arm,
 * whose tool server it runs. `own` holds those of a harness that its file alone describes.
 * Every kept path lies beside or below the masked paths; one that contains a masked path would
 * expose it. Nothing is installed here.
 */
export function sharedKeep(specs: readonly ArmSpec[], own: readonly string[] = []): string[] {
    const keep = [REPO_ROOT, ...own];
    if (specs.some(launchesNode)) keep.push(nodeRoot(), piInstallRoot());
    if (specs.some((spec) => hasPlugin(spec) || spec.harness === "opencode")) {
        keep.push(opencodeKeepRoot(opencodeBinary()));
    }
    if (specs.some((spec) => spec.memory === "keyed")) keep.push(dirname(process.execPath));
    const masked = ["/tmp", realpathSync(homedir())];
    const broad = keep.find((path) => masked.some((hidden) => within(hidden, realKept(path))));
    if (broad !== undefined) {
        throw new Error(`kept path ${broad} contains a masked path; every arm could read it`);
    }
    return keep;
}

/**
 * The launcher's arguments: the arm's own root, and behind it each shared path once, by any name. The script puts them
 * in order.
 */
export function sandboxKeep(spec: ArmSpec, armRoot: string, own?: readonly string[]): string[] {
    return [armRoot, ...new Set(sharedKeep([spec], own))].map(plainPath);
}

/** The directory of `program`, and the one of the file that a link there names. */
export function programDirs(program: string): string[] {
    return [dirname(program), dirname(realpathSync(program))];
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
        { env: { ...process.env, PATH: launcher.path, AB_SANDBOX_PROBE: "preserved" } },
    );
    return probe.status === 0;
}

/** Whether `sudo` reaches the user of probe 5.17, who is neither this one nor root and can read the checkout's files. */
export function otherUserAvailable(): boolean {
    const { PORTABLE_ISOLATION_OTHER_USER: user } = process.env;
    if (!user) return false;
    const how = { cwd: REPO_ROOT, env: { ...process.env, PATH: launcher.path } };
    const probe = ["sh", "-c", "test -r Cargo.toml && id -u"];
    const asked = spawnSync("sudo", ["-n", "-u", user, ...probe], how);
    const id = asked.stdout?.toString().trim();
    return asked.status === 0 && !["", "0", String(process.getuid?.())].includes(id);
}
