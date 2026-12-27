import { afterEach, describe, expect, it } from "bun:test";
import { execFileSync, spawnSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { PI_INSTALLERS_LAUNCHER } from "./__tests__/pi-installer-launcher";
import { childPathWithLauncherDir } from "./command-invocation";
import {
    eidnaraPiPackageEntry,
    getAvailableModels,
    getPiCommandInvocation,
    getPiFallbackCandidates,
    getPiNodeVersion,
    getPiVersion,
    installedPiPackage,
    PI_MINIMUM_VERSION,
    parseModelListOutput,
    piBroughtItsNode,
    piEntrypoint,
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

/** The body of a program that ignores SIGTERM. Left alone for three seconds it writes `<itself>.ended` and tells a version. */
const STUBBORN =
    "trap '' TERM\ni=0\nwhile [ $i -lt 30 ]; do /bin/sleep 0.1; i=$((i + 1)); done\n: > \"$0.ended\"\necho 99.1.2";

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

    it("kills a probe that ignores SIGTERM when its time is over", () => {
        const pi = fakePi(STUBBORN);
        expect(getPiVersion(pi, 300)).toBeNull();
        expect(existsSync(`${pi}.ended`)).toBeFalse();
    });

    it("accepts stderr output after a clean exit", () => {
        const pi = fakePi('echo "0.80.0" >&2');
        expect(getPiVersion(pi)).toBe("0.80.0");
    });
});

describe.if(isPosix)("getPiNodeVersion", () => {
    const originalPath = process.env.PATH;
    const originalDataHome = process.env.XDG_DATA_HOME;
    afterEach(() => {
        if (originalPath === undefined) delete process.env.PATH;
        else process.env.PATH = originalPath;
        if (originalDataHome === undefined) delete process.env.XDG_DATA_HOME;
        else process.env.XDG_DATA_HOME = originalDataHome;
    });

    /** A program in `directory` that tells `version`. */
    function program(directory: string, name: string, version: string): string {
        const path = join(directory, name);
        writeFileSync(path, `#!/bin/sh\n[ "$1" = --version ] && echo ${version}\n`);
        chmodSync(path, 0o755);
        return path;
    }

    /** A Pi that begins with `first` beside a `node` and a `bun`, for a user whose `PATH` is one empty directory. */
    function piBeginning(first: string): string {
        const pi = fakePi("");
        writeFileSync(pi, `${first}\nprocess.exit(1);\n`);
        program(dirname(pi), "node", "v99.1.2");
        program(dirname(pi), "bun", "1.3.14");
        process.env.PATH = mkdtempSync(join(tmpdir(), "eidnara-pi-path-"));
        tempDirs.push(process.env.PATH);
        return pi;
    }

    it("asks the node that the user's PATH finds, and never the one beside the launcher", () => {
        const pi = piBeginning("#!/usr/bin/env node");
        expect(getPiNodeVersion(pi)).toBeNull();
        program(process.env.PATH ?? "", "node", "v99.3.4");
        expect(getPiNodeVersion(pi)).toBe("99.3.4");
    });

    /** Pi's directory with a launcher of `text`, and the name under which the launcher's release holds its `pi`. */
    function managedInstall(text: string): { agent: string; launcher: string; linked: string } {
        const agent = mkdtempSync(join(tmpdir(), "eidnara-pi-agent-"));
        tempDirs.push(agent);
        const launcher = join(agent, "bin", "pi");
        const linked = join(agent, "install", "releases", "1.2.3", "node_modules", ".bin", "pi");
        for (const file of [launcher, linked]) mkdirSync(dirname(file), { recursive: true });
        writeFileSync(launcher, text);
        process.env.XDG_DATA_HOME = join(agent, "data");
        return { agent, launcher, linked };
    }

    it("asks behind Pi's own installer the node of the release that is current, and first the one that the installer brought", () => {
        const pi = piBeginning("#!/usr/bin/env node");
        const { agent, launcher, linked } = managedInstall(PI_INSTALLERS_LAUNCHER);
        symlinkSync(pi, linked);
        program(process.env.PATH ?? "", "node", "v99.3.4");
        const current = join(agent, "install", "current-version");
        expect(getPiNodeVersion(launcher)).toBeNull();
        for (const [release, told] of [
            ["1.2.3\n", "99.3.4"],
            ["1.2.4\n", null],
            ["..\n", null],
            ["../releases/1.2.3\n", null],
        ] as const) {
            writeFileSync(current, release);
            expect(getPiNodeVersion(launcher)).toBe(told);
        }
        writeFileSync(current, "1.2.3\n");
        const brought = join(agent, "data", "pi-node", "current", "bin");
        mkdirSync(brought, { recursive: true });
        program(brought, "node", "v99.5.6");
        expect(getPiNodeVersion(launcher)).toBe("99.5.6");
        const onPath = join(agent, "on-path");
        symlinkSync(launcher, onPath);
        expect(getPiNodeVersion(onPath)).toBe("99.5.6");
        // A launcher that says nothing of the brought one starts Pi on the one of PATH.
        const older = PI_INSTALLERS_LAUNCHER.replaceAll("pi-node", "another");
        writeFileSync(launcher, older);
        expect(getPiNodeVersion(launcher)).toBe("99.3.4");
        expect(piBroughtItsNode(launcher)).toBeFalse();
    });

    it("believes nothing of an install that lies beside a launcher which does not name it", () => {
        const { agent, launcher, linked } = managedInstall('#!/bin/sh\nexec /opt/pi/pi "$@"\n');
        const node = join(agent, "node");
        writeFileSync(node, '#!/bin/sh\n: > "$0.ran"\necho v99.7.8\n');
        chmodSync(node, 0o755);
        writeFileSync(linked, `#!${node}\n`);
        writeFileSync(join(agent, "install", "current-version"), "1.2.3\n");
        const brought = join(agent, "data", "pi-node", "current", "bin");
        mkdirSync(brought, { recursive: true });
        program(brought, "node", "v99.5.6");

        expect(getPiNodeVersion(launcher)).toBeNull();
        expect(piBroughtItsNode(launcher)).toBeFalse();
        expect(piEntrypoint(launcher)).toBe(realpathSync(launcher));
        expect(existsSync(`${node}.ran`)).toBeFalse();

        writeFileSync(launcher, PI_INSTALLERS_LAUNCHER);
        expect(getPiNodeVersion(launcher)).toBe("99.7.8");
        expect(piBroughtItsNode(launcher)).toBeTrue();
        expect(piEntrypoint(launcher)).toBe(realpathSync(linked));
        expect(existsSync(`${node}.ran`)).toBeTrue();
    });

    it("does not wait at a named pipe in the place of Pi's script", () => {
        const { agent, launcher, linked } = managedInstall(PI_INSTALLERS_LAUNCHER);
        writeFileSync(join(agent, "install", "current-version"), "1.2.3\n");
        execFileSync("mkfifo", [linked]);
        // An open that waits blocks this process for good, so another one asks.
        const asked = spawnSync(
            process.execPath,
            [
                "-e",
                `const { getPiNodeVersion } = await import(${JSON.stringify(join(import.meta.dir, "pi-helpers.ts"))}); console.log(getPiNodeVersion(${JSON.stringify(launcher)}));`,
            ],
            { encoding: "utf8", timeout: 20_000, killSignal: "SIGKILL" },
        );
        expect(asked.stdout).toBe("null\n");
    });

    it("asks the node that the launcher names by its path, whatever PATH finds", () => {
        const pi = piBeginning("");
        writeFileSync(pi, `#!${join(dirname(pi), "node")}\n`);
        program(process.env.PATH ?? "", "node", "v99.3.4");
        expect(getPiNodeVersion(pi)).toBe("99.1.2");
    });

    it("asks the node alone, without what stands behind it in the first line", () => {
        const pi = piBeginning("");
        const node = join(dirname(pi), "node");
        for (const first of [
            `${node} --`,
            `/usr/bin/env -S ${node} --`,
            `/usr/bin/env -S A=1 ${node} --no-warnings --`,
        ]) {
            writeFileSync(pi, `#!${first}\n`);
            expect(getPiNodeVersion(pi)).toBe("99.1.2");
        }
    });

    it("hands the node the user's PATH as it is, an empty one and none at all too", () => {
        const pi = piBeginning("");
        const node = join(dirname(pi), "node");
        writeFileSync(pi, `#!${node}\n`);
        writeFileSync(
            node,
            '#!/bin/sh\n/usr/bin/env | while read -r line; do case $line in PATH=*) echo "$line";; esac; done > "$0.path"\necho v99.1.2\n',
        );
        for (const path of ["/nowhere", "", undefined]) {
            if (path === undefined) delete process.env.PATH;
            else process.env.PATH = path;
            expect(getPiNodeVersion(pi)).toBe("99.1.2");
            expect(readFileSync(`${node}.path`, "utf8")).toBe(
                path === undefined ? "" : `PATH=${path}\n`,
            );
        }
    });

    it("tells none for a first line that runs another program, and does not run a node behind it", () => {
        const pi = piBeginning("");
        const node = program(process.env.PATH ?? "", "node", "");
        writeFileSync(node, `#!/bin/sh\n: > '${node}.ran'\necho v99.1.2\n`);
        for (const first of [
            "",
            "\u007fELF node",
            "#!/bin/sh",
            "#!/bin/sh node",
            `#!/bin/sh ${node}`,
            "#!/usr/bin/env",
            "#!/usr/bin/env bun",
            `#!/usr/bin/env -S /bin/sh ${node}`,
        ]) {
            writeFileSync(pi, `${first}\n`);
            expect(getPiNodeVersion(pi)).toBeNull();
        }
        expect(existsSync(`${node}.ran`)).toBeFalse();
        writeFileSync(pi, "#!/usr/bin/env node\n");
        expect(getPiNodeVersion(pi)).toBe("99.1.2");
        expect(existsSync(`${node}.ran`)).toBeTrue();
    });

    it("tells none for a node that fails behind its version, and for a launcher that is not there", () => {
        const pi = piBeginning("#!/usr/bin/env node");
        const node = program(process.env.PATH ?? "", "node", "v99.1.2");
        expect(getPiNodeVersion(pi)).toBe("99.1.2");
        writeFileSync(node, "#!/bin/sh\necho v99.1.2\nexit 1\n");
        expect(getPiNodeVersion(pi)).toBeNull();
        expect(getPiNodeVersion(join(dirname(pi), "absent"))).toBeNull();
    });

    it("kills a node that ignores SIGTERM when its time is over", () => {
        const pi = piBeginning("");
        const node = join(dirname(pi), "node");
        writeFileSync(pi, `#!${node}\n`);
        writeFileSync(node, `#!/bin/sh\n${STUBBORN}\n`);
        expect(getPiNodeVersion(pi, 300)).toBeNull();
        expect(existsSync(`${node}.ended`)).toBeFalse();
    });
});

describe("getAvailableModels", () => {
    it("returns [] when pi output parses to no models (no static fallback)", () => {
        const piPath = process.platform === "win32" ? "where" : "true";
        expect(getAvailableModels(piPath)).toEqual([]);
    });

    it.if(isPosix)("reads models from --list-models", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-models-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const pi = fakePi(
            `echo "$*" >> "${log}"\nif [ "$1" = "--list-models" ]; then printf '${HEADER}\\nanthropic claude-fable-5 1M 128K yes yes\\n'; fi`,
        );

        expect(getAvailableModels(pi)).toEqual(["anthropic/claude-fable-5"]);
        expect(readFileSync(log, "utf-8").trim().split("\n")).toEqual(["--list-models"]);
    });

    it.if(isPosix)("never sends positional prompts when Pi lists no models", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-models-"));
        tempDirs.push(root);
        const log = join(root, "calls.log");
        const pi = fakePi(`echo "$*" >> "${log}"\nprintf '${HEADER}\\n'`);

        expect(getAvailableModels(pi)).toEqual([]);
        expect(readFileSync(log, "utf-8").trim().split("\n")).toEqual(["--list-models"]);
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
