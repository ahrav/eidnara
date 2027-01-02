/**
 * Pre-native trust pipeline: platform gate, retained-bootstrap revalidation,
 * certified physical install-layout resolution, and capacity-preflighted
 * no-follow staging. Nothing in this module executes a
 * byte — it only decides whether a trusted launcher object exists and stages
 * one when the certified package path allows it. Every failure is one closed
 * lifecycle reason.
 */

import { createHash, type Hash } from "node:crypto";
import {
    accessSync,
    closeSync,
    fchmodSync,
    constants as fsConstants,
    fstatSync,
    fsync,
    linkSync,
    lstatSync,
    mkdirSync,
    openSync,
    readdirSync,
    readFileSync,
    readSync,
    realpathSync,
    renameSync,
    type Stats,
    statfsSync,
    statSync,
    unlinkSync,
    writeSync,
} from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { log } from "../logger";
import { platformOf } from "../platform";
import type { InstallLayout } from "./contract-vocabulary";
import { ancestorFault, faultOf, isSafeAncestor } from "./paths";

const SHA256_HEX = /^[0-9a-f]{64}$/;

export type LifecycleFailureReason =
    | "data_dir_insecure"
    | "data_dir_too_long"
    | "wedged"
    | "unsupported_platform"
    | "unsupported_install_layout"
    | "native_payload_missing"
    | "native_payload_invalid"
    | "insufficient_storage"
    | "internal_error";

/** What keeps the launcher from its place. It names a path, so it stays inside the process. */
export interface StagingFault {
    /** The directory that the failing step worked on, or the entry in it. */
    directory: string;
    fault: string;
    /** The command that takes the fault away once `directory` stands behind it, where a change of the mode does. */
    cure?: string;
}

export class BootstrapError extends Error {
    constructor(
        readonly reason: LifecycleFailureReason,
        message: string,
        readonly staging?: StagingFault,
    ) {
        super(message);
        this.name = "BootstrapError";
    }
}

/**
 * Kernel permission checks and newly created files use the effective UID, so
 * ownership checks compare against the effective UID rather than the real one.
 * A missing `process.geteuid` is an unsupported platform, not a file defect.
 * Comparing numeric `stat.uid` with `undefined` reports owned files as foreign.
 */
function currentUid(): number {
    if (typeof process.geteuid !== "function") {
        throw new BootstrapError("unsupported_platform", "cannot determine process uid");
    }
    return process.geteuid();
}

// ---------------------------------------------------------------------------
// Platform gate (R24). Runs before any package byte is opened.
// ---------------------------------------------------------------------------

export interface PlatformReaders {
    platform: NodeJS.Platform;
    arch: string;
    /** Kernel release, e.g. `5.10.220-x`. */
    kernelRelease: () => string;
    /** glibc runtime version, e.g. `2.34`, or null when unverifiable. */
    glibcVersion: () => string | null;
    /** True only when `/proc/self/fd` resolves on a real procfs. */
    procSelfFdUsable: () => boolean;
}

function detectGlibcVersion(): string | null {
    try {
        const report: unknown = process.report?.getReport?.();
        if (typeof report === "object" && report !== null) {
            const header = (report as { header?: { glibcVersionRuntime?: unknown } }).header;
            const version = header?.glibcVersionRuntime;
            if (typeof version === "string" && version.length > 0) return version;
        }
    } catch {
        // fall through to the conservative null below
    }
    return null;
}

/** `statfs` reports `PROC_SUPER_MAGIC` as `f_type` for procfs mounts. */
const PROC_SUPER_MAGIC = 0x9fa0n;

const PROC_SELF_FD = "/proc/self/fd";

/**
 * Whether this host can execute a retained payload through `/proc/self/fd`,
 * the Linux `procfs_self_fd_exec` capability the certified lane requires.
 *
 * Exported so qualification evidence records the same fact this gate decides:
 * a smoke report that omits it, or derives it some other way, describes a host
 * the platform gate never evaluated.
 */
export function detectProcSelfFd(): boolean {
    let fd: number | null = null;
    try {
        // `/proc/self/fd` must be mounted from procfs; reject other filesystem
        // types. Only procfs gives its `fd` entries magic-link semantics.
        if (statfsSync(PROC_SELF_FD, { bigint: true }).type !== PROC_SUPER_MAGIC) return false;
        // `/proc/self/fd/0` disappears when file descriptor 0 is closed, so the probe opens its own descriptor.
        // Path traversal requires search permission, not read permission, on `/`.
        fd = openSync(PROC_SELF_FD, fsConstants.O_RDONLY | fsConstants.O_DIRECTORY);
        // A magic link resolves to the open description itself, so the path and
        // the descriptor name one inode.
        const viaLink = statSync(`${PROC_SELF_FD}/${fd}`);
        const direct = fstatSync(fd);
        return viaLink.dev === direct.dev && viaLink.ino === direct.ino;
    } catch {
        return false;
    } finally {
        if (fd !== null) {
            try {
                closeSync(fd);
            } catch {
                // The probe descriptor's close is best-effort: the capability
                // answer is already decided and a close error cannot change it.
            }
        }
    }
}

export const defaultPlatformReaders: PlatformReaders = {
    platform: process.platform,
    arch: process.arch,
    kernelRelease: () => os.release(),
    glibcVersion: detectGlibcVersion,
    procSelfFdUsable: detectProcSelfFd,
};

function parseVersionPair(value: string): [number, number] | null {
    const match = /^(\d+)\.(\d+)/.exec(value);
    if (!match) return null;
    return [Number.parseInt(match[1] as string, 10), Number.parseInt(match[2] as string, 10)];
}

function meetsFloor(value: string, floor: string): boolean {
    const parsed = parseVersionPair(value);
    const min = parseVersionPair(floor);
    if (!parsed || !min) return false;
    if (parsed[0] !== min[0]) return parsed[0] > min[0];
    return parsed[1] >= min[1];
}

export type PlatformGate =
    | { ok: true; target: string }
    | {
          ok: false;
          reason: "unsupported_platform";
          detail: string;
          /** Of a machine whose system and processor are supported: what it has, and the floor that is above it. */
          below?: string;
      };

/**
 * Enforce the release contract's table of platforms: a row for the system and
 * the processor, with kernel and glibc at or above its floors, plus usable
 * procfs self-fd execution.
 * Unknown, below-floor, and unverifiable hosts are `unsupported_platform`.
 */
export function checkPlatform(readers: PlatformReaders = defaultPlatformReaders): PlatformGate {
    const rejected = (detail: string, below?: string): PlatformGate => ({
        ok: false,
        reason: "unsupported_platform",
        detail,
        ...(below === undefined ? {} : { below }),
    });
    const row = platformOf(readers.platform, readers.arch);
    if (row === undefined) {
        const isKnown = hostRelease.platforms.supported.some(({ os }) => os === readers.platform);
        return rejected(isKnown ? "unsupported architecture" : "unsupported operating system");
    }
    const kernel = readers.kernelRelease();
    if (!meetsFloor(kernel, row.kernel_min)) {
        const below = `its kernel is ${kernel}, and Eidnara needs ${row.kernel_min} or newer`;
        return rejected("kernel below the supported floor", below);
    }
    const needed = `Eidnara needs glibc ${row.glibc_min} or newer`;
    const glibc = readers.glibcVersion();
    if (glibc === null)
        return rejected("glibc version is unverifiable", `it names no glibc, and ${needed}`);
    if (!meetsFloor(glibc, row.glibc_min)) {
        return rejected("glibc below the supported floor", `its glibc is ${glibc}, and ${needed}`);
    }
    if (!readers.procSelfFdUsable()) {
        const below = "no program starts from its /proc/self/fd, and Eidnara needs that";
        return rejected("procfs self-fd execution is unavailable", below);
    }
    return { ok: true, target: row.target };
}

/**
 * What a user reads of a machine that Eidnara does not support, in the words that the machine has for its system, its
 * processor and its C library. `undefined` of one that it supports.
 */
export function unsupportedMachine(
    readers: PlatformReaders = defaultPlatformReaders,
): string | undefined {
    const gate = checkPlatform(readers);
    if (gate.ok) return undefined;
    const glibc = readers.glibcVersion();
    const machine = `${readers.platform} ${readers.arch}, ${glibc === null ? "no glibc" : `glibc ${glibc}`}`;
    return `Eidnara does not support this machine (${machine})${gate.below ? `: ${gate.below}` : ""}, so memory, search and folding are off here. OpenCode and Pi work as they do without Eidnara.`;
}

// ---------------------------------------------------------------------------
// Certified physical install layouts (KTD10).
// ---------------------------------------------------------------------------

const MAX_HOIST_PARENT_SEGMENTS = 8;

export type LayoutResolution =
    | {
          ok: true;
          layout: InstallLayout;
          packageDir: string;
      }
    | {
          ok: false;
          reason: "unsupported_install_layout" | "native_payload_missing";
          detail: string;
      };

type EntryKind = "dir" | "symlink" | "absent" | "other" | "inaccessible";

/**
 * Classify one candidate path by its own metadata. Only a genuine absence is
 * `absent`, because absence is the single kind that lets the hoist walk climb
 * past a candidate: EACCES on a parent directory, ELOOP on an intermediate
 * component, descriptor exhaustion, and I/O faults all mean a nearer candidate
 * may exist but cannot be certified, so reporting them as absence would let a
 * more distant ancestor package win. ENOTDIR is absence because a
 * non-directory ancestor cannot contain the candidate at all.
 */
function classifyEntry(entryPath: string): EntryKind {
    try {
        const stat = lstatSync(entryPath);
        if (stat.isSymbolicLink()) return "symlink";
        if (stat.isDirectory()) return "dir";
        return "other";
    } catch (error) {
        const code = (error as NodeJS.ErrnoException).code;
        return code === "ENOENT" || code === "ENOTDIR" ? "absent" : "inaccessible";
    }
}

/**
 * Resolve the exact payload package from the lexical declaring-parent root:
 * the nested `node_modules/<pkg>` path, a hoisted sibling `node_modules`
 * within eight lexical parent segments, one Bun package-manager symlink that
 * resolves under the SAME install's `node_modules/.bun/.../node_modules/`,
 * or an explicit external compiled-host root. No importer, cwd, global
 * store, or unrelated ancestor is ever consulted, so nothing here can
 * trigger an auto-install.
 */
export function resolvePayloadPackageDir(options: {
    /** Start of the lexical `node_modules` walk; unused once `explicitExternalRoot` is set. */
    declaringParentRoot?: string;
    packageName: string;
    /** Compiled-Bun external root; checked before lexical walking. */
    explicitExternalRoot?: string;
}): LayoutResolution {
    const { declaringParentRoot, packageName } = options;
    // A relative root is resolved against `process.cwd()` by every syscall
    // below, so an install elsewhere could certify a payload from whatever
    // directory the process happens to run in.
    if (
        (declaringParentRoot !== undefined && !path.isAbsolute(declaringParentRoot)) ||
        (options.explicitExternalRoot !== undefined &&
            !path.isAbsolute(options.explicitExternalRoot))
    ) {
        return {
            ok: false,
            reason: "unsupported_install_layout",
            detail: "install root is not an absolute path",
        };
    }
    if (options.explicitExternalRoot !== undefined) {
        const externalCandidate = path.join(
            options.explicitExternalRoot,
            "node_modules",
            ...packageName.split("/"),
        );
        if (classifyEntry(externalCandidate) === "dir") {
            if (!containedWithin(options.explicitExternalRoot, externalCandidate)) {
                return {
                    ok: false,
                    reason: "unsupported_install_layout",
                    detail: "external payload directory resolves outside its declared root",
                };
            }
            return { ok: true, layout: "compiled_bun_external", packageDir: externalCandidate };
        }
        return {
            ok: false,
            reason: "unsupported_install_layout",
            detail: "explicit external root has no physical payload directory",
        };
    }
    if (declaringParentRoot === undefined) {
        return {
            ok: false,
            reason: "unsupported_install_layout",
            detail: "no declaring parent root to walk and no explicit external root",
        };
    }
    const segments = packageName.split("/");
    let current = declaringParentRoot;
    for (let depth = 0; depth <= MAX_HOIST_PARENT_SEGMENTS; depth++) {
        const nodeModules = path.join(current, "node_modules");
        const candidate = path.join(nodeModules, ...segments);
        const kind = classifyEntry(candidate);
        if (kind === "dir") {
            // A real directory that resolves outside this install is a foreign
            // payload reached through a symlinked ancestor, not this install's.
            // It is present, so it does not license climbing either — only
            // absence does.
            if (!containedWithin(current, candidate)) {
                return {
                    ok: false,
                    reason: "unsupported_install_layout",
                    detail: "payload directory resolves outside the declaring install",
                };
            }
            return {
                ok: true,
                layout: depth === 0 ? "npm_nested" : "npm_hoisted",
                packageDir: candidate,
            };
        }
        if (kind === "symlink") {
            const bunLayout = resolveBunLink(current, nodeModules, candidate, segments);
            if (bunLayout) return bunLayout;
            return {
                ok: false,
                reason: "unsupported_install_layout",
                detail: "payload entry is a non-certified symlink",
            };
        }
        if (kind === "other") {
            return {
                ok: false,
                reason: "unsupported_install_layout",
                detail: "payload entry is not a directory",
            };
        }
        if (kind === "inaccessible") {
            return {
                ok: false,
                reason: "unsupported_install_layout",
                detail: "payload entry is not inspectable",
            };
        }
        const parent = path.dirname(current);
        if (parent === current) break;
        current = parent;
    }
    return {
        ok: false,
        reason: "native_payload_missing",
        detail: "no certified physical layout carries the payload package",
    };
}

/**
 * Prove `candidate` still resolves to somewhere inside `root`'s own tree.
 *
 * {@link classifyEntry} lstats only the final component, so by the time it
 * answers `"dir"` the kernel has already followed every ancestor: a
 * `node_modules`, scope directory, or `.bun` entry replaced by a symlink to a
 * different install yields a final component that looks like a real directory
 * belonging to this one. That defeats one level up the same cross-install
 * redirection the symlink branch rejects at the final component.
 *
 * Canonical *equality* would be the wrong test. macOS resolves `/var` to
 * `/private/var` and symlinked home directories are common, so requiring the
 * resolved path to equal the literal one would reject benign installs.
 * Containment is the property actually needed: wherever the declaring parent's
 * tree really lives, the payload must be inside it.
 *
 * A resolution failure is not containment. This is a check-then-use, so an
 * ancestor swapped afterwards is still not excluded — that needs the `*at`
 * syscalls Node does not expose, and belongs to the native layer.
 */
export function containedWithin(root: string, candidate: string): boolean {
    let realRoot: string;
    let realCandidate: string;
    try {
        realRoot = realpathSync(root);
        realCandidate = realpathSync(candidate);
    } catch {
        return false;
    }
    // Compared through `path.relative` rather than a string prefix. A prefix test
    // has to append a separator to avoid matching a sibling whose name merely
    // starts with the root's, and that breaks when the root already ends in one:
    // for `/` the prefix becomes `//` and every real descendant fails, rejecting
    // a valid root-level `node_modules` layout. `relative` handles the root,
    // trailing separators, and `..` uniformly, and is the same boundary
    // discipline `redactLifecyclePath` uses.
    const relative = path.relative(realRoot, realCandidate);
    if (relative === "") return true;
    return relative !== ".." && !relative.startsWith(`..${path.sep}`) && !path.isAbsolute(relative);
}

function resolveBunLink(
    walkRoot: string,
    nodeModules: string,
    candidate: string,
    segments: string[],
): LayoutResolution | null {
    let resolved: string;
    try {
        resolved = realpathSync(candidate);
    } catch {
        return null;
    }
    if (classifyEntry(resolved) !== "dir") return null;
    const bunStore = path.join(nodeModules, ".bun");
    let bunStoreReal: string;
    try {
        bunStoreReal = realpathSync(bunStore);
    } catch {
        return null;
    }
    // The store must belong to the install being walked. Without this the
    // containment below is self-referential: a symlinked `node_modules` or
    // `.bun` makes `bunStoreReal` the attacker's store, and every path under it
    // then certifies as "the same install's" store.
    if (!containedWithin(walkRoot, bunStoreReal)) return null;
    const withinStore = resolved.startsWith(`${bunStoreReal}${path.sep}`);
    // The suffix is anchored on a separator so only a real `node_modules`
    // path component certifies: a bare suffix match also accepts a sibling
    // directory whose name merely ends in `node_modules`.
    const expectedSuffix = `${path.sep}${path.join("node_modules", ...segments)}`;
    if (!withinStore || !resolved.endsWith(expectedSuffix)) return null;
    return { ok: true, layout: "bun_physical_link", packageDir: resolved };
}

// ---------------------------------------------------------------------------
// Capacity preflight (KTD22 / R46). Checked arithmetic via BigInt.
// ---------------------------------------------------------------------------

const RESERVE_FLOOR_BYTES = 256n * 1024n * 1024n;
const MAX_REASONABLE_REQUIRED = 1n << 60n;

export type CapacityVerdict =
    | { ok: true }
    | { ok: false; reason: "insufficient_storage" | "native_payload_invalid"; detail: string };

/**
 * `available >= required + max(256 MiB, ceil(required * 10%))` with checked
 * arithmetic: a negative, non-integral, or implausibly large requirement is
 * `native_payload_invalid`, and a true shortfall is `insufficient_storage`.
 */
export function checkCapacity(requiredBytes: bigint, availableBytes: bigint): CapacityVerdict {
    if (requiredBytes < 0n || requiredBytes > MAX_REASONABLE_REQUIRED) {
        return {
            ok: false,
            reason: "native_payload_invalid",
            detail: "required byte count is impossible",
        };
    }
    if (availableBytes < 0n) {
        return {
            ok: false,
            reason: "native_payload_invalid",
            detail: "available bytes is negative",
        };
    }
    const tenPercent = (requiredBytes + 9n) / 10n;
    const reserve = tenPercent > RESERVE_FLOOR_BYTES ? tenPercent : RESERVE_FLOOR_BYTES;
    if (availableBytes < requiredBytes + reserve) {
        return {
            ok: false,
            reason: "insufficient_storage",
            detail: "destination filesystem lacks the required reserve",
        };
    }
    return { ok: true };
}

export function availableBytesFor(dirPath: string): bigint {
    const stats = statfsSync(dirPath, { bigint: true });
    return stats.bavail * stats.bsize;
}

// ---------------------------------------------------------------------------
// Retained-bootstrap revalidation and no-follow staging (KTD18 / R29-R31).
// ---------------------------------------------------------------------------

export interface RetainedBootstrap {
    /** Open O_NOFOLLOW read descriptor for the verified launcher object. */
    fd: number;
    path: string;
    sha256: string;
    /** Its directory by {@link directoryId}. */
    directory: string;
}

function invalid(detail: string, staging?: StagingFault): BootstrapError {
    return new BootstrapError("native_payload_invalid", detail, staging);
}

/** Errors of the process and of no file. */
const PROCESS_LIMITS: ReadonlySet<string> = new Set(["EMFILE", "ENFILE", "ENOMEM"]);

/** A failed read is the fault of the file that is read, so it names no directory of Eidnara's. */
function reading<T>(step: () => T): T {
    try {
        return step();
    } catch (error) {
        throw invalid(`read failed: ${(error as NodeJS.ErrnoException).code ?? "unknown error"}`);
    }
}

/**
 * Sparse files can report large logical sizes without occupying blocks.
 * A debug `eidnara-host` with full debuginfo measures about 380 MiB.
 */
const MAX_LAUNCHER_BYTES = 1 << 30;

function assertLauncherSize(size: number, what: string): void {
    if (size > MAX_LAUNCHER_BYTES) throw invalid(`${what} exceeds the launcher size cap`);
}

/**
 * Reading until live EOF lets an endlessly appended object block the reader indefinitely.
 * A digest covers only bytes read; a grown object produces a corruption-like mismatch.
 */
function readExactBytes(
    fd: number,
    expectedBytes: number,
    sink: (chunk: Buffer) => void,
    mismatch: { shrank: string; grew: string },
): void {
    const buffer = Buffer.alloc(64 * 1024);
    let position = 0;
    while (position < expectedBytes) {
        const want = Math.min(buffer.length, expectedBytes - position);
        const read = reading(() => readSync(fd, buffer, 0, want, position));
        if (read === 0) throw invalid(mismatch.shrank);
        sink(buffer.subarray(0, read));
        position += read;
    }
    // One readable byte past the expected size means the object exceeds its certified size.
    if (reading(() => readSync(fd, buffer, 0, 1, position)) !== 0) throw invalid(mismatch.grew);
}

function sha256OfFd(fd: number, expectedBytes: number): string {
    const hash = createHash("sha256");
    readExactBytes(fd, expectedBytes, (chunk) => hash.update(chunk), {
        shrank: "retained bootstrap shrank during revalidation",
        grew: "retained bootstrap grew during revalidation",
    });
    return hash.digest("hex");
}

/**
 * The byte count is the one capacity was preflighted against, so a source that
 * grows cannot drag the copy past the reserve `checkCapacity` approved.
 */
export function copyExactBytes(
    sourceFd: number,
    outFd: number,
    expectedBytes: number,
    hash: Hash,
): void {
    readExactBytes(
        sourceFd,
        expectedBytes,
        (chunk) => {
            hash.update(chunk);
            let written = 0;
            while (written < chunk.length) {
                written += writeSync(outFd, chunk, written, chunk.length - written);
            }
        },
        {
            shrank: "launcher source shrank during staging",
            grew: "launcher source grew during staging",
        },
    );
}

/**
 * Complete revalidation of a retained digest-addressed bootstrap: owner-only
 * regular file, single link, owner-executable, and byte-for-byte digest
 * match through one retained O_NOFOLLOW descriptor whose identity is checked
 * against the path before AND after hashing. Any failure closes the
 * descriptor and throws; a failed retained object is never executed and
 * never causes fallback to a different generation.
 */
export function revalidateRetainedBootstrap(
    bootstrapPath: string,
    expectedSha256: string,
    /** A live bootstrap directory descriptor already admitted by `openBootstrapDirectory`. */
    directoryFd?: number,
): RetainedBootstrap {
    if (!SHA256_HEX.test(expectedSha256)) throw invalid("expected digest is noncanonical");
    const uid = currentUid();
    const directory = directoryFd ?? openBootstrapDirectory(path.dirname(bootstrapPath));
    if (directory === null) {
        throw new BootstrapError("native_payload_missing", "retained bootstrap is absent");
    }
    try {
        return revalidateBootstrapFile(directory, bootstrapPath, expectedSha256, uid);
    } finally {
        if (directoryFd === undefined) closeSync(directory);
    }
}

function revalidateBootstrapFile(
    directory: number,
    bootstrapPath: string,
    expectedSha256: string,
    uid: number,
): RetainedBootstrap {
    const name = path.basename(bootstrapPath);
    if (name === "" || name === "." || name === "..") throw invalid("invalid bootstrap name");
    const file = path.join(descriptorPath(directory), name);
    let fd: number;
    try {
        fd = openSync(
            file,
            // O_NONBLOCK so a FIFO at this name fails fstat instead of
            // blocking the open until a writer appears; regular-file reads
            // are unaffected.
            fsConstants.O_RDONLY | fsConstants.O_NOFOLLOW | fsConstants.O_NONBLOCK,
        );
    } catch (error) {
        // Only ENOENT means the retained bootstrap is absent.
        // ENOTDIR denotes a non-directory path component, not an absent bootstrap.
        const code = (error as NodeJS.ErrnoException).code;
        if (code === "ENOENT") {
            throw new BootstrapError("native_payload_missing", "retained bootstrap is absent");
        }
        throw invalid("retained bootstrap is not openable");
    }
    try {
        const stat = fstatSync(fd);
        if (!stat.isFile()) throw invalid("retained bootstrap is not a regular file");
        assertLauncherSize(stat.size, "retained bootstrap");
        if (stat.nlink !== 1) throw invalid("retained bootstrap is not single-link");
        if (stat.uid !== uid) throw invalid("retained bootstrap has a foreign owner");
        if ((stat.mode & 0o077) !== 0)
            throw invalid("retained bootstrap is group/world accessible");
        if ((stat.mode & 0o100) === 0) throw invalid("retained bootstrap is not owner-executable");
        // Staging writes 0o500, so a writable retained object did not come from
        // this code path. Accepting one leaves the digest below describing bytes
        // that can still change: nothing snapshots the inode between
        // `sha256OfFd` and the exec of `/proc/self/fd/3`, and the post-read
        // identity check compares dev/ino, which an in-place overwrite
        // preserves.
        //
        // This enforces the invariant staging already establishes rather than
        // achieving immutability: the owner can always chmod the file back and
        // rewrite it, so the digest-to-exec window is only truly closed by a
        // sealed object, which needs the native layer.
        if ((stat.mode & 0o200) !== 0) throw invalid("retained bootstrap is owner-writable");
        const digest = sha256OfFd(fd, stat.size);
        if (digest !== expectedSha256) throw invalid("retained bootstrap digest mismatch");
        // This is the one path-addressed stat
        // in the sequence, so a bootstrap unlinked after its descriptor was read
        // would otherwise escape as a raw errno with no lifecycle reason.
        let after: ReturnType<typeof lstatSync>;
        try {
            after = lstatSync(file);
        } catch {
            throw invalid("retained bootstrap identity could not be reconfirmed");
        }
        if (after.ino !== stat.ino || after.dev !== stat.dev || after.nlink !== 1) {
            throw invalid("retained bootstrap identity drifted during revalidation");
        }
        return {
            fd,
            path: bootstrapPath,
            sha256: digest,
            directory: directoryId(fstatSync(directory)),
        };
    } catch (error) {
        try {
            closeSync(fd);
        } catch {
            // The outer catch reports the original failure.
        }
        // `fstat` and hashing reads can fail with filesystem errors after opening the descriptor.
        // Wrap filesystem failures so callers receive a `BootstrapError` reason.
        if (error instanceof BootstrapError) throw error;
        const code = (error as { code?: string } | null)?.code;
        throw invalid(
            `retained bootstrap revalidation failed: ${code ?? "unknown filesystem error"}`,
        );
    }
}

/**
 * Gives the staged copy the launcher's name. Where a whole launcher already has it, as one that a neighbour published
 * a moment ago, that file stays: a rename over it puts another file under the name while the neighbour checks it, and
 * of processes that start at once each fails the other's check. Any other file at the name is replaced, and so is the
 * name where the link fails for another reason, as on a file system without links. A directory there cannot be replaced
 * by a file and refuses the start. The caller removes the staged name.
 */
function publishStaged(
    directory: number,
    staged: string,
    expectedSha256: string,
    uid: number,
): void {
    const published = path.join(descriptorPath(directory), expectedSha256);
    try {
        linkSync(staged, published);
    } catch (error) {
        const isTaken = (error as NodeJS.ErrnoException).code === "EEXIST";
        if (!isTaken || !holdsWholeLauncher(directory, published, expectedSha256, uid)) {
            renameSync(staged, published);
        }
    }
}

/** Whether the file under the launcher's name passes the whole check, in one of the tries that a stager has. */
function holdsWholeLauncher(
    directory: number,
    published: string,
    expectedSha256: string,
    uid: number,
): boolean {
    for (let attempt = 1; attempt <= BOOTSTRAP_REVALIDATION_ATTEMPTS; attempt++) {
        try {
            const found = revalidateBootstrapFile(directory, published, expectedSha256, uid);
            // The disk can have refused the file while it was hashed, behind the look at its mode.
            const isRefused = launcherRefusal(found) !== undefined;
            closeLauncher(found.fd);
            if (!isRefused) return true;
        } catch {
            // This try found no whole launcher. The stager that published one holds a second link until it removes its
            // staged name, so the next try can.
        }
    }
    return false;
}

const STAGING_TEMP_PREFIX = ".staging-";
const BOOTSTRAP_REVALIDATION_ATTEMPTS = 3;
const STAGING_TEMP_NAME = /^\.staging-(\d+)-(\d+)-\d+$/;

/**
 * `/proc/<pid>/stat` field 22 is the process start time in clock ticks since boot.
 * A PID alone does not identify a process because PIDs can be reused.
 * Start ticks distinguish a reused PID from its prior process.
 * `comm` may contain spaces and parentheses, so split fields after the last `)`.
 */
function processStartTicks(pid: number): bigint | null {
    let stat: string;
    try {
        stat = readFileSync(`/proc/${pid}/stat`, "utf8");
    } catch {
        return null;
    }
    const close = stat.lastIndexOf(")");
    if (close < 0) return null;
    const ticks = stat.slice(close + 2).split(" ")[19];
    return ticks !== undefined && /^\d+$/.test(ticks) ? BigInt(ticks) : null;
}

/**
 * Only regular, single-link, owner-owned entries qualify, so a foreign object
 * planted under the prefix is left alone.
 */
function reclaimStaleStagingTemps(destDir: string, uid: number): void {
    for (const name of readdirSync(destDir)) {
        const match = STAGING_TEMP_NAME.exec(name);
        if (!match) continue;
        const pid = Number.parseInt(match[1] as string, 10);
        if (!Number.isSafeInteger(pid) || pid < 1) continue;
        const started = BigInt(match[2] as string);
        const tempPath = path.join(destDir, name);
        let stat: ReturnType<typeof lstatSync>;
        try {
            stat = lstatSync(tempPath);
        } catch {
            continue;
        }
        if (!stat.isFile() || stat.nlink !== 1 || stat.uid !== uid) continue;
        // Matching start ticks name a live stager, including this process.
        if (processStartTicks(pid) === started) continue;
        try {
            unlinkSync(tempPath);
        } catch {
            // Another stager may have reclaimed the same temp first.
        }
    }
}

const DIRECTORY_FLAGS = fsConstants.O_RDONLY | fsConstants.O_DIRECTORY | fsConstants.O_NOFOLLOW;

function descriptorPath(fd: number): string {
    return `${PROC_SELF_FD}/${fd}`;
}

function openBootstrapChild(entry: string, purpose: DirectoryPurpose): number | null {
    try {
        return openSync(entry, DIRECTORY_FLAGS);
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
    }
    // What `mkdir` would ask of the directory that holds the name.
    if (purpose === "preview") accessSync(path.dirname(entry), WRITE_AND_SEARCH);
    if (purpose !== "stage") return null;
    try {
        mkdirSync(entry, { mode: 0o700 });
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    }
    return openSync(entry, DIRECTORY_FLAGS);
}

function directoryParts(directory: string): string[] {
    return directory.split(path.sep).filter((name) => name !== "" && name !== ".");
}

type DirectoryPurpose = "lookup" | "preview" | "stage" | "verify";

const WRITE_AND_SEARCH = fsConstants.W_OK | fsConstants.X_OK;

/**
 * Open each component without following links. The caller owns the returned descriptor.
 * Lookup admits a caller-owned destination with no group or other write bits. Staging
 * creates only beneath validated parents and requires an owner-only destination, as does
 * the check after promotion. A preview refuses what staging would, and creates nothing.
 * The managed caller supplies the root it used for the path.
 */
export function openBootstrapDirectory(
    destDir: string,
    purpose: DirectoryPurpose = "verify",
    dataRoot?: string,
): number | null {
    const uid = currentUid();
    if (!detectProcSelfFd()) {
        throw new BootstrapError("unsupported_platform", "cannot address a directory descriptor");
    }
    const parts = directoryParts(destDir);
    const rootDepth = dataRoot === undefined ? parts.length : directoryParts(dataRoot).length;
    const insecure = (staging?: StagingFault) =>
        new BootstrapError(
            "data_dir_insecure",
            "a bootstrap ancestor is not a safe directory",
            staging,
        );
    if (!path.isAbsolute(destDir) || parts.length === 0 || parts.includes("..")) throw insecure();
    let fd: number | null = openSync("/", DIRECTORY_FLAGS);
    try {
        if (!isSafeAncestor(fstatSync(fd), true)) throw insecure();
        for (const [index, name] of parts.entries()) {
            const leaf = index === parts.length - 1;
            const managed = index === rootDepth && name === hostRelease.layout.managed_subtree;
            const opened = `/${parts.slice(0, index + 1).join("/")}`;
            /** `parentDenies`: the directory that holds this one is at fault, and is the one to name. */
            const refused = (
                fault: string | StagingFault,
                parentDenies = false,
            ): BootstrapError => {
                const directory = parentDenies ? path.dirname(opened) : opened;
                const staging = typeof fault === "string" ? { directory, fault } : fault;
                if (managed && !parentDenies)
                    return new BootstrapError("wedged", "the eidnara directory is unsafe", staging);
                return leaf
                    ? invalid("bootstrap destination is not a safe directory", staging)
                    : insecure(staging);
            };
            const entry = path.join(descriptorPath(fd), name);
            let child: number | null;
            try {
                child = openBootstrapChild(entry, purpose);
            } catch (error) {
                const code = (error as NodeJS.ErrnoException).code;
                if (code === "EACCES" || code === "EPERM") {
                    // Looking at the name through the held parent distinguishes an existing child from a denied lookup or creation.
                    try {
                        lstatSync(entry);
                    } catch {
                        const fault = `${faultOf(error)}, and it has to be open and writable for you`;
                        throw refused(fault, true);
                    }
                    throw refused(faultOf(error));
                }
                if (code === "ELOOP" || code === "ENOTDIR") throw refused(faultOf(error));
                throw error;
            }
            if (child === null) return null;
            const parent = fd;
            fd = child;
            closeSync(parent);
            const stat = fstatSync(fd);
            if (!leaf) {
                const fault = ancestorFault(opened, stat);
                if (fault !== undefined) throw refused(fault);
                continue;
            }
            if (stat.uid !== uid) throw refused(`it belongs to user id ${stat.uid}`);
            if ((stat.mode & (purpose === "lookup" ? 0o022 : 0o077)) !== 0) {
                const cure = (stat.mode & 0o077) === 0o020 ? "chmod g-w" : "chmod go-rwx";
                throw refused({ directory: opened, fault: "it is open to other users", cure });
            }
            const closed = closedDirectories.get(directoryId(stat));
            if (closed !== undefined) throw invalid("the disk refused the launcher there", closed);
        }
        const destination = fd;
        fd = null;
        return destination;
    } finally {
        if (fd !== null) closeSync(fd);
    }
}

/**
 * Asks where nothing is staged what staging would meet in its directory, or in the nearest one that is there: one that
 * others can read, which a lookup takes, or one that the user cannot write. A pass is no promise: a full disk or a
 * change behind it can still refuse the launcher.
 */
export function checkStagingAccess(destDir: string, dataRoot: string): void {
    let fd: number | null = null;
    try {
        fd = openBootstrapDirectory(destDir, "preview", dataRoot);
        if (fd !== null) accessSync(descriptorPath(fd), WRITE_AND_SEARCH);
    } catch (error) {
        if (error instanceof BootstrapError) throw error;
        const fault = { directory: destDir, fault: faultOf(error) };
        throw invalid("staging destination is not writable", fault);
    } finally {
        if (fd !== null) closeSync(fd);
    }
}

/** A directory by device and number, one for every path that leads there. */
function directoryId({ dev, ino }: Stats): string {
    return `${dev}:${ino}`;
}

/**
 * The directories whose disk refused the launcher and also its mark. This process runs and stages none there again.
 * Another process does not hear of it, and a file system that gives one number to two directories closes both.
 */
const closedDirectories = new Map<string, StagingFault>();

/** The launchers whose sync still runs, and whether their holder has let go of them meanwhile. */
const syncing = new Map<RetainedBootstrap, boolean>();

/**
 * Has the retained launcher written to the disk, off the calling thread. Where the disk refuses it, the file can hold
 * other bytes than the ones that were hashed, while a read from memory still finds the right ones. So the file itself
 * loses the right to be run: {@link launcherRefusal} tells that to every holder, and the next staging puts a new file
 * in its place. Where no mode can be set either, its directory is closed for this process.
 */
export function syncRetainedBootstrap(retained: RetainedBootstrap): void {
    syncing.set(retained, false);
    fsync(retained.fd, (error) => {
        if (error) refuseLauncher(retained, faultOf(error));
        const isReleased = syncing.get(retained);
        syncing.delete(retained);
        if (isReleased) closeLauncher(retained.fd);
    });
}

/** The number is free also where the close fails, so that is only said. */
function closeLauncher(fd: number): void {
    try {
        closeSync(fd);
    } catch (error) {
        log.warn(
            `[managed-start] the launcher's copy was closed with an error (${faultOf(error)})`,
        );
    }
}

function refuseLauncher(retained: RetainedBootstrap, fault: string): void {
    let rest = "the next start copies it";
    try {
        fchmodSync(retained.fd, 0o400);
    } catch {
        rest =
            "it takes no mode either, so this harness starts no daemon until it is started again, and another harness can still run that copy";
        closedDirectories.set(retained.directory, {
            directory: path.dirname(retained.path),
            fault: `${fault}, so this harness runs no launcher from there until it is started again`,
        });
    }
    log.warn(`[managed-start] the disk refused the launcher's copy (${fault}); ${rest}`);
}

/**
 * Why a retained launcher must not be run any more, asked ahead of each run. The one who learned that the disk refused
 * it can be another holder, in this process or in another one.
 */
export function launcherRefusal(retained: RetainedBootstrap): StagingFault | undefined {
    const closed = closedDirectories.get(retained.directory);
    if (closed !== undefined) return closed;
    let fault = "the disk refused the launcher's copy";
    try {
        if ((fstatSync(retained.fd).mode & 0o100) !== 0) return undefined;
    } catch (error) {
        fault = faultOf(error);
        log.warn(
            `[managed-start] the launcher's copy cannot be looked at (${fault}); the next start opens it anew`,
        );
    }
    return { directory: path.dirname(retained.path), fault };
}

/** Closes the descriptor, behind a sync that still runs: until then its number must not become another file's. */
export function releaseRetainedBootstrap(retained: RetainedBootstrap): void {
    if (syncing.has(retained)) syncing.set(retained, true);
    else closeLauncher(retained.fd);
}

/**
 * Stage a package launcher into an owner-only digest-addressed bootstrap:
 * one O_NOFOLLOW source descriptor supplies both the hash and the copied
 * bytes (a hardlinked package-cache source is acceptable as bytes only),
 * output goes through an exclusive owner-only temp that takes the launcher's
 * name as a whole file ({@link publishStaged}). The file under that name, this
 * copy or a neighbour's, is completely revalidated before its retained
 * descriptor is returned. No fsync here: this runs on the harness's own
 * thread, and {@link syncRetainedBootstrap} has the file synced behind it. The name
 * is not synced at all: every process hashes the launcher before it first runs it,
 * so a copy that a power cut tore or lost is staged again. Each destination
 * operation is relative to the open owner-only directory, including cleanup.
 * Single-link temps left by stagers whose process is gone are reclaimed, then
 * capacity is preflighted with the checked reserve before the temp is created;
 * post-preflight failures remove only the owned temp.
 */
export function stageBootstrap(options: {
    sourcePath: string;
    destDir: string;
    dataRoot?: string;
    expectedSha256: string;
    availableBytesOverride?: bigint;
}): RetainedBootstrap {
    const { sourcePath, destDir, dataRoot, expectedSha256 } = options;
    if (!SHA256_HEX.test(expectedSha256)) throw invalid("expected digest is noncanonical");
    // Resolve uid and process identity before filesystem effects so unavailable identity fails without creating destination or temp.
    const uid = currentUid();
    const ownStart = processStartTicks(process.pid);
    if (ownStart === null) {
        throw new BootstrapError("unsupported_platform", "cannot determine process start time");
    }
    let sourceFd: number;
    try {
        sourceFd = openSync(
            sourcePath,
            fsConstants.O_RDONLY | fsConstants.O_NOFOLLOW | fsConstants.O_NONBLOCK,
        );
    } catch (error) {
        // Only true absence is "missing". A source that is present but cannot be
        // opened safely — a symlink rejected by O_NOFOLLOW (ELOOP), an
        // unreadable mode, an unsearchable parent — is an installed payload that
        // cannot be trusted, which the contract calls `native_payload_invalid`
        // with `reinstall_eidnara`. Reporting `install_native_payload`
        // instead tells the operator to install what is already installed, and
        // also lowers the reason's precedence.
        // ENOTDIR denotes a non-directory path component, not an absent launcher.
        const code = (error as NodeJS.ErrnoException).code;
        if (code === "ENOENT") {
            throw new BootstrapError("native_payload_missing", "launcher source is absent");
        }
        throw invalid("launcher source is not openable");
    }
    let tempPath: string | null = null;
    let destFd: number | null = null;
    let at = destDir;
    try {
        const before = reading(() => fstatSync(sourceFd));
        if (!before.isFile()) throw invalid("launcher source is not a regular file");
        assertLauncherSize(before.size, "launcher source");
        destFd = openBootstrapDirectory(destDir, "stage", dataRoot);
        if (destFd === null) throw invalid("staging destination disappeared");
        const destination = descriptorPath(destFd);
        const destBefore = fstatSync(destFd);
        // Reclaim before preflight so the freed bytes count toward capacity.
        reclaimStaleStagingTemps(destination, uid);
        const capacity = checkCapacity(
            BigInt(before.size),
            options.availableBytesOverride ?? availableBytesFor(destination),
        );
        if (!capacity.ok) throw new BootstrapError(capacity.reason, capacity.detail);
        const tmp = path.join(
            destination,
            `${STAGING_TEMP_PREFIX}${process.pid}-${ownStart}-${Math.floor(Math.random() * 1e9)}`,
        );
        const outFd = openSync(
            tmp,
            fsConstants.O_WRONLY |
                fsConstants.O_CREAT |
                fsConstants.O_EXCL |
                fsConstants.O_NOFOLLOW,
            0o700,
        );
        tempPath = tmp;
        const hash = createHash("sha256");
        try {
            copyExactBytes(sourceFd, outFd, before.size, hash);
            const digest = hash.digest("hex");
            if (digest !== expectedSha256) throw invalid("launcher source digest mismatch");
            const after = reading(() => fstatSync(sourceFd));
            if (
                after.ino !== before.ino ||
                after.dev !== before.dev ||
                after.size !== before.size ||
                after.mtimeMs !== before.mtimeMs
            ) {
                throw invalid("launcher source mutated during staging");
            }
            fchmodSync(outFd, 0o500);
        } finally {
            closeSync(outFd);
        }
        // Something else at the launcher's name keeps it out as well, and `namei` of that name shows the directory too.
        at = path.join(destDir, expectedSha256);
        publishStaged(destFd, tmp, expectedSha256, uid);
        at = destDir;
        try {
            unlinkSync(tmp);
        } catch (error) {
            // A rename took the name along, or a stager in another process namespace took this one for dead and
            // reclaimed the copy.
            if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
        }
        tempPath = null;
        // Do not report success if the name no longer refers to the directory that was written.
        const named = openBootstrapDirectory(destDir, "verify", dataRoot);
        if (named === null) throw invalid("staging destination disappeared");
        try {
            const destAfter = fstatSync(named);
            if (destAfter.dev !== destBefore.dev || destAfter.ino !== destBefore.ino) {
                throw invalid("staging destination identity drifted during staging");
            }
        } finally {
            closeSync(named);
        }
        const finalPath = path.join(destDir, expectedSha256);
        for (let attempt = 1; ; attempt++) {
            try {
                return revalidateBootstrapFile(destFd, finalPath, expectedSha256, uid);
            } catch (error) {
                if (
                    !(error instanceof BootstrapError) ||
                    error.reason !== "native_payload_invalid" ||
                    attempt === BOOTSTRAP_REVALIDATION_ATTEMPTS
                ) {
                    throw error;
                }
            }
        }
    } catch (error) {
        // This module's contract is that every failure is one closed lifecycle
        // reason, but the syscalls above can still fail in ways no explicit
        // check anticipates: statfs/chmod/rename can fail for reasons of their own. Left raw,
        // those escape as a bare `Error` with no `reason` and every caller
        // branching on the closed union mishandles them. Storage exhaustion
        // keeps its own reason; anything else is an untrusted payload.
        if (error instanceof BootstrapError) throw error;
        const code = (error as { code?: string } | null)?.code;
        if (code === "ENOSPC" || code === "EDQUOT") {
            throw new BootstrapError("insufficient_storage", `staging failed: ${code}`);
        }
        // `reading` has the errors of the source, so what is left is the destination's or the process's.
        const placed = code !== undefined && !PROCESS_LIMITS.has(code);
        throw invalid(
            `staging failed: ${code ?? "unknown filesystem error"}`,
            placed ? { directory: at, fault: faultOf(error) } : undefined,
        );
    } finally {
        // A close error escaping here would replace a successful return with a
        // raw error and skip the remaining cleanup.
        try {
            closeSync(sourceFd);
        } catch {
            // best-effort
        }
        if (tempPath !== null) {
            try {
                unlinkSync(tempPath);
            } catch {
                // Best-effort cleanup through the still-open destination.
            }
        }
        if (destFd !== null) {
            try {
                closeSync(destFd);
            } catch {
                // best-effort
            }
        }
    }
}
