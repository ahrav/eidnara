/**
 *
 *
 * Lifecycle paths must not use `getDataDir()`: it can resolve a different root than `resolveLifecycleDataRoot`, whose root the launcher hands the daemon.
 * That root differs from `eidnara-host` on purpose: an `XDG_DATA_HOME` that is set and not absolute is ignored here, and the host refuses it.
 */

import { execFileSync } from "node:child_process";
import { lstatSync, readFileSync, readlinkSync, realpathSync, type Stats } from "node:fs";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { getTestBackstopDataRoot } from "../data-path";
import type { FailingReason, Remediation } from "./contract-vocabulary";

/** Canonical publication filename (version-2 literal). */
export const CONNECTION_FILE_NAME = hostRelease.layout.connection_file;

// Verdict fields narrow the contract unions instead of restating their literals.
// `Extract` collapses to `never` when the contract drops a member, so a stale literal fails to compile.
export type DataRootResolution =
    | { ok: true; root: string }
    | { ok: false; reason: Extract<FailingReason, "no_data_dir"> };

function absoluteOrNull(value: string | undefined): string | null {
    if (!value || !path.isAbsolute(value)) return null;
    return value;
}

/** What each root that the environment named was when it was first asked for. */
const settledRoots = new Map<string, string>();

/**
 * The data root that the environment names, with the links on the way to it followed. A link that is made or turned
 * while this process runs changes nothing here, so a daemon that it starts and a client that it opens keep one root.
 */
export function resolveLifecycleDataRoot(
    env: Record<string, string | undefined> = process.env,
): DataRootResolution {
    const spelled = spelledDataRoot(env);
    if (spelled === null) return { ok: false, reason: "no_data_dir" };
    const root = settledRoots.get(spelled) ?? followLinks(spelled);
    settledRoots.set(spelled, root);
    return { ok: true, root };
}

function spelledDataRoot(env: Record<string, string | undefined>): string | null {
    const named = absoluteOrNull(env.XDG_DATA_HOME) ?? absoluteOrNull(env.EIDNARA_TEST_DATA_DIR);
    if (named !== null) return named;
    if (env.NODE_ENV === "test") return getTestBackstopDataRoot();
    const home = absoluteOrNull(env.HOME);
    return home === null ? null : path.join(home, ".local", "share");
}

const S_ISVTX = 0o1000;
const GROUP_OR_OTHER_WRITABLE = 0o022;

/** A safe ancestor is owned by the caller or root and is not group- or other-writable unless sticky. */
export function isSafeAncestor(stat: { uid: number; mode: number }): boolean {
    const ours = process.geteuid?.();
    if (ours !== undefined && stat.uid !== ours && stat.uid !== 0) return false;
    return (stat.mode & GROUP_OR_OTHER_WRITABLE) === 0 || (stat.mode & S_ISVTX) !== 0;
}

/** A path with more links than this is taken for a loop, as Linux takes it. */
const MAX_LINKS = 40;

/** Throws for bytes that are not UTF-8, which would read as another name than the one they are. */
const UTF8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/**
 * `root` with its links followed, where each of them counts: the current user or root owns the link, its target is
 * UTF-8, every part passed on the way to it is a directory and a safe ancestor, and the directory that holds it is
 * writable by its owner alone, with the sticky bit or without it. A parent segment asks that the parts ahead of it,
 * which the path that is found no longer names, are safe ancestors. `root` comes back as it is spelled where it holds
 * no link, one that does not count, or an entry that cannot be looked at; what walks the root then refuses the last
 * two.
 *
 * The host has to find the same directory: `crates/host-runtime/src/data_root.rs` keeps the same rule, and
 * `release/data-root-links.json` holds the cases that the tests of both read. A root whose bytes are not UTF-8 has
 * another name here, since the environment is read as text, and the host follows no link of it.
 */
export function followLinks(root: string, user: number | undefined = process.geteuid?.()): string {
    const rest = namesFromLast(root);
    if (rest.includes("..")) return root;
    let found = "/";
    let links = 0;
    try {
        let safe = isSafeAncestor(lstatSync(found));
        for (let name = rest.pop(); name !== undefined; name = rest.pop()) {
            if (name === "..") {
                if (!safe) return root;
                found = path.dirname(found);
                continue;
            }
            const next = path.join(found, name);
            const entry = lookAt(next);
            if (entry === undefined) {
                // The host makes what is not there, and a parent segment has nothing to leave.
                if (links === 0 || rest.includes("..")) return root;
                return path.join(next, ...rest.reverse());
            }
            if (!entry.isSymbolicLink()) {
                safe &&= entry.isDirectory() && isSafeAncestor(entry);
                found = next;
                continue;
            }
            links += 1;
            const shared = (lstatSync(found).mode & GROUP_OR_OTHER_WRITABLE) !== 0;
            const foreign = entry.uid !== user && entry.uid !== 0;
            if (!safe || shared || foreign || links > MAX_LINKS) return root;
            const target = UTF8.decode(readlinkSync(next, "buffer"));
            if (path.isAbsolute(target)) found = "/";
            rest.push(...namesFromLast(target));
        }
    } catch {
        return root;
    }
    return links === 0 ? root : found;
}

/** The names of `value` with its parent segments, the last one first. */
function namesFromLast(value: string): string[] {
    return value
        .split("/")
        .filter((name) => name !== "" && name !== ".")
        .reverse();
}

/** What stands at `entry` itself, or `undefined` where nothing does. */
function lookAt(entry: string): Stats | undefined {
    try {
        return lstatSync(entry);
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
        throw error;
    }
}

export function coordinationDirPath(dataRoot: string): string {
    return path.join(dataRoot, hostRelease.coordination.directory);
}

export function managedSubtreePath(dataRoot: string): string {
    return path.join(dataRoot, hostRelease.layout.managed_subtree);
}

export function runtimeDirPath(dataRoot: string): string {
    return path.join(managedSubtreePath(dataRoot), hostRelease.layout.runtime_directory);
}

export function connectionFilePath(dataRoot: string): string {
    return path.join(runtimeDirPath(dataRoot), CONNECTION_FILE_NAME);
}

/**
 * The connection file a managed daemon publishes to.
 *
 *
 * Use `fallbackRoot` only when resolution returns `no_data_dir`.
 */
export function defaultConnectionFilePath(
    fallbackRoot: string,
    env: Record<string, string | undefined> = process.env,
): string {
    const resolution = resolveLifecycleDataRoot(env);
    return connectionFilePath(resolution.ok ? resolution.root : fallbackRoot);
}

/** The data root, and what the environment spells: with a link on the way, a path can hold either. */
export function sensitiveRootsFor(
    dataRoot: string,
    env: Record<string, string | undefined> = process.env,
): string[] {
    const roots = new Set([dataRoot]);
    for (const spelled of [absoluteOrNull(env.XDG_DATA_HOME), absoluteOrNull(env.HOME)]) {
        if (spelled !== null) roots.add(spelled);
    }
    return [...roots];
}

/**
 * A path matches a sensitive root only when it is the root or lies beneath it.
 * A sibling whose name starts with a root's text is not beneath that root.
 */
export function redactLifecyclePath(value: string, sensitiveRoots: string[]): string {
    let redacted = value;
    for (const root of sensitiveRoots) {
        // A `<data-root>` placeholder is not an absolute path.
        // Resolving a placeholder against cwd could redact it twice.
        if (!path.isAbsolute(redacted)) break;
        const relative = path.relative(root, redacted);
        const beneathRoot =
            relative !== ".." &&
            !relative.startsWith(`..${path.sep}`) &&
            !path.isAbsolute(relative);
        if (!beneathRoot) continue;
        redacted = relative === "" ? "<data-root>" : `<data-root>${path.sep}${relative}`;
    }
    return redacted;
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------

/**
 * Only release-qualified platforms undergo filesystem admission.
 * Report an unqualified platform as `unsupported_platform`.
 * Do not return a filesystem verdict for an unsupported platform.
 * Do not recommend `set_data_directory` when the platform cannot admit a data directory.
 */
export type FilesystemAdmission =
    | { ok: true }
    | {
          ok: false;
          reason: Extract<FailingReason, "unsupported_filesystem">;
          remediation: Extract<Remediation, "set_data_directory">;
          detail: string;
      }
    | {
          ok: false;
          reason: Extract<FailingReason, "unsupported_platform">;
          remediation: Extract<Remediation, "use_supported_platform">;
          detail: string;
      };

/**
 * The deny-list excludes filesystems that lack required locking, no-follow, atomic replacement, fsync, or retained execution semantics.
 *
 * Unknown filesystem types pass because required semantics are release-qualified rather than runtime-probed.
 * The deny-list must enumerate remote filesystem families because omitted types are admitted.
 * The deny-list includes distributed and network filesystems because omitted types are admitted.
 *
 */
const UNSUPPORTED_FS_TYPES = new Set([
    // Classic remote/network.
    "nfs",
    "nfs4",
    "cifs",
    "smb",
    "smb2",
    "smb3",
    "smbfs",
    "sshfs",
    "fuse.sshfs",
    "9p",
    "afs",
    "ncpfs",
    "curlftpfs",
    "davfs",
    "fuse.davfs2",
    "ceph",
    "cephfs",
    "fuse.ceph",
    "glusterfs",
    "fuse.glusterfs",
    "lustre",
    "beegfs",
    // BeeGFS registered as `fhgfs` before its rename.
    "fhgfs",
    "gpfs",
    "orangefs",
    // The in-tree OrangeFS module registers its filesystem type as `pvfs2`.
    "pvfs2",
    "panfs",
    "wekafs",
    "coda",
    "moosefs",
    "fuse.moosefs",
    "gfs",
    "gfs2",
    "ocfs2",
    "fuse.s3fs",
    "fuse.rclone",
    "fuse.gcsfuse",
    "vboxsf",
    "vmhgfs",
    "prl_fs",
    "virtiofs",
    // An untriggered automount point has no backing store to admit.
    "autofs",
]);

export interface MountEntry {
    mountPoint: string;
    fsType: string;
    options: string[];
}

/* */
export function parseMounts(text: string): MountEntry[] {
    const entries: MountEntry[] = [];
    for (const line of text.split("\n")) {
        const fields = line.split(" ");
        if (fields.length < 4) continue;
        const mountPoint = (fields[1] as string).replace(/\\(\d{3})/g, (_, oct: string) =>
            String.fromCharCode(Number.parseInt(oct, 8)),
        );
        entries.push({
            mountPoint,
            fsType: fields[2] as string,
            options: (fields[3] as string).split(","),
        });
    }
    return entries;
}

/**
 * The longest containing mount point governs `root`.
 * Among equal-length mount points, the parser selects the last entry in the table.
 * When mounts share a mount point, ascending mount-table order makes the final equal-length match the topmost mount.
 * The kernel traverses only the topmost mount.
 */
function longestMountFor(root: string, mounts: MountEntry[]): MountEntry | null {
    let best: MountEntry | null = null;
    for (const entry of mounts) {
        const point = entry.mountPoint;
        const contains =
            point === "/" ||
            root === point ||
            root.startsWith(point.endsWith("/") ? point : `${point}/`);
        if (contains && (best === null || point.length >= best.mountPoint.length)) {
            best = entry;
        }
    }
    return best;
}

/**
 * The kernel traverses `root` after lexical resolution and after replacing its deepest existing ancestor with that ancestor's realpath.
 * Otherwise, admission would describe a filesystem different from the one the daemon writes to.
 *
 */
function mountLookupPath(root: string, realpath: (value: string) => string): string {
    let cursor = path.resolve(root);
    const missing: string[] = [];
    for (;;) {
        try {
            return path.join(realpath(cursor), ...missing);
        } catch (error) {
            const code = (error as NodeJS.ErrnoException).code;
            if (code !== "ENOENT" && code !== "ENOTDIR") throw error;
            const parent = path.dirname(cursor);
            if (parent === cursor) throw error;
            missing.unshift(path.basename(cursor));
            cursor = parent;
        }
    }
}

const nativeRealpath = (value: string): string => realpathSync.native(value);

export interface AdmissionIo {
    platform: NodeJS.Platform;
    readMounts: () => string;
    /**
     * A custom canonicalizer supports fabricated mount-table paths that do not exist on the host.
     */
    realpath?: (value: string) => string;
}

// Caching avoids spawning synchronous `/sbin/mount` for every admission.
// Caching avoids blocking the event loop by spawning `/sbin/mount` for each demand-start.
// The cache expires after 1,000 ms because the mount table can change.
// Without expiry, a later-mounted unsupported filesystem could be admitted through the `/` fallback.
// The 1,000 ms cache bounds mount-table staleness while coalescing bursts into one read.
// A monotonic clock prevents wall-clock adjustments from changing cache expiry.
// stretch it.
const DARWIN_MOUNTS_CACHE_TTL_MS = 1_000;

let cachedDarwinMounts: string | undefined;
let cachedDarwinMountsAt = 0;

const defaultAdmissionIo: AdmissionIo = {
    platform: process.platform,
    readMounts: () => {
        if (process.platform !== "darwin") return readFileSync("/proc/self/mounts", "utf8");
        const now = performance.now();
        if (
            cachedDarwinMounts === undefined ||
            now - cachedDarwinMountsAt >= DARWIN_MOUNTS_CACHE_TTL_MS
        ) {
            cachedDarwinMounts = execFileSync("/sbin/mount", [], {
                encoding: "utf8",
                timeout: 2_000,
                maxBuffer: 1024 * 1024,
            });
            cachedDarwinMountsAt = now;
        }
        return cachedDarwinMounts;
    },
    realpath: nativeRealpath,
};

function parseDarwinMounts(text: string): MountEntry[] {
    const entries: MountEntry[] = [];
    for (const line of text.split("\n")) {
        // The lazy device capture preserves mount points containing ` on `.
        // An entry carrying only a filesystem type is admitted.
        const match = /^(.+?) on (.+) \(([^,()]+)(?:,\s*([^)]*))?\)$/.exec(line);
        if (!match) continue;
        entries.push({
            mountPoint: match[2] as string,
            fsType: (match[3] as string).trim(),
            options: (match[4] ?? "")
                .split(",")
                .map((option) => option.trim())
                .filter(Boolean),
        });
    }
    return entries;
}

/**
 * Linux rejects known remote or synthetic filesystem types and `noexec` mounts.
 * Linux classifies the canonicalized root, so `..` segments and symlinked ancestors are judged on the mount the kernel uses.
 * mutates anything.
 */
export function admitLifecycleFilesystem(
    dataRoot: string,
    io: AdmissionIo = defaultAdmissionIo,
): FilesystemAdmission {
    const rejected = (detail: string): FilesystemAdmission => ({
        ok: false,
        reason: "unsupported_filesystem",
        remediation: "set_data_directory",
        detail,
    });
    if (!path.isAbsolute(dataRoot)) return rejected("data root is not absolute");
    if (io.platform !== "linux" && io.platform !== "darwin") {
        return {
            ok: false,
            reason: "unsupported_platform",
            remediation: "use_supported_platform",
            detail: "platform is outside the release's qualified set",
        };
    }
    // Canonicalization runs before the mount-table read because traversing the root can trigger an automount.
    // A table read before traversal would still list the trigger instead of the mounted filesystem.
    // Linux classifies a nonexistent root by the mount containing its would-be path because the kernel will use that mount.
    let lookupRoot: string;
    try {
        lookupRoot = mountLookupPath(dataRoot, io.realpath ?? nativeRealpath);
    } catch {
        return rejected("data root cannot be resolved");
    }
    let mounts: MountEntry[];
    try {
        mounts =
            io.platform === "darwin"
                ? parseDarwinMounts(io.readMounts())
                : parseMounts(io.readMounts());
    } catch {
        return rejected("mount table is unreadable");
    }
    const mount = longestMountFor(lookupRoot, mounts);
    if (!mount) return rejected("no mount contains the data root");
    const baseType = mount.fsType.toLowerCase();
    if (
        UNSUPPORTED_FS_TYPES.has(baseType) ||
        baseType.startsWith("nfs") ||
        baseType.startsWith("fuse") ||
        baseType.includes("osxfuse")
    ) {
        return rejected(`unsupported filesystem type ${baseType}`);
    }
    if (io.platform === "darwin" && (baseType !== "apfs" || !mount.options.includes("local"))) {
        return rejected(`unsupported filesystem type ${baseType}`);
    }
    if (mount.options.includes("noexec")) {
        return rejected("data root mount is noexec");
    }
    return { ok: true };
}
