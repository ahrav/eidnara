/**
 *
 *
 * Lifecycle paths must not use `getDataDir()`: it can resolve a different root than `resolveLifecycleDataRoot`, whose root the launcher hands the daemon.
 * That root differs from `eidnara-host` on purpose: an `XDG_DATA_HOME` that is set and not absolute is ignored here, and the host refuses it.
 */

import { execFileSync } from "node:child_process";
import { lstatSync, readdirSync, readFileSync, readlinkSync, type Stats } from "node:fs";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { getTestBackstopDataRoot, needsTestBackstop, storageSubtreePath } from "../data-path";
import { hasParentPathComponent } from "../path-spelling";
import { isHeldStrictly, othersCanRename } from "../safe-ancestor";
import { shellQuote } from "../shell-quote";
import type { StagingFault } from "./bootstrap";
import type { FailingReason, Remediation } from "./contract-vocabulary";

/** Canonical publication filename (version-2 literal). */
export const CONNECTION_FILE_NAME = hostRelease.layout.connection_file;

// The refusal keeps the spelling for diagnostics, not for use as a data directory.
type RefusedRoot = {
    readonly ok: false;
    readonly reason: Extract<FailingReason, "data_dir_insecure">;
    readonly root: string;
    readonly retryable?: true;
};
type SpelledRootResolution = { readonly ok: true; readonly root: string } | RefusedRoot;

export type DataRootResolution =
    | SpelledRootResolution
    | { readonly ok: false; readonly reason: Extract<FailingReason, "no_data_dir"> };

function absoluteOrNull(value: string | undefined): string | null {
    if (!value || !path.isAbsolute(value)) return null;
    return value;
}

/** What each root that the environment named was when it was first asked for. */
const settledRoots = new Map<string, SpelledRootResolution>();

/**
 * The data root that the environment names, with the links on the way to it followed. A link that is made or turned
 * while this process runs changes nothing here, so a daemon that it starts and a client that it opens keep one root.
 */
export function resolveLifecycleDataRoot(
    env: Record<string, string | undefined> = process.env,
): DataRootResolution {
    return settleSpelledRoot(spelledDataRoot(env));
}

function settleSpelledRoot(spelled: ReturnType<typeof spelledDataRoot>): DataRootResolution {
    if (spelled === null) return { ok: false, reason: "no_data_dir" };
    if (typeof spelled !== "string") return spelled;
    const refusal = rootSpellingRefusal(spelled);
    if (refusal !== null) return refusal;
    const settled = settledRoots.get(spelled);
    if (settled !== undefined) return settled;
    const resolved = Object.freeze(followLinks(spelled));
    if (resolved.ok || !resolved.retryable) settledRoots.set(spelled, resolved);
    return resolved;
}

function spelledDataRoot(env: Record<string, string | undefined>): string | RefusedRoot | null {
    const named = absoluteOrNull(env.XDG_DATA_HOME) ?? absoluteOrNull(env.EIDNARA_TEST_DATA_DIR);
    if (named !== null) return named;
    if (needsTestBackstop(env)) return getTestBackstopDataRoot();
    const home = absoluteOrNull(env.HOME);
    if (home === null) return null;
    // Check HOME before join changes its spelling.
    return rootSpellingRefusal(home) ?? path.join(home, ".local", "share");
}

/** Where each refusal of a root ended, for the notice of this process. No result carries it, since it names a path. */
const rootFaults = new WeakMap<DataRootResolution, StagingFault>();

/** The directory or link at which `resolution` ended, and why; `undefined` for a root that was found. */
export function rootFaultOf(resolution: DataRootResolution): StagingFault | undefined {
    return rootFaults.get(resolution);
}

function refusedRoot(root: string, fault: StagingFault, retryable?: true): RefusedRoot {
    const refused: RefusedRoot = {
        ok: false,
        reason: "data_dir_insecure",
        root,
        ...(retryable ? { retryable } : {}),
    };
    rootFaults.set(refused, fault);
    return refused;
}

function rootSpellingRefusal(root: string): RefusedRoot | null {
    // JS's environment strings cannot distinguish a decoder replacement from a spelled U+FFFD.
    if (root.includes("\uFFFD"))
        return refusedRoot(root, { directory: root, fault: "its name is not UTF-8" });
    return hasParentPathComponent(root)
        ? refusedRoot(root, { directory: root, fault: "its name goes up with `..`" })
        : null;
}

const GROUP_OR_OTHER_WRITABLE = 0o022;

/**
 * A safe ancestor is owned by the caller or root, and nobody else can rename its entries. `strict` takes the exception
 * for the user's private group away, as in {@link othersCanRename}.
 */
export function isSafeAncestor(
    stat: { uid: number; gid: number; mode: number },
    strict: boolean,
): boolean {
    const uid = process.geteuid?.();
    if (uid !== undefined && stat.uid !== uid && stat.uid !== 0) return false;
    return !othersCanRename(stat, { uid, gid: process.getegid?.() }, strict);
}

/**
 * What keeps the walk of a start from passing `directory`, and the command against it where a change of the mode ends it.
 * `undefined` where the walk passes: a safe ancestor by {@link isSafeAncestor}.
 */
export function ancestorFault(
    directory: string,
    stat: { uid: number; gid: number; mode: number },
    strict = isHeldStrictly(directory),
): StagingFault | undefined {
    if (isSafeAncestor(stat, strict)) return undefined;
    if (stat.uid !== process.geteuid?.() && stat.uid !== 0)
        return { directory, fault: `it belongs to user id ${stat.uid}` };
    return { directory, fault: "other users can write it", cure: withoutWriters(stat.mode) };
}

/** The command that takes the write bits of `mode` away from everybody but the owner. */
function withoutWriters(mode: number): string {
    return `chmod ${mode & 0o020 ? "g" : ""}${mode & 0o002 ? "o" : ""}-w`;
}

/** The words of a failed system call, such as `EACCES: permission denied`, without its path. */
export function faultOf(error: unknown): string {
    return String((error as Error | null)?.message).split(",", 1)[0] as string;
}

/** A path with more links than this is taken for a loop, as Linux takes it. */
const MAX_LINKS = 40;

/** Throws for bytes that are not UTF-8, which would read as another name than the one they are. */
const UTF8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/**
 * `root` with its links followed, where each of them counts: the current user or root owns the link, its target is
 * UTF-8, every part passed on the way to it is a directory and a safe ancestor, and the directory that holds it is
 * writable by its owner alone, with the sticky bit or without it. A parent segment asks that the parts ahead of it,
 * which the path that is found no longer names, are safe ancestors. The exception for the user's private group does not
 * count for a link. With no link, the root keeps its spelling.
 * A link that cannot be followed returns a refusal with that spelling for diagnostics.
 *
 * The host uses the same selection rule in `crates/host-runtime/src/data_root.rs`. The shared cases in
 * `release/data-root-links.json` record the spelling on refusal. Callers check the settled pathname at use.
 */
export function followLinks(
    root: string,
    user: number | undefined = process.geteuid?.(),
): SpelledRootResolution {
    const unchanged = { ok: true, root } as const;
    const refuse = (directory: string, fault: string): RefusedRoot =>
        refusedRoot(root, { directory, fault });
    const rest = namesFromLast(root);
    if (rest.includes("..")) return unchanged;
    let found = "/";
    let looked = found;
    let links = 0;
    try {
        // The first part passed that is no safe ancestor.
        let unsafe = ancestorFault(found, lstatSync(found), true);
        for (let name = rest.pop(); name !== undefined; name = rest.pop()) {
            if (name === "..") {
                if (unsafe) return refusedRoot(root, unsafe);
                found = path.dirname(found);
                continue;
            }
            const next = path.join(found, name);
            looked = next;
            const entry = lookAt(next);
            if (entry === undefined) {
                // The host makes what is not there, and a parent segment has nothing to leave.
                if (links === 0) return unchanged;
                if (rest.includes(".."))
                    return refuse(next, "it does not exist, and a link goes up from it");
                return { ok: true, root: path.join(next, ...rest.reverse()) };
            }
            if (!entry.isSymbolicLink()) {
                if (!entry.isDirectory() && rest.length > 0) {
                    return links === 0 ? unchanged : refuse(next, "it is no directory");
                }
                unsafe ??= entry.isDirectory()
                    ? ancestorFault(next, entry, true)
                    : { directory: next, fault: "it is no directory" };
                found = next;
                continue;
            }
            links += 1;
            if (unsafe) return refusedRoot(root, unsafe);
            const holder = lstatSync(found);
            if ((holder.mode & GROUP_OR_OTHER_WRITABLE) !== 0) {
                // It has the sticky bit, or it had been unsafe. The bits of a directory like /tmp are right, so no
                // command stands here: it is the link that has to go elsewhere.
                return refuse(
                    found,
                    `others can write it, and it holds the link ${shellQuote(name)}`,
                );
            }
            if (entry.uid !== user && entry.uid !== 0)
                return refuse(next, `this link belongs to user id ${entry.uid}`);
            if (links > MAX_LINKS)
                return refuse(
                    next,
                    `it is link number ${links}, and more than ${MAX_LINKS} are taken for a circle`,
                );
            const bytes = readlinkSync(next, "buffer");
            let target: string;
            try {
                target = UTF8.decode(bytes);
            } catch {
                return refuse(next, "the target of this link is not UTF-8");
            }
            if (path.isAbsolute(target)) found = "/";
            rest.push(...namesFromLast(target));
        }
    } catch (error) {
        // A failed metadata read found neither a usable root nor a confirmed violation.
        return refusedRoot(root, { directory: looked, fault: faultOf(error) }, true);
    }
    return links === 0 ? unchanged : { ok: true, root: found };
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

/**
 * The directory of the Memory Store under `dataRoot` where a start would begin a new one, since no store's file is there.
 * `undefined` where one is, where the look failed for any reason but "no such file", which is no sign of a new store, and
 * where a link or a file stands in the directory's place, since the daemon opens no store there.
 */
export function newStoreDirectory(dataRoot: string): string | undefined {
    const directory = storageSubtreePath(dataRoot);
    try {
        if (lookAt(directory)?.isDirectory() === false) return undefined;
        return lookAt(path.join(directory, "store.db")) === undefined ? directory : undefined;
    } catch {
        return undefined;
    }
}

export function coordinationDirPath(dataRoot: string): string {
    return path.join(dataRoot, hostRelease.coordination.directory);
}

export function managedSubtreePath(dataRoot: string): string {
    return path.join(dataRoot, hostRelease.layout.managed_subtree);
}

/** Where setup has npm lay a pinned Pi and its Node.js for the daemon's own Pi calls. */
export function fetchedPiPath(dataRoot: string): string {
    return path.join(managedSubtreePath(dataRoot), "pi-runner");
}

/** Such a directory by the names that the daemon's manifests have: of Pi's packages, and of the program of Node.js. */
export function fetchedPiRoots(directory: string): { "pi-install": string; runtime: string } {
    return {
        "pi-install": directory,
        runtime: path.join(directory, "node_modules", "node-linux-x64", "bin"),
    };
}

/** The directory of the daemon's lifecycle record; the host's `lifecycle.rs` holds the name. */
export function lifecycleDirPath(dataRoot: string): string {
    return path.join(managedSubtreePath(dataRoot), "lifecycle");
}

/** The name of a copy of the daemon's files that a start still writes, or that was cut off. */
const UNFINISHED_COPY = /^tmp-[0-9a-f]{16}$/;

/**
 * Whether an unfinished copy of the daemon's files lies in the store: one that a start still writes, or one that was
 * cut off, which the next start removes ahead of all else. Which of the two it is only the launcher can tell. The
 * directory is read whole on the calling thread, and holds a handful of names.
 */
export function holdsUnfinishedCopy(dataRoot: string): boolean {
    try {
        const names = readdirSync(path.join(lifecycleDirPath(dataRoot), "generations"));
        return names.some((name) => UNFINISHED_COPY.test(name));
    } catch {
        // No store, or none that this user can read.
        return false;
    }
}

/**
 * Whether a finished copy of the daemon's files lies in the store, of this release or another. Until one does, no
 * daemon has served under the root; memory that the user moved there can stand beside it all the same. A store that
 * cannot be read counts as holding one, since that is no sign of a new root.
 */
export function holdsFinishedCopy(dataRoot: string): boolean {
    try {
        const names = readdirSync(path.join(lifecycleDirPath(dataRoot), "generations"));
        return names.some((name) => !UNFINISHED_COPY.test(name));
    } catch (error) {
        return (error as NodeJS.ErrnoException).code !== "ENOENT";
    }
}

/**
 * A file that a start refuses for its other names, and how many names it has. Each start refuses the daemon's log and the
 * records that select a payload; one with the installed package copies a file of the payload itself anew. The launcher
 * names the file on a standard error that nobody here reads.
 */
export function fileWithOtherNames(dataRoot: string) {
    const store = lifecycleDirPath(dataRoot);
    const profiles = ["current", "search", "vector"].map((of) => `${of}-profile.json`);
    const always = profiles.map((name) => path.join(store, name));
    always.push(path.join(coordinationDirPath(dataRoot), "eidnara.log"));
    try {
        const profile = readFileSync(path.join(store, "current-profile.json"), "utf8");
        const { current } = JSON.parse(profile);
        const payload = path.join(store, "generations", current);
        const files = readdirSync(payload, { recursive: true }) as string[];
        for (const file of [...always, ...files.map((name) => path.join(payload, name))]) {
            const stat = lstatSync(file, { throwIfNoEntry: false });
            if (stat?.isFile() && stat.nlink > 1)
                return { file, names: stat.nlink, stopsEach: always.includes(file) };
        }
    } catch {
        // No payload is selected, or none that this user can read.
    }
    return undefined;
}

export function runtimeDirPath(dataRoot: string): string {
    return path.join(managedSubtreePath(dataRoot), hostRelease.layout.runtime_directory);
}

export function connectionFilePath(dataRoot: string): string {
    return path.join(runtimeDirPath(dataRoot), CONNECTION_FILE_NAME);
}

/**
 * The connection file a managed daemon publishes to. A refused root has no connection file.
 * Application storage is consulted only when no lifecycle root was selected.
 */
export function defaultConnectionFilePath(
    fallbackRoot: () => string,
    env: Record<string, string | undefined> = process.env,
): string | null {
    return defaultConnectionFileSelector(fallbackRoot, env)();
}

/** Selects the default connection file at each call, `null` for a refused root. */
export interface ConnectionFileSelector {
    (): string | null;
    /** The root itself, as the same call finds it. */
    resolution: () => DataRootResolution;
}

/** Retains the spelling, so a retry after I/O failure does not select a different data root. */
export function defaultConnectionFileSelector(
    fallbackRoot: () => string,
    env: Record<string, string | undefined> = process.env,
): ConnectionFileSelector {
    const spelled = spelledDataRoot(env);
    const resolution = () => settleSpelledRoot(spelled);
    const select = () => {
        const settled = resolution();
        if (settled.ok) return connectionFilePath(settled.root);
        return settled.reason === "no_data_dir" ? connectionFilePath(fallbackRoot()) : null;
    };
    return Object.assign(select, { resolution });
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
          /** The data root, where the table of mounts did not tell what file system it is on. */
          refused?: StagingFault;
      }
    | {
          ok: false;
          reason: Extract<FailingReason, "unsupported_platform">;
          remediation: Extract<Remediation, "use_supported_platform">;
          detail: string;
      }
    | {
          ok: false;
          reason: Extract<FailingReason, "data_dir_insecure">;
          remediation: Extract<Remediation, "secure_data_directory">;
          detail: string;
          /** The first directory that the walk refused. It names a path, so it stays inside the process. */
          refused: StagingFault;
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

type DirectoryStat = (name: string) => Pick<Stats, "isDirectory" | "uid" | "gid" | "mode">;

/** Inspect each existing component of a settled pathname, stopping before any refused component's descendants. */
function inspectSettledDirectory(
    directory: string,
    inspect: DirectoryStat = lstatSync,
): "directory" | "missing" | StagingFault {
    const absolute = path.resolve(directory);
    let current = path.parse(absolute).root;
    const names = path.relative(current, absolute).split(path.sep).filter(Boolean);
    for (const child of ["", ...names]) {
        current = path.join(current, child);
        try {
            const stat = inspect(current);
            if (!stat.isDirectory())
                return { directory: current, fault: "it is a link or no directory" };
            const fault = ancestorFault(current, stat);
            if (fault !== undefined) return fault;
        } catch (error) {
            if ((error as NodeJS.ErrnoException).code === "ENOENT") return "missing";
            return { directory: current, fault: faultOf(error) };
        }
    }
    return "directory";
}

/** Metadata for a publication whose pathname passes a no-follow walk; connection admission still authenticates it. */
export function lstatConnectionPublication(connectionFile: string): Stats | null {
    if (hasParentPathComponent(connectionFile)) return null;
    const absolute = path.resolve(connectionFile);
    if (inspectSettledDirectory(path.dirname(absolute)) !== "directory") return null;
    try {
        const stat = lstatSync(absolute);
        return stat.isFile() ? stat : null;
    } catch {
        return null;
    }
}

export interface AdmissionIo {
    platform: NodeJS.Platform;
    readMounts: () => string;
    /** Inspect a component without following links; tests supply fabricated filesystem observations. */
    lstat?: DirectoryStat;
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
 * Linux rejects known remote or synthetic filesystem types and `noexec` mounts at the settled root.
 * A missing suffix uses the mount of its existing parent. The pathname walk neither creates directories nor follows links.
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
    const unknown = (fault: string): FilesystemAdmission =>
        Object.assign(rejected(fault), { refused: { directory: dataRoot, fault } });
    if (!path.isAbsolute(dataRoot)) return rejected("data root is not absolute");
    if (io.platform !== "linux" && io.platform !== "darwin") {
        return {
            ok: false,
            reason: "unsupported_platform",
            remediation: "use_supported_platform",
            detail: "platform is outside the release's qualified set",
        };
    }
    // Inspect before reading the mount table so it includes any mounts triggered by visiting the path.
    const lookupRoot = path.resolve(dataRoot);
    const looked = inspectSettledDirectory(lookupRoot, io.lstat);
    if (typeof looked !== "string") {
        return {
            ok: false,
            reason: "data_dir_insecure",
            remediation: "secure_data_directory",
            detail: "data root or ancestor is not a safe directory",
            refused: looked,
        };
    }
    let mounts: MountEntry[];
    try {
        mounts =
            io.platform === "darwin"
                ? parseDarwinMounts(io.readMounts())
                : parseMounts(io.readMounts());
    } catch {
        return unknown("mount table is unreadable");
    }
    const mount = longestMountFor(lookupRoot, mounts);
    if (!mount) return unknown("no mount contains the data root");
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

const LINUX_SUN_PATH_BYTES = 108;
const SETUP_SOCKET_SUFFIX_BYTES = Buffer.byteLength(
    `${hostRelease.layout.managed_subtree}/${hostRelease.layout.runtime_directory}/setup.sock`,
);

/** Linux's bound in host-runtime/instance.rs, including the closing NUL of the setup socket path. */
export function dataRootFitsSetupSocket(root: string): boolean {
    // Rust's Path::join adds a separator only if needed and otherwise preserves the spelling.
    const separator = root.endsWith("/") ? 0 : 1;
    return Buffer.byteLength(root) + separator + SETUP_SOCKET_SUFFIX_BYTES < LINUX_SUN_PATH_BYTES;
}
