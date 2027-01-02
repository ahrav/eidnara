import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, type Stats } from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { writeFileAtomicSync } from "./atomic-file";
import { getHarness, type HarnessId } from "./harness";
import { MANAGED_SUBTREE, STORAGE_SUBDIRECTORY } from "./host-release-layout";
import { hasParentPathComponent } from "./path-spelling";

/**
 * The absolute `XDG_DATA_HOME` override, or `null` when the variable is
 * unset, empty, or relative. A relative value is rejected rather than joined
 * against the working directory, which would move the storage tree with cwd.
 * Not trimmed: the daemon builds its path from the raw variable, so a trimmed value would name a different tree.
 */
function configuredDataHome(): string | null {
    const value = process.env.XDG_DATA_HOME;
    return value && path.isAbsolute(value) ? value : null;
}

/**
 * The absolute home of this launch.
 * `os.homedir()` falls back to the account database when `HOME` is unset, but the daemon reads only the variable and reports no data directory.
 * Windows has no daemon to match and no `HOME`, so `os.homedir()` (`USERPROFILE`) stays the source there.
 */
function launchHome(): string | null {
    const home = process.platform === "win32" ? os.homedir() : process.env.HOME;
    return home && path.isAbsolute(home) ? home : null;
}

function homeDataDir(): string | null {
    const home = launchHome();
    return home && path.join(home, ".local", "share");
}

/**
 * Throws when neither `XDG_DATA_HOME` nor the home directory resolves to an absolute path.
 * A cwd-relative fallback would open a database the daemon never reads.
 */
export function getDataDir(): string {
    const dir = configuredDataHome() ?? homeDataDir();
    if (dir === null) {
        throw new Error(
            "cannot resolve a data directory: XDG_DATA_HOME and HOME are unset, empty, or relative",
        );
    }
    return dir;
}

// `opencode run --dir` can change cwd after OpenCode has chosen its database.
const openCodeStartDirectory = process.cwd();

/** OpenCode accepts a relative data home; Eidnara's own store still uses getDataDir. */
export function getOpenCodeDbPath(): string {
    const override = process.env.OPENCODE_DB;
    if (override && (override === ":memory:" || path.isAbsolute(override))) return override;
    const dataHome = process.env.XDG_DATA_HOME || path.join(os.homedir(), ".local", "share");
    // Use the opened path as the SQLite cache key, even when the data home was relative.
    return path.resolve(openCodeStartDirectory, dataHome, "opencode", override || "opencode.db");
}

export function getEidnaraTempRoot(): string {
    const owner = process.getuid?.() ?? os.userInfo().username;
    return path.join(os.tmpdir(), `eidnara-${owner}`);
}

function getEidnaraTempDir(harness: HarnessId = getHarness()): string {
    return path.join(getEidnaraTempRoot(), harness);
}

/** The absolute home in the entry of the user id `uid`, of `entries` in the form of `/etc/passwd`. */
function homeIn(entries: string, uid: string): string | undefined {
    const fields = entries.split("\n").map((entry) => entry.split(":"));
    const home = fields.find((entry) => entry[2] === uid)?.[5];
    return home && path.isAbsolute(home) ? home : undefined;
}

/** What `getent` answered for each user id: a directory service can take its time, so a process asks once. */
const askedHomes = new Map<string, string | undefined>();

/**
 * The home that the system records for the login, and no `HOME` of a launch, which Bun's `os.userInfo()` gives: by the
 * entry of the user id in `/etc/passwd`, and for a login with none there, as one of a directory service, by `getent`. That
 * is the system's own, since the `PATH` of a harness and that of its doctor can differ. `undefined` where neither has one:
 * no launch then has the harness's directory for its data home.
 */
function loginHome(): string | undefined {
    const uid = String(process.getuid?.());
    try {
        const home = homeIn(readFileSync("/etc/passwd", "utf8"), uid);
        if (home !== undefined) return home;
    } catch {
        // No such file, as on Windows.
    }
    if (!askedHomes.has(uid)) {
        let answer = "";
        try {
            answer = execFileSync("/usr/bin/getent", ["passwd", uid], {
                encoding: "utf8",
                stdio: ["ignore", "pipe", "ignore"],
                timeout: 2_000,
            });
        } catch {
            // No entry, no such program, or no answer in time.
        }
        askedHomes.set(uid, homeIn(answer, uid));
    }
    return askedHomes.get(uid);
}

/**
 * The data home that a launch names, as its store takes it: `XDG_DATA_HOME`, and with none that is absolute
 * `EIDNARA_TEST_DATA_DIR`, verbatim unless it is blank, which moves the store outside a test too. `null` with neither.
 */
function namedDataHome(): string | null {
    const testDataDir = process.env.EIDNARA_TEST_DATA_DIR;
    return configuredDataHome() ?? (testDataDir?.trim() ? testDataDir : null);
}

const belowHome = (home: string): string => `${home}/.local/share`;

/** The spelling of a data home that names its log. One that goes up with `..` stays as it is written: behind a link that is
 * another directory than its text folds to. */
const logSpelling = (dataHome: string): string =>
    hasParentPathComponent(dataHome) ? dataHome : path.resolve(dataHome);

/**
 * Where this launch's log stands. A launch whose data home is the login's own keeps the harness's directory, where the
 * log stood before a data home had one of its own. Any other data home, named as the store takes it
 * ({@link namedDataHome}) or taken from another `HOME`, has a daemon and a store of its own, and its lines stand in a
 * directory for it, so two data homes of one login hold no line of each other. A relative name counts for none here, as it
 * does for the daemon: two homes would have one log in the directory where both run. The directory is named by the first 16
 * hexadecimal digits of the SHA-256 of the path as written, with a last slash and each `.` folded out. A spelling of
 * `HOME` or a variable that goes up with `..`, from which no data root is taken, has a directory of its own. A link is not
 * followed: a data home spelled once through a link and once without has two logs, and a link that is turned to another
 * directory keeps its log. A launch with no data home at all keeps the harness's directory. The variables are read at
 * each flush, as `EIDNARA_LOG_PATH` is.
 */
function getEidnaraLogDir(harness: HarnessId): string {
    const shared = getEidnaraTempDir(harness);
    const named = namedDataHome();
    const home = launchHome();
    const dataHome = named && path.isAbsolute(named) ? named : home && belowHome(home);
    if (dataHome === null) return shared;
    const spelled = logSpelling(dataHome);
    const ofLogin = loginHome();
    if (ofLogin !== undefined && spelled === logSpelling(belowHome(ofLogin))) return shared;
    const digest = createHash("sha256").update(spelled).digest("hex");
    return path.join(shared, `data-home-${digest.slice(0, 16)}`);
}

/**
 * The default path includes `harness`, preventing default-path collisions, and the data home that the launch names.
 *
 */
export function getEidnaraLogPath(harness: HarnessId = getHarness()): string {
    // The path is used verbatim; only an all-whitespace value counts as unset.
    const envPath = process.env.EIDNARA_LOG_PATH;
    if (envPath?.trim()) return envPath;
    return path.join(getEidnaraLogDir(harness), "eidnara.log");
}

/** Where the lines go that a log held when it reached its bound. */
export function getOlderLogPath(logPath: string): string {
    return `${logPath}.1`;
}

/**
 * Each harness stores history_summarizer artifacts separately.
 */
export function getEidnaraHistorySummarizerDir(harness: HarnessId = getHarness()): string {
    return path.join(getEidnaraTempDir(harness), "history_summarizer");
}

/**
 *
 * Layout: `<project-directory>/.eidnara/context/`
 *
 *
 * The ignore rule leaves `eidnara.jsonc` trackable.
 *
 *
 */
export function getProjectEidnaraDir(directory: string): string {
    return path.join(directory, ".eidnara", "context");
}

const GITIGNORE_GUARD_OPEN = "# >>> eidnara";
const GITIGNORE_GUARD_CLOSE = "# <<< eidnara";
const GITIGNORE_RULE = "context/";
const GITIGNORE_BLOCK = `${GITIGNORE_GUARD_OPEN}\n${GITIGNORE_RULE}\n${GITIGNORE_GUARD_CLOSE}\n`;

/**
 * Whole-line matching prevents `# >>> eidnara-cache` from matching Eidnara's guard.
 * A block missing `context/` or its closing marker is removed and the complete block appended.
 */
function withGitignoreBlock(existing: string): string | null {
    const lines = existing.split(/\r?\n/);
    const open = lines.findIndex((line) => line.trim() === GITIGNORE_GUARD_OPEN);
    if (open >= 0) {
        const closeOffset = lines
            .slice(open + 1)
            .findIndex((line) => line.trim() === GITIGNORE_GUARD_CLOSE);
        const close = closeOffset >= 0 ? open + 1 + closeOffset : lines.length - 1;
        const body = lines.slice(open + 1, close);
        if (closeOffset >= 0 && body.some((line) => line.trim() === GITIGNORE_RULE)) return null;
        lines.splice(open, close - open + 1);
    }
    let kept = lines.join("\n");
    if (kept.length > 0 && !kept.endsWith("\n")) kept += "\n";
    return kept + GITIGNORE_BLOCK;
}

/**
 * Symlinks are rejected because project contents choose their target.
 */
function isPlainEntry(stat: Stats, kind: "directory" | "file"): boolean {
    if (stat.isSymbolicLink()) return false;
    return kind === "directory" ? stat.isDirectory() : stat.isFile();
}

/**
 * If no opening guard exists, preserve existing entries and append the `context/` block.
 *
 * The opening guard prevents duplicate block insertion.
 *
 * Reject symlinks so project contents cannot redirect writes outside `directory`.
 */
export function ensureEidnaraArtifactGitignore(directory: string): void {
    try {
        const eidnaraDir = path.join(directory, ".eidnara");
        const gitignorePath = path.join(eidnaraDir, ".gitignore");
        const dirStat = lstatSync(eidnaraDir, { throwIfNoEntry: false });
        if (dirStat && !isPlainEntry(dirStat, "directory")) return;
        const fileStat = lstatSync(gitignorePath, { throwIfNoEntry: false });
        if (fileStat && !isPlainEntry(fileStat, "file")) return;
        const existing = fileStat ? readFileSync(gitignorePath, "utf8") : "";
        const next = withGitignoreBlock(existing);
        if (next === null) return;
        mkdirSync(eidnaraDir, { recursive: true });
        writeFileAtomicSync(gitignorePath, next);
    } catch {
        // Ignore errors while reading or updating `.eidnara/.gitignore`.
    }
}

/**
 *
 * Layout: `<project-directory>/.eidnara/context/history_summarizer/`
 *
 * Used for:
 *
 * Callers must create this directory before writing because a fresh project may not contain `.eidnara/`.
 */
export function getProjectEidnaraHistorySummarizerDir(directory: string): string {
    return path.join(getProjectEidnaraDir(directory), "history_summarizer");
}

/**
 * `OpenCode` and `Pi` use this path for shared persistent storage.
 *
 * Layout: <XDG_DATA_HOME>/eidnara/context/
 *
 * Tests must not resolve the user's shared database path.
 * Without an absolute `XDG_DATA_HOME`, `EIDNARA_TEST_DATA_DIR` overrides the storage root.
 * Without an absolute `XDG_DATA_HOME` or `EIDNARA_TEST_DATA_DIR`, a process of `bun test` uses a memoized throwaway directory.
 * An absolute `XDG_DATA_HOME` takes precedence over both test overrides.
 */
export function getEidnaraStorageDir(): string {
    const named = namedDataHome();
    if (named !== null) return storageSubtreePath(named);
    if (needsTestBackstop()) return getTestBackstopStorageDir();
    return storageSubtreePath(getDataDir());
}

/**
 * Eidnara's storage subtree under an explicit data root (`${dataRoot}/eidnara/context`).
 * Harnesses and scripts can use their own data roots while addressing the daemon's storage subtree.
 */
export function storageSubtreePath(dataRoot: string): string {
    return path.join(dataRoot, MANAGED_SUBTREE, STORAGE_SUBDIRECTORY);
}

/**
 * Whether `bun test` runs this process with `env`. `NODE_ENV` alone says too little: a user's shell can hold `test`, and
 * the build of a release puts its own word in the place of `process.env.NODE_ENV`. The main module of `bun test` is the
 * test file, and that of a harness is not.
 */
export function needsTestBackstop(env: Record<string, string | undefined> = process.env): boolean {
    if (env.NODE_ENV !== "test" || typeof Bun === "undefined") return false;
    return /\.test\.tsx?$/.test(Bun.main);
}

let testBackstopDataRoot: string | null = null;
let testBackstopWarned = false;

/**
 * The resolver uses this throwaway data root when `XDG_DATA_HOME` and `EIDNARA_TEST_DATA_DIR` are unset and `needsTestBackstop` holds.
 * Memoization keeps repeated calls on one database path.
 * A fresh temporary directory per call would bypass `openDatabase()`'s path cache.
 *
 */
export function getTestBackstopDataRoot(): string {
    if (!testBackstopDataRoot) {
        testBackstopDataRoot = mkdtempSync(path.join(os.tmpdir(), "eidnara-test-db-backstop-"));
    }
    if (!testBackstopWarned) {
        testBackstopWarned = true;
        console.warn(
            "[eidnara] TEST BACKSTOP: NODE_ENV=test with no EIDNARA_TEST_DATA_DIR " +
                `— redirecting storage to a throwaway temp dir (${testBackstopDataRoot}) so no ` +
                "test can touch the user's real shared database or daemon state. Wire " +
                "`[test] preload` in this package's bunfig.toml.",
        );
    }
    return testBackstopDataRoot;
}

function getTestBackstopStorageDir(): string {
    return storageSubtreePath(getTestBackstopDataRoot());
}

/** `||` matches OpenCode's `xdg-basedir`, which treats an empty `XDG_CACHE_HOME` as unset. */
export function getCacheDir(): string {
    return process.env.XDG_CACHE_HOME || path.join(os.homedir(), ".cache");
}

export function getOpenCodeCacheDir(): string {
    return path.join(getCacheDir(), "opencode");
}
