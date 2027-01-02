import { afterAll, afterEach, beforeAll, describe, expect, it } from "bun:test";
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { ensurePiInstall, pinnedOpencodeOnPath } from "../bedrock-peer/harness-runtime";
import { armSpec } from "./arms";
import { withoutNamespaces } from "./invented-harness";
import { stopOwnedTree } from "./procs";
import {
    assertRunRootMaskable,
    checkRunRoot,
    ensureSandboxScript,
    maskedPaths,
    nodeRoot,
    opencodeBinary,
    opencodeKeepRoot,
    programDirs,
    sandboxAvailable,
    sandboxKeep,
    sandboxPath,
    sharedKeep,
    shellQuote,
} from "./sandbox";

describe("sandbox masking plan", () => {
    it("masks a run root outside /tmp and the home directory, and both of them", () => {
        // A home at `/tmp` or below it lies under that mask, as in a container whose user has none of its own, and a
        // home of `/` is the one mask of all.
        const home = realpathSync(homedir());
        const own = home === "/tmp" || home.startsWith("/tmp/") ? [] : [home];
        const masked = home === "/" ? ["/"] : ["/tmp", ...own, "/dev/shm/ab-run"];
        expect(maskedPaths("/dev/shm/ab-run").sort()).toEqual(masked.sort());
    });

    // A home of `/` is the one mask of all, and `/tmp` is then no mask of its own.
    it.skipIf(homedir() === "/")("folds a run root under /tmp into the /tmp mask", () => {
        expect(maskedPaths("/tmp/ab-eval/runs/x").filter((p) => p.startsWith("/tmp"))).toEqual([
            "/tmp",
        ]);
    });

    it("refuses a run root inside a path every arm keeps visible", () => {
        expect(() => assertRunRootMaskable("/repo/out/run", ["/repo", "/node"])).toThrow(
            /inside \/repo/,
        );
        expect(() => assertRunRootMaskable("/dev/shm/run", ["/repo", "/node"])).not.toThrow();
    });
});

describe("sandbox keep list", () => {
    it.skipIf(!pinnedOpencodeOnPath().ok)(
        "keeps only the toolchains the selected arms launch",
        () => {
            const piOff = sharedKeep([armSpec("pi-off")]);
            const ocOff = sharedKeep([armSpec("oc-off")]);
            const ocOn = sharedKeep([armSpec("oc-on")]);
            const piInstall = ensurePiInstall();
            expect(piOff).toContain(piInstall);
            expect(piOff).not.toContain(opencodeKeepRoot(opencodeBinary()));
            expect(ocOff).toContain(opencodeKeepRoot(opencodeBinary()));
            expect(ocOff).not.toContain(piInstall);
            // An Eidnara arm materializes both harness closures.
            expect(ocOn).toContain(piInstall);
            expect(ocOff).not.toContain(nodeRoot());
            expect(piOff).toContain(nodeRoot());
        },
    );

    it.skipIf(!Bun.which("node"))(
        "gives every arm of a harness one PATH, with the Node runtime on it for the harness that runs under Node",
        () => {
            const node = join(nodeRoot(), "bin");
            for (const arm of ["pi-off", "pi-on", "pi-keyed"])
                expect(sandboxPath(armSpec(arm))).toBe(`${node}:/usr/local/bin:/usr/bin:/bin`);
            // A command that a task runs finds the same programs with each memory means.
            for (const arm of ["oc-off", "oc-on", "oc-keyed"])
                expect(sandboxPath(armSpec(arm))).toBe("/usr/local/bin:/usr/bin:/bin");
        },
    );

    it("keeps the OpenCode install tree, never an ancestor such as the home directory", () => {
        expect(opencodeKeepRoot("/prefix/lib/node_modules/opencode-ai/bin/opencode")).toBe(
            "/prefix/lib/node_modules",
        );
        expect(opencodeKeepRoot("/home/u/.opencode/bin/opencode")).toBe("/home/u/.opencode/bin");
    });
});

describe("OpenCode binary", () => {
    it.skipIf(!pinnedOpencodeOnPath().ok)(
        "launches the file the pinned-release check hashed",
        () => {
            const pinned = pinnedOpencodeOnPath();
            expect(pinned.ok && opencodeBinary()).toBe(pinned.ok ? pinned.binary : "");
        },
    );
});

describe("shell quoting", () => {
    it("quotes a path for a POSIX shell line", () => {
        expect(shellQuote("/opt/open code/bin/opencode")).toBe("'/opt/open code/bin/opencode'");
        expect(shellQuote("/it's/here")).toBe("'/it'\\''s/here'");
    });
});

describe("sandbox availability", () => {
    it("is available when sudo preserves the environment and the namespaces are created", () => {
        const bin = mkdtempSync(join(tmpdir(), "ab-fake-sudo-"));
        // Each fake skips its own options and runs the command that follows with the caller's environment.
        const passThrough =
            '#!/bin/sh\nwhile [ $# -gt 0 ]; do case "$1" in unshare|/*) break;; esac; shift; done\nexec "$@"\n';
        writeFileSync(join(bin, "sudo"), passThrough, { mode: 0o755 });
        writeFileSync(join(bin, "unshare"), passThrough, { mode: 0o755 });
        const env = { ...process.env, PATH: `${bin}:${process.env.PATH ?? ""}` };
        const probe = `import { launcher, sandboxAvailable } from ${JSON.stringify(join(import.meta.dir, "sandbox.ts"))}; launcher.path = process.env.PATH; console.log(sandboxAvailable());`;
        try {
            const result = spawnSync(process.execPath, ["-e", probe], { env, encoding: "utf8" });
            expect(result.stdout.trim()).toBe("true");
        } finally {
            rmSync(bin, { recursive: true, force: true });
        }
    });

    it("is unavailable when sudo refuses to preserve the environment", () => {
        const bin = mkdtempSync(join(tmpdir(), "ab-fake-sudo-"));
        // A sudoers rule that allows unshare without SETENV: `--preserve-env` is refused.
        writeFileSync(
            join(bin, "sudo"),
            '#!/bin/sh\ncase "$*" in *--preserve-env*) echo "sudo: sorry, you are not allowed to preserve the environment" >&2; exit 1;; esac\nexit 0\n',
            { mode: 0o755 },
        );
        const env = { ...process.env, PATH: `${bin}:${process.env.PATH ?? ""}` };
        const probe = `import { launcher, sandboxAvailable } from ${JSON.stringify(join(import.meta.dir, "sandbox.ts"))}; launcher.path = process.env.PATH; console.log(sandboxAvailable());`;
        try {
            const result = spawnSync(process.execPath, ["-e", probe], { env, encoding: "utf8" });
            expect(result.stdout.trim()).toBe("false");
        } finally {
            rmSync(bin, { recursive: true, force: true });
        }
    });

    it("is unavailable when sudo ignores the request to preserve the environment", () => {
        const bin = mkdtempSync(join(tmpdir(), "ab-fake-sudo-"));
        // sudo-rs warns, drops the caller's environment, and runs the command; the command is the first absolute path or `true`.
        writeFileSync(
            join(bin, "sudo"),
            '#!/bin/sh\necho "sudo: preserving the entire environment is not supported, \'--preserve-env\' is ignored" >&2\nwhile [ $# -gt 0 ]; do case "$1" in /*|true) break;; esac; shift; done\nexec env -i "$@"\n',
            { mode: 0o755 },
        );
        const env = { ...process.env, PATH: `${bin}:${process.env.PATH ?? ""}` };
        const probe = `import { launcher, sandboxAvailable } from ${JSON.stringify(join(import.meta.dir, "sandbox.ts"))}; launcher.path = process.env.PATH; console.log(sandboxAvailable());`;
        try {
            const result = spawnSync(process.execPath, ["-e", probe], { env, encoding: "utf8" });
            expect(result.stdout.trim()).toBe("false");
        } finally {
            rmSync(bin, { recursive: true, force: true });
        }
    });

    it("is unavailable when sudo works but namespace creation is refused", () => {
        const bin = mkdtempSync(join(tmpdir(), "ab-fake-sudo-"));
        writeFileSync(
            join(bin, "sudo"),
            '#!/bin/sh\ncase "$*" in *unshare*) echo "unshare: Operation not permitted" >&2; exit 1;; esac\nexit 0\n',
            { mode: 0o755 },
        );
        // Bun resolves executables through the PATH it started with, so the probe runs in a child.
        const env = { ...process.env, PATH: `${bin}:${process.env.PATH ?? ""}` };
        const probe = `import { launcher, sandboxAvailable } from ${JSON.stringify(join(import.meta.dir, "sandbox.ts"))}; launcher.path = process.env.PATH; console.log(sandboxAvailable());`;
        try {
            expect(spawnSync("sudo", ["-n", "true"], { env }).status).toBe(0);
            const result = spawnSync(process.execPath, ["-e", probe], { env, encoding: "utf8" });
            expect(result.stdout.trim()).toBe("false");
        } finally {
            rmSync(bin, { recursive: true, force: true });
        }
    });
});

const CHECKOUT = resolve(import.meta.dir, "../../../..");
const spec = { ...armSpec("oc-off"), harness: "command" as const };

describe("the paths that an arm keeps", () => {
    let root = "";
    beforeAll(() => {
        root = realpathSync(mkdtempSync("/tmp/ab-keep-"));
    });
    afterAll(() => rmSync(root, { recursive: true, force: true }));

    it("name the arm's own root first, and each shared one once", () => {
        const own = ["app/bin", "app", "other", "app/bin"].map((path) => join(root, path));
        for (const dir of own) mkdirSync(dir, { recursive: true });
        const [first, ...shared] = sandboxKeep(spec, "/invented/arm", own);
        expect(first).toBe("/invented/arm");
        expect(shared).toEqual([CHECKOUT, ...own.slice(0, 3)]);
        // With Eidnara's tools it keeps no program of another harness's, which its task could then find.
        const byTools = { ...spec, memory: "eidnara" as const };
        expect(sandboxKeep(byTools, "/invented/arm", own)).toEqual([first as string, ...shared]);
    });

    it("are held by what a link among them names", () => {
        mkdirSync(join(root, "tools/runs"), { recursive: true });
        const link = join(root, "link");
        symlinkSync(join(root, "tools"), link);
        expect(() => checkRunRoot(join(root, "tools/runs/one"), [link])).toThrow("can read");
        checkRunRoot(join(root, "runs/one"), [link]);
        const home = join(root, "home");
        symlinkSync("/tmp", home);
        expect(() => sharedKeep([spec], [home])).toThrow("contains a masked path");
        // The launcher takes plain words alone, and it binds what the link names.
        mkdirSync(join(root, "two words"));
        symlinkSync(join(root, "two words"), join(root, "plain"));
        expect(() => checkRunRoot(join(root, "runs/one"), [join(root, "plain")])).toThrow("words");
        // One that leads nowhere is refused by its name.
        symlinkSync(join(root, "gone"), join(root, "broken"));
        expect(() => sharedKeep([spec], [join(root, "broken")])).toThrow(join(root, "broken"));
    });
});

it("programDirs names the directory of a program and the one of the file that it links to", () => {
    const root = realpathSync(mkdtempSync("/tmp/ab-program-"));
    try {
        mkdirSync(join(root, "bin"));
        writeFileSync(join(root, "invented"), "");
        symlinkSync("../invented", join(root, "bin/invented"));
        expect(programDirs(join(root, "bin/invented"))).toEqual([join(root, "bin"), root]);
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
});

describe("a kept path and a link", () => {
    let base = "";
    afterEach(() => rmSync(base, { recursive: true, force: true }));

    /** Lays out `dir`: the masks hide `run` in it and leave what stands beside it. */
    const lay = (dir: string) => {
        base = realpathSync(mkdtempSync(dir));
        mkdirSync(join(base, "run/arms/a"), { recursive: true });
        for (const kept of ["beside", "beside/bin", "run/tool/bin", "run/app"]) {
            mkdirSync(join(base, kept, "empty"), { recursive: true });
            writeFileSync(join(base, kept, "tool"), "a tool ");
        }
        for (const link of ["above", "run/app/current", "run/hidden"])
            symlinkSync(join(base, "beside"), join(base, link));
        symlinkSync(join(base, "run/tool"), join(base, "into"));
    };

    /** Starts `script` in the sandbox with each path of `kept` as an argument. */
    const started = (script: string, kept: string[]) => {
        const own = kept.map((path) => join(base, path));
        const keep = sandboxKeep(spec, join(base, "run/arms/a"), own);
        const line = [...keep.filter((path) => path !== CHECKOUT), "--", "/bin/sh", "-c", script];
        return spawnSync(ensureSandboxScript(join(base, "run")), [...line, "sh", ...own], {
            ...{ cwd: join(base, "run/arms/a"), encoding: "utf8", timeout: 30_000 },
        });
    };

    /** What is kept, and what the script binds in its order. */
    const CASES = [
        ["no path", [], []],
        ["a link beside the masks", ["above/bin"], ["beside/bin"]],
        ["a link into a mask", ["into/bin", "run/tool/bin"], ["run/tool/bin"]],
        ["a link in a kept one", ["run/app", "run/app/current/bin"], ["beside/bin", "run/app"]],
        ["a name ahead of the one around it", ["above/bin", "beside"], ["beside", "beside/bin"]],
        ["a link that a mask hides", ["run/hidden/bin"], ["beside/bin"]],
    ] as const;

    it.each(CASES)("start the arm, each bound by its real path: %s", async (_, kept, real) => {
        lay("/tmp/ab-linked-");
        const use = async () => {
            const { stdout, status } = started('for p; do cat "$p/tool"; done', [...kept]);
            expect([stdout, status]).toEqual(["a tool ".repeat(kept.length), 0]);
        };
        await withoutNamespaces(base, use, join(base, "run"));
        const logged = (name: string) => readFileSync(join(base, "stand-ins", name), "utf8");
        const targets = logged("targets").trim().split("\n");
        expect(targets).toEqual([...real, "run/arms/a"].map((path) => join(base, path)));
        // The script clears away its staging directories.
        const [staged = ""] = logged("binds").split("/1 ");
        expect(staged).toStartWith("/dev/shm/abst.");
        expect(existsSync(staged)).toBe(false);
    });

    it("are made read-only by the paths of the mount table, and nothing else is", async () => {
        lay("/tmp/ab-linked-");
        // Every host has a mount there.
        symlinkSync("/proc", join(base, "mounted"));
        await withoutNamespaces(base, async () => {
            expect(started("exit 0", ["mounted"]).status).toBe(0);
        });
        const made = readFileSync(join(base, "stand-ins/read-only"), "utf8").trim().split("\n");
        expect(made).toContain("/proc");
        expect(made.filter((path) => !`${path}/`.startsWith("/proc/"))).toEqual([]);
    });

    it.skipIf(!sandboxAvailable()).each(CASES)("take no write of the arm: %s", (_, kept, real) => {
        // Beside the run's root nothing of this place is masked.
        lay("/dev/shm/ab-linked-");
        const script =
            'for p; do cat "$p/tool"; echo x > "$p/tool"; echo x > "$p/new"; done; echo x > mine';
        expect(started(script, [...kept]).stdout).toBe("a tool ".repeat(kept.length));
        for (const path of real) {
            expect(readFileSync(join(base, path, "tool"), "utf8")).toBe("a tool ");
            // The launcher clears away its staging directories, and no empty one of a kept one.
            const own = readdirSync(join(base, path)).filter(
                (name) => !/^(bin|current)$/.test(name),
            );
            expect(own.sort()).toEqual(["empty", "tool"]);
        }
        expect(readFileSync(join(base, "run/arms/a/mine"), "utf8")).toBe("x\n");
    });
});

describe.skipIf(!sandboxAvailable())("sandbox isolation", () => {
    const sentinel = `ab-sandbox-sentinel-${process.pid}`;
    let runRoot = "";
    let armRoot = "";
    let outsider: ChildProcess | null = null;

    beforeAll(() => {
        runRoot = mkdtempSync("/dev/shm/ab-sandbox-test-");
        armRoot = join(runRoot, "arms/a");
        mkdirSync(armRoot, { recursive: true });
        writeFileSync(join(armRoot, "arm.txt"), "own arm\n");
        writeFileSync(join(runRoot, "world.json"), '{"answer":"secret"}\n');
        outsider = spawn("/bin/sleep", ["60"], {
            env: { ...process.env, AB_SANDBOX_SENTINEL: sentinel },
            stdio: "ignore",
        });
    });

    afterAll(() => {
        outsider?.kill("SIGKILL");
        if (runRoot) rmSync(runRoot, { recursive: true, force: true });
    });

    function inSandbox(script: string): Record<string, string> {
        const run = spawnSync(
            ensureSandboxScript(runRoot),
            [armRoot, "--", "/bin/sh", "-c", script],
            { cwd: armRoot, encoding: "utf8", timeout: 30_000 },
        );
        expect(run.stderr).toBe("");
        expect(run.status).toBe(0);
        return Object.fromEntries(
            run.stdout
                .trim()
                .split("\n")
                .map((line) => line.split("=", 2) as [string, string]),
        );
    }

    it("shows the arm its own directory and nothing else of the run", () => {
        const seen = inSandbox(`
echo uid=$(id -u)
echo arm=$(cat ${armRoot}/arm.txt)
[ -e ${runRoot}/world.json ] && echo world=visible || echo world=hidden
echo tmp=$(ls -A /tmp | wc -l)
[ -e ${homedir()}/.bashrc ] && echo home=visible || echo home=hidden
`);
        expect(seen).toEqual({
            uid: String(process.getuid?.()),
            arm: "own arm",
            world: "hidden",
            tmp: "0",
            home: "hidden",
        });
    });

    it("starts in a directory from which no relative path leads to another arm", () => {
        const others = join(armRoot, "../other-arm");
        mkdirSync(others);
        try {
            const seen = inSandbox(
                "echo own=$(cat arm.txt); echo beside=$(ls -A .. | grep -c other)",
            );
            expect(seen).toEqual({ own: "own arm", beside: "0" });
        } finally {
            rmSync(others, { recursive: true });
        }
    });

    it("hides processes outside the arm, so their environment and root stay unreadable", () => {
        const pid = outsider?.pid as number;
        const needle = join(armRoot, "needle.txt");
        writeFileSync(needle, `${sentinel}\n`);
        const seen = inSandbox(`
[ -e /proc/${pid} ] && echo outsider=visible || echo outsider=hidden
if grep -qsFf ${needle} /proc/[0-9]*/environ; then echo sentinel=visible; else echo sentinel=hidden; fi
`);
        expect(seen).toEqual({ outsider: "hidden", sentinel: "hidden" });
    });

    it("keeps the agent from regaining root through sudo", () => {
        const seen = inSandbox(`
if sudo -n true 2>/dev/null; then echo sudo=root; else echo sudo=denied; fi
`);
        expect(seen).toEqual({ sudo: "denied" });
    });

    it("removes its staging directory once the arm's mounts are in place", () => {
        const staging = () =>
            readdirSync("/dev/shm")
                .filter((name) => name.startsWith("abst."))
                .sort();
        const before = staging();
        inSandbox("echo ok=yes");
        expect(staging()).toEqual(before);
    });

    it("stops the sandboxed harness when asked", async () => {
        const child = spawn(ensureSandboxScript(runRoot), [armRoot, "--", "/bin/sleep", "300"], {
            cwd: armRoot,
            stdio: "ignore",
        });
        const exited = new Promise<void>((resolve) => child.once("exit", () => resolve()));
        await Bun.sleep(500);
        const started = Date.now();
        await stopOwnedTree(child.pid as number, 5_000);
        await exited;
        expect(Date.now() - started).toBeLessThan(5_000);
        expect(existsSync(`/proc/${child.pid}`)).toBe(false);
    });
});
