import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";

import { dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import {
    type CommandInvocation,
    getCommandInvocation,
    invocationSpawnOptions,
} from "./command-invocation";
import { findOnPath, isExecutableFile, packageManagerBinCandidates } from "./find-on-path";
import { installedPackageDir } from "./installed-package";
import { absoluteHomeDir, envFirstHomeDir } from "./paths";
import { compareVersionStrings } from "./version";

export interface PiBinaryInfo {
    path: string;
    source: "path" | "home";
}

export const PI_PACKAGE_NAME = "@eidnara/pi";

/** How Pi reads its `settings.json`: a comment in it, and Pi takes none of the settings. */
export const PI_SETTINGS_READER = { strictReader: "Pi" } as const;

/** The `source` string of a Pi `packages[]` entry, or `null` for an unrecognized shape. */
export function piPackageEntrySource(entry: unknown): string | null {
    if (typeof entry === "string") return entry;
    if (
        entry &&
        typeof entry === "object" &&
        typeof (entry as { source?: unknown }).source === "string"
    ) {
        return (entry as { source: string }).source;
    }
    return null;
}

/** Pi treats sources without these prefixes as filesystem paths. */
const NON_LOCAL_SOURCE_PREFIXES = ["npm:", "git:", "github:", "http:", "https:", "ssh:"];

/** Pi expands `~`, accepts `file://` URLs, and resolves relative paths against the scope directory. */
function resolveLocalPackagePath(source: string, baseDir: string): string {
    const trimmed = source.trim();
    if (trimmed === "~") return envFirstHomeDir();
    if (trimmed.startsWith("~/") || trimmed.startsWith("~\\")) {
        return join(envFirstHomeDir(), trimmed.slice(2));
    }
    if (/^file:\/\//.test(trimmed)) return fileURLToPath(trimmed);
    return resolve(baseDir, trimmed);
}

interface PiPackageEntryOf<State extends string> {
    state: State;
    /** The npm source, or the resolved directory. */
    where: string;
    /** The entry holds a filter that Pi reads. */
    filtered: boolean;
}

/** A path at which the package can lie and that says nothing of what it holds. */
export interface UnclearPiPackageEntry extends PiPackageEntryOf<"unclear"> {
    problem: string;
    remedy: string;
}

/**
 * - `loads`: a directory that holds the package. A glob in the entry can still leave its extension out.
 * - `off`: such a directory whose entry turns the extension off, which is the user's choice.
 * - `repeated`: such a directory that an earlier entry names already. Pi goes by the earlier one.
 * - `unpublished`: an npm source. The package is not published, so Pi does not load it.
 * - `gone`: an install's directory that is not there. Pi passes over it without a word.
 */
export type PiPackageEntry =
    | PiPackageEntryOf<"loads" | "off" | "repeated" | "unpublished" | "gone">
    | UnclearPiPackageEntry;

/** The lists by which an entry in the object form picks what Pi loads of a package. An empty one is "nothing". */
const PI_FILTER_LISTS = ["extensions", "skills", "prompts", "themes"] as const;

/** Whether the entry holds a filter that Pi reads. It passes over any other key. */
function isFiltered(entry: unknown): boolean {
    return (
        isRecord(entry) &&
        (entry.autoload === false || PI_FILTER_LISTS.some((list) => Array.isArray(entry[list])))
    );
}

/**
 * Whether the entry turns off every extension that the package at `where` declares, as Pi's package manager
 * reads it. `pi config` does so by `-<path>`, which wins over any other pattern; with `autoload: false` the
 * last pattern that takes a file decides. What a glob takes is not looked into, so it leaves the answer at no.
 */
function turnsExtensionOff(entry: unknown, where: string, declared: readonly unknown[]): boolean {
    if (!isRecord(entry)) return false;
    const onDemand = entry.autoload === false;
    const patterns = Array.isArray(entry.extensions) ? entry.extensions.map(String) : undefined;
    // An empty list is "nothing", and so is no list where the entry loads on demand alone.
    if (!patterns?.length) return onDemand || patterns !== undefined;
    const isOff = (file: unknown): boolean => {
        const names = (pattern: string) =>
            resolve(where, pattern.slice(1)) === resolve(where, String(file));
        if (!onDemand) return patterns.some((each) => each.startsWith("-") && names(each));
        const last = [...patterns]
            .reverse()
            .find((each) => (/^[+-]/.test(each) ? names(each) : !each.startsWith("!")));
        return last === undefined || last.startsWith("-");
    };
    return declared.length > 0 && declared.every(isOff);
}

/**
 * What Pi makes of an entry of `packages[]` that stands for `@eidnara/pi`, or `null` for an entry of
 * another package. A directory names its package; one that cannot be read counts by its path.
 */
export function eidnaraPiPackageEntry(entry: unknown, baseDir: string): PiPackageEntry | null {
    const source = piPackageEntrySource(entry);
    if (source === null) return null;
    const filtered = isFiltered(entry);
    const trimmed = source.trim();
    if (trimmed.startsWith("npm:")) {
        const spec = trimmed.slice("npm:".length).trim();
        const name = /^(@?[^@]+(?:\/[^@]+)?)(?:@.+)?$/.exec(spec)?.[1];
        return name === PI_PACKAGE_NAME ? { state: "unpublished", where: trimmed, filtered } : null;
    }
    if (NON_LOCAL_SOURCE_PREFIXES.some((prefix) => trimmed.startsWith(prefix))) return null;
    let where: string;
    try {
        // `resolve` drops the last slash, which a file URL and a `~/` path keep.
        where = resolve(resolveLocalPackagePath(trimmed, baseDir));
    } catch {
        return null;
    }
    try {
        // A FIFO or directory at the manifest path is rejected instead of blocking the read.
        const manifest: unknown = JSON.parse(readRegularFileSync(join(where, "package.json")));
        if (!isRecord(manifest) || manifest.name !== PI_PACKAGE_NAME) return null;
        const declared = isRecord(manifest.pi) ? manifest.pi.extensions : undefined;
        const off = turnsExtensionOff(entry, where, Array.isArray(declared) ? declared : []);
        return { state: off ? "off" : "loads", where, filtered };
    } catch (error) {
        const unread = unreadPackagePath(where, error);
        return unread && { ...unread, where, filtered };
    }
}

/**
 * What Pi makes of each entry of `packages[]`, at the entry's own index: `null` stands for another package.
 * Pi takes the first entry of a directory, with its filters, and passes over a later one.
 */
export function eidnaraPiPackageEntries(
    packages: readonly unknown[],
    baseDir: string,
): (PiPackageEntry | null)[] {
    const seen = new Set<string>();
    return packages.map((each): PiPackageEntry | null => {
        const entry = eidnaraPiPackageEntry(each, baseDir);
        if (entry?.state !== "loads" && entry?.state !== "off") return entry;
        if (seen.has(entry.where)) return { ...entry, state: "repeated" };
        seen.add(entry.where);
        return entry;
    });
}

/** The entry of a local package that stands already: one that loads, or else one that is turned off. */
export function registeredPiPackage(
    entries: readonly (PiPackageEntry | null)[],
): PiPackageEntry | undefined {
    const inState = (state: PiPackageEntry["state"]) =>
        entries.find((entry) => entry?.state === state) ?? undefined;
    return inState("loads") ?? inState("off");
}

/**
 * What a path is whose manifest could not be read, for the reason that `error` gives, or `null` where
 * nothing points to Eidnara. An install's path names the package. Setup registers `packages/pi-plugin`
 * out of a checkout, and another project can have a directory of that name, so such an entry is never
 * replaced or removed for its path alone.
 */
function unreadPackagePath(where: string, error: unknown) {
    const install = where.endsWith(join(sep, PI_PACKAGE_NAME));
    if (!install && !where.endsWith(join(sep, "packages", "pi-plugin"))) return null;
    const code = (error as NodeJS.ErrnoException).code;
    // Without a code the text was read and is no manifest, so it stands for no package of ours.
    if (code === undefined) return null;
    if (code !== "ENOENT" && code !== "ENOTDIR") {
        const problem = `cannot be looked up (${code})`;
        return { state: "unclear", problem, remedy: "Make it readable" } as const;
    }
    if (existsSync(where)) return null;
    if (install) return { state: "gone" } as const;
    const problem = "is not there and may have been Eidnara's";
    return { state: "unclear", problem, remedy: "Correct its path" } as const;
}

/** Why an unclear entry stays as it is, and what the user can do about it. */
export function describeUnclearEntry({ where, problem, remedy }: UnclearPiPackageEntry): string {
    return `packages[] names ${where}, which ${problem}. ${remedy}, or take it out with \`pi remove ${where}\``;
}

/** The `@eidnara/pi` package directory installed beside this CLI, the source setup and doctor register. */
export function installedPiPackage(moduleUrl: string = import.meta.url): string {
    return installedPackageDir(PI_PACKAGE_NAME, ["pi", "pi-plugin"], moduleUrl);
}

const PI_BINARY_ENV = "EIDNARA_PI_BINARY";

export function getPiCommandInvocation(piPath: string, args: string[]): CommandInvocation {
    return getCommandInvocation(piPath, args, PI_BINARY_ENV);
}

/** The installer's `~/.pi/bin` comes first; the package-manager launchers follow. Without a home only the system launchers remain. */
export function getPiFallbackCandidates(
    platform: NodeJS.Platform,
    home: string | undefined,
    appData?: string,
): string[] {
    const installerBinary = home
        ? [join(home, ".pi", "bin", platform === "win32" ? "pi.cmd" : "pi")]
        : [];
    return [...installerBinary, ...packageManagerBinCandidates("pi", platform, home, appData)];
}

export function detectPiBinary(): PiBinaryInfo | null {
    const fromPath = findOnPath("pi");
    if (fromPath) return { path: fromPath, source: "path" };

    const candidates = getPiFallbackCandidates(
        process.platform,
        absoluteHomeDir(),
        process.env.APPDATA,
    );
    const candidate = candidates.find((path) => isExecutableFile(path));
    return candidate ? { path: candidate, source: "home" } : null;
}

/**
 * Setup and doctor start Pi offline. A start that loads the settings, as the one for the model list
 * does, otherwise installs each npm source there that is not installed yet, and an earlier setup left
 * `npm:@eidnara/pi` among them. A Pi older than {@link PI_OFFLINE_SINCE} does not know the variable.
 */
function offlineSpawnOptions(invocation: CommandInvocation) {
    const options = invocationSpawnOptions(invocation);
    return { ...options, env: { ...(options.env ?? process.env), PI_OFFLINE: "1" } };
}

/** The first Pi release that installs nothing under `PI_OFFLINE`. */
export const PI_OFFLINE_SINCE = "0.55.1";

/** The names under which Pi was published to the npm registry. */
const PI_HOST_PACKAGES: readonly unknown[] = [
    "@earendil-works/pi-coding-agent",
    "@mariozechner/pi-coding-agent",
];

/** The version of the Pi package that `piPath` leads into, or `null` where it leads into none. */
function installedPiVersion(piPath: string): string | null {
    let dir: string;
    try {
        dir = dirname(realpathSync(piPath));
    } catch {
        return null;
    }
    for (;;) {
        try {
            const manifest: unknown = JSON.parse(readRegularFileSync(join(dir, "package.json")));
            if (isRecord(manifest) && PI_HOST_PACKAGES.includes(manifest.name)) {
                return typeof manifest.version === "string" ? manifest.version : null;
            }
        } catch {
            // No manifest to read here, so the package can begin further up.
        }
        const parent = dirname(dir);
        if (parent === dir) return null;
        dir = parent;
    }
}

/**
 * Pi's own answer to `--version`, or `null` where it does not exit cleanly. A Pi whose package says that it
 * is older than {@link PI_OFFLINE_SINCE} installs what the settings name ahead of its answer, so it is not
 * started and the package's word stands. `start` narrows that further: `"known"` starts no launcher that
 * lies outside of Pi's package, as a version manager's shim does, and `"none"` starts nothing.
 *
 * Pi gets an empty agent directory for this. The settings of a project in the working directory stay in its
 * reach: from another directory a shim could start another Pi.
 */
export function getPiVersion(
    piPath: string,
    start: "any" | "known" | "none" = "any",
    timeout = 10_000,
): string | null {
    const installed = installedPiVersion(piPath);
    const old = installed !== null && compareVersionStrings(installed, PI_OFFLINE_SINCE) < 0;
    if (old || start === "none" || (start === "known" && installed === null)) return installed;
    let agentDir: string | undefined;
    try {
        agentDir = mkdtempSync(join(tmpdir(), "eidnara-pi-version-"));
        const invocation = getPiCommandInvocation(piPath, ["--version"]);
        const options = offlineSpawnOptions(invocation);
        const result = spawnSync(invocation.command, invocation.args, {
            encoding: "utf-8",
            timeout,
            ...options,
            env: { ...options.env, PI_CODING_AGENT_DIR: agentDir },
        });
        // A failing executable can print a dependency's version to stderr;
        // only a clean exit's output is a Pi version.
        if (result.error || result.status !== 0) return null;
        const stdout = result.stdout?.trim();
        if (stdout) return stdout;
        const stderr = result.stderr?.trim();
        if (stderr) return stderr;
        return null;
    } catch {
        return null;
    } finally {
        if (agentDir !== undefined) removeQuietly(agentDir);
    }
}

/** What stays of a directory for one question does no harm. */
function removeQuietly(dir: string): void {
    try {
        rmSync(dir, { recursive: true, force: true });
    } catch {
        // A child that outlived its time can still write there.
    }
}

export function runPiCommand(piPath: string, args: string[], timeout = 20_000): string | null {
    try {
        const invocation = getPiCommandInvocation(piPath, args);
        return execFileSync(invocation.command, invocation.args, {
            encoding: "utf-8",
            stdio: ["ignore", "pipe", "ignore"],
            timeout,
            ...offlineSpawnOptions(invocation),
        }).trim();
    } catch {
        return null;
    }
}

function stripAnsi(text: string): string {
    return text.replace(new RegExp(`${String.fromCharCode(27)}\\[[0-9;]*m`, "g"), "");
}

const PROVIDER_TOKEN = /^[a-z0-9][a-z0-9._-]*$/i;
// A leading `@` admits scoped model identifiers such as `@modal/qwen/model-v1`.
const MODEL_TOKEN = /^[a-z0-9@][a-z0-9._:/@-]*$/i;
const SIZE_TOKEN = /^(?:\d+(?:\.\d+)?[kmgt]?|-)$/i;
const CAPABILITY_TOKEN = /^(?:yes|no|true|false|-)$/i;

export function parseModelListOutput(output: string): string[] {
    const models = new Set<string>();
    let sawHeader = false;

    for (const rawLine of stripAnsi(output).split(/\r?\n/)) {
        const line = rawLine.trim();
        if (!line) continue;
        const cols = line.split(/\s+/);
        const lower = cols.map((column) => column.toLowerCase());

        if (
            lower[0] === "provider" &&
            lower[1] === "model" &&
            lower.some((column) => column.startsWith("context"))
        ) {
            sawHeader = true;
            continue;
        }
        if (!sawHeader || cols.length < 6) continue;

        const provider = cols[0] ?? "";
        const model = cols[1] ?? "";
        const metadata = cols.slice(-4);
        if (
            PROVIDER_TOKEN.test(provider) &&
            MODEL_TOKEN.test(model) &&
            SIZE_TOKEN.test(metadata[0] ?? "") &&
            SIZE_TOKEN.test(metadata[1] ?? "") &&
            CAPABILITY_TOKEN.test(metadata[2] ?? "") &&
            CAPABILITY_TOKEN.test(metadata[3] ?? "")
        ) {
            models.add(`${provider}/${model}`);
        }
    }
    return [...models];
}

/** The probe order avoids starting a second process when `--list-models` returns models. */
const MODEL_LIST_PROBES: readonly string[][] = [["--list-models"], ["models", "list"]];

export function getAvailableModels(piPath: string): string[] {
    for (const args of MODEL_LIST_PROBES) {
        const output = runPiCommand(piPath, args);
        if (!output) continue;
        const models = parseModelListOutput(output);
        if (models.length > 0) return models;
    }
    return [];
}

/**
 * The lowest Pi release the CLI certifies. It is the floor of the
 * `@earendil-works/pi-coding-agent` peer range that `@eidnara/pi` declares;
 * `pi-helpers.test.ts` fails when the two drift apart.
 */
export const PI_MINIMUM_VERSION = "1.8.0";
