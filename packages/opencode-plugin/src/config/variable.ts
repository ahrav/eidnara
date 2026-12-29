import { isUtf8 } from "node:buffer";
import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, isAbsolute, relative, resolve, sep } from "node:path";

import { getLocation, type JSONPath } from "jsonc-parser";

import { stripJsoncComments } from "../shared/jsonc-parser";
import { readRegularFileBytesSync } from "../shared/regular-file";
import { MAX_CONFIG_TIER_BYTES } from "./config-paths";

/**
 * The environment's home takes precedence over the account database, so a harness or test can point every home-relative path at a scratch directory; Bun's `os.homedir()` does not re-read `HOME` after startup.
 */
function homeDir(): string {
    if (process.platform === "win32") {
        return process.env.USERPROFILE || process.env.HOME || homedir();
    }
    return followParents(process.env.HOME || homedir());
}

/**
 * `path` without its `..` segments. One that stands behind a link leads to the parent of the link's target, as for the
 * operating system and so for the daemon; `join`, `resolve` and Bun's `realpathSync` fold it ahead of the link, and the path
 * then names another directory. Any other is folded, and so is one that cannot be followed: nothing stands there, or the
 * name behind the link is no UTF-8, so that no string names it. No user's file is read under a configuration home with a
 * `..` that leads nowhere (`homeFault` in `config-paths.ts`).
 */
export function followParents(path: string): string {
    return path.split(/\/\.\.(?=\/|$)/).reduce((at, below) => {
        const [folded, real] = [resolve(`${at}/..`), resolve(realPathOrSelf(`${at}/`), "..")];
        const isFolded = realPathOrSelf(folded) === real || !existsSync(real);
        return resolve(isFolded ? folded : real, `.${below}`);
    });
}

export interface SubstituteInput {
    /** Raw config text before JSONC parsing. */
    text: string;
    /**
     * Resolves relative `{file:...}` references.
     * Pass `undefined` for virtual inputs.
     * When `configPath` is undefined, relative `{file:}` paths resolve against `cwd`.
     * Pass `configPath` when a backing file exists.
     */
    configPath?: string;
    /**
     * Project-level config files leave `{env:}` and `{file:}` tokens literal to prevent secret expansion.
     */
    isProjectConfig?: boolean;
}

export interface SubstituteFailure {
    /** The same text as the matching entry in `SubstituteResult.warnings`. */
    message: string;
    /**
     * The JSONC path of the value or key that held the token, read from the document before the
     * token was replaced, a file token in a key masked. `undefined` when the failure is not tied to one token.
     */
    path: JSONPath | undefined;
    /** Whether the token's file was refused since its bytes are not UTF-8. */
    isNotUtf8?: boolean;
}

export interface SubstituteResult {
    /* */
    text: string;
    /**
     * Warnings cover missing environment variables, unreadable files, tokens replaced with an empty string, and sensitive-path advisories.
     */
    warnings: string[];
    /**
     * The subset of `warnings` where a token was replaced with an empty string or left unresolved.
     * A sensitive-path advisory is not a failure: the file was read and inlined.
     */
    failures: SubstituteFailure[];
}

/** No token runs over the end of its string, so an unclosed one takes no other member with it. */
const ENV_PATTERN = /\{env:([^}"]+)\}/g;
const FILE_PATTERN = /\{file:([^}"]+)\}/g;
/** A file token whose path may embed complete `{env:...}` groups; `FILE_PATTERN` only needs to detect the token's presence. */
const NESTED_FILE_PATTERN = /\{file:((?:[^{}"]|\{(?!env:)|\{env:[^{}"]*\})+)\}/g;
const PLACEHOLDER_PATTERN = /\uE000eidnara:(\d+)\uE000/g;

/** `path.relative` applies the platform's separator and case rules, so a descendant is detected on Windows as well as POSIX. */
function isWithinDirectory(dir: string, candidate: string): boolean {
    const rel = relative(dir, candidate);
    return rel === "" || (rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel));
}

function realPathOrSelf(path: string): string {
    try {
        return realpathSync.native(path);
    } catch {
        return path;
    }
}

/** User-level configs warn, rather than block, when `{file:}` resolves under these directories. Each directory is compared by its spelled path and by its real path, so a home or credential directory that is itself a symlink still catches a candidate given by its real location. */
function sensitiveFilePathReason(resolvedPath: string): string | null {
    const home = homeDir();
    const sensitiveDirs: Array<{ dir: string; label: string }> = [
        { dir: resolve(home, ".ssh"), label: "SSH keys" },
        { dir: resolve(home, ".aws"), label: "AWS credentials" },
        { dir: resolve(home, ".gnupg"), label: "GnuPG keyring" },
        { dir: resolve(home, ".config", "gh"), label: "GitHub CLI auth" },
    ];
    for (const { dir, label } of sensitiveDirs) {
        if (isWithinDirectory(dir, resolvedPath)) return label;
        const realDir = realPathOrSelf(dir);
        if (realDir !== dir && isWithinDirectory(realDir, resolvedPath)) return label;
    }
    return null;
}

/**
 *
 *   - `{env:VAR}` → `process.env.VAR` (trimmed key), JSON-escaped for safe inlining, empty string when missing
 *   - `{file:~/path}` → contents of `~/path`, JSON-escaped for safe inlining
 * `{file:./rel}` and `{file:rel}` resolve against `dirname(configPath)`, or `cwd` when `configPath` is undefined.
 *   - `{file:/abs}` → resolved as absolute
 *
 * A file's target is a regular file of at most `MAX_CONFIG_TIER_BYTES` that holds UTF-8, or any bytes for a member of
 * `host`, a `model` and an `agent`. One that cannot be read as such a file reads as an empty string, also outside a string
 * of the tier. A missing file or variable leaves nothing in its token's place.
 *
 * Missing values produce warnings instead of errors.
 *
 */
export function substituteConfigVariables(input: SubstituteInput): SubstituteResult {
    const warnings: string[] = [];
    const failures: SubstituteFailure[] = [];
    // A token's path is read from the text being scanned, a file token's with no file token's braces in it; placeholders from an
    // earlier pass are ordinary string tokens, so the structure is unchanged.
    let tokenPath: JSONPath | undefined;
    const fail = (message: string, isNotUtf8?: boolean): void => {
        warnings.push(message);
        failures.push({ message, path: tokenPath, isNotUtf8 });
    };
    let text = input.text;

    if (input.isProjectConfig) {
        // Scan comment-stripped text so a documented token in a `//` or `/* */`
        // comment does not raise the security warning; the returned text stays
        // unchanged.
        const scanText = stripJsoncComments(text);
        const hasEnvTokens = ENV_PATTERN.test(scanText);
        const hasFileTokens = FILE_PATTERN.test(scanText);
        ENV_PATTERN.lastIndex = 0;
        FILE_PATTERN.lastIndex = 0;
        if (hasEnvTokens || hasFileTokens) {
            const tokenTypes = [
                hasEnvTokens ? "{env:}" : undefined,
                hasFileTokens ? "{file:}" : undefined,
            ]
                .filter(Boolean)
                .join(" and ");
            fail(
                `Project-level config no longer supports ${tokenTypes} tokens for security reasons; leaving tokens literal. Move secret expansion to user-level config.`,
            );
        }
        return { text, warnings, failures };
    }

    // Strip JSONC comments before substitution to prevent tokens in comments from triggering environment or file reads.
    text = stripJsoncComments(text);

    // Substituted values go in as placeholders and come back out in one final pass, so replacement text is never rescanned: an environment value that spells `{file:...}` stays a value, and file contents that spell `{env:...}` stay contents. The delimiter is a private-use code point.
    const substitutions: string[] = [];
    const placeholder = (value: string): string => {
        substitutions.push(value);
        return `\uE000eidnara:${substitutions.length - 1}\uE000`;
    };

    const envValue = (rawName: string): string | undefined => {
        const varName = rawName.trim();
        const value = varName ? process.env[varName] : undefined;
        if (value === undefined || value === "") {
            fail(
                `Environment variable ${varName} is not set (referenced via {env:${varName}}); using empty string`,
            );
            return undefined;
        }
        return value;
    };

    const configDir = input.configPath ? dirname(input.configPath) : process.cwd();

    // The reader of a token's place would take the braces of an earlier token for the object's own, so it reads none of them.
    const places = text.replace(NESTED_FILE_PATTERN, (token) => "1".repeat(token.length));

    // A file token's path may embed `{env:...}` groups, and each group's value is a raw path fragment that may itself contain `}`; matching the groups as units keeps such a value from ending the token early.
    text = text.replace(
        NESTED_FILE_PATTERN,
        (token, rawPath: string, index: number, source: string) => {
            const lineStart = source.lastIndexOf("\n", index - 1) + 1;
            const prefix = source.slice(lineStart, index).trimStart();
            if (prefix.startsWith("//")) return token;
            tokenPath = getLocation(places, index).path;

            // A missing fragment must not leave a shorter path that names some other existing file (`{file:{env:DIR}/secret}` with `DIR` unset would read `/secret`), so the whole token yields the empty string the env warning already announced.
            let nestedEnvMissing = false;
            let nestedEnvExpanded = false;
            let filePath = rawPath
                .replace(ENV_PATTERN, (_, rawName: string) => {
                    const value = envValue(rawName);
                    if (value === undefined) nestedEnvMissing = true;
                    else nestedEnvExpanded = true;
                    return value ?? "";
                })
                .trim();
            if (nestedEnvMissing) return "";
            if (filePath.startsWith("~/")) {
                filePath = resolve(homeDir(), filePath.slice(2));
            } else if (!isAbsolute(filePath)) {
                filePath = resolve(configDir, filePath);
            }
            // `token` is the literal text, so it names the `{env:...}` group rather than its value; the
            // resolved path carries that value and is withheld from every warning about this token.
            const shownPath = nestedEnvExpanded
                ? "path withheld: it contains an {env:} expansion"
                : filePath;

            // Inlining a sensitive file exposes its contents in the substituted config. The spelled path is classified before the existence check so the warning fires whether or not the file is there.
            const warnSensitive = (reason: string, target: string): void => {
                warnings.push(
                    `${token} resolves to a sensitive path (${reason}: ${target}); ` +
                        "inlining its contents into config — make sure this is intentional.",
                );
            };
            const spelledReason = sensitiveFilePathReason(filePath);
            if (spelledReason) warnSensitive(spelledReason, shownPath);

            if (!existsSync(filePath)) {
                fail(`File not found for ${token} (resolved to ${shownPath}); using empty string`);
                return "";
            }

            // The read follows symlinks, so an existing file's real path is classified too; a link elsewhere into a credential directory is still a credential read.
            if (!spelledReason) {
                const realPath = realPathOrSelf(filePath);
                const realReason = realPath === filePath ? null : sensitiveFilePathReason(realPath);
                if (realReason) {
                    warnSensitive(
                        realReason,
                        nestedEnvExpanded ? shownPath : `${filePath} -> ${realPath}`,
                    );
                }
            }

            let contents: string;
            let isNotUtf8: boolean | undefined;
            try {
                const bytes = readRegularFileBytesSync(filePath, MAX_CONFIG_TIER_BYTES);
                // A byte that is not UTF-8 would read as U+FFFD, and two names that differ in such bytes as one. A daemon, a
                // `model` or an `agent` that is named so keeps the text: with none, the user's messages would go to another.
                const isAddress =
                    tokenPath[0] === "host" || /^(model|agent)$/.test(`${tokenPath.at(-1)}`);
                isNotUtf8 = !isAddress && !isUtf8(bytes);
                if (isNotUtf8) throw new Error(`the file is not UTF-8: ${filePath}`);
                contents = bytes.toString("utf8").trim();
            } catch (error) {
                const { code, message } = error as NodeJS.ErrnoException;
                // The reader and the check above end their own messages with the path. Node embeds the path in `message`; an expanded token keeps only `code` of such an error.
                const own = `: ${filePath}`;
                const reason = message.endsWith(own)
                    ? message.slice(0, -own.length)
                    : nestedEnvExpanded
                      ? (code ?? "read error")
                      : message;
                fail(
                    `Failed to read file for ${token} (${shownPath}): ${reason}; using empty string`,
                    isNotUtf8,
                );
                // Outside a string nothing would stand in the token's place, and the whole tier would be refused as no JSONC. A
                // string ends on its line, so an odd number of quotes ahead of the token there says that it stands in one.
                return prefix.replace(/\\./g, "").split('"').length % 2 === 0 ? "" : '""';
            }

            if (contents === "") {
                fail(`File for ${token} (${shownPath}) is empty; using empty string`);
                return "";
            }

            // JSON-escape substitutions so quotes, backslashes, and line breaks survive JSONC parsing.
            // `slice(1, -1)` removes `JSON.stringify`'s outer quotes so the substitution remains inside the caller's string literal.
            return placeholder(JSON.stringify(contents).slice(1, -1));
        },
    );

    text = text.replace(ENV_PATTERN, (_, rawName: string, index: number, source: string) => {
        tokenPath = getLocation(source, index).path;
        const value = envValue(rawName);
        return value === undefined ? "" : placeholder(JSON.stringify(value).slice(1, -1));
    });

    text = text.replace(
        PLACEHOLDER_PATTERN,
        (_, index: string) => substitutions[Number(index)] ?? "",
    );
    return { text, warnings, failures };
}
