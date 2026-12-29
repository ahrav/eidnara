import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fetchedPiPath, isFetchedFor } from "@eidnara/opencode/shared/host-lifecycle/paths";
import npmPackage from "../../../../release/pi-runner/package.json";
import npmLock from "../../../../release/pi-runner/package-lock.json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import {
    fetchedPi,
    fetchPi,
    offerPi,
    PINNED_NODE,
    PINNED_PI_RELEASES,
    publish,
    RUNNER_STEPS,
    type RunnerSteps,
    runnerRoot,
    whyNotPinned,
} from "./pi-runner";
import type { PromptIO } from "./prompts";

const PI = productionInputs.harnesses.pi;
const NEWEST = PINNED_PI_RELEASES.at(-1);
const newest = [PI, ...PI.also_qualified].find(({ version }) => version === NEWEST) ?? PI;
const sha256 = (text: string) => new Bun.CryptoHasher("sha256").update(text).digest("hex");

let data: string;
beforeEach(() => {
    data = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-runner-")));
});
afterEach(() => rmSync(data, { recursive: true, force: true }));

const PI_OF_USER = { path: "/usr/bin/pi", version: "99.0.0" };

/** Writes `text` to `path` below the test's directory, and gives the whole path. */
function lay(path: string, text: string): string {
    const file = join(data, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
    return file;
}

describe("the lock that npm gets", () => {
    it("names the newest pinned Pi and its Node.js at their places, each with its digest and none with an address", () => {
        const { "": top, ...packages } = npmLock.packages;
        expect(top.dependencies).toEqual(npmPackage.dependencies);
        expect(
            Object.fromEntries(Object.entries(packages).map(([at, { version }]) => [at, version])),
        ).toEqual({
            ...newest.closure.anchors["pi-install"].packages,
            "node_modules/node-linux-x64": PINNED_NODE,
        });
        for (const entry of Object.values(packages)) {
            expect(entry.integrity).toMatch(/^sha512-[A-Za-z0-9+/]{86}==$/);
            // With one the user's own registry would not be asked.
            expect(entry).not.toHaveProperty("resolved");
        }
    });
});

describe("whether a Pi is a pinned one", () => {
    const { source_path } = PI.closure.anchors["pi-install"];
    const own = "node_modules/@earendil-works/pi-coding-agent";
    const file = (source_root: string, path: string, text: string) => ({
        path,
        source_root,
        source_path: path,
        size_bytes: Buffer.byteLength(text),
        sha256: sha256(text),
    });
    const manifest = () => [
        file("pi-install", source_path, "pi"),
        file("pi-install", `${own}/node_modules/jiti/index.js`, "jiti"),
        file("runtime", "node", "a build of nodejs.org"),
    ];

    it.if(process.platform !== "win32")(
        "goes by each file, also where Pi's own installer lays the packages beside it",
        () => {
            const program = lay("bin/node", "");
            const pi = lay(`npm/lib/${source_path}`, `#!${program}\n`);
            const says = `#!/bin/sh\necho ${program}\n`;
            writeFileSync(program, says);
            chmodSync(program, 0o755);
            const files = () => [
                file("pi-install", source_path, `#!${program}\n`),
                manifest()[1] ?? file("", "", ""),
                file("runtime", "node", says),
            ];
            const link = join(data, "pi");
            symlinkSync(pi, link);
            const why = (version: string | null = PI.version, of = files) =>
                whyNotPinned({ path: link, version }, of);

            const jiti = `${own}/node_modules/jiti/index.js`;
            expect(why()).toBe(`${jiti} in it is not the file that Pi ${PI.version} has`);
            lay("npm/lib/node_modules/jiti/index.js", "jiti");
            expect(why()).toBeUndefined();
            // The one below Pi counts where both are there.
            lay(`npm/lib/${jiti}`, "another");
            expect(why()).toContain("jiti");
            lay(`npm/lib/${jiti}`, "jiti");
            expect(why()).toBeUndefined();
            expect(why(PI.version, manifest)).toContain("bundle");

            // The daemon follows no link below the install and takes no longer file, whatever it reads there.
            rmSync(join(data, "npm/lib/node_modules/jiti"), { recursive: true });
            const [below, away] = [join(data, "npm/lib", jiti), join(data, "away")];
            for (const at of [below, dirname(below)]) {
                renameSync(at, away);
                symlinkSync(away, at);
                expect([at, why()]).toEqual([at, expect.stringContaining("jiti")]);
                rmSync(at);
                renameSync(away, at);
                expect([at, why()]).toEqual([at, undefined]);
            }
            const [first, second, third] = files();
            const longer = [{ ...second, size_bytes: 5 }, first, third] as ReturnType<typeof files>;
            expect(why(PI.version, () => longer)).toContain("jiti");

            // As a distribution builds it: the version is the same, and the file is not.
            const built = () => [...files().slice(0, 2), ...manifest().slice(2)];
            expect(why(PI.version, built)).toBe(
                `it runs on another Node.js than ${PINNED_NODE} from nodejs.org`,
            );
            expect(why("99.0.0")).toBe("this is Pi 99.0.0");
            expect(why(null)).toBe("this is Pi of a release that it does not tell");
            writeFileSync(program, "#!/bin/sh\nexit 1\n");
            expect(why()).toBe("it does not say which Node.js runs it");
            rmSync(link);
            writeFileSync(link, "#!/bin/sh\n");
            expect(why()).toBe("its launcher does not show where Pi lies");
        },
    );
});

describe.if(process.platform !== "win32")("the fetch", () => {
    /** An npm that notes how it was run and ends as `end` says. */
    function npm(end: string): string[] {
        const program = lay("npm.sh", `#!/bin/sh\necho "$@" > ran\nenv > env\n${end}\n`);
        chmodSync(program, 0o755);
        return [program];
    }
    const directory = () => fetchedPiPath(data);
    /** Whether a process has ended, also where nobody has asked for its status. */
    function isGone(pid: number): boolean {
        const { status, stdout } = spawnSync("ps", ["-o", "stat=", "-p", String(pid)]);
        return status !== 0 || String(stdout).startsWith("Z");
    }

    it("runs one `npm ci` without scripts beside our two files, with the settings of no project", async () => {
        const { npm_execpath, npm_command, npm_config_registry } = process.env;
        // As `npx` hands them on.
        process.env.npm_execpath = "/usr/lib/npm/bin/npm-cli.js";
        process.env.npm_config_registry = "http://project.example";
        process.env.NPM_CONFIG_USERCONFIG = "/home/user/.config/npmrc";
        try {
            lay("eidnara/pi-runner/of-before", "");
            // No process has the number of the one, and this test's parent that of the other.
            lay("eidnara/pi-runner.4194305.part/of-a-fetch-that-was-killed", "");
            lay(`eidnara/pi-runner.${process.ppid}.part/of-one-that-runs`, "");
            const whole = () => (existsSync(join(directory(), "of-before")) ? NEWEST : "early");
            expect(await fetchPi(data, PI_OF_USER, npm("exit 0"), whole)).toBeUndefined();
        } finally {
            delete process.env.npm_execpath;
            delete process.env.npm_command;
        }
        const seen = () => readFileSync(join(directory(), "env"), "utf8");
        expect(seen()).not.toContain("project.example");
        expect(seen()).toContain("NPM_CONFIG_USERCONFIG=/home/user/.config/npmrc");
        expect(readdirSync(join(data, "eidnara")).sort()).toEqual([
            "pi-runner",
            `pi-runner.${process.ppid}.part`,
        ]);
        expect(readdirSync(directory()).sort()).toEqual([
            "env",
            "package-lock.json",
            "package.json",
            "ran",
        ]);
        const ran = readFileSync(join(directory(), "ran"), "utf8").trim().split(" ");
        expect(ran[0]).toBe("ci");
        expect(ran).toEqual(
            expect.arrayContaining([
                "--ignore-scripts",
                "--no-workspaces",
                "--no-global",
                "--install-strategy=hoisted",
                "--no-dry-run",
                "--no-package-lock-only",
            ]),
        );
        // What the user's own shell sets counts.
        try {
            expect(await fetchPi(data, PI_OF_USER, npm("exit 0"), () => NEWEST)).toBeUndefined();
            expect(seen()).toContain("npm_config_registry=http://project.example");
        } finally {
            for (const [name, value] of Object.entries({
                npm_execpath,
                npm_command,
                npm_config_registry,
                NPM_CONFIG_USERCONFIG: undefined,
            }))
                if (value === undefined) delete process.env[name];
                else process.env[name] = value;
        }
        for (const [name, content] of [
            ["package.json", npmPackage],
            ["package-lock.json", npmLock],
        ] as const)
            expect(JSON.parse(readFileSync(join(directory(), name), "utf8"))).toEqual(content);
    });

    it("notes the Pi that it fetches for where that one is of a pinned release, and of another one nothing", async () => {
        const { source_path } = PI.closure.anchors["pi-install"];
        const node = lay("bin/node", "");
        writeFileSync(node, `#!/bin/sh\necho ${node}\n`);
        chmodSync(node, 0o755);
        const entrypoint = lay(`npm/lib/${source_path}`, `#!${node}\n`);
        const path = join(data, "pi");
        symlinkSync(entrypoint, path);
        const own = { path, version: PI.version };
        const fetchFor = (pi: typeof own) => fetchPi(data, pi, npm("exit 0"), () => NEWEST);

        await fetchFor({ ...own, version: "99.0.0" });
        expect(isFetchedFor(directory(), { entrypoint, node })).toBeFalse();
        // By its releases a session on this one would go on with its own files.
        expect(fetchedPi(directory(), own)).toBeUndefined();
        expect(fetchedPi(directory(), PI_OF_USER)).toBe("torn");
        await fetchFor(own);
        expect(isFetchedFor(directory(), { entrypoint, node })).toBeTrue();
        expect(fetchedPi(directory(), own)).toBe("torn");
    });

    it("gives the new one its name, or the old one back where that cannot be", () => {
        const [part, name] = [join(data, "pi-runner.7.part"), join(data, "pi-runner")];
        const fill = () => {
            lay("pi-runner.7.part/new", "");
            lay("pi-runner/old", "");
        };
        fill();
        publish(part, name);
        expect(readdirSync(data)).toEqual(["pi-runner"]);
        expect(readdirSync(name)).toEqual(["new"]);
        rmSync(name, { recursive: true });
        fill();
        const second = (from: string, to: string) => {
            if (from === part) throw new Error("EXDEV");
            renameSync(from, to);
        };
        expect(() => publish(part, name, second)).toThrow("EXDEV");
        expect(readdirSync(data).sort()).toEqual(["pi-runner", "pi-runner.7.part"]);
        expect(readdirSync(name)).toEqual(["old"]);
    });

    it("leaves no part where it ends by an error of its own", async () => {
        const broken = fetchPi(data, PI_OF_USER, npm("exit 0"), () => {
            throw new Error("EIO");
        });
        await expect(broken).rejects.toThrow("EIO");
        expect(readdirSync(join(data, "eidnara"))).toEqual([]);
    });

    it("ends what an npm leaves running, and does not wait for it", async () => {
        const left = join(data, "left");
        const started = performance.now();
        // As a script of a site with a helper behind it, which holds the pipe of npm's errors.
        expect(await fetchPi(data, PI_OF_USER, npm(`sleep 20 & echo $! > ${left}; exit 7`))).toBe(
            "7",
        );
        expect(performance.now() - started).toBeLessThan(10_000);
        const helper = Number(readFileSync(left, "utf8"));
        for (let look = 0; look < 100 && !isGone(helper); look += 1) await Bun.sleep(20);
        expect(isGone(helper)).toBeTrue();
    });

    it("takes npm and its part with it where the command ends under it", async () => {
        const left = join(data, "npm-runs");
        const [program] = npm(`echo $$ > ${left}.new; mv ${left}.new ${left}; sleep 20`);
        const code = `const { fetchPi } = await import(${JSON.stringify(join(import.meta.dir, "pi-runner.ts"))}); process.on("SIGTERM", () => process.exit(1)); await fetchPi(${JSON.stringify(data)}, ${JSON.stringify(PI_OF_USER)}, [${JSON.stringify(program)}]);`;
        const command = Bun.spawn([process.execPath, "-e", code], { stderr: "inherit" });
        for (let look = 0; look < 400 && !existsSync(left); look += 1) await Bun.sleep(20);
        const runs = Number(readFileSync(left, "utf8"));
        expect(readdirSync(join(data, "eidnara"))).toEqual([`pi-runner.${command.pid}.part`]);
        command.kill("SIGTERM");
        expect(await command.exited).toBe(1);
        expect(readdirSync(join(data, "eidnara"))).toEqual([]);
        for (let look = 0; look < 100 && !isGone(runs); look += 1) await Bun.sleep(20);
        expect(isGone(runs)).toBeTrue();
    });

    it("counts what a killed fetch holds of the disk as free", () => {
        const free = RUNNER_STEPS.freeBytes(data) ?? 0;
        lay("eidnara/pi-runner.4194305.part/held", "x".repeat(40_000_000));
        // The rest of the disk can change by the way.
        expect(Math.abs((RUNNER_STEPS.freeBytes(data) ?? 0) - free)).toBeLessThan(20_000_000);
    });

    it("says why nothing came, and does not take what is not the daemon's", async () => {
        const failed = (text: string) =>
            fetchPi(data, PI_OF_USER, npm(`echo '${text}' >&2; exit 1`));
        expect(await failed("npm error code EINTEGRITY\nnpm error wanted a but got b")).toStartWith(
            "the registry of your npm handed out another archive than npm's own registry has",
        );
        expect(
            await failed(
                "npm error code E404\nnpm error 404 Not Found - GET http://r/node-linux-x64",
            ),
        ).toContain(`under Node.js ${PINNED_NODE} from nodejs.org brings the daemon both`);
        expect(
            await failed(
                "npm error code E401\nnpm error A log is in: /h/_logs/x-debug-0.log\u001b[2J",
            ),
        ).toBe("code E401");
        expect(await fetchPi(data, PI_OF_USER, npm("exit 7"))).toBe("7");
        expect(await fetchPi(data, PI_OF_USER, [join(data, "none")])).toContain("ENOENT");
        expect(await fetchPi(data, PI_OF_USER, npm("exit 0"))).toBe(
            "npm laid other files than the daemon takes",
        );
        // A fetch that failed leaves nothing of its own, and what was there before.
        expect(readdirSync(join(data, "eidnara"))).toEqual([]);
        expect(fetchedPi(directory())).toBeUndefined();
        lay("eidnara/pi-runner/of-before", "");
        await failed("npm error code E401");
        expect(readdirSync(join(data, "eidnara"))).toEqual(["pi-runner"]);
        expect(readdirSync(directory())).toEqual(["of-before"]);
        expect(fetchedPi(directory())).toBe("torn");
    });
});

describe.if(process.platform === "linux" && process.arch === "x64")(
    "where a fetch would go",
    () => {
        const before = process.env.XDG_DATA_HOME;
        beforeEach(() => {
            process.env.XDG_DATA_HOME = data;
        });
        afterEach(() => {
            if (before === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = before;
        });

        it("is refused where the launcher would refuse Eidnara's own directory, and nothing is written", () => {
            chmodSync(data, 0o700);
            const own = join(data, "eidnara");
            expect(runnerRoot()).toEqual({ root: data });
            expect(readdirSync(data)).toEqual([]);
            mkdirSync(own, { mode: 0o700 });
            expect(runnerRoot()).toEqual({ root: data });
            chmodSync(own, 0o770);
            expect(runnerRoot()).toEqual({
                refused: expect.stringContaining("open to other users"),
            });
            rmSync(own, { recursive: true });
            mkdirSync(join(data, "elsewhere"), { mode: 0o700 });
            symlinkSync(join(data, "elsewhere"), own);
            expect(runnerRoot()).toEqual({
                refused: expect.stringContaining(`Eidnara cannot use '${own}': `),
            });
            expect(readdirSync(join(data, "elsewhere"))).toEqual([]);
        });
    },
);

describe.if(process.platform === "linux" && process.arch === "x64")("the offer of a fetch", () => {
    const NAMED = { history_summarizer: { model: "anthropic/m", disallowed_tools: [] } };
    const WITHOUT =
        "Without a Pi of its own Eidnara does not fold history or sort memories for your Pi sessions. Stored memories stay available.";

    async function offered(yes: boolean, own: Partial<RunnerSteps> = {}, settings: object = NAMED) {
        const said: string[] = [];
        const say = (kind: string) => (text: string) => void said.push(`${kind}: ${text}`);
        const prompts = {
            log: { info: say("info"), warn: say("warn"), message: say("message") },
            confirm: async (question: string, byEnter?: boolean) => {
                said.push(`asked: ${question} [${byEnter}]`);
                return yes;
            },
            spinner: () => ({ start: say("start"), stop: say("stop") }),
        } as unknown as PromptIO;
        let fetches = 0;
        const steps: RunnerSteps = {
            root: () => ({ root: data }),
            hasPi: () => false,
            freeBytes: () => 10_000_000_000,
            fetch: async () => {
                fetches += 1;
                return undefined;
            },
            ...own,
        };
        await offerPi(prompts, settings, { path: "/usr/bin/pi", version: "99.0.0" }, steps);
        return { said, fetches };
    }

    it("names the source and all that it takes of the disk, and fetches by a yes alone", async () => {
        const yes = await offered(true);
        expect(yes.said[0]).toContain(
            `Fetch Pi ${NEWEST} and Node.js ${PINNED_NODE} from the registry of your npm? 63 MB to load, and 364 MB of the disk for good: 221 MB as fetched and 143 MB for the daemon's copy, `,
        );
        // Enter alone fetches nothing.
        expect(yes.said[0]).toEndWith(
            "Your own Pi, your Node.js and your PATH stay as they are. [false]",
        );
        expect(yes.fetches).toBe(1);
        expect(yes.said.at(-1)).toStartWith("info: The next Pi session gives them to the daemon. ");

        const no = await offered(false);
        expect(no.fetches).toBe(0);
        expect(no.said.slice(1)).toEqual([
            `warn: ${WITHOUT} To fetch them later, run \`eidnara setup --harness pi\` again.`,
        ]);
        // Nothing is written ahead of the yes.
        expect(readdirSync(data)).toEqual([]);
        const failed = await offered(true, { fetch: async () => "code E401" });
        expect(failed.said.at(-1)).toBe(
            `warn: Pi ${NEWEST} and Node.js ${PINNED_NODE} did not come: code E401. ${WITHOUT} To try once more, run \`eidnara setup --harness pi\` again.`,
        );
        const broken = await offered(true, { fetch: () => Promise.reject(new Error("EROFS")) });
        expect(broken.said.at(-1)).toContain(" did not come: EROFS. ");
    });

    it("is not made where the daemon has a Pi, has nothing to do, or is another's", async () => {
        const has = await offered(true, { hasPi: () => true });
        const settings = [
            {},
            { ...NAMED, enabled: false },
            { ...NAMED, compaction: { enabled: false }, memory: { enabled: false } },
            { ...NAMED, host: { connection_file: "/run/c.json" } },
        ];
        for (const { said, fetches } of [
            has,
            ...(await Promise.all(settings.map((of) => offered(true, {}, of)))),
        ])
            expect([said, fetches]).toEqual([[], 0]);
        const sorts = await offered(false, {}, { ...NAMED, compaction: { enabled: false } });
        expect(sorts.said[0]).toStartWith("asked: To sort memories for your Pi sessions, ");
    });

    it("says why it is not made where the daemon could not take the files, or the disk has no room", async () => {
        const refused = await offered(true, { root: () => ({ refused: "It is open to others." }) });
        expect(refused).toEqual({
            said: [
                `warn: Setup fetches no Pi for Eidnara's own calls, since its daemon could not take it. It is open to others. ${WITHOUT}`,
            ],
            fetches: 0,
        });
        const full = await offered(true, { freeBytes: () => 425_000_000 });
        expect(full.said).toEqual([
            `warn: Eidnara can fetch a Pi for its own calls, which needs 426 MB free below ${data}, and 425 MB are. ${WITHOUT} Once there is room, run \`eidnara setup --harness pi\` again.`,
        ]);
        expect((await offered(true, { freeBytes: () => undefined })).fetches).toBe(1);
        expect(existsSync(fetchedPiPath(data))).toBeFalse();
    });
});
