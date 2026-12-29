import { afterAll, beforeAll, describe, expect, it } from "bun:test";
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
import { dirname, join, resolve } from "node:path";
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
    sandboxAvailable,
    sandboxKeep,
    sandboxPath,
    sharedKeep,
    shellQuote,
} from "./sandbox";

describe("sandbox masking plan", () => {
    it("masks a run root outside /tmp and the home directory", () => {
        expect(maskedPaths("/dev/shm/ab-run")).toContain("/dev/shm/ab-run");
    });

    it("folds a run root under /tmp into the /tmp mask", () => {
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

describe("the paths that an arm keeps", () => {
    let root = "";
    beforeAll(() => {
        root = realpathSync(mkdtempSync("/tmp/ab-keep-"));
    });
    afterAll(() => rmSync(root, { recursive: true, force: true }));
    const spec = { ...armSpec("oc-off"), harness: "command" as const };

    it("name the arm's own root first, and each shared one once and ahead of one in it", () => {
        const checkout = resolve(import.meta.dir, "../../../..");
        const above = dirname(checkout);
        const own = [join(root, "app/bin"), join(root, "app"), above, join(root, "app/bin")];
        for (const dir of own) mkdirSync(dir, { recursive: true });
        const [first, ...shared] = sandboxKeep(spec, "/invented/arm", own);
        expect(first).toBe("/invented/arm");
        expect(shared).toEqual([above, checkout, join(root, "app"), join(root, "app/bin")].sort());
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
    });
});

describe("a kept path behind a link", () => {
    let root = "";
    beforeAll(() => {
        root = realpathSync(mkdtempSync("/dev/shm/ab-linked-"));
        mkdirSync(join(root, "arms/a"), { recursive: true });
        mkdirSync(join(root, "tools"));
        writeFileSync(join(root, "tools/tool"), "a tool");
        symlinkSync(join(root, "tools"), join(root, "link"));
    });
    afterAll(() => rmSync(root, { recursive: true, force: true }));

    /** Runs `script` in the sandbox, with the link's path as its first argument. */
    const linked = (script: string) => {
        const [arm, link] = [join(root, "arms/a"), join(root, "link")];
        const line = [arm, link, "--", "/bin/sh", "-c", script, "sh", link];
        return spawnSync(ensureSandboxScript(root), line, {
            ...{ cwd: arm, encoding: "utf8", timeout: 30_000 },
        });
    };

    it("is bound back by the path that the mount table names", async () => {
        await withoutNamespaces(root, async () => {
            expect(linked('cat "$1/tool"').stdout).toBe("a tool");
        });
        const targets = readFileSync(join(root, "stand-ins/targets"), "utf8").trim().split("\n");
        expect(targets).toEqual([join(root, "tools"), join(root, "arms/a")]);
        // The script clears away its staging directories.
        const staged = readFileSync(join(root, "stand-ins/binds"), "utf8").split("/1 ")[0] ?? "";
        expect(staged).toStartWith("/dev/shm/abst.");
        expect(existsSync(staged)).toBe(false);
    });

    it("is refused by its name where it leads nowhere", () => {
        symlinkSync(join(root, "gone"), join(root, "broken"));
        const spec = { ...armSpec("oc-off"), harness: "command" as const };
        expect(() => sharedKeep([spec], [join(root, "broken")])).toThrow(join(root, "broken"));
    });

    it.skipIf(!sandboxAvailable())("takes no write of the arm, whose own root does", () => {
        mkdirSync(join(root, "tools/empty"));
        const { stdout } = linked(
            'cat "$1/tool"; echo x > "$1/tool"; echo x > "$1/new"; echo x > mine',
        );
        expect(stdout).toBe("a tool");
        expect(readFileSync(join(root, "tools/tool"), "utf8")).toBe("a tool");
        expect(readFileSync(join(root, "arms/a/mine"), "utf8")).toBe("x\n");
        // The script clears away its own staging directories and nothing of a kept one.
        expect(readdirSync(join(root, "tools")).sort()).toEqual(["empty", "tool"]);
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
