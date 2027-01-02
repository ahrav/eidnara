import { afterAll, describe, expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { type CliDispatchDependencies, dispatchCli, usageText } from "./dispatch";
import { PromptCancelledError } from "./lib/prompts";

const builtCliRoot = mkdtempSync(join(tmpdir(), "eidnara-cli-built-"));
// A per-run home prevents concurrent shared-host runs from racing on a fixed path and keeps the CLI out of the real home directory.
const entrypointHome = mkdtempSync(join(tmpdir(), "eidnara-cli-entrypoint-"));
// An absolute data root stops lifecycle resolution at XDG_DATA_HOME, avoiding the NODE_ENV=test fallback's one-time stderr warning.
const entrypointDataRoot = join(entrypointHome, ".local", "share");

afterAll(() => {
    rmSync(builtCliRoot, { recursive: true, force: true });
    rmSync(entrypointHome, { recursive: true, force: true });
});

function dependencies() {
    const daemonArgs: string[][] = [];
    const reviewArgs: string[][] = [];
    const projectsArgs: string[][] = [];
    const stdout: string[] = [];
    const stderr: string[] = [];
    const order: string[] = [];
    const deps: CliDispatchDependencies = {
        settleDefaults: async () => {
            order.push("settled");
        },
        runDaemon: async (args) => {
            order.push("daemon");
            daemonArgs.push(args);
            return 0;
        },
        runReview: async (args) => {
            reviewArgs.push(args);
            return 0;
        },
        runProjects: async (args) => {
            projectsArgs.push(args);
            return 1;
        },
        stdout: (line) => stdout.push(line),
        stderr: (line) => stderr.push(line),
    };
    return {
        deps,
        order,
        daemonArgs,
        reviewArgs,
        projectsArgs,
        stdout,
        stderr,
    };
}

describe("import-safe CLI dispatch", () => {
    test("review dispatches its subcommand and arguments without importing the command eagerly", async () => {
        const h = dependencies();
        const exit = await dispatchCli(["review", "list", "--limit", "3", "--json"], h.deps);
        expect(exit).toBe(0);
        expect(h.reviewArgs).toEqual([["list", "--limit", "3", "--json"]]);
        expect(h.daemonArgs).toEqual([]);
        const help = dependencies();
        await dispatchCli(["--help"], help.deps);
        expect(help.stdout.join("\n")).toContain("review list");
        expect(help.stdout.join("\n")).toContain("review status");
    });

    // Rejects a daemon of this release that runs ahead of the look at what stood before, and a command that only looks and
    // settles all the same.
    test("the defaults are settled ahead of a daemon's start and by no command that only looks", async () => {
        for (const [argv, order] of [
            [
                ["daemon", "start"],
                ["settled", "daemon"],
            ],
            [
                ["daemon", "restart", "--json"],
                ["settled", "daemon"],
            ],
            [["daemon", "status"], ["daemon"]],
            [["daemon", "doctor"], ["daemon"]],
        ] as const) {
            const h = dependencies();
            await dispatchCli([...argv], h.deps);
            expect({ argv, order: h.order }).toEqual({ argv, order: [...order] });
        }
    });

    test("projects dispatches its arguments and ends with the command's status", async () => {
        const h = dependencies();
        expect(await dispatchCli(["projects", "--json"], h.deps)).toBe(1);
        expect(h.projectsArgs).toEqual([["--json"]]);
        expect(h.stdout).toEqual([]);
    });

    test("help lists all daemon actions and --json", async () => {
        const h = dependencies();

        const exit = await dispatchCli(["--help"], h.deps);

        expect(exit).toBe(0);
        expect(h.stdout).toEqual([usageText()]);
        for (const action of ["start", "stop", "restart", "status", "doctor"]) {
            expect(h.stdout[0]).toContain(`daemon ${action}`);
        }
        expect(h.stdout[0]).toContain("--json");
    });

    test.each([
        "start",
        "stop",
        "restart",
        "status",
        "doctor",
    ])("daemon %s dispatches to the daemon command", async (action) => {
        const h = dependencies();

        const exit = await dispatchCli(["daemon", action, "--json"], h.deps);

        expect(exit).toBe(0);
        expect(h.daemonArgs).toEqual([[action, "--json"]]);
    });

    test("--version prints the package version", async () => {
        const h = dependencies();
        const pkg = JSON.parse(
            readFileSync(join(import.meta.dir, "..", "package.json"), "utf8"),
        ) as {
            version: string;
        };

        const exit = await dispatchCli(["--version"], h.deps);

        expect(exit).toBe(0);
        expect(pkg.version).toBe("0.1.0");
        expect(h.stdout).toEqual([pkg.version]);
    });

    test("help lists no storage or migration subcommands", () => {
        const text = usageText();
        for (const gone of [
            "--clear",
            "repair-db",
            "reset-db",
            "merge-identity",
            "drain-authority",
            "migrate",
            "npx",
        ]) {
            expect(text).not.toContain(gone);
        }
    });

    test("a cancelled prompt exits 1 rather than escaping as an error", async () => {
        const h = dependencies();
        // `return await` lets `dispatchCli` catch `PromptCancelledError` rejections and return 1.
        h.deps.runDaemon = async () => {
            throw new PromptCancelledError("Cancelled.");
        };

        const exit = await dispatchCli(["daemon", "status"], h.deps);

        expect(exit).toBe(1);
        expect(h.stderr).toEqual([]);
    });

    test.each([
        [["setup", "--help"]],
        [["doctor", "-h"]],
        [["doctor", "--harness", "pi", "--help"]],
    ])("%p prints the usage instead of running the command", async (argv) => {
        const h = dependencies();

        const exit = await dispatchCli(argv, h.deps);

        expect(exit).toBe(0);
        expect(h.stdout).toEqual([usageText()]);
        expect(h.stderr).toEqual([]);
    });

    test.each([
        [["doctor", "repair-db"], "Unknown doctor argument: repair-db"],
        [["doctor", "--clear"], "Unknown doctor argument: --clear"],
        [["doctor", "--harness", "pi", "migrate"], "Unknown doctor argument: migrate"],
        [
            ["doctor", "--harness", "pi", "--harness", "repair-db"],
            "Unknown doctor arguments: --harness repair-db",
        ],
        [["setup", "migrate", "--clear"], "Unknown setup arguments: migrate --clear"],
    ])("%p is rejected as an argument error", async (argv, message) => {
        const h = dependencies();

        const exit = await dispatchCli(argv, h.deps);

        expect(exit).toBe(1);
        expect(h.stderr).toEqual([message]);
        expect(h.stdout).toEqual([usageText()]);
    });

    test("the --harness value is not reported as an unknown argument", async () => {
        const h = dependencies();

        // An invalid value reaches the harness resolver, which rejects it by name.
        await expect(dispatchCli(["doctor", "--harness", "opencdoe"], h.deps)).rejects.toThrow(
            "Invalid --harness value: opencdoe",
        );
        expect(h.stderr).toEqual([]);
    });

    test("importing the executable module does not run or exit", async () => {
        const cliRoot = join(import.meta.dir, "..");
        const child = Bun.spawn({
            cmd: [
                process.execPath,
                "-e",
                'await import("./src/index.ts"); console.log("IMPORT_SAFE")',
            ],
            cwd: cliRoot,
            stdout: "pipe",
            stderr: "pipe",
        });

        const [exit, stdout, stderr] = await Promise.all([
            child.exited,
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);

        expect(exit).toBe(0);
        expect(stdout.trim()).toBe("IMPORT_SAFE");
        expect(stderr).toBe("");
    });

    test("an unresolvable entry path reports the failure instead of exiting 0 silently", async () => {
        const cliRoot = join(import.meta.dir, "..");
        const missingEntry = join(builtCliRoot, "vanished", "context");
        const child = Bun.spawn({
            cmd: [
                process.execPath,
                "-e",
                // A bin path that cannot be realpath-resolved must not be treated as a module import.
                `process.argv[1] = ${JSON.stringify(missingEntry)}; await import("./src/index.ts")`,
            ],
            cwd: cliRoot,
            stdout: "pipe",
            stderr: "pipe",
        });

        const [exit, stdout, stderr] = await Promise.all([
            child.exited,
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);

        expect(exit).toBe(1);
        expect(stdout).toBe("");
        expect(stderr).toContain("cannot resolve the invoked path");
        expect(stderr).toContain(missingEntry);
    });

    test("Node dispatches a built CLI invoked through an npm-style bin symlink", async () => {
        const cliRoot = join(import.meta.dir, "..");
        // Node resolves the bundle's `@eidnara/shm-native` import through the workspace package's `import` export, which its `build:js` produces.
        const nativeJs = spawnSync("bun", ["run", "--cwd", "../shm-native", "build:js"], {
            cwd: cliRoot,
            encoding: "utf8",
        });
        expect(nativeJs.status).toBe(0);
        const built = spawnSync("bun", ["run", "build"], {
            cwd: cliRoot,
            encoding: "utf8",
        });
        expect(built.status).toBe(0);
        const entry = join(cliRoot, "dist", "index.js");
        expect(readFileSync(entry, "utf8").startsWith("#!/usr/bin/env node")).toBe(true);
        const bin = join(builtCliRoot, "eidnara");
        symlinkSync(entry, bin);

        const version = Bun.spawnSync({
            cmd: ["node", bin, "--version"],
            stdout: "pipe",
            stderr: "pipe",
        });
        expect(version.exitCode).toBe(0);
        expect(version.stdout.toString().trim()).toBe("0.1.0");
        expect(version.stderr.toString()).toBe("");

        const child = Bun.spawn({
            cmd: ["node", bin, "--help"],
            stdout: "pipe",
            stderr: "pipe",
        });
        const [exit, stdout, stderr] = await Promise.all([
            child.exited,
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);

        expect(exit).toBe(0);
        expect(stdout).toContain("daemon start");
        expect(stderr).toBe("");
    });

    test("under a Node.js that cannot load the command it names the version that it needs, and else the fault", () => {
        const cliRoot = join(import.meta.dir, "..");
        const { build } = JSON.parse(readFileSync(join(cliRoot, "package.json"), "utf8")).scripts;
        const old = join(builtCliRoot, "old");
        mkdirSync(old);
        const entry = join(old, "index.js");
        const [, ofEntry] = /&& (bun build src\/index\.ts .*?) &&/.exec(build) ?? [];
        const command = `${ofEntry}`.replace("dist/index.js", entry);
        expect(spawnSync(command, { shell: true, cwd: cliRoot }).status).toBe(0);
        // As a name that node:util has only later, which no module can catch.
        writeFileSync(join(old, "dispatch.js"), 'import { notThereYet } from "node:util";\n');
        writeFileSync(join(old, "package.json"), '{ "type": "module" }');
        const preload = join(old, "version.cjs");
        const under = (version: string) => {
            const versions = `{ ...process.versions, node: "${version}" }`;
            writeFileSync(
                preload,
                `Object.defineProperty(process, "versions", { value: ${versions} });`,
            );
            const run = spawnSync("node", ["--require", preload, entry, "--version"], {
                encoding: "utf8",
            });
            return { status: run.status, stdout: run.stdout, stderr: run.stderr };
        };
        const { engines } = JSON.parse(readFileSync(join(cliRoot, "package.json"), "utf8"));
        const floor = /^>=(\d+\.\d+)\.0$/.exec(engines.node)?.[1];
        for (const version of ["18.19.1", "20.11.0", "24.14.9"]) {
            const run = under(version);
            expect(run).toMatchObject({ status: 1, stdout: "" });
            expect(run.stderr).toStartWith(
                `eidnara needs Node.js ${floor} or newer. This is Node.js ${version}, `,
            );
        }
        for (const version of [`${floor}.0`, "26.0.0"])
            expect(under(version).stderr).toContain("notThereYet");
    });

    /** Runs `eidnara setup --harness pi` in a process of its own, whose files, data and log lie below `home`. */
    async function setupWithoutTerminal(home: string, stdin: "ignore" | "pipe") {
        const child = Bun.spawn({
            cmd: [process.execPath, "src/index.ts", "setup", "--harness", "pi"],
            cwd: join(import.meta.dir, ".."),
            env: {
                ...process.env,
                HOME: home,
                XDG_CONFIG_HOME: join(home, ".config"),
                XDG_DATA_HOME: join(home, ".local", "share"),
                EIDNARA_LOG_PATH: join(home, "eidnara.log"),
                PI_CODING_AGENT_DIR: join(home, ".pi", "agent"),
                OPENCODE_CONFIG_DIR: join(home, ".config", "opencode"),
                // `0` disables Bun's runtime transpiler cache, which it keeps below `HOME`.
                BUN_RUNTIME_TRANSPILER_CACHE_PATH: "0",
            },
            stdin,
            stdout: "pipe",
            stderr: "pipe",
        });

        const [exit, stdout, stderr] = await Promise.all([
            child.exited,
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);
        expect(exit).toBe(1);
        expect(stdout.split("Setup did not run:")).toHaveLength(2);
        expect(stderr).toBe("");
        return stdout;
    }

    // `ignore` is /dev/null; `pipe` stays open and sends nothing.
    test.each([
        "ignore",
        "pipe",
    ] as const)("setup with standard input %s ends the process with status 1 and writes nothing", async (stdin) => {
        const home = mkdtempSync(join(entrypointHome, "setup-"));
        await setupWithoutTerminal(home, stdin);
        expect(readdirSync(home)).toEqual([]);
    });

    test("setup without a terminal prints no model of the user's file", async () => {
        const home = mkdtempSync(join(entrypointHome, "setup-"));
        const file = join(home, ".config", "eidnara", "eidnara.jsonc");
        const text = '{ "history_summarizer": { "model": "zz-provider/zz-model" } }';
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, text);

        const stdout = await setupWithoutTerminal(home, "ignore");
        expect(stdout).toContain(shownFilePath(file));
        expect(stdout).not.toMatch(/zz-provider|zz-model/);
        expect(readFileSync(file, "utf8")).toBe(text);
    });

    test("a doctor whose harness selection is refused says so on standard error and ends the process with status 1", () => {
        const child = spawnSync(process.execPath, ["src/index.ts", "doctor", "--harness", "omp"], {
            cwd: join(import.meta.dir, ".."),
            env: {
                ...process.env,
                HOME: entrypointHome,
                XDG_DATA_HOME: entrypointDataRoot,
                // Bun colors standard error where the caller's environment forces color.
                FORCE_COLOR: "0",
            },
            encoding: "utf8",
        });
        expect([child.status, child.stdout, child.stderr]).toEqual([
            1,
            "",
            "Invalid --harness value: omp (expected opencode or pi)\n",
        ]);
    });

    /** The home that the system records for the login, as `getent passwd <user id>` prints it; the runtime's own answer follows `HOME`. */
    const loginHome = (): string =>
        spawnSync("getent", ["passwd", String(process.getuid?.())], {
            encoding: "utf8",
        }).stdout.split(":")[5] ?? "";

    /** A launch of one login: the `HOME` that it has, and the data home where it names one. */
    type Launch = {
        who: string;
        HOME: string;
        XDG_DATA_HOME?: string;
        EIDNARA_TEST_DATA_DIR?: string;
    };

    /** The standard output of `cmd` in a process of its own: a launch of one login, whose temporary directory, harness and settings lie below `root`. */
    async function launched(root: string, { who: _who, ...named }: Launch, cmd: string[]) {
        const {
            XDG_DATA_HOME: _named,
            EIDNARA_LOG_PATH: _chosen,
            EIDNARA_TEST_DATA_DIR: _suite,
            ...login
        } = process.env;
        const child = Bun.spawn({
            cmd: [process.execPath, ...cmd],
            cwd: join(import.meta.dir, ".."),
            env: {
                ...login,
                // The logger writes nothing under `test`, and a session's line from `info` on.
                NODE_ENV: "production",
                EIDNARA_LOG_LEVEL: "info",
                TMPDIR: join(root, "tmp"),
                // The doctor looks for the harness there, and no test depends on the install of this machine.
                PATH: join(root, "bin"),
                XDG_CONFIG_HOME: join(root, ".config"),
                PI_CODING_AGENT_DIR: join(root, ".pi", "agent"),
                OPENCODE_CONFIG_DIR: join(root, ".config", "opencode"),
                BUN_RUNTIME_TRANSPILER_CACHE_PATH: "0",
                ...named,
            },
            stdout: "pipe",
            stderr: "ignore",
        });
        const [stdout] = await Promise.all([new Response(child.stdout).text(), child.exited]);
        return stdout;
    }

    /**
     * Each launch writes a line of one session id through the plugins' logger. The log of each, at the place that the rule
     * gives and not the function that the doctor asks, then holds the line of its launch and no other, and its doctor and
     * the collector of its `--issue` report name that log. The paths hold a space.
     */
    async function expectALogEach(
        harness: "pi" | "opencode",
        launches: (root: string) => Launch[],
    ) {
        const root = mkdtempSync(join(entrypointHome, "two logs-"));
        for (const made of ["tmp", "bin"]) mkdirSync(join(root, made));
        // The doctor of OpenCode goes on only where it finds the harness.
        writeFileSync(join(root, "bin", "opencode"), "#!/bin/sh\necho 1.19.6\n", { mode: 0o755 });
        for (const launch of launches(root)) {
            const line = `setHarness("${harness}"); sessionLog("s1", "pass of ${launch.who}"); flushLogger();`;
            const script = `import { setHarness } from "@eidnara/opencode/shared/harness";\nimport { flushLogger, sessionLog } from "@eidnara/opencode/shared/logger";\n${line}`;
            await launched(root, launch, ["--eval", script]);
        }
        const collector = join(import.meta.dir, "lib", `diagnostics-${harness}.ts`);
        const collect = `import { collectDiagnostics } from ${JSON.stringify(collector)};\nconsole.log(JSON.stringify((await collectDiagnostics(${JSON.stringify(root)})).logFile));`;
        const harnessDir = join(root, "tmp", `eidnara-${process.getuid?.()}`, harness);
        const ofLogin = join(loginHome(), ".local", "share");
        for (const launch of launches(root)) {
            const dataHome =
                launch.XDG_DATA_HOME ??
                launch.EIDNARA_TEST_DATA_DIR ??
                join(launch.HOME, ".local", "share");
            const digits = createHash("sha256").update(dataHome).digest("hex").slice(0, 16);
            const logDir =
                dataHome === ofLogin ? harnessDir : join(harnessDir, `data-home-${digits}`);
            const log = join(logDir, "eidnara.log");
            const lines = readFileSync(log, "utf8").split("\n").filter(Boolean);
            expect(lines.map((line) => line.replace(/^\[[^\]]+\] /, ""))).toEqual([
                `[eidnara][s1] pass of ${launch.who}`,
            ]);
            // The directory of a data home is private, as the harness's own is.
            expect(statSync(logDir).mode & 0o777).toBe(0o700);
            // A doctor of the login's own home would read this machine's files.
            if (dataHome === ofLogin) continue;
            const doctor = await launched(root, launch, [
                "src/index.ts",
                "doctor",
                "--harness",
                harness,
            ]);
            expect(doctor).toContain(`Log file: ${log} (0 KB)`);
            if (harness === "pi")
                expect(doctor.match(/Last plugin log line: .*/g)).toEqual([
                    expect.stringMatching(new RegExp(`\\[s1\\] pass of ${launch.who}$`)),
                ]);
            const collected = await launched(root, launch, ["--eval", collect]);
            expect(JSON.parse(collected.trim().split("\n").at(-1) ?? "null")).toMatchObject({
                path: log,
                exists: true,
            });
        }
    }

    // One launch names a data home, and two have a `HOME` each and name the data home that they would have without.
    test.each([
        "pi",
        "opencode",
    ] as const)("two data homes of one login keep a %s log each, and the doctor of each reads its own", async (harness) => {
        await expectALogEach(harness, (root) => [
            { who: "acme", HOME: root, XDG_DATA_HOME: join(root, "acme") },
            ...["alice", "bob"].map((who) => ({
                who,
                HOME: join(root, who),
                XDG_DATA_HOME: join(root, who, ".local", "share"),
            })),
        ]);
    }, 60_000);

    // Two launches name no data home and differ in `HOME` alone, a third moves its store by the test override under the
    // `HOME` of the first, and one has the login's own home.
    test.each([
        "pi",
        "opencode",
    ] as const)("launches that differ in HOME alone keep a %s log each, and the login's own home keeps the harness's", async (harness) => {
        await expectALogEach(harness, (root) => [
            ...["carol", "dave"].map((who) => ({ who, HOME: join(root, who) })),
            { who: "erin", HOME: join(root, "carol"), EIDNARA_TEST_DATA_DIR: join(root, "erin") },
            { who: "the login", HOME: loginHome() },
        ]);
    }, 60_000);

    test("subprocess entrypoint dispatches a daemon action as one JSON result", async () => {
        const cliRoot = join(import.meta.dir, "..");
        const child = Bun.spawn({
            cmd: [process.execPath, "src/index.ts", "daemon", "status", "--json"],
            cwd: cliRoot,
            env: {
                ...process.env,
                XDG_DATA_HOME: entrypointDataRoot,
                EIDNARA_TEST_DATA_DIR: entrypointDataRoot,
                HOME: entrypointHome,
            },
            stdout: "pipe",
            stderr: "pipe",
        });

        const [exit, stdout, stderr] = await Promise.all([
            child.exited,
            new Response(child.stdout).text(),
            new Response(child.stderr).text(),
        ]);

        expect(exit).toBe(1);
        expect(stderr).toBe("");
        const lines = stdout.trim().split("\n");
        expect(lines).toHaveLength(1);
        expect(JSON.parse(lines[0] ?? "")).toMatchObject({
            schema: "eidnara.daemon/v1",
            command: "status",
            ok: false,
        });
    });
});
