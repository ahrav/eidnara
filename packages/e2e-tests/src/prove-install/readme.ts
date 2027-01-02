/**
 * The commands that the README gives a person who installs, taken out of its text as they stand there. Only the commands
 * that are known here are taken: another one, one more or one less is an error that names it, and nothing of it is run.
 */

import { Red } from "./report";

export interface Readme {
    /** The check of the loaded files. The README of `eidnara-2026.12.29` names none: that release's own page does. */
    readonly check: string;
    /** The `package.json` of the install directory on this machine, with `T` for the directory of the tarballs. */
    readonly manifest: string;
    /** `npm install`. */
    readonly install: string;
    /** The `export` line that puts the install's commands on the `PATH`. */
    readonly onPath: string;
    /** The lines that register Eidnara in Pi, in order. */
    readonly pi: readonly string[];
    /** OpenCode by npm, and Eidnara in it. */
    readonly openCode: readonly string[];
    /** The command that tells two builds apart, and whether the release's `SHA256SUMS` has the line that it prints. */
    readonly build: { readonly command: string; readonly isSummed: boolean };
    readonly stop: string;
    readonly status: string;
    /** What an update takes away ahead of `npm install`. */
    readonly removes: readonly string[];
}

/** The README does not say what this proof knows, so a person who reads it would type something else. */
export class ReadmeError extends Red {}

const FENCED = /^```(\w*)\n([\s\S]*?)^```$/gm;
const PACKAGE = /^@eidnara\/[a-z\d-]+$/;
const TARBALL = /^file:T\/(eidnara-[a-z\d.-]+\.tgz)$/;

const CHECK = "sha256sum -c --ignore-missing SHA256SUMS";
/** The look at what npm installed. The README of `eidnara-2026.12.29` does not name it. */
export const LOOK = "ls node_modules/@eidnara";
const exactly = (line: string): RegExp => new RegExp(`^${line.replace(/[.$]/g, "\\$&")}$`);

const INSTALL = [
    // Without the option npm's audit asks the public registry for `@eidnara/opencode`, as up to eidnara-2026.12.29.
    /^npm install(?: --no-audit)?$/,
    // The releases up to eidnara-2026.12.29 have the install's commands first.
    /^export PATH="(?:\$PATH:\$PWD\/node_modules\/\.bin|\$PWD\/node_modules\/\.bin:\$PATH)"$/,
];
const PI = [
    /^pi install "\$PWD\/node_modules\/@eidnara\/pi"$/,
    /^eidnara doctor --harness pi --force$/,
    /^eidnara setup --harness pi$/,
];

function installSection(readme: string): string {
    const start = readme.indexOf("\n## Install\n");
    if (start < 0) throw new ReadmeError('the README has no section "Install"');
    const end = readme.indexOf("\n## ", start + 4);
    return readme.slice(start, end < 0 ? undefined : end);
}

/** The one block of `language` that holds `words`, line by line, without its comments. */
function block(section: string, language: string, words: string): string[] {
    const found = [...section.matchAll(FENCED)]
        .filter(([, of, body = ""]) => of === language && body.includes(words))
        .map(([, , body = ""]) =>
            body.split("\n").filter((line) => line !== "" && !line.startsWith("#")),
        );
    if (found.length !== 1)
        throw new ReadmeError(
            `the section "Install" has ${found.length} blocks of ${language} with ${words}, and not one`,
        );
    return found[0] as string[];
}

/** `lines`, where they are the `known` ones and no other. */
function asKnown(lines: string[], known: readonly RegExp[]): string[] {
    const other = lines.find((line, at) => !known[at]?.test(line));
    if (other !== undefined)
        throw new ReadmeError(
            `the README has the command \`${other}\`, which this proof does not know at its place`,
        );
    if (lines.length < known.length)
        throw new ReadmeError(
            `the README has no command behind \`${lines.at(-1)}\`, and this proof knows one more there`,
        );
    return lines;
}

interface Manifest {
    readonly name: unknown;
    readonly private: unknown;
    readonly dependencies: Record<string, string>;
    readonly overrides: Record<string, string>;
}

/** What a `package.json` gives each package. */
const given = ({ dependencies, overrides }: Manifest): Record<string, string> => ({
    ...dependencies,
    ...overrides,
});

/** A `package.json` that names packages of Eidnara alone, each by a tarball of the release. */
function manifestOf(text: string): Manifest {
    let manifest: Manifest;
    try {
        manifest = JSON.parse(text);
    } catch (error) {
        throw new ReadmeError(
            `the README's package.json is no JSON: ${error instanceof Error ? error.message : error}`,
        );
    }
    const { name: _name, private: _private, dependencies, overrides, ...more } = manifest;
    const packages = [dependencies, overrides].flatMap((each) => Object.entries(each ?? {}));
    const other =
        Object.keys(more)[0] ??
        packages.find(([name, from]) => !PACKAGE.test(name) || !TARBALL.test(String(from)))?.[0];
    if (other !== undefined)
        throw new ReadmeError(
            `the README's package.json has "${other}", which this proof does not know`,
        );
    return manifest;
}

/** The `package.json` in which `own`, the daemon's package of this machine, comes from its own tarball. */
function manifestFor(section: string, own: string): string {
    const tarball = `file:T/${own.slice(1).replace("/", "-")}-`;
    const found = [...section.matchAll(FENCED)]
        .filter(([, language, body]) => language === "json" && body?.includes('"overrides"'))
        .map(([, , body = ""]) => manifestOf(body))
        .filter((manifest) => given(manifest)[own]?.startsWith(tarball));
    if (found.length !== 1)
        throw new ReadmeError(
            `the section "Install" has ${found.length} files for a machine whose package is ${own}, and not one`,
        );
    return JSON.stringify(found[0], null, 2);
}

/** The commands of the README's section "Install" for the machine whose daemon package is `own`. */
export function readReadme(readme: string, own: string): Readme {
    const section = installSection(readme);
    const prose = section.replace(FENCED, "");
    const inText = (command: RegExp, what: string): string => {
        const found = [...prose.matchAll(/`([^`]+)`/g)]
            .map(([, text = ""]) => text.replace(/\s+/g, " "))
            .find((text) => command.test(text));
        if (found === undefined)
            throw new ReadmeError(`the section "Install" does not say how to ${what}`);
        return found;
    };
    const [install, onPath] = asKnown(block(section, "bash", "export PATH="), INSTALL);
    const removes = /remove `(node_modules)` and `(package-lock\.json)`/.exec(prose);
    if (removes === null)
        throw new ReadmeError('the section "Install" does not say what an update removes first');
    const hasCheck = [...section.matchAll(FENCED)].some(([, , body]) =>
        body?.includes("SHA256SUMS"),
    );
    return {
        check: hasCheck
            ? (asKnown(block(section, "bash", "SHA256SUMS"), [exactly(CHECK)])[0] as string)
            : CHECK,
        manifest: manifestFor(section, own),
        install: install as string,
        onPath: onPath as string,
        pi: asKnown(block(section, "bash", "pi install"), PI),
        openCode: [
            inText(/^npm install -g opencode-ai@\d+\.\d+\.\d+$/, "install OpenCode with npm"),
            inText(/^eidnara setup --harness opencode$/, "set Eidnara up in OpenCode"),
        ],
        build: {
            command: inText(
                /^sha256sum node_modules\/@eidnara\/host-linux-(?:x64|\*)-gnu\/payload-manifest\.json$/,
                "tell two builds apart",
            ),
            isSummed: /the line that it prints stands in the release's `SHA256SUMS`/.test(
                prose.replace(/\s+/g, " "),
            ),
        },
        stop: inText(/^eidnara daemon stop$/, "stop the daemon"),
        status: inText(/^eidnara daemon status$/, "see the daemon's state"),
        removes: removes.slice(1),
    };
}

/** The tarballs that the manifest names. */
export const tarballsOf = (manifest: string): string[] => [
    ...new Set(
        Object.values(given(JSON.parse(manifest))).map(
            (from) => (TARBALL.exec(from) as RegExpExecArray)[1] as string,
        ),
    ),
];
