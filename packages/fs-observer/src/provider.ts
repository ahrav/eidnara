import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { access, type FileHandle, open, opendir, readlink, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { promisify } from "node:util";
import { fsError, hasErrnoCode, isMissingError, ProviderError } from "./errors";
import {
    MAX_SYMLINK_HOPS,
    refuseProcPath,
    resolveAndFenceBytes,
    resolveAndFenceProviderPath,
    revalidateProviderPath,
} from "./path-fence";

export { ProviderError } from "./errors";

const execFileAsync = promisify(execFile);
const SCALAR_VERSION = 1;
const FILE_CONTAINS_CHUNK_BYTES = 64 * 1024;
const FILE_CONTAINS_MAX_NEEDLE_BYTES = FILE_CONTAINS_CHUNK_BYTES;
// Node's execFile default is 1 MiB, which a broad tag pattern in a large
// repository exceeds. 16 MiB holds roughly half a million 32-byte tag names.
const GIT_OUTPUT_MAX_BYTES = 16 * 1024 * 1024;
// A listing of that size names at most this many tags, each in two bytes.
const LOOSE_TAG_ENTRIES_MAX = GIT_OUTPUT_MAX_BYTES / 2;
// Replaces the inherited environment so git reads only the repository's own config.
const GIT_ENV = {
    PATH: process.env.PATH,
    GIT_CONFIG_GLOBAL: "/dev/null",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_SYSTEM: "/dev/null",
    GIT_TERMINAL_PROMPT: "0",
} as const;

interface PredicateAudit {
    /** resolved_path_exists is false when the source was relative or absent at write time. */
    resolved_path_exists?: boolean;
}

export type AtomicPredicate =
    | (PredicateAudit & { kind: "file_contains"; path: string; needle: string; absent?: boolean })
    | (PredicateAudit & { kind: "path_exists"; path: string; gone?: boolean })
    | (PredicateAudit & { kind: "mtime_after"; path: string; since_ms: number })
    | (PredicateAudit & {
          kind: "git_commit_after";
          repo_path: string;
          ref?: string;
          sha: string;
      })
    | (PredicateAudit & {
          kind: "git_tag_matching";
          repo_path: string;
          pattern: string;
          above?: string;
      });

export type ProviderConfig = AtomicPredicate | { any: readonly AtomicPredicate[] };

interface PredicateScalar {
    state: unknown;
    occurrence: number;
}

export interface ProviderScalar {
    version: 1;
    predicates: Record<string, PredicateScalar>;
}

export interface ProviderEvent {
    id: string;
    kind: AtomicPredicate["kind"];
    path: string;
    predicate: AtomicPredicate;
    observed: Record<string, unknown>;
    fired_at_ms: number;
}

export interface ProviderOutput {
    events: ProviderEvent[];
    scalar: ProviderScalar;
}

interface EvaluationOptions {
    homeDirectory?: string;
    dataDirectory?: string;
    now?: () => number;
    beforePathUseForTests?: (canonicalPath: string) => void | Promise<void>;
}

interface EvaluatedPredicate {
    state: unknown;
    occurrence: number;
    events: Array<{ marker: string; observed: Record<string, unknown> }>;
}

export async function runProvider(
    input: unknown,
    options: EvaluationOptions = {},
): Promise<ProviderOutput> {
    const { config, scalar } = parseInput(input);
    const predicates = "any" in config ? config.any : [config];
    const previous = scalar?.predicates ?? {};
    const next: ProviderScalar = { version: SCALAR_VERSION, predicates: {} };
    const events: ProviderEvent[] = [];
    const firedAt = (options.now ?? Date.now)();

    for (const [index, predicate] of predicates.entries()) {
        const predicateHash = sha256(canonicalJson(predicateIdentity(predicate)));
        const scalarKey = `${index}:${predicateHash}`;
        const pathOptions = {
            allowMissing: predicate.kind === "path_exists",
            homeDirectory: options.homeDirectory,
            dataDirectory: options.dataDirectory,
        };
        const canonicalPath = await resolveAndFenceProviderPath(
            "repo_path" in predicate ? predicate.repo_path : predicate.path,
            pathOptions,
        );
        let beforePathUseForTests = options.beforePathUseForTests;
        const pathAtUse = async (below?: string) => {
            // A path that a predicate reads below its own, as a directory of a repository's tags, meets the same fence.
            if (below) return resolveAndFenceBytes(below, pathOptions);
            const revalidated = await revalidateProviderPath(canonicalPath, pathOptions);
            // Tests can mutate the path after revalidation and before the filesystem operation.
            const beforeUse = beforePathUseForTests;
            beforePathUseForTests = undefined;
            await beforeUse?.(revalidated);
            return revalidated;
        };
        const evaluated = await evaluatePredicate(predicate, previous[scalarKey], pathAtUse);
        next.predicates[scalarKey] = {
            state: evaluated.state,
            occurrence: evaluated.occurrence,
        };

        for (const occurrence of evaluated.events) {
            events.push({
                id: sha256(`local-fs:${canonicalPath}:${predicateHash}:${occurrence.marker}`),
                kind: predicate.kind,
                path: canonicalPath,
                predicate,
                observed: occurrence.observed,
                fired_at_ms: firedAt,
            });
        }
    }

    return { events, scalar: next };
}

async function evaluatePredicate(
    predicate: AtomicPredicate,
    previous: PredicateScalar | undefined,
    pathAtUse: (below?: string) => Promise<string>,
): Promise<EvaluatedPredicate> {
    switch (predicate.kind) {
        case "file_contains": {
            const contains = await fileContains(await pathAtUse(), predicate.needle);
            return evaluateBooleanState(
                contains,
                predicate.absent ? !contains : contains,
                previous,
                { contains },
            );
        }
        case "path_exists": {
            const exists = await pathExists(await pathAtUse());
            return evaluateBooleanState(exists, predicate.gone ? !exists : exists, previous, {
                exists,
            });
        }
        case "mtime_after": {
            const metadata = await readableStat(await pathAtUse());
            const mtimeMs = metadata.mtimeMs;
            const fires = mtimeMs > predicate.since_ms && previous?.state !== mtimeMs;
            const occurrence = fires ? nextOccurrence(previous) : (previous?.occurrence ?? 0);
            return {
                state: mtimeMs,
                occurrence,
                events: fires
                    ? [{ marker: `${mtimeMs}:${occurrence}`, observed: { mtime_ms: mtimeMs } }]
                    : [],
            };
        }
        case "git_commit_after": {
            const currentSha = await git(pathAtUse, [
                "rev-parse",
                "--verify",
                `${predicate.ref ?? "HEAD"}^{commit}`,
            ]);
            const baseSha = await git(pathAtUse, [
                "rev-parse",
                "--verify",
                `${predicate.sha}^{commit}`,
            ]);
            const isAfter =
                currentSha !== baseSha && (await gitIsAncestor(pathAtUse, baseSha, currentSha));
            // A count of 0 says that no tip was told yet, so a tip that an earlier build stored holds no event back.
            const fires = isAfter && (previous?.state !== currentSha || previous?.occurrence === 0);
            const occurrence = fires ? nextOccurrence(previous) : (previous?.occurrence ?? 0);
            // A stored tip stays where a cut history may hide its descent, so that it is not told twice. Where Git shows
            // that it is no descendant, the condition has ended, and its next match is an event.
            const hidden =
                !isAfter &&
                currentSha !== baseSha &&
                previous?.state === currentSha &&
                ((await gitMayHideDescent(pathAtUse, baseSha, currentSha)) ||
                    // A fetch can have brought the history behind the first question.
                    (await gitIsAncestor(pathAtUse, baseSha, currentSha)));
            return {
                state: isAfter || hidden ? currentSha : null,
                occurrence,
                events: fires
                    ? [
                          {
                              marker: `${currentSha}:${occurrence}`,
                              observed: {
                                  sha: currentSha,
                                  ref: predicate.ref ?? "HEAD",
                                  after_sha: predicate.sha,
                              },
                          },
                      ]
                    : [],
            };
        }
        case "git_tag_matching": {
            await requireListableTags(pathAtUse);
            // A repository's column.tag setting can print several tags per line.
            const tagsOutput = await git(pathAtUse, [
                "tag",
                "--list",
                "--no-column",
                "--end-of-options",
                predicate.pattern,
            ]);
            const above = predicate.above ? parseSemver(predicate.above) : undefined;
            const tags = tagsOutput
                .split("\n")
                .filter(Boolean)
                .filter((tag) => {
                    if (!above) {
                        return true;
                    }
                    const version = tryParseSemver(tag);
                    return version !== null && compareSemver(version, above) > 0;
                })
                .sort();
            const previousTags = Array.isArray(previous?.state)
                ? previous.state.filter((tag): tag is string => typeof tag === "string")
                : [];
            const prior = new Set(previousTags);
            let occurrence = previous?.occurrence ?? 0;
            const events = tags
                .filter((tag) => !prior.has(tag))
                .map((tag) => {
                    occurrence = nextOccurrence({ occurrence });
                    return { marker: `${tag}:${occurrence}`, observed: { tag } };
                });
            return { state: tags, occurrence, events };
        }
    }
}

// nextOccurrence saturates at Number.MAX_SAFE_INTEGER because parseScalar accepts only safe integers.
function nextOccurrence(previous: Pick<PredicateScalar, "occurrence"> | undefined): number {
    return Math.min(Number.MAX_SAFE_INTEGER, (previous?.occurrence ?? 0) + 1);
}

function evaluateBooleanState(
    state: boolean,
    matches: boolean,
    previous: PredicateScalar | undefined,
    observed: Record<string, unknown>,
): EvaluatedPredicate {
    const transitioned = previous === undefined || previous.state !== state;
    const occurrence =
        matches && transitioned ? nextOccurrence(previous) : (previous?.occurrence ?? 0);
    return {
        state,
        occurrence,
        events: matches && transitioned ? [{ marker: `${state}:${occurrence}`, observed }] : [],
    };
}

/** Fixed-size chunks bound memory independently of file size. */
async function fileContains(path: string, needle: string): Promise<boolean> {
    // Opening first keeps the regular-file check for an empty needle too.
    const handle = await openRegularFile(path);
    try {
        // For valid UTF-8 files, byte search matches string search.
        const needleBytes = Buffer.from(needle, "utf8");
        if (needleBytes.length === 0) {
            return true;
        }
        // Carrying the chunk tail into the next read keeps a seam-straddling needle in one window.
        const overlap = needleBytes.length - 1;
        const buffer = Buffer.alloc(overlap + FILE_CONTAINS_CHUNK_BYTES);
        let carried = 0;
        while (true) {
            const { bytesRead } = await handle.read(
                buffer,
                carried,
                FILE_CONTAINS_CHUNK_BYTES,
                null,
            );
            if (bytesRead === 0) {
                return false;
            }
            const window = buffer.subarray(0, carried + bytesRead);
            if (window.indexOf(needleBytes) !== -1) {
                return true;
            }
            carried = Math.min(overlap, window.length);
            buffer.copy(buffer, 0, window.length - carried, window.length);
        }
    } catch (error) {
        throw fsError(path, error);
    } finally {
        await handle.close();
    }
}

async function openRegularFile(path: string): Promise<FileHandle> {
    let handle: FileHandle;
    try {
        // O_NONBLOCK makes open(2) return at once on a FIFO instead of waiting for a writer.
        // O_NONBLOCK does not affect regular-file reads.
        // O_NOFOLLOW rejects a symlink at the final path component.
        handle = await open(path, constants.O_RDONLY | constants.O_NONBLOCK | constants.O_NOFOLLOW);
    } catch (error) {
        // ELOOP means path resolution encountered a symlink.
        if (hasErrnoCode(error, "ELOOP")) {
            throw pathChangedError(path);
        }
        throw fsError(path, error);
    }
    try {
        // fstat on the open descriptor decides the type without a stat/open race.
        const metadata = await handle.stat();
        if (!metadata.isFile()) {
            throw fsError(path, new Error("not a regular file"));
        }
        // O_NOFOLLOW does not reject an ancestor directory replaced by a symlink.
        // Linux exposes the descriptor's resolved path through /proc/self/fd.
        if (process.platform === "linux") {
            const opened = await readlink(`/proc/self/fd/${handle.fd}`);
            if (opened !== path) {
                throw pathChangedError(path);
            }
        }
        return handle;
    } catch (error) {
        await handle.close();
        throw error instanceof ProviderError ? error : fsError(path, error);
    }
}

function pathChangedError(path: string): ProviderError {
    return new ProviderError("fenced_path", `Refusing path changed after fence check: ${path}`);
}

async function readableStat(path: string): Promise<Awaited<ReturnType<typeof stat>>> {
    try {
        await access(path, constants.R_OK);
        return await stat(path);
    } catch (error) {
        throw fsError(path, error);
    }
}

async function pathExists(path: string): Promise<boolean> {
    try {
        await stat(path);
        return true;
    } catch (error) {
        if (isMissingError(error)) {
            return false;
        }
        throw fsError(path, error);
    }
}

// What can be told in words of our own where a Git command fails, by its code and the start of its complaint.
const GIT_CAUSES = [
    [/^ENOENT/, "there is no git on the PATH"],
    [/^ERR_CHILD_PROCESS_STDIO_MAXBUFFER/, "its answer is above the limit"],
    [/^fatal: not a git repository/m, "the directory is no Git repository"],
    [/^fatal: detected dubious owner/m, "another user owns it, and no safe.directory is read here"],
    [/^fatal: (Needed a single|Not a valid)/m, "the repository has no such commit"],
    [/^warning: ignoring broken ref/m, "Git ignores a broken tag"],
] as const;
const GIT_WORDS_KEPT = "Git's own words are not repeated, since they can quote a file";

/** Git quotes a line of any file that it cannot read, also of one behind the fence to which a link in the repository
 *  leads. So its words choose the cause that is told and are never passed on. */
function gitError(path: string, args: string[], error: unknown): ProviderError {
    const { code, signal, stderr } = Object(error) as Record<string, unknown>;
    const known = GIT_CAUSES.find(([words]) => words.test(`${code}\n${stderr}`));
    const cause = known ? `: ${known[1]}` : `; ${GIT_WORDS_KEPT}`;
    const command = `git ${args.join(" ")} ended with ${code ?? signal}`;
    return new ProviderError("git_error", `Could not inspect ${path}: ${command}${cause}`);
}

async function git(
    pathAtUse: () => Promise<string>,
    args: string[],
    encoding: BufferEncoding = "utf8",
    named = args,
): Promise<string> {
    const repoPath = await pathAtUse();
    try {
        const { stdout, stderr } = await execFileAsync("git", ["-C", repoPath, ...args], {
            encoding,
            env: GIT_ENV,
            maxBuffer: GIT_OUTPUT_MAX_BYTES,
        });
        // A listing ends with 0 where Git left out a ref that it could not read, and says so on standard error.
        if (args[0] === "tag" && stderr.includes("ignoring broken ref")) throw { code: 0, stderr };
        return stdout.trim();
    } catch (error) {
        throw gitError(repoPath, named, error);
    }
}

/** A shallow repository can hide that `base` is an ancestor of `tip` only behind a commit at which it cuts the history
 *  of `tip`, and not behind one from which `base` descends. Such a commit is a root to Git, and its object has parents,
 *  which the raw form of the listing gives. That form indents each line of a message. */
async function gitMayHideDescent(
    pathAtUse: () => Promise<string>,
    base: string,
    tip: string,
): Promise<boolean> {
    const isShallow = await git(pathAtUse, ["rev-parse", "--is-shallow-repository"]);
    if (isShallow !== "true") return false;
    // The two commits come from Git's own answers, so an error does not name them.
    const named = ["rev-list", "--max-parents=0", "--pretty=raw"];
    const roots = await git(pathAtUse, [...named, tip, `^${base}`, "--"], "utf8", named);
    return /^tree .*\nparent /m.test(roots);
}

/** Ends the poll where a directory of the loose tags, read as Git reads them, cannot be listed: Git says nothing. */
async function requireListableTags(pathAtUse: (below?: string) => Promise<string>): Promise<void> {
    // A character of a path is one byte here, so that a name which is no text stays what it is.
    const asked = ["rev-parse", "--show-ref-format", "--git-path", "refs/tags"];
    const [format, ...root] = (await git(pathAtUse, asked, "latin1")).split("\n");
    const repoPath = Buffer.from(await pathAtUse()).toString("latin1");
    // Git comes to the tags by the listing of the directory above them. Its names do not count: `tags` sets the count to 0.
    const refs = resolve(repoPath, root.join("\n"), "..");
    const pending = [{ path: refs, links: 0 }];
    let entries = -1;
    for (let next = pending.pop(); next; next = pending.pop()) {
        try {
            const directory = await pathAtUse(next.path).catch((error: unknown) => error);
            // What resolves to itself is no link.
            if (directory !== next.path) await refuseProcPath(next.path);
            if (typeof directory !== "string") throw directory;
            // Git reads no directory for the tags of such a repository.
            if (format === "reftable") return;
            const links = next.links + (directory === next.path ? 0 : 1);
            // The system follows no more links in one path, so a ring of links ends here for Git too.
            if (links > MAX_SYMLINK_HOPS) continue;
            const bytes = Buffer.from(directory, "latin1");
            for await (const entry of await opendir(bytes, { encoding: "latin1" })) {
                if (next.path === refs && entry.name !== "tags") continue;
                // Git passes over these names among its loose refs, so they count for nothing here.
                if (entry.name.startsWith(".") || entry.name.endsWith(".lock")) continue;
                if (++entries > LOOSE_TAG_ENTRIES_MAX) throw new Error("too many entries");
                if (!entry.isFile()) pending.push({ path: join(directory, entry.name), links });
            }
        } catch (error) {
            // Git passes over a link that leads nowhere or to itself, and over what is no directory.
            if (hasErrnoCode(error, "ENOENT", "ENOTDIR", "ELOOP")) continue;
            if (error instanceof ProviderError && error.code === "fenced_path") throw error;
            const shown = Buffer.from(next.path, "latin1");
            throw new ProviderError("git_error", `Could not list ${shown}: ${error}`);
        }
    }
}

async function gitIsAncestor(
    pathAtUse: () => Promise<string>,
    ancestor: string,
    descendant: string,
): Promise<boolean> {
    const repoPath = await pathAtUse();
    try {
        await execFileAsync(
            "git",
            ["-C", repoPath, "merge-base", "--is-ancestor", ancestor, descendant],
            { env: GIT_ENV },
        );
        return true;
    } catch (error) {
        if (typeof error === "object" && error !== null && "code" in error && error.code === 1) {
            return false;
        }
        throw gitError(repoPath, ["merge-base", "--is-ancestor"], error);
    }
}

interface Semver {
    major: bigint;
    minor: bigint;
    patch: bigint;
    prerelease: Array<bigint | string>;
}

// SemVer 2.0.0 grammar. A numeric identifier has no leading zero; an
// alphanumeric identifier contains at least one letter or hyphen; identifiers
// are non-empty.
const SEMVER_NUMERIC = String.raw`0|[1-9]\d*`;
const SEMVER_ALPHANUMERIC = String.raw`\d*[A-Za-z-][0-9A-Za-z-]*`;
const SEMVER_PRERELEASE_IDENTIFIER = `(?:${SEMVER_NUMERIC}|${SEMVER_ALPHANUMERIC})`;
const SEMVER_BUILD_IDENTIFIER = "[0-9A-Za-z-]+";
const SEMVER_PATTERN = new RegExp(
    `^v?(${SEMVER_NUMERIC})\\.(${SEMVER_NUMERIC})\\.(${SEMVER_NUMERIC})` +
        `(?:-(${SEMVER_PRERELEASE_IDENTIFIER}(?:\\.${SEMVER_PRERELEASE_IDENTIFIER})*))?` +
        `(?:\\+${SEMVER_BUILD_IDENTIFIER}(?:\\.${SEMVER_BUILD_IDENTIFIER})*)?$`,
);

function parseSemver(value: string): Semver {
    const match = SEMVER_PATTERN.exec(value);
    if (!match) {
        throw new ProviderError("invalid_config", `Invalid semantic version: ${value}`);
    }
    // BigInt keeps numeric identifiers exact beyond Number.MAX_SAFE_INTEGER.
    return {
        major: BigInt(match[1] as string),
        minor: BigInt(match[2] as string),
        patch: BigInt(match[3] as string),
        prerelease: match[4]
            ? match[4].split(".").map((part) => (/^\d+$/.test(part) ? BigInt(part) : part))
            : [],
    };
}

function tryParseSemver(value: string): Semver | null {
    try {
        return parseSemver(value);
    } catch {
        return null;
    }
}

function compareSemver(left: Semver, right: Semver): number {
    for (const key of ["major", "minor", "patch"] as const) {
        if (left[key] !== right[key]) {
            return left[key] < right[key] ? -1 : 1;
        }
    }
    if (left.prerelease.length === 0 || right.prerelease.length === 0) {
        return left.prerelease.length === right.prerelease.length
            ? 0
            : left.prerelease.length === 0
              ? 1
              : -1;
    }
    const length = Math.max(left.prerelease.length, right.prerelease.length);
    for (let index = 0; index < length; index += 1) {
        const leftPart = left.prerelease[index];
        const rightPart = right.prerelease[index];
        if (leftPart === undefined || rightPart === undefined) {
            return leftPart === rightPart ? 0 : leftPart === undefined ? -1 : 1;
        }
        if (leftPart === rightPart) {
            continue;
        }
        if (typeof leftPart === "bigint" && typeof rightPart === "bigint") {
            return leftPart < rightPart ? -1 : 1;
        }
        if (typeof leftPart === "bigint") {
            return -1;
        }
        if (typeof rightPart === "bigint") {
            return 1;
        }
        // SemVer 11.4.2 compares alphanumeric identifiers in ASCII order.
        // Code-unit comparison is ASCII order for the [0-9A-Za-z-] class parseSemver admits.
        return leftPart < rightPart ? -1 : 1;
    }
    return 0;
}

export type ProviderConfigValidation =
    | { success: true; config: ProviderConfig }
    | { success: false; reason: string };

export function validateProviderConfig(input: unknown): ProviderConfigValidation {
    try {
        return { success: true, config: parseConfig(input) };
    } catch (error) {
        return {
            success: false,
            reason: error instanceof Error ? error.message : String(error),
        };
    }
}

function parseInput(input: unknown): { config: ProviderConfig; scalar: ProviderScalar | null } {
    const request = requireObject(input, "request");
    requireOnlyKeys(request, ["scalar", "config"], "request");
    if (!("scalar" in request) || !("config" in request)) {
        invalid("Request must contain scalar and config");
    }
    return {
        config: parseConfig(request.config),
        scalar: parseScalar(request.scalar),
    };
}

function parseConfig(value: unknown): ProviderConfig {
    const config = requireObject(value, "config");
    if ("any" in config) {
        requireOnlyKeys(config, ["any"], "compound config");
        if (!Array.isArray(config.any) || config.any.length < 1 || config.any.length > 4) {
            invalid("config.any must contain between 1 and 4 predicates");
        }
        return { any: config.any.map(parseAtomicPredicate) };
    }
    return parseAtomicPredicate(config);
}

function parseAtomicPredicate(value: unknown): AtomicPredicate {
    const predicate = requireObject(value, "predicate");
    if (typeof predicate.kind !== "string") {
        invalid("predicate.kind must be a string");
    }
    switch (predicate.kind) {
        case "file_contains": {
            requireOnlyKeys(
                predicate,
                ["kind", "path", "needle", "absent", "resolved_path_exists"],
                predicate.kind,
            );
            const needle = requireString(predicate.needle, "needle", true);
            if (Buffer.byteLength(needle, "utf8") > FILE_CONTAINS_MAX_NEEDLE_BYTES) {
                invalid(`needle must be at most ${FILE_CONTAINS_MAX_NEEDLE_BYTES} bytes`);
            }
            return {
                kind: predicate.kind,
                path: requireString(predicate.path, "path"),
                needle,
                ...(optionalBoolean(predicate.absent, "absent") === undefined
                    ? {}
                    : { absent: predicate.absent as boolean }),
                ...predicateAudit(predicate),
            };
        }
        case "path_exists":
            requireOnlyKeys(
                predicate,
                ["kind", "path", "gone", "resolved_path_exists"],
                predicate.kind,
            );
            return {
                kind: predicate.kind,
                path: requireString(predicate.path, "path"),
                ...(optionalBoolean(predicate.gone, "gone") === undefined
                    ? {}
                    : { gone: predicate.gone as boolean }),
                ...predicateAudit(predicate),
            };
        case "mtime_after":
            requireOnlyKeys(
                predicate,
                ["kind", "path", "since_ms", "resolved_path_exists"],
                predicate.kind,
            );
            return {
                kind: predicate.kind,
                path: requireString(predicate.path, "path"),
                since_ms: requireFiniteNumber(predicate.since_ms, "since_ms"),
                ...predicateAudit(predicate),
            };
        case "git_commit_after":
            requireOnlyKeys(
                predicate,
                ["kind", "repo_path", "ref", "sha", "resolved_path_exists"],
                predicate.kind,
            );
            return {
                kind: predicate.kind,
                repo_path: requireString(predicate.repo_path, "repo_path"),
                sha: requireString(predicate.sha, "sha"),
                ...(predicate.ref === undefined
                    ? {}
                    : { ref: requireString(predicate.ref, "ref") }),
                ...predicateAudit(predicate),
            };
        case "git_tag_matching": {
            requireOnlyKeys(
                predicate,
                ["kind", "repo_path", "pattern", "above", "resolved_path_exists"],
                predicate.kind,
            );
            const above =
                predicate.above === undefined ? undefined : requireString(predicate.above, "above");
            if (above !== undefined) {
                parseSemver(above);
            }
            // The pattern is a bare positional to `git tag --list`, which parses
            // options anywhere in argv; a leading dash would turn it into one.
            const pattern = requireString(predicate.pattern, "pattern");
            if (pattern.startsWith("-")) {
                invalid("pattern must not start with '-'");
            }
            return {
                kind: predicate.kind,
                repo_path: requireString(predicate.repo_path, "repo_path"),
                pattern,
                ...(above === undefined ? {} : { above }),
                ...predicateAudit(predicate),
            };
        }
        default:
            invalid(`Unsupported predicate kind: ${predicate.kind}`);
    }
}

function parseScalar(value: unknown): ProviderScalar | null {
    if (value === null) {
        return null;
    }
    const scalar = requireObject(value, "scalar");
    requireOnlyKeys(scalar, ["version", "predicates"], "scalar");
    if (scalar.version !== SCALAR_VERSION) {
        invalid(`scalar.version must be ${SCALAR_VERSION}`);
    }
    const predicates = requireObject(scalar.predicates, "scalar.predicates");
    const parsed: Record<string, PredicateScalar> = {};
    for (const [key, raw] of Object.entries(predicates)) {
        const entry = requireObject(raw, `scalar.predicates.${key}`);
        requireOnlyKeys(entry, ["state", "occurrence"], `scalar.predicates.${key}`);
        if (!("state" in entry)) {
            invalid(`scalar.predicates.${key}.state is required`);
        }
        if (!Number.isSafeInteger(entry.occurrence) || (entry.occurrence as number) < 0) {
            invalid(`scalar.predicates.${key}.occurrence must be a non-negative integer`);
        }
        parsed[key] = { state: entry.state, occurrence: entry.occurrence as number };
    }
    return { version: SCALAR_VERSION, predicates: parsed };
}

function requireObject(value: unknown, field: string): Record<string, unknown> {
    if (typeof value !== "object" || value === null || Array.isArray(value)) {
        invalid(`${field} must be an object`);
    }
    return value as Record<string, unknown>;
}

function requireOnlyKeys(value: Record<string, unknown>, allowed: string[], field: string): void {
    const unknown = Object.keys(value).filter((key) => !allowed.includes(key));
    if (unknown.length > 0) {
        invalid(`${field} contains unknown field(s): ${unknown.join(", ")}`);
    }
}

function requireString(value: unknown, field: string, allowEmpty = false): string {
    if (typeof value !== "string" || (!allowEmpty && value.length === 0)) {
        invalid(`${field} must be ${allowEmpty ? "a string" : "a non-empty string"}`);
    }
    return value as string;
}

function predicateAudit(
    predicate: Record<string, unknown>,
): Pick<AtomicPredicate, "resolved_path_exists"> {
    const exists = optionalBoolean(predicate.resolved_path_exists, "resolved_path_exists");
    return exists === undefined ? {} : { resolved_path_exists: exists };
}

// Audit metadata must not affect predicate identity.
function predicateIdentity(
    predicate: AtomicPredicate,
): Omit<AtomicPredicate, keyof PredicateAudit> {
    const { resolved_path_exists: _audit, ...identity } = predicate;
    return identity;
}

function optionalBoolean(value: unknown, field: string): boolean | undefined {
    if (value !== undefined && typeof value !== "boolean") {
        invalid(`${field} must be a boolean`);
    }
    return value as boolean | undefined;
}

function requireFiniteNumber(value: unknown, field: string): number {
    if (typeof value !== "number" || !Number.isFinite(value)) {
        invalid(`${field} must be a finite number`);
    }
    return value;
}

function invalid(message: string): never {
    throw new ProviderError("invalid_config", message);
}

function canonicalJson(value: unknown): string {
    if (Array.isArray(value)) {
        return `[${value.map(canonicalJson).join(",")}]`;
    }
    if (typeof value === "object" && value !== null) {
        return `{${Object.entries(value)
            .sort(([left], [right]) => left.localeCompare(right))
            .map(([key, child]) => `${JSON.stringify(key)}:${canonicalJson(child)}`)
            .join(",")}}`;
    }
    return JSON.stringify(value);
}

function sha256(value: string): string {
    return createHash("sha256").update(value).digest("hex");
}
