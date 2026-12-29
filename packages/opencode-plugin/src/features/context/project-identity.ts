/**
 * Strategy:
 * `resolveProjectIdentity()` uses the root commit hash for Git repositories with commits; repositories that retain the same root commit share it.
 * `resolveProjectIdentity()` uses a directory hash for empty Git repositories.
 * `resolveProjectIdentity()` uses a directory hash for non-Git directories.
 *
 * The root commit hash is independent of remotes and URLs; repositories that retain the same root commit share it.
 */

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { accessSync, existsSync, constants as fsConstants, realpathSync, statSync } from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { log } from "../../shared/logger";
import { shellQuote } from "../../shared/shell-quote";

// The resolver caches successful Git identities to avoid repeated synchronous probes.
// The cooldown prevents repeated failed Git probes.
const GIT_TIMEOUT_MS = 5_000;
const TRANSIENT_FAILURE_COOLDOWN_MS = 5 * 60 * 1000;
const GIT_IDENTITY_REVALIDATION_MS = 5 * 60 * 1000;
/** A cached `git:` identity is valid until revalidation while the directory resolves to its recorded Git root. */
const identityCache = new Map<
    string,
    { identity: string; gitRoot: string; revalidateAfterMs: number }
>();
const lastKnownGitIdentityCache = new Map<string, { identity: string; gitRoot: string }>();
// `directoryFallbackCache` stores `dir:` fallbacks by physical path only when no ancestor has a `.git` entry.
// Resolution bypasses `directoryFallbackCache` when an ancestor has a `.git` entry.
// A `.git` entry bypasses cached directory identities so Git resolution can replace them.
// Re-resolving prevents project state from splitting when the first commit is created.
// Git repositories use `identityCache` or the transient-failure cooldown instead of `directoryFallbackCache`.
const directoryFallbackCache = new Map<string, string>();
// The cooldown suppresses repeated Git probes after transient failures.
// During `transientFailureCooldown`, resolution reuses a process-local successful `git:` identity when available.
// Cold-start `git_missing`, `git_timeout`, `dubious_ownership`, and `unknown` failures use the deterministic `dir:` fallback.
// After cooldown expiry, the next call re-probes Git.
// Cooldown expiry allows recovery after Git or disk failures.
const transientFailureCooldown = new Map<string, number>();
const dubiousOwnershipFallbackDirectories = new Set<string>();
const dubiousOwnershipLoggedDirectories = new Set<string>();
const dubiousOwnershipWarnedDirectories = new Set<string>();
const transientGitIdentityReuseLoggedDirectories = new Set<string>();
let execFileSyncForIdentity: typeof execFileSync = execFileSync;
let userHomeDirectoryForIdentity = (): string => homedir();
let nowMs = (): number => Date.now();

/**
 * Project identity failures use stable machine-readable classifications.
 *
 * Caller policy:
 * `not_git_repo` permits a `dir:<md5-12>` fallback for an accessible directory without a Git root commit.
 * `git_missing`, `git_timeout`, `dubious_ownership`, and `unknown` failures use a directory fallback with a five-minute retry cooldown.
 * Git recovery replaces the temporary directory identity.
 * `permission_denied` does not fall back during normal resolution because an unreadable directory may not be the intended path.
 */
export type ProjectIdentityErrorClass =
    | "not_git_repo"
    | "git_missing"
    | "git_timeout"
    | "dubious_ownership"
    | "permission_denied"
    | "unknown";

/**
 * ProjectIdentityError exposes a stable, machine-readable errorClass.
 */
export class ProjectIdentityError extends Error {
    readonly errorClass: ProjectIdentityErrorClass;
    readonly rawDirectory: string;

    constructor(
        errorClass: ProjectIdentityErrorClass,
        rawDirectory: string,
        message: string,
        cause?: Error,
    ) {
        super(message);
        this.name = "ProjectIdentityError";
        this.errorClass = errorClass;
        this.rawDirectory = rawDirectory;
        if (cause) {
            this.cause = cause;
        }
    }
}

function asError(error: unknown): Error | undefined {
    return error instanceof Error ? error : undefined;
}

function getErrorCode(error: unknown): string | undefined {
    if (error === null || typeof error !== "object" || !("code" in error)) {
        return undefined;
    }
    const code = (error as { code?: unknown }).code;
    return typeof code === "string" ? code : undefined;
}

function getErrorSignal(error: unknown): string | undefined {
    if (error === null || typeof error !== "object" || !("signal" in error)) {
        return undefined;
    }
    const signal = (error as { signal?: unknown }).signal;
    return typeof signal === "string" ? signal : undefined;
}

function getErrorKilled(error: unknown): boolean {
    if (error === null || typeof error !== "object" || !("killed" in error)) {
        return false;
    }
    return (error as { killed?: unknown }).killed === true;
}

function getErrorStderr(error: unknown): string {
    if (error === null || typeof error !== "object" || !("stderr" in error)) {
        return "";
    }
    const stderr = (error as { stderr?: unknown }).stderr;
    if (typeof stderr === "string") {
        return stderr;
    }
    if (Buffer.isBuffer(stderr)) {
        return stderr.toString("utf8");
    }
    return "";
}

export function physicalIdentityPath(directory: string): string | undefined {
    const resolved = path.resolve(directory);
    try {
        return realpathSync.native(resolved);
    } catch {
        return undefined;
    }
}

function directoryFallback(identityPath: string): string {
    const hash = createHash("md5").update(identityPath, "utf8").digest("hex").slice(0, 12);
    return `dir:${hash}`;
}

function assertDirectoryUsable(canonicalDirectory: string, rawDirectory: string): void {
    try {
        const stat = statSync(canonicalDirectory);
        if (!stat.isDirectory()) {
            throw new ProjectIdentityError(
                "unknown",
                rawDirectory,
                `Project path is not a directory: ${canonicalDirectory}`,
            );
        }
        accessSync(canonicalDirectory, fsConstants.R_OK | fsConstants.X_OK);
    } catch (error) {
        if (error instanceof ProjectIdentityError) {
            throw error;
        }

        const code = getErrorCode(error);
        if (code === "EACCES" || code === "EPERM") {
            throw new ProjectIdentityError(
                "permission_denied",
                rawDirectory,
                `Permission denied while accessing project directory: ${canonicalDirectory}`,
                asError(error),
            );
        }

        throw new ProjectIdentityError(
            "unknown",
            rawDirectory,
            `Unable to access project directory: ${canonicalDirectory}`,
            asError(error),
        );
    }
}

function isGitTimeoutError(error: unknown): boolean {
    const code = getErrorCode(error);
    const signal = getErrorSignal(error);
    return (
        code === "ETIMEDOUT" ||
        signal === "SIGTERM" ||
        signal === "SIGKILL" ||
        getErrorKilled(error)
    );
}

function classifyGitError(error: unknown, rawDirectory: string): ProjectIdentityError {
    if (isGitTimeoutError(error)) {
        return new ProjectIdentityError(
            "git_timeout",
            rawDirectory,
            `git rev-list timed out after ${GIT_TIMEOUT_MS}ms`,
            asError(error),
        );
    }

    const code = getErrorCode(error);
    if (code === "ENOENT") {
        return new ProjectIdentityError(
            "git_missing",
            rawDirectory,
            "git binary is not available in PATH",
            asError(error),
        );
    }
    if (code === "EACCES" || code === "EPERM") {
        return new ProjectIdentityError(
            "permission_denied",
            rawDirectory,
            "Permission denied while spawning git",
            asError(error),
        );
    }

    const stderr = getErrorStderr(error).toLowerCase();
    if (stderr.includes("detected dubious ownership")) {
        return new ProjectIdentityError(
            "dubious_ownership",
            rawDirectory,
            "git refused to read the repository because it detected dubious ownership",
            asError(error),
        );
    }
    if (
        stderr.includes("not a git repository") ||
        stderr.includes("does not have any commits yet") ||
        stderr.includes("ambiguous argument 'head'") ||
        stderr.includes("unknown revision or path")
    ) {
        return new ProjectIdentityError(
            "not_git_repo",
            rawDirectory,
            "Directory has no git root commit; caller may use directory fallback",
            asError(error),
        );
    }

    return new ProjectIdentityError(
        "unknown",
        rawDirectory,
        "git rev-list failed while resolving project identity",
        asError(error),
    );
}

/**
 * `resolveProjectIdentityStrict()` returns `git:<root-commit-sha>` or throws `ProjectIdentityError`; it never falls back to a directory hash.
 * ProjectIdentityError exposes errorClass so callers can distinguish non-git directories from transient git or runtime failures.
 *
 * `identityCache` never stores transient failures.
 */
export function resolveProjectIdentityStrict(directory: string): string {
    const canonical = path.resolve(directory);
    const gitRoot = gitRootDirectory(canonical);
    const cached = identityCache.get(canonical);
    if (cached !== undefined) {
        if (cached.gitRoot === gitRoot) {
            if (nowMs() < cached.revalidateAfterMs) return cached.identity;
            try {
                assertDirectoryUsable(canonical, directory);
            } catch {
                identityCache.set(canonical, {
                    ...cached,
                    revalidateAfterMs: nowMs() + TRANSIENT_FAILURE_COOLDOWN_MS,
                });
                return cached.identity;
            }
        }
        if (gitRoot === null) {
            try {
                assertDirectoryUsable(canonical, directory);
            } catch {
                // A path that cannot be inspected cannot prove that Git metadata disappeared.
                return cached.identity;
            }
        }
        if (cached.gitRoot !== gitRoot) {
            // A changed Git root invalidates cached Git identities.
            identityCache.delete(canonical);
            lastKnownGitIdentityCache.delete(canonical);
            if (gitRoot === null) lastKnownGitIdentityCache.delete(cached.gitRoot);
        }
    }

    assertDirectoryUsable(canonical, directory);

    if (gitRoot === null) {
        throw new ProjectIdentityError(
            "not_git_repo",
            directory,
            "Directory has no git metadata; caller may use directory fallback",
        );
    }

    let output: string;
    try {
        output = execFileSyncForIdentity("git", ["rev-list", "--max-parents=0", "HEAD"], {
            cwd: canonical,
            encoding: "utf8",
            env: { ...process.env, LC_ALL: "C", LANG: "C" },
            stdio: ["ignore", "pipe", "pipe"],
            timeout: GIT_TIMEOUT_MS,
        }) as string;
    } catch (error) {
        const classified = classifyGitError(error, directory);
        if (cached !== undefined && cached.gitRoot === gitRoot) {
            if (classified.errorClass === "not_git_repo") {
                identityCache.delete(canonical);
                lastKnownGitIdentityCache.delete(canonical);
                lastKnownGitIdentityCache.delete(gitRoot);
            } else {
                identityCache.set(canonical, {
                    ...cached,
                    revalidateAfterMs: nowMs() + TRANSIENT_FAILURE_COOLDOWN_MS,
                });
                return cached.identity;
            }
        }
        throw classified;
    }

    // Repositories with multiple root commits require deterministic root selection.
    const rootCommit = output
        .split("\n")
        .map((line) => line.trim().slice(0, 64))
        .filter((line) => /^[0-9a-f]{7,64}$/.test(line))
        .sort()[0];
    if (!rootCommit) {
        throw new ProjectIdentityError(
            "unknown",
            directory,
            "git rev-list returned no valid root commit hash",
        );
    }

    const identity = `git:${rootCommit}`;
    identityCache.set(canonical, {
        identity,
        gitRoot,
        revalidateAfterMs: nowMs() + GIT_IDENTITY_REVALIDATION_MS,
    });
    lastKnownGitIdentityCache.set(canonical, { identity, gitRoot });
    lastKnownGitIdentityCache.set(gitRoot, { identity, gitRoot });
    transientFailureCooldown.delete(canonical);
    dubiousOwnershipFallbackDirectories.delete(canonical);
    transientGitIdentityReuseLoggedDirectories.delete(canonical);
    return identity;
}

function shouldUseDirectoryFallback(error: ProjectIdentityError): boolean {
    return error.errorClass !== "permission_denied";
}

function getActiveCooldown(canonical: string): number | undefined {
    const until = transientFailureCooldown.get(canonical);
    if (until === undefined) return undefined;
    if (nowMs() < until) return until;
    transientFailureCooldown.delete(canonical);
    return undefined;
}

function lastKnownGitIdentity(canonical: string, gitRoot: string): string | undefined {
    const cached = lastKnownGitIdentityCache.get(canonical) ?? identityCache.get(canonical);
    return cached?.gitRoot === gitRoot ? cached.identity : undefined;
}

function nearestLastKnownGitIdentity(
    canonical: string,
    gitRoot: string,
): { identity: string; source: string } | undefined {
    const visited = new Set<string>();
    // The walk stops at the directory's own Git root: an ancestor above it belongs to an enclosing repository whose identity is not this one's.
    const walk = (start: string): { identity: string; source: string } | undefined => {
        let current = start;
        while (!visited.has(current)) {
            visited.add(current);
            const cached = lastKnownGitIdentity(current, gitRoot);
            if (cached !== undefined) return { identity: cached, source: current };
            if (existsSync(path.join(current, ".git"))) break;
            const parent = path.dirname(current);
            if (parent === current) break;
            current = parent;
        }
        return undefined;
    };

    const exact = lastKnownGitIdentity(canonical, gitRoot);
    if (exact !== undefined) return { identity: exact, source: canonical };

    try {
        const realCanonical = realpathSync.native(canonical);
        // A symlinked directory belongs to its physical ancestor chain; lexical ancestors may be an unrelated enclosing repository.
        if (realCanonical !== canonical) {
            const physical = walk(realCanonical);
            if (physical) return physical;
        }
    } catch {}
    return walk(canonical);
}

function reuseLastKnownGitIdentity(canonical: string, gitRoot: string): string | undefined {
    const cached = nearestLastKnownGitIdentity(canonical, gitRoot);
    if (cached === undefined) return undefined;
    if (!transientGitIdentityReuseLoggedDirectories.has(canonical)) {
        transientGitIdentityReuseLoggedDirectories.add(canonical);
        const sourceNote = cached.source === canonical ? "" : ` from ancestor ${cached.source}`;
        log(
            `[eidnara] git identity resolution is temporarily unavailable for ${canonical}; reusing the last successful project identity${sourceNote} to avoid splitting project-scoped memory`,
        );
    }
    return cached.identity;
}

function formatDubiousOwnershipWarning(canonical: string): string {
    return `Eidnara: git refused to read ${canonical} (dubious ownership — the repo is owned by a different user). Using a directory-based project identity for now, which keeps memory separate from this repo's normal identity. Fix: git config --global --add safe.directory ${shellQuote(canonical)}`;
}

function recordDubiousOwnershipFallback(canonical: string): void {
    dubiousOwnershipFallbackDirectories.add(canonical);
    if (dubiousOwnershipLoggedDirectories.has(canonical)) return;
    dubiousOwnershipLoggedDirectories.add(canonical);
    log(`[eidnara] ${formatDubiousOwnershipWarning(canonical)}`);
}

export function takeDubiousOwnershipProjectIdentityWarning(directory: string): string | null {
    const canonical = path.resolve(directory);
    if (!dubiousOwnershipFallbackDirectories.has(canonical)) return null;
    if (dubiousOwnershipWarnedDirectories.has(canonical)) return null;
    dubiousOwnershipWarnedDirectories.add(canonical);
    return formatDubiousOwnershipWarning(canonical);
}

/**
 * Filesystem-canonical paths prevent symlink aliases from creating separate directory identities.
 */
function canonicalUserHomeDirectory(): string {
    const homeDirectory = userHomeDirectoryForIdentity();
    try {
        return realpathSync.native(homeDirectory);
    } catch {
        // The fallback returns the original path so later checks can recognize projects under `$HOME`.
        return homeDirectory;
    }
}

/**
 * `resolveProjectIdentity()` returns `git:<sha>` for Git repositories with at least one commit.
 * `resolveProjectIdentity()` returns `dir:<md5-12>` for accessible non-Git directories, empty repositories, and cold-start `git_missing`, `git_timeout`, `dubious_ownership`, or `unknown` failures.
 *
 * A cold-start `dir:` fallback can split project-scoped rows until Git recovers.
 * During transient failures, resolution reuses the last known `git:` identity so mid-session rows stay under one key.
 */
export function resolveProjectIdentity(directory: string): string {
    const canonical = path.resolve(directory);
    const physicalPath = physicalIdentityPath(canonical);
    const fallbackIdentityPath = physicalPath ?? canonical;
    // Missing paths have no stable physical cache key and must be resolved again after creation.
    const cachedFallback =
        physicalPath === undefined ? undefined : directoryFallbackCache.get(fallbackIdentityPath);
    if (cachedFallback !== undefined) {
        // Fallback deletion forces re-resolution so the identity can become `git:<root>`.
        if (!hasGitDir(canonical)) {
            return cachedFallback;
        }
        directoryFallbackCache.delete(fallbackIdentityPath);
    }

    if (getActiveCooldown(canonical) !== undefined) {
        const gitRoot = gitRootDirectory(canonical);
        if (gitRoot !== null) {
            const cachedGitIdentity = reuseLastKnownGitIdentity(canonical, gitRoot);
            if (cachedGitIdentity !== undefined) {
                return cachedGitIdentity;
            }
        }
        return directoryFallback(fallbackIdentityPath);
    }

    try {
        return resolveProjectIdentityStrict(directory);
    } catch (error) {
        if (error instanceof ProjectIdentityError && shouldUseDirectoryFallback(error)) {
            const fallback = directoryFallback(fallbackIdentityPath);
            const gitRoot = gitRootDirectory(canonical);
            const hasGitMetadata = gitRoot !== null;
            if (!hasGitMetadata) {
                if (physicalPath !== undefined) {
                    directoryFallbackCache.set(fallbackIdentityPath, fallback);
                }
                transientFailureCooldown.delete(canonical);
            } else {
                transientFailureCooldown.set(canonical, nowMs() + TRANSIENT_FAILURE_COOLDOWN_MS);
                const cachedGitIdentity = reuseLastKnownGitIdentity(canonical, gitRoot);
                if (cachedGitIdentity !== undefined) {
                    return cachedGitIdentity;
                }
            }
            if (error.errorClass === "dubious_ownership") {
                recordDubiousOwnershipFallback(canonical);
            }
            return fallback;
        }
        throw error;
    }
}

export function resolveProjectIdentityOrFallback(directory: string): string {
    try {
        return resolveProjectIdentity(directory);
    } catch (error) {
        const canonical = path.resolve(directory);
        const fallback = directoryFallback(physicalIdentityPath(canonical) ?? canonical);
        const message = error instanceof Error ? error.message : String(error);
        log(
            `[eidnara] project identity resolution failed for ${canonical}; using directory fallback ${fallback}: ${message}`,
        );
        return fallback;
    }
}

/** The probe treats `.git` in `canonical` or any ancestor as Git metadata.
 * The probe treats a `.git` file as Git metadata for worktrees and submodules.
 * Filesystem misses do not prove that no ancestor contains `.git`. */
function hasGitDir(canonical: string): boolean {
    return gitRootDirectory(canonical) !== null;
}

/** Lexical ancestors of a physical `startDirectory` retain physical spelling, so a root found from a physical start is already physical. */
function nearestGitAncestor(startDirectory: string): string | null {
    let current = startDirectory;
    while (true) {
        if (existsSync(path.join(current, ".git"))) return current;
        const parent = path.dirname(current);
        if (parent === current) {
            return null;
        }
        current = parent;
    }
}

/** Lexical ancestors can traverse symlinks, so the root resolves to its physical spelling when possible and keeps its absolute lexical spelling when resolution throws. */
function gitRootInAncestorChain(startDirectory: string): string | null {
    const root = nearestGitAncestor(startDirectory);
    if (root === null) return null;
    try {
        return realpathSync.native(root);
    } catch {
        return path.resolve(root);
    }
}

function gitRootDirectory(canonical: string): string | null {
    try {
        const realCanonical = realpathSync.native(canonical);
        return nearestGitAncestor(realCanonical);
    } catch {
        return gitRootInAncestorChain(canonical);
    }
}

/**
 * The root of the process's own working directory where the runtime could not decode its name. A name that is no
 * UTF-8 reads with U+FFFD in the place of each invalid byte, so two directories can read alike, and a root taken
 * from that spelling would give both one project. Where `resolved` is the working directory's spelling and the
 * directory's bytes are not the UTF-8 of it, the nearest `.git` is looked for along the bytes, as
 * `nearestGitAncestor` looks along a string. A root whose own bytes are UTF-8 is returned as its text; any other is
 * spelled with U+FFFD and two hexadecimal digits in the place of each invalid byte and of each byte of a U+FFFD
 * that the name holds, so that two such directories have two spellings. `undefined` for every other directory,
 * the bytes of which the runtime does not give.
 */
function undecodableWorkingRoot(resolved: string): string | undefined {
    if (!resolved.includes("\uFFFD")) return undefined;
    let bytes: Buffer;
    try {
        if (resolved !== path.resolve(process.cwd())) return undefined;
        bytes = realpathSync.native(".", { encoding: "buffer" });
    } catch {
        return undefined;
    }
    if (bytes.equals(Buffer.from(resolved))) return undefined;
    let root = bytes;
    for (let end = bytes.length; end > 0; end = bytes.lastIndexOf(0x2f, end - 1)) {
        if (existsSync(Buffer.concat([bytes.subarray(0, end), Buffer.from("/.git")]))) {
            root = bytes.subarray(0, end);
            break;
        }
    }
    const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
    let spelled = "";
    let whole = true;
    for (let at = 0; at < root.length; ) {
        // A sequence of UTF-8 is one to four bytes, and the shortest that decodes at `at` is the character there.
        let character: string | undefined;
        let length = 0;
        while (character === undefined && length < 4) {
            length += 1;
            try {
                character = decoder.decode(root.subarray(at, at + length));
            } catch {
                // No character in these bytes: a longer sequence is tried, and at four the byte is no UTF-8.
            }
        }
        if (character === undefined) {
            whole = false;
            length = 1;
        }
        if (character === undefined || character === "\uFFFD") {
            character = "";
            for (const byte of root.subarray(at, at + length)) {
                character += `\uFFFD${byte.toString(16).padStart(2, "0")}`;
            }
        }
        spelled += character;
        at += length;
    }
    return whole ? root.toString("utf8") : spelled;
}

/** Answers the git worktree root containing `directory`, or the directory's canonical path when no `.git` is found, matching the daemon's canonical project root. */
export function resolveProjectRootDirectory(directory: string): string {
    const resolved = path.resolve(directory);
    const undecodable = undecodableWorkingRoot(resolved);
    if (undecodable !== undefined) return undecodable;
    // Git discovers the repository from the physical path, so a symlinked subtree beneath another checkout belongs to the link target's repository, not the outer one; walking the raw spelling first would find the outer `.git`. The daemon's `ProjectBinding` hashes the root a route opens with after the same `canonical_root` symlink resolution, so a raw spelling would also derive a distinct import identity inside one daemon scope.
    let canonical: string;
    try {
        canonical = realpathSync.native(resolved);
    } catch {
        // A path with a missing component has no physical spelling; the raw ancestor chain still finds an existing `.git`.
        return gitRootInAncestorChain(resolved) ?? resolved;
    }
    return nearestGitAncestor(canonical) ?? canonical;
}

/** What `root` holds as `.git`. A linked worktree has a file, and so has a submodule that git cloned into its place. A first checkout and a clone have a directory, unless git was told to keep it elsewhere. `git worktree add` and `git clone` write the entry anew, so `createdAtMs`, its creation time in whole epoch milliseconds as `Date.now()` counts them, is normally that of the checkout. It is the target's where `.git` is a symbolic link, and a change time where the file system or the runtime gives that in its place. It is absent where the time given is not above zero. `undefined` where there is no entry, or none that can be read. */
export function readGitEntry(root: string): { isFile: boolean; createdAtMs?: number } | undefined {
    try {
        const entry = statSync(path.join(root, ".git"));
        const createdAtMs = Math.floor(entry.birthtimeMs);
        return { isFile: entry.isFile(), ...(createdAtMs > 0 && { createdAtMs }) };
    } catch {
        return undefined;
    }
}

export function resolveProjectIdentityForSession(
    directory: string,
    allowHomeProject = false,
): string | undefined {
    if (!goesByHome(directory)) return resolveProjectIdentityOrFallback(directory);
    // Sessions whose effective Git root is `$HOME` use the home identity.
    // Treating a session whose effective Git root is `$HOME` as the home identity prevents child directories from bypassing the home opt-in through `$HOME/.git`.
    return allowHomeProject ? directoryFallback(canonicalUserHomeDirectory()) : undefined;
}

export function goesByHome(directory: string): boolean {
    const canonicalHome = canonicalUserHomeDirectory();
    const physicalDirectory = physicalIdentityPath(directory);
    const canonicalDirectory = physicalDirectory ?? path.resolve(directory);
    const gitRoot =
        physicalDirectory === undefined
            ? gitRootDirectory(canonicalDirectory)
            : nearestGitAncestor(physicalDirectory);
    const inheritsHomeRepository = gitRoot === canonicalHome;
    return canonicalDirectory === canonicalHome || inheritsHomeRepository;
}

export function __setProjectIdentityTestHooks(hooks: {
    execFileSync?: typeof execFileSync;
    homeDirectory?: () => string;
    nowMs?: () => number;
}): void {
    execFileSyncForIdentity = hooks.execFileSync ?? execFileSync;
    userHomeDirectoryForIdentity = hooks.homeDirectory ?? (() => homedir());
    nowMs = hooks.nowMs ?? (() => Date.now());
}

export function __clearProjectIdentityTransientCooldownForTests(directory?: string): void {
    if (directory === undefined) {
        transientFailureCooldown.clear();
        return;
    }
    transientFailureCooldown.delete(path.resolve(directory));
}

export function __resetProjectIdentityForTests(): void {
    identityCache.clear();
    lastKnownGitIdentityCache.clear();
    directoryFallbackCache.clear();
    transientFailureCooldown.clear();
    dubiousOwnershipFallbackDirectories.clear();
    dubiousOwnershipLoggedDirectories.clear();
    dubiousOwnershipWarnedDirectories.clear();
    transientGitIdentityReuseLoggedDirectories.clear();
    execFileSyncForIdentity = execFileSync;
    userHomeDirectoryForIdentity = (): string => homedir();
    nowMs = (): number => Date.now();
}
