import { execFileSync, spawnSync } from "node:child_process";
import { statSync } from "node:fs";

import { join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import {
    type CommandInvocation,
    getCommandInvocation,
    invocationSpawnOptions,
} from "./command-invocation";
import { findOnPath, isExecutableFile, packageManagerBinCandidates } from "./find-on-path";
import { installedPackageDir } from "./installed-package";
import { absoluteHomeDir, envFirstHomeDir } from "./paths";

export interface PiBinaryInfo {
    path: string;
    source: "path" | "home";
}

export const PI_PACKAGE_NAME = "@eidnara/pi";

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

export type PiPackageEntry =
    /** A directory that holds the package, which Pi loads. */
    | { state: "loads"; where: string }
    /** An npm source. The package is not published, so Pi does not load it. */
    | { state: "unpublished"; where: string }
    /** A directory that is not there. Pi passes over it without a word. */
    | { state: "gone"; where: string }
    /** An install's directory that the system refuses to look up, so nobody can say what it holds. */
    | { state: "inaccessible"; where: string; code: string };

/**
 * What Pi makes of an entry of `packages[]` that stands for `@eidnara/pi`, or `null` for an entry of
 * another package. `where` is the npm source or the resolved directory. A directory that is gone can
 * no longer name its package, so it counts by the path an install gives it.
 */
export function eidnaraPiPackageEntry(entry: unknown, baseDir: string): PiPackageEntry | null {
    const source = piPackageEntrySource(entry);
    if (source === null) return null;
    const trimmed = source.trim();
    if (trimmed.startsWith("npm:")) {
        const spec = trimmed.slice("npm:".length).trim();
        const name = /^(@?[^@]+(?:\/[^@]+)?)(?:@.+)?$/.exec(spec)?.[1];
        return name === PI_PACKAGE_NAME ? { state: "unpublished", where: trimmed } : null;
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
        const manifest = JSON.parse(readRegularFileSync(join(where, "package.json"))) as {
            name?: unknown;
        };
        return manifest.name === PI_PACKAGE_NAME ? { state: "loads", where } : null;
    } catch {
        return where.endsWith(join(sep, PI_PACKAGE_NAME)) ? unreadPackageEntry(where) : null;
    }
}

/** An install's path whose manifest cannot be read. `existsSync` answers false for a refused lookup too. */
function unreadPackageEntry(where: string): PiPackageEntry | null {
    try {
        statSync(where);
        return null;
    } catch (error) {
        const code = (error as NodeJS.ErrnoException).code ?? "unknown error";
        return code === "ENOENT" || code === "ENOTDIR"
            ? { state: "gone", where }
            : { state: "inaccessible", where, code };
    }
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
 * `npm:@eidnara/pi` among them.
 */
function offlineSpawnOptions(invocation: CommandInvocation) {
    const options = invocationSpawnOptions(invocation);
    return { ...options, env: { ...(options.env ?? process.env), PI_OFFLINE: "1" } };
}

export function getPiVersion(piPath: string, timeout = 10_000): string | null {
    try {
        const invocation = getPiCommandInvocation(piPath, ["--version"]);
        const result = spawnSync(invocation.command, invocation.args, {
            encoding: "utf-8",
            timeout,
            ...offlineSpawnOptions(invocation),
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
