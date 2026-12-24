import { afterEach, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { childPathWithLauncherDir } from "./command-invocation";
import {
    eidnaraPiPackageEntry,
    getAvailableModels,
    getPiCommandInvocation,
    getPiFallbackCandidates,
    getPiVersion,
    installedPiPackage,
    PI_MINIMUM_VERSION,
    parseModelListOutput,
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
        expect(getPiVersion(pi, 200)).toBeNull();
        expect(performance.now() - started).toBeLessThan(3_000);
    });

    it("accepts stderr output after a clean exit", () => {
        const pi = fakePi('echo "0.80.0" >&2');
        expect(getPiVersion(pi)).toBe("0.80.0");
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
        expect(eidnaraPiPackageEntry(entry, agentDir)).toEqual({ state: "gone", where });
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
                    });
                }
            }
        } finally {
            if (previousHome === undefined) delete process.env.HOME;
            else process.env.HOME = previousHome;
        }
    });

    it.if(isPosix && process.getuid?.() !== 0)(
        "tells an install that it may not look up from one that is gone",
        () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara-pi-entry-"));
            tempDirs.push(root);
            const where = join(root, "node_modules", "@eidnara", "pi");
            mkdirSync(where, { recursive: true });
            writeFileSync(join(where, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
            const closed = join(root, "node_modules");
            chmodSync(closed, 0o000);
            try {
                expect(eidnaraPiPackageEntry(where, root)).toEqual({
                    state: "inaccessible",
                    where,
                    code: "EACCES",
                });
            } finally {
                chmodSync(closed, 0o755);
            }
            expect(eidnaraPiPackageEntry(where, root)?.state).toBe("loads");
            // A file in the way of the path is as good as an absent directory.
            rmSync(closed, { recursive: true });
            writeFileSync(closed, "");
            expect(eidnaraPiPackageEntry(where, root)?.state).toBe("gone");
        },
    );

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
