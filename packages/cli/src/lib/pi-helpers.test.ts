import { afterEach, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { childPathWithLauncherDir } from "./command-invocation";
import {
    eidnaraPiPackageEntries,
    eidnaraPiPackageEntry,
    getAvailableModels,
    getPiCommandInvocation,
    getPiFallbackCandidates,
    getPiVersion,
    installedPiPackage,
    PI_MINIMUM_VERSION,
    parseModelListOutput,
    registeredPiPackage,
} from "./pi-helpers";

// Executable shell stubs require POSIX.
const isPosix = process.platform !== "win32";
const originalComSpec = process.env.ComSpec;
const tempDirs: string[] = [];

afterEach(() => {
    if (originalComSpec === undefined) delete process.env.ComSpec;
    else process.env.ComSpec = originalComSpec;
    for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

function fakePi(body: string): string {
    const dir = mkdtempSync(join(tmpdir(), "eidnara-pi-bin-"));
    tempDirs.push(dir);
    const bin = join(dir, "pi");
    writeFileSync(bin, `#!/bin/sh\n${body}\n`);
    chmodSync(bin, 0o755);
    return bin;
}

const HEADER = "provider      model                context  max-out  thinking  images";

describe("parseModelListOutput", () => {
    it("parses validated rows below the models table header", () => {
        const output = [
            HEADER,
            "anthropic     claude-fable-5       1M       128K     yes       yes",
            "openai-codex  gpt-5.5              400K     128K     yes       yes",
            "opencode-go   kimi-k2.6            262.1K   65.5K    yes       yes",
        ].join("\n");
        expect(parseModelListOutput(output)).toEqual([
            "anthropic/claude-fable-5",
            "openai-codex/gpt-5.5",
            "opencode-go/kimi-k2.6",
        ]);
    });

    it("allows provider-qualified and scoped model ids in the model column", () => {
        const output = [
            HEADER,
            "openrouter anthropic/claude-sonnet-4 200K 64K yes no",
            "modal @modal/qwen/model-v1 128K 32K no no",
        ].join("\n");
        expect(parseModelListOutput(output)).toEqual([
            "openrouter/anthropic/claude-sonnet-4",
            "modal/@modal/qwen/model-v1",
        ]);
    });

    it("ignores headings, prose, and rows before a recognized header", () => {
        const output = [
            "Available models:",
            "anthropic claude-fake 1M 128K yes yes",
            HEADER,
            "Documentation is available online now",
            "anthropic claude-real 1M 128K yes yes",
        ].join("\n");
        expect(parseModelListOutput(output)).toEqual(["anthropic/claude-real"]);
    });

    it("requires the expected metadata columns", () => {
        const output = [
            HEADER,
            "anthropic claude-prose words that look plausible here",
            "anthropic claude-real 1M 128K yes no",
        ].join("\n");
        expect(parseModelListOutput(output)).toEqual(["anthropic/claude-real"]);
    });

    it("dedupes rows and strips ANSI color codes", () => {
        const esc = String.fromCharCode(27);
        const output = [
            HEADER,
            `${esc}[32manthropic${esc}[0m claude-opus-4-8 1M 128K yes yes`,
            "anthropic claude-opus-4-8 1M 128K yes yes",
        ].join("\n");
        expect(parseModelListOutput(output)).toEqual(["anthropic/claude-opus-4-8"]);
    });
});

describe("Pi fallback discovery", () => {
    it("probes the installer directory, then Bun and ~/.local launchers on POSIX", () => {
        const home = "/virt/home";
        expect(getPiFallbackCandidates("linux", home)).toEqual([
            join(home, ".pi", "bin", "pi"),
            join(home, ".bun", "bin", "pi"),
            join(home, ".local", "bin", "pi"),
            "/usr/local/bin/pi",
            "/opt/homebrew/bin/pi",
        ]);
    });

    it("probes the installer directory, then npm and Bun launchers on Windows", () => {
        const home = "C:\\Users\\fox";
        const appData = "C:\\Users\\fox\\AppData\\Roaming";
        expect(getPiFallbackCandidates("win32", home, appData)).toEqual([
            join(home, ".pi", "bin", "pi.cmd"),
            join(appData, "npm", "pi.cmd"),
            join(appData, "npm", "pi.exe"),
            join(home, ".bun", "bin", "pi.exe"),
            join(home, ".bun", "bin", "pi.cmd"),
        ]);
    });

    it("probes only the system launchers when no home directory resolves", () => {
        expect(getPiFallbackCandidates("linux", undefined)).toEqual([
            "/usr/local/bin/pi",
            "/opt/homebrew/bin/pi",
        ]);
        expect(getPiFallbackCandidates("win32", undefined)).toEqual([]);
        const appData = "C:\\Users\\fox\\AppData\\Roaming";
        expect(getPiFallbackCandidates("win32", undefined, appData)).toEqual([
            join(appData, "npm", "pi.cmd"),
            join(appData, "npm", "pi.exe"),
        ]);
    });
});

describe("Pi command execution", () => {
    it("routes cmd shims through ComSpec as one quoted command", () => {
        process.env.ComSpec = "custom-cmd.exe";
        const shim = "C:\\Users\\John Doe\\AppData\\Roaming\\npm\\pi.cmd";

        expect(getPiCommandInvocation(shim, ["--version"])).toEqual({
            command: "custom-cmd.exe",
            args: ["/d", "/s", "/v:off", "/c", '""%EIDNARA_PI_BINARY%" "--version""'],
            env: { PATH: childPathWithLauncherDir(shim), EIDNARA_PI_BINARY: shim },
            windowsVerbatimArguments: true,
        });
    });

    it.if(isPosix)(
        "runs a cmd shim through a stand-in ComSpec and parses its output",
        () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara pi command "));
            tempDirs.push(root);
            const comSpec = join(root, "fake-cmd");
            writeFileSync(
                comSpec,
                `#!/bin/sh\ncase "$5" in\n  *--version*) printf '0.75.1\\n' ;;\n  *) printf '${HEADER}\\nanthropic claude-fable-5 1M 128K yes yes\\n' ;;\nesac\n`,
            );
            chmodSync(comSpec, 0o755);
            process.env.ComSpec = comSpec;
            const shim = join(root, "pi.cmd");

            expect(getPiVersion(shim)).toBe("0.75.1");
            expect(getAvailableModels(shim)).toEqual(["anthropic/claude-fable-5"]);
        },
        30_000,
    );

    it("invokes a POSIX binary directly with its directory on the child PATH", () => {
        expect(getPiCommandInvocation("/usr/local/bin/pi", ["--version"])).toEqual({
            command: "/usr/local/bin/pi",
            args: ["--version"],
            env: { PATH: childPathWithLauncherDir("/usr/local/bin/pi") },
        });
    });
});

describe.if(isPosix)("getPiVersion", () => {
    it("returns null when the probe exits nonzero, even with stderr output", () => {
        const pi = fakePi('echo "pi: unknown option --version" >&2; exit 2');
        expect(getPiVersion(pi)).toBeNull();
    });

    it("returns null when the probe times out after writing to stderr", () => {
        const pi = fakePi('echo "starting" >&2; sleep 5');
        const started = performance.now();
        expect(getPiVersion(pi, "any", 200)).toBeNull();
        expect(performance.now() - started).toBeLessThan(3_000);
    });

    it("accepts stderr output after a clean exit", () => {
        const pi = fakePi('echo "0.80.0" >&2');
        expect(getPiVersion(pi)).toBe("0.80.0");
    });

    /** A launcher that is a link into a Pi package of `version`, as npm installs it. */
    function installedPi(version: string, body: string, name = "@earendil-works/pi-coding-agent") {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-installed-"));
        tempDirs.push(root);
        const dir = join(root, "node_modules", name);
        mkdirSync(join(dir, "dist"), { recursive: true });
        writeFileSync(join(dir, "package.json"), JSON.stringify({ name, version }));
        const cli = join(dir, "dist", "cli.js");
        const started = join(root, "started");
        writeFileSync(cli, `#!/bin/sh\ntouch "${started}"\n${body}\n`);
        chmodSync(cli, 0o755);
        const launcher = join(root, "pi");
        symlinkSync(cli, launcher);
        return { launcher, wasStarted: () => existsSync(started) };
    }

    it("goes by the package of a Pi that is older than 0.55.1, and does not start it", () => {
        for (const name of ["@earendil-works/pi-coding-agent", "@mariozechner/pi-coding-agent"]) {
            const { launcher, wasStarted } = installedPi("0.55.0", "echo 9.9.9", name);

            expect(getPiVersion(launcher)).toBe("0.55.0");
            expect(wasStarted()).toBe(false);
        }
    });

    it("asks a newer Pi itself, so one that cannot run has no version", () => {
        for (const version of ["0.55.1", "1.10.0"]) {
            const broken = installedPi(version, `echo ${version}; exit 1`);
            expect(getPiVersion(broken.launcher)).toBeNull();
            expect(broken.wasStarted()).toBe(true);

            const answers = installedPi(version, "echo 1.10.1");
            expect(getPiVersion(answers.launcher, "known")).toBe("1.10.1");
        }
    });

    it("starts nothing for `none`, and for `known` no launcher outside of Pi's package", () => {
        const { launcher, wasStarted } = installedPi("1.10.0", "echo 1.10.0");
        expect(getPiVersion(launcher, "none")).toBe("1.10.0");
        expect(wasStarted()).toBe(false);

        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-shim-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const shim = fakePi(`echo called >> "${log}"\necho 1.10.0`);
        for (const start of ["none", "known"] as const) {
            expect(getPiVersion(shim, start)).toBeNull();
        }
        expect(existsSync(log)).toBe(false);
        expect(getPiVersion(shim)).toBe("1.10.0");
        expect(existsSync(log)).toBe(true);
    });

    it("asks a launcher outside Pi's package with an agent directory that is empty, and removes that", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-shim-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const pi = fakePi(
            `echo "$PI_CODING_AGENT_DIR" >> "${log}"\nls -A "$PI_CODING_AGENT_DIR" >> "${log}"\necho 0.55.0`,
        );
        const previous = process.env.PI_CODING_AGENT_DIR;
        process.env.PI_CODING_AGENT_DIR = root;
        try {
            expect(getPiVersion(pi)).toBe("0.55.0");
        } finally {
            if (previous === undefined) delete process.env.PI_CODING_AGENT_DIR;
            else process.env.PI_CODING_AGENT_DIR = previous;
        }
        const [agentDir, ...held] = readFileSync(log, "utf-8").trim().split("\n");
        expect(agentDir).not.toBe(root);
        expect(held).toEqual([]);
        expect(existsSync(agentDir)).toBe(false);
    });
});

describe("getAvailableModels", () => {
    it("returns [] when pi output parses to no models (no static fallback)", () => {
        const piPath = process.platform === "win32" ? "where" : "true";
        expect(getAvailableModels(piPath)).toEqual([]);
    });

    it.if(isPosix)("does not run the compatibility probe when --list-models succeeds", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-models-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const pi = fakePi(
            `echo "$*" >> "${log}"\nif [ "$1" = "--list-models" ]; then printf '${HEADER}\\nanthropic claude-fable-5 1M 128K yes yes\\n'; fi`,
        );

        expect(getAvailableModels(pi)).toEqual(["anthropic/claude-fable-5"]);
        expect(readFileSync(log, "utf-8").trim().split("\n")).toEqual(["--list-models"]);
    });

    it.if(isPosix)("falls back to `models list` when --list-models yields nothing", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-models-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const pi = fakePi(
            `echo "$*" >> "${log}"\nif [ "$1" = "models" ]; then printf '${HEADER}\\nanthropic claude-fable-5 1M 128K yes yes\\n'; fi`,
        );

        expect(getAvailableModels(pi)).toEqual(["anthropic/claude-fable-5"]);
        expect(readFileSync(log, "utf-8").trim().split("\n")).toEqual([
            "--list-models",
            "models list",
        ]);
    });

    it.if(isPosix)("starts Pi offline for every probe, whatever the environment says", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-offline-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const pi = fakePi(`echo "$PI_OFFLINE $*" >> "${log}"\necho 1.10.0`);
        const previous = process.env.PI_OFFLINE;
        process.env.PI_OFFLINE = "0";
        try {
            expect(getPiVersion(pi)).toBe("1.10.0");
            expect(getAvailableModels(pi)).toEqual([]);
        } finally {
            if (previous === undefined) delete process.env.PI_OFFLINE;
            else process.env.PI_OFFLINE = previous;
        }
        expect(readFileSync(log, "utf-8").trim().split("\n")).toEqual([
            "1 --version",
            "1 --list-models",
            "1 models list",
        ]);
    });
});

describe("eidnaraPiPackageEntry", () => {
    const stateOf = (entry: unknown, baseDir: string) =>
        eidnaraPiPackageEntry(entry, baseDir)?.state;

    function checkoutOf(name: string): { root: string; dir: string } {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-entry-"));
        tempDirs.push(root);
        const dir = join(root, "checkout");
        mkdirSync(dir, { recursive: true });
        writeFileSync(join(dir, "package.json"), JSON.stringify({ name }));
        return { root, dir };
    }

    it("takes a bare or pinned npm spec, in the object form too, for one that Pi cannot load", () => {
        expect(stateOf("npm:@eidnara/pi", "/base")).toBe("unpublished");
        expect(stateOf("npm:@eidnara/pi@0.36.0", "/base")).toBe("unpublished");
        expect(stateOf({ source: "npm:@eidnara/pi" }, "/base")).toBe("unpublished");
        expect(eidnaraPiPackageEntry("npm:@eidnara/pi-theme", "/base")).toBeNull();
        expect(eidnaraPiPackageEntry("npm:other-pi-extension", "/base")).toBeNull();
    });

    it("takes a local checkout for one that loads, by its package name, resolving relative paths against the base", () => {
        const { root, dir } = checkoutOf("@eidnara/pi");
        expect(stateOf(dir, "/elsewhere")).toBe("loads");
        expect(stateOf("./checkout", root)).toBe("loads");
        expect(stateOf(pathToFileURL(dir).href, "/elsewhere")).toBe("loads");
        expect(stateOf({ source: dir }, "/elsewhere")).toBe("loads");
    });

    it("expands a home-relative entry written with either separator", () => {
        const { root } = checkoutOf("@eidnara/pi");
        const previousHome = process.env.HOME;
        process.env.HOME = root;
        try {
            expect(stateOf("~/checkout", "/elsewhere")).toBe("loads");
            expect(stateOf("~\\checkout", "/elsewhere")).toBe("loads");
        } finally {
            if (previousHome === undefined) delete process.env.HOME;
            else process.env.HOME = previousHome;
        }
    });

    it("names the directory an entry points at when it is gone, and only an install's own path", () => {
        const { root } = checkoutOf("eidnara-theme");
        const agentDir = join(root, ".pi", "agent");
        const entry = "../../eidnara-install/node_modules/@eidnara/pi";
        const where = join(root, "eidnara-install", "node_modules", "@eidnara", "pi");
        expect(eidnaraPiPackageEntry(entry, agentDir)).toEqual({
            state: "gone",
            where,
            filtered: false,
        });
        // A directory that is there and holds another package is not ours to replace.
        mkdirSync(where, { recursive: true });
        expect(eidnaraPiPackageEntry(entry, agentDir)).toBeNull();
    });

    it("takes an install that is gone for the same one with and without a last slash", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-entry-"));
        tempDirs.push(root);
        const where = join(root, "node_modules", "@eidnara", "pi");
        const previousHome = process.env.HOME;
        process.env.HOME = root;
        try {
            for (const entry of [
                where,
                "node_modules/@eidnara/pi",
                "~/node_modules/@eidnara/pi",
                pathToFileURL(where).href,
            ]) {
                for (const source of [entry, `${entry}/`]) {
                    expect(eidnaraPiPackageEntry({ source }, root)).toEqual({
                        state: "gone",
                        where,
                        filtered: false,
                    });
                }
            }
        } finally {
            if (previousHome === undefined) delete process.env.HOME;
            else process.env.HOME = previousHome;
        }
    });

    it.if(isPosix && process.getuid?.() !== 0)(
        "tells an install or a checkout that it may not look up from one that is gone",
        () => {
            for (const path of ["node_modules/@eidnara/pi", "repo/packages/pi-plugin"]) {
                const root = mkdtempSync(join(tmpdir(), "eidnara-pi-entry-"));
                tempDirs.push(root);
                const where = join(root, path);
                const manifest = join(where, "package.json");
                mkdirSync(where, { recursive: true });
                writeFileSync(manifest, JSON.stringify({ name: "@eidnara/pi" }));
                const above = join(root, dirname(path));
                // The refusal can stand above the directory, at it, or at the manifest alone.
                for (const closed of [above, where, manifest]) {
                    chmodSync(closed, 0o000);
                    try {
                        if (closed !== above) expect(statSync(where).isDirectory()).toBe(true);
                        expect(() => readFileSync(manifest)).toThrow("EACCES");
                        expect(eidnaraPiPackageEntry(where, root)).toEqual({
                            state: "unclear",
                            where,
                            filtered: false,
                            problem: "cannot be looked up (EACCES)",
                            remedy: "Make it readable",
                        });
                    } finally {
                        chmodSync(closed, 0o755);
                    }
                }
                expect(eidnaraPiPackageEntry(where, root)?.state).toBe("loads");
                // A file in the way of the path is as good as an absent directory.
                rmSync(above, { recursive: true });
                writeFileSync(above, "");
                const gone = path.endsWith("@eidnara/pi") ? "gone" : "unclear";
                expect(eidnaraPiPackageEntry(where, root)?.state).toBe(gone);
            }
        },
    );

    it("does not say of a checkout's path that is gone whose it was", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-entry-"));
        tempDirs.push(root);
        const where = join(root, "packages", "pi-plugin");
        expect(eidnaraPiPackageEntry({ source: where, extensions: [] }, root)).toEqual({
            state: "unclear",
            where,
            filtered: true,
            problem: "is not there and may have been Eidnara's",
            remedy: "Correct its path",
        });
        // The directory is there, so it speaks for itself.
        mkdirSync(where, { recursive: true });
        expect(eidnaraPiPackageEntry(where, root)).toBeNull();
        writeFileSync(join(where, "package.json"), JSON.stringify({ name: "another-plugin" }));
        expect(eidnaraPiPackageEntry(where, root)).toBeNull();
    });

    it("reads the filters of an entry as Pi does", () => {
        const { dir } = checkoutOf("@eidnara/pi");
        const declares = (extensions: string[]) =>
            writeFileSync(
                join(dir, "package.json"),
                JSON.stringify({ name: "@eidnara/pi", pi: { extensions } }),
            );
        declares(["./dist/index.js"]);
        const on = "+dist/index.js";
        const off = "-dist/index.js";
        for (const [filters, state, filtered] of [
            [{}, "loads", false],
            [{ label: "old", autoload: true }, "loads", false],
            [{ skills: [] }, "loads", true],
            [{ extensions: [] }, "off", true],
            // `pi config` writes the first of these; the path counts in each form that Pi takes.
            [{ extensions: [off] }, "off", true],
            [{ extensions: ["-./dist/index.js"] }, "off", true],
            [{ extensions: [`-${join(dir, "dist", "index.js")}`] }, "off", true],
            [{ extensions: [off, on, "dist/*.js"] }, "off", true],
            [{ extensions: ["-dist/other.js"] }, "loads", true],
            [{ extensions: ["!dist/index.js"] }, "loads", true],
            [{ extensions: ["dist/index.js"] }, "loads", true],
            [{ autoload: false }, "off", true],
            [{ autoload: false, skills: ["one"] }, "off", true],
            [{ autoload: false, extensions: [] }, "off", true],
            [{ autoload: false, extensions: ["!dist/other.js", off] }, "off", true],
            [{ autoload: false, extensions: [on] }, "loads", true],
            [{ autoload: false, extensions: ["dist/*.js"] }, "loads", true],
            // With `autoload: false` the last pattern that names the file decides.
            [{ autoload: false, extensions: [on, off] }, "off", true],
            [{ autoload: false, extensions: [off, on] }, "loads", true],
        ] as const) {
            expect(eidnaraPiPackageEntry({ source: dir, ...filters }, "/elsewhere")).toEqual({
                state,
                where: dir,
                filtered,
            });
        }

        // The package is off only when each of its extensions is.
        declares(["./dist/index.js", "./dist/second.js"]);
        const both = [off, "-dist/second.js"];
        expect(stateOf({ source: dir, extensions: [off] }, "/elsewhere")).toBe("loads");
        expect(stateOf({ source: dir, extensions: both }, "/elsewhere")).toBe("off");
    });

    it("passes over a later entry for a directory that an earlier one names, as Pi does", () => {
        const { root, dir } = checkoutOf("@eidnara/pi");
        const link = join(root, "link");
        symlinkSync(dir, link);
        const off = { source: dir, extensions: [] };
        const states = (packages: unknown[]) =>
            eidnaraPiPackageEntries(packages, root).map((entry) => entry?.state ?? null);

        expect(states([off, "npm:other", "./checkout/"])).toEqual(["off", null, "repeated"]);
        expect(states(["./checkout/", off])).toEqual(["loads", "repeated"]);
        // Pi compares the paths as they are written, so a link to the directory is another one.
        expect(states([off, link])).toEqual(["off", "loads"]);
        expect(states(["npm:@eidnara/pi", "npm:@eidnara/pi"])).toEqual([
            "unpublished",
            "unpublished",
        ]);
        expect(registeredPiPackage(eidnaraPiPackageEntries([off, link], root))?.where).toBe(link);
    });

    it("rejects local checkouts of other packages, git sources, and unknown shapes", () => {
        const { dir } = checkoutOf("eidnara-theme");
        expect(eidnaraPiPackageEntry(dir, "/elsewhere")).toBeNull();
        expect(eidnaraPiPackageEntry(join(dir, "missing"), "/elsewhere")).toBeNull();
        expect(eidnaraPiPackageEntry("git:github.com/ahrav/eidnara", "/base")).toBeNull();
        expect(eidnaraPiPackageEntry(42, "/base")).toBeNull();
        expect(eidnaraPiPackageEntry({ name: "@eidnara/pi" }, "/base")).toBeNull();
    });

    it.if(process.platform !== "win32")("rejects a FIFO manifest instead of blocking on it", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-entry-"));
        tempDirs.push(root);
        const dir = join(root, "checkout");
        mkdirSync(dir, { recursive: true });
        execFileSync("mkfifo", [join(dir, "package.json")]);
        const started = performance.now();
        expect(eidnaraPiPackageEntry("./checkout", root)).toBeNull();
        expect(performance.now() - started).toBeLessThan(2_000);
    });
});

describe("PI_MINIMUM_VERSION", () => {
    it("equals the floor of the pi-coding-agent peer range @eidnara/pi declares", () => {
        const manifest = JSON.parse(
            readFileSync(new URL("../../../pi-plugin/package.json", import.meta.url), "utf-8"),
        ) as { peerDependencies?: Record<string, string> };
        const range = manifest.peerDependencies?.["@earendil-works/pi-coding-agent"];

        expect(range).toBe(`^${PI_MINIMUM_VERSION}`);
    });
});

describe("installedPiPackage", () => {
    it("names the package an install or a checkout holds beside the CLI", () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-beside-")));
        tempDirs.push(root);
        const cli = join(root, "node_modules", "@eidnara", "cli");
        const pi = join(root, "node_modules", "@eidnara", "pi");
        for (const [dir, name] of [
            [cli, "@eidnara/cli"],
            [pi, "@eidnara/pi"],
        ] as const) {
            mkdirSync(dir, { recursive: true });
            writeFileSync(join(dir, "package.json"), JSON.stringify({ name }));
        }

        expect(installedPiPackage(pathToFileURL(join(cli, "dist", "index.js")).href)).toBe(pi);
        expect(eidnaraPiPackageEntry(installedPiPackage(), "/elsewhere")?.state).toBe("loads");
    });
});
