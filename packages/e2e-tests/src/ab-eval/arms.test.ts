import { Database } from "bun:sqlite";
import { afterEach, beforeEach, describe, expect, it, jest, spyOn } from "bun:test";
import { spawn, spawnSync } from "node:child_process";
import {
    linkSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import lock from "../../../../release/production-inputs.lock.json";
import * as opencodeRunner from "../opencode-runner/spawn";
import { PiRpcProtocol } from "../pi-runner/rpc-client";
import { processStartTimeMs } from "../rust-runner/hermetic-host";
import {
    Arm,
    armSpec,
    DRAIN_MS,
    inheritedHarnessEnv,
    MODEL_REF,
    OpencodeArm,
    PiArm,
    type PromptResult,
    piArmLaunch,
    piOutcome,
} from "./arms";
import { marksOf } from "./compare";
import { StillRunningError } from "./deadline";
import { descendants } from "./procs";

describe("Pi arm process", () => {
    it("runs the closure's pinned bundle entrypoint with Node's and jiti's caches off", () => {
        const entry = `/install/${lock.harnesses.pi.closure.anchors["pi-install"].source_path}`;
        const plugin = resolve(import.meta.dir, "../../../pi-plugin");
        const flags = [
            "--mode",
            "rpc",
            "--no-extensions",
            "--no-skills",
            "--no-prompt-templates",
            "--no-themes",
        ];
        for (const [name, extension] of [
            ["pi-off", []],
            ["pi-on", ["--extension", plugin]],
            ["pi-onraw", ["--extension", plugin]],
            ["pi-keyed", ["--extension", "builtin:mcp"]],
        ] as const) {
            expect(piArmLaunch(armSpec(name), "/install")).toEqual({
                args: [entry, ...flags, ...extension, "--model", MODEL_REF],
                switches: {
                    NODE_DISABLE_COMPILE_CACHE: "1",
                    JITI_FS_CACHE: "false",
                    PI_CACHE_RETENTION: "short",
                },
            });
        }
    });

    it("loads the plugin with its memory off as with it on, under the model that a run names", () => {
        const launch = (memory: "eidnara" | "eidnara_off", model?: string) =>
            piArmLaunch({ memory }, "/install", model).args;
        expect(launch("eidnara_off")).toEqual(launch("eidnara"));
        expect(launch("eidnara_off", "amazon-bedrock/invented").slice(-2)).toEqual([
            "--model",
            "amazon-bedrock/invented",
        ]);
    });

    it("leaves the note tool out by Pi's own switch, and by nothing else of its launch", () => {
        const launch = (memory: "eidnara" | "eidnara_light" | "eidnara_no_notes") =>
            piArmLaunch({ memory }, "/install").args;
        expect(launch("eidnara_light")).toEqual(launch("eidnara"));
        const without = launch("eidnara_no_notes");
        const at = without.indexOf("--exclude-tools");
        expect(without.splice(at, 2)).toEqual(["--exclude-tools", "eidnara_note"]);
        expect(without).toEqual(launch("eidnara"));
    });

    it("keeps ambient secrets out of the agent's inherited environment", () => {
        const env = inheritedHarnessEnv({
            PATH: "/usr/bin",
            LANG: "C.UTF-8",
            GITHUB_TOKEN: "ghp_real",
            ANTHROPIC_API_KEY: "sk-real",
            OPENAI_API_KEY: "sk-real",
            DATABASE_URL: "postgres://u:p@h/db",
            AWS_SESSION_TOKEN: "real",
            EIDNARA_LAUNCH_NONCE: "n",
            NODE_ENV: "test",
        });
        expect(env).toEqual({ PATH: "/usr/bin", LANG: "C.UTF-8" });
    });
});

describe("arm names", () => {
    it("maps the five supported names to their specs", () => {
        expect(["pi-off", "pi-on", "pi-onraw", "oc-off", "oc-on"].map(armSpec)).toEqual([
            { name: "pi-off", harness: "pi", memory: "none", stripClosureTemperature: false },
            { name: "pi-on", harness: "pi", memory: "eidnara", stripClosureTemperature: true },
            { name: "pi-onraw", harness: "pi", memory: "eidnara", stripClosureTemperature: false },
            { name: "oc-off", harness: "opencode", memory: "none", stripClosureTemperature: false },
            {
                name: "oc-on",
                harness: "opencode",
                memory: "eidnara",
                stripClosureTemperature: true,
            },
        ]);
    });

    it("names a keyed arm for each harness, which strips nothing", () => {
        expect(["pi-keyed", "oc-keyed"].map(armSpec)).toEqual([
            { name: "pi-keyed", harness: "pi", memory: "keyed", stripClosureTemperature: false },
            {
                name: "oc-keyed",
                harness: "opencode",
                memory: "keyed",
                stripClosureTemperature: false,
            },
        ]);
    });

    it("rejects a name outside the supported set", () => {
        expect(() => armSpec("pi-of")).toThrow(/pi-of/);
        expect(() => armSpec("")).toThrow();
    });
});

class FailingTeardownArm extends Arm {
    async openSession(): Promise<void> {}
    async prompt(): Promise<PromptResult> {
        return { answer: "", ms: 0 };
    }
    async closeSession(): Promise<void> {
        throw new Error("harness still running");
    }
    harnessPid(): number | undefined {
        return undefined;
    }
    harnessDataDirs(): string[] {
        return [];
    }
    sessionId(): string | null {
        return null;
    }
}

/** An arm of no directory, for the cases that write nothing. */
const ctx = {
    root: "/nonexistent/arm",
    resultsDir: "/nonexistent/results",
    workdir: "/nonexistent/work",
    sandboxDir: "",
    enforceWindow: false,
    onCall: () => {},
    fixtureBin: "/nonexistent/fixture",
};

describe("host liveness", () => {
    class DeadHostArm extends FailingTeardownArm {
        harnessPid(): number | undefined {
            return process.pid;
        }
        hostPid(): number | undefined {
            return 2 ** 22 + 1;
        }
    }

    it("fails an Eidnara arm whose host is gone and leaves an off arm alone", () => {
        expect(() => new DeadHostArm(armSpec("pi-on"), ctx).assertAlive("0:1")).toThrow(
            /host.*0:1/,
        );
        expect(() => new DeadHostArm(armSpec("pi-off"), ctx).assertAlive("0:1")).not.toThrow();
    });

    it("treats a zombie harness as gone", async () => {
        // The background `sleep 0.1` exits while `sh` waits on the foreground `sleep 30`, so it
        // stays a zombie child of `sh` until then.
        const sh = spawn("/bin/sh", ["-c", "sleep 0.1 & exec sleep 30"], { stdio: "ignore" });
        try {
            await Bun.sleep(400);
            const zombie = descendants(sh.pid as number).find((pid) => {
                const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
                return stat.slice(stat.lastIndexOf(")") + 2).split(" ")[0] === "Z";
            });
            expect(zombie).toBeDefined();
            class ZombieHarnessArm extends FailingTeardownArm {
                harnessPid(): number | undefined {
                    return zombie;
                }
            }
            expect(() => new ZombieHarnessArm(armSpec("pi-off"), ctx).assertAlive("0:1")).toThrow(
                /harness.*0:1/,
            );
        } finally {
            sh.kill("SIGKILL");
        }
    });

    it("fails a keyed arm whose turn was offered fewer than its two tools", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-keyed-arm-"));
        const arm = new DeadHostArm(armSpec("oc-keyed"), {
            ...ctx,
            root,
            resultsDir: root,
            upstream: async () => {
                throw new Error("a scripted turn forwards no call");
            },
        });
        const request = async (...offers: string[]) => {
            const response = await fetch(`${arm.main.http1Url}/model/x/converse`, {
                method: "POST",
                body: JSON.stringify({
                    messages: [{ role: "user", content: [{ text: "hello" }] }],
                    toolConfig: { tools: offers.map((name) => ({ toolSpec: { name } })) },
                }),
            });
            expect(response.status).toBe(200);
        };
        const turn = (key: string) => {
            const steps = [{ kind: "text" as const, text: "Hello." }];
            const scripted = {
                index: 0,
                kind: "filler" as const,
                user: "hello",
                steps,
                factIds: [],
            };
            arm.setTurn({ key, turn: scripted, probe: null, deadlineAt: Date.now() + 10_000 });
        };
        try {
            await arm.start();
            turn("0:0");
            // A turn that ended ahead of its first request says nothing of the tools.
            expect(() => arm.assertAlive("0:0", "timeout")).not.toThrow();
            // One that was answered without a request the gateway knows is no turn of a keyed arm.
            expect(() => arm.assertAlive("0:0")).toThrow("offered no keyed_lookup, keyed_search");
            await request("bash", "keyed_lookup");
            // The two tools come too late for a turn that began without one of them.
            await request("bash", "keyed_lookup", "keyed_search");
            expect(() => arm.assertAlive("0:0")).toThrow("turn 0:0 offered no keyed_search");
            turn("0:2");
            await request("bash", "keyed_search");
            expect(() => arm.assertAlive("0:2")).toThrow("turn 0:2 offered no keyed_lookup");
            // An error behind a request says nothing for the turn: the request had its tools or it had not.
            expect(() => arm.assertAlive("0:2", "timeout")).toThrow(
                "turn 0:2 offered no keyed_lookup",
            );
            turn("0:1");
            await request("bash", "keyed_lookup", "keyed_search");
            // A subagent of the harness can have fewer tools than the agent that started it.
            await request("bash");
            expect(() => arm.assertAlive("0:1")).not.toThrow();
        } finally {
            await arm.main.stop();
            await arm.closure.stop();
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails any arm whose harness is gone", () => {
        class DeadHarnessArm extends FailingTeardownArm {
            harnessPid(): number | undefined {
                return 2 ** 22 + 1;
            }
        }
        expect(() => new DeadHarnessArm(armSpec("pi-off"), ctx).assertAlive("0:1")).toThrow(
            /harness.*0:1/,
        );
    });
});

describe("an arm's gateways", () => {
    it("both forward to the upstream of the arm's context", async () => {
        const sent: unknown[] = [];
        const arm = new FailingTeardownArm(armSpec("pi-off"), {
            ...ctx,
            upstream: async (command) => {
                sent.push(command.input.messages);
                return { usage: { inputTokens: 1 } };
            },
        });
        // A request that offers no `bash` is no call of the agent, so a gateway forwards it.
        const forward = async (gateway: Arm["main"], said: string) => {
            const messages = [{ role: "user", content: [{ text: said }] }];
            const response = await fetch(`${gateway.http1Url}/model/x/converse`, {
                method: "POST",
                body: JSON.stringify({ messages }),
            });
            expect(response.status).toBe(200);
            return messages;
        };
        try {
            await arm.start();
            const main = await forward(arm.main, "An invented call of the main gateway.");
            const closure = await forward(arm.closure, "An invented call of the closure gateway.");
            expect(sent).toEqual([main, closure]);
        } finally {
            await arm.main.stop();
            await arm.closure.stop();
        }
    });
});

describe("Pi arm teardown", () => {
    it("reports a Pi process that survived its shutdown", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        const harness = spawn("/bin/sleep", ["30"], { stdio: "ignore" });
        try {
            const arm = new PiArm(armSpec("pi-off"), {
                root,
                resultsDir: root,
                workdir: root,
                sandboxDir: "",
                enforceWindow: false,
                onCall: () => {},
                fixtureBin: "/nonexistent/fixture",
            });
            (arm as unknown as { rpc: unknown }).rpc = {
                child: harness,
                shutdown: async () => {
                    throw new Error("Pi RPC process did not exit");
                },
            };
            await expect(arm.closeSession()).rejects.toThrow("did not exit");
        } finally {
            harness.kill("SIGKILL");
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("a session's set-up", () => {
    // The harness of an earlier session of the arm could write in the arm's root. Each place is one at which the driver
    // writes ahead of the next session, or a directory on the way there.
    it.each([
        ["Pi", "home/.pi/agent/settings.json"],
        ["Pi", "home/.pi/agent/models.json"],
        ["Pi", "home/.pi/agent/mcp.json"],
        ["Pi", "home/.pi/agent"],
        ["Pi", "home/.pi"],
        ["Pi", "home"],
        ["Pi", "home/config/eidnara"],
        ["OpenCode", "home"],
        ["OpenCode", "sbin"],
        ["OpenCode", "sbin/opencode"],
        ["OpenCode", "home/config/opencode.json"],
        ["OpenCode", "home/config/eidnara/eidnara.jsonc"],
        // The daemon reads this name where no file of the other stands, and the driver writes there then.
        ["OpenCode", "home/config/eidnara/eidnara.json"],
    ])("is written through no link and into no pipe that stands in an arm of %s at %s", async (harness, place) => {
        const run = realpathSync(mkdtempSync(join(tmpdir(), "ab-set-up-")));
        const [root, next] = [join(run, "0-this"), join(run, "1-next")];
        const context = {
            // The root is the same directory however it is written.
            ...{
                root: `${root}/./`,
                resultsDir: run,
                workdir: run,
                sandboxDir: "",
                enforceWindow: false,
            },
            ...{ onCall: () => {}, fixtureBin: "/nonexistent/fixture" },
        };
        mkdirSync(next);
        writeFileSync(join(next, "theirs"), "The next arm's own.");
        try {
            const arm =
                harness === "Pi"
                    ? new PiArm(armSpec("pi-off"), context)
                    : new OpencodeArm(armSpec("oc-off"), context);
            rmSync(join(root, place), { recursive: true, force: true });
            mkdirSync(dirname(join(root, place)), { recursive: true });
            const isFile = /\.json|sbin\/opencode$/.test(place);
            const theirs = join(next, "theirs");
            const planted = {
                link: () => symlinkSync(isFile ? theirs : next, join(root, place)),
                // Of a directory's place, a file.
                pipe: () =>
                    void (isFile
                        ? spawnSync("mkfifo", [join(root, place)])
                        : writeFileSync(join(root, place), "")),
                second: () => isFile && linkSync(theirs, join(root, place)),
            };
            for (const plant of Object.values(planted)) {
                // A place of a directory takes no second name.
                if (plant() === false) continue;
                await expect(arm.openSession(1)).rejects.toThrow(
                    `${join(root, place)} is a link or no ${isFile ? "file" : "directory"}`,
                );
                rmSync(join(root, place));
            }
            expect(readdirSync(next)).toEqual(["theirs"]);
            expect(readFileSync(join(next, "theirs"), "utf8")).toBe("The next arm's own.");
        } finally {
            rmSync(run, { recursive: true, force: true });
        }
    });

    it("starts OpenCode from a launcher of this session's own, and nothing of the PATH where that one does not run", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "ab-launcher-")));
        const context = {
            ...{ root, resultsDir: root, workdir: root, sandboxDir: root, enforceWindow: false },
            ...{ onCall: () => {}, fixtureBin: "/nonexistent/fixture" },
        };
        const started: [string, number, string][] = [];
        const spawned = spyOn(opencodeRunner, "spawnOpencode").mockImplementation(
            async ({ binary = "" }) => {
                started.push([binary, statSync(binary).mode & 0o777, readFileSync(binary, "utf8")]);
                throw new Error("an invented end");
            },
        );
        const arm = new OpencodeArm(armSpec("oc-off"), context);
        try {
            await arm.main.start();
            mkdirSync(join(root, "sbin"));
            writeFileSync(join(root, "sbin/opencode"), "#!/bin/sh\n", { mode: 0o644 });
            await expect(arm.openSession(1)).rejects.toThrow("an invented end");
            expect(started).toEqual([
                [
                    join(root, "sbin/opencode"),
                    0o755,
                    expect.stringContaining(join(root, "sandbox.sh")),
                ],
            ]);
        } finally {
            spawned.mockRestore();
            await arm.main.stop();
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("arm teardown", () => {
    it("reports a harness that would not stop and still stops the gateways", async () => {
        const arm = new FailingTeardownArm(armSpec("pi-off"), {
            root: "/nonexistent/arm",
            resultsDir: "/nonexistent/results",
            workdir: "/nonexistent/work",
            sandboxDir: "",
            enforceWindow: false,
            onCall: () => {},
            fixtureBin: "/nonexistent/fixture",
        });
        const stopped: string[] = [];
        arm.main.stop = async () => {
            stopped.push("main");
        };
        arm.closure.stop = async () => {
            stopped.push("closure");
        };
        await expect(arm.stop()).rejects.toThrow("harness still running");
        expect(stopped.sort()).toEqual(["closure", "main"]);
    });
});

describe("OpenCode arm process", () => {
    it("drops a cached serve PID that now names another process", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-oc-arm-"));
        try {
            const arm = new OpencodeArm(armSpec("oc-off"), {
                root,
                resultsDir: root,
                workdir: root,
                sandboxDir: "",
                enforceWindow: false,
                onCall: () => {},
                fixtureBin: "/nonexistent/fixture",
            });
            // A port no `opencode serve` listens on, and a live PID that is this test runner.
            (arm as unknown as { oc: unknown; servePid: number }).oc = { port: 65_431 };
            (arm as unknown as { servePid: number }).servePid = process.pid;
            expect(arm.harnessPid()).toBeUndefined();
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("what an arm reads of its processes and its stores", () => {
    const armAt = (root: string) =>
        new OpencodeArm(armSpec("oc-on"), {
            root,
            resultsDir: root,
            workdir: root,
            sandboxDir: "",
            enforceWindow: false,
            onCall: () => {},
            fixtureBin: "/nonexistent/fixture",
        });

    it("finds the server in the tree of the process it started, and no other one of that shape", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-oc-arm-"));
        const start = (...words: string[]) =>
            spawn("sh", ["-c", "sleep 30 & wait", ...words], { stdio: "ignore" });
        const [child, other] = [start("serve", "65431"), start("another")];
        try {
            const arm = armAt(root) as unknown as { oc: unknown; harnessPid(): number | undefined };
            for (const pid of [undefined, other.pid]) {
                arm.oc = { port: 65_431, pid };
                expect(arm.harnessPid()).toBeUndefined();
            }
            arm.oc = { port: 65_431, pid: child.pid };
            expect(arm.harnessPid()).toBe(child.pid as number);
        } finally {
            for (const { pid } of [child, other] as { pid: number }[])
                for (const one of [...descendants(pid), pid]) process.kill(one, "SIGKILL");
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("turns memory off in the plugin's own file for the one arm that asks for it", () => {
        for (const memory of ["eidnara", "eidnara_off"] as const) {
            const root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
            const arm = new PiArm({ ...armSpec("pi-on"), memory }, armAt(root).ctx);
            const gateway = arm as unknown as { main: unknown; writeConfigs(): void };
            gateway.main = { h2Url: "http://127.0.0.1:1" };
            gateway.writeConfigs();
            const path = join(root, "home/config/eidnara/eidnara.jsonc");
            const { enabled, memory: written } = JSON.parse(readFileSync(path, "utf8"));
            rmSync(root, { recursive: true, force: true });
            expect([enabled, written.enabled]).toEqual([true, memory === "eidnara"]);
        }
    });

    it("reads what the stores hold by their pages, wherever the log of one stands", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-oc-arm-"));
        try {
            const arm = armAt(root);
            const stores = join(root, "host-data/eidnara/context");
            mkdirSync(join(stores, "kernel"), { recursive: true });
            expect(() => arm.storeSize()).toThrow();
            const open = [join(stores, "store.db"), join(stores, "kernel/kernel.sqlite")].map(
                (path) => {
                    const store = new Database(path);
                    store.run("PRAGMA page_size = 4096");
                    store.run("PRAGMA journal_mode = WAL");
                    store.run("PRAGMA wal_autocheckpoint = 0");
                    store.run("CREATE TABLE kept (text)");
                    return store;
                },
            );
            const fill = (store: Database, rows: number) => {
                for (let row = 0; row < rows; row++)
                    store.run("INSERT INTO kept VALUES (?)", ["x".repeat(3_000)]);
            };
            for (const store of open) fill(store, 50);
            const held = arm.storeSize();
            const { file, wal } = arm.storeBytes();
            // All of it stands in the logs, each page more than once. 100 rows of 3,000 bytes take a page each.
            expect([file < 50_000, wal > 2 * held]).toEqual([true, true]);
            expect(held).toBeWithin(100 * 4_096, 110 * 4_096);
            const own = () =>
                open.reduce((bytes, store) => {
                    const [pages] = store.query("PRAGMA page_count").values()[0] as [number];
                    return bytes + pages * 4_096;
                }, 0);
            expect(held).toBe(own());
            // A log that begins anew holds pages of its earlier round behind the new ones, which are of a larger store.
            for (const store of open) {
                store.run("DELETE FROM kept WHERE rowid > 5");
                store.run("VACUUM");
                store.run("PRAGMA wal_checkpoint(RESTART)");
                fill(store, 2);
            }
            expect([arm.storeSize(), own() < held]).toEqual([own(), true]);
            for (const store of open) fill(store, 50);
            for (const store of open) store.run("PRAGMA wal_checkpoint(TRUNCATE)");
            const settled = own();
            expect(arm.storeSize()).toBe(settled);
            expect(arm.storeBytes()).toMatchObject({ file: settled, wal: 0 });
            for (const store of open) store.close();
            // The read leaves no file: the daemon refuses a sealed index with one more than its list names.
            const before = readdirSync(stores, { recursive: true }).sort();
            expect(before).toEqual(["kernel", "kernel/kernel.sqlite", "store.db"]);
            expect(arm.storeSize()).toBe(settled);
            expect(readdirSync(stores, { recursive: true }).sort()).toEqual(before);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("sums the two stores and their sidecars by kind, and nothing else beside them", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-oc-arm-"));
        try {
            const arm = armAt(root);
            const stores = join(root, "host-data/eidnara/context");
            mkdirSync(join(stores, "kernel/leases"), { recursive: true });
            const write = (name: string, bytes: number) =>
                writeFileSync(join(stores, name), "x".repeat(bytes));
            write("store.db", 1);
            write("store.db-wal", 10);
            write("kernel/leases/a.lease", 7_000);
            expect(() => arm.storeBytes()).toThrow("kernel.sqlite");
            write("kernel/kernel.sqlite", 100);
            write("kernel/kernel.sqlite-wal", 1_000);
            write("kernel/kernel.sqlite-shm", 10_000);
            expect(arm.storeBytes()).toEqual({ file: 101, wal: 1_010, shm: 10_000 });
            // The index of the production search route stands beside the stores, with a file that is none of it.
            const index = join(root, "host-data/search-families/invented/search");
            mkdirSync(index, { recursive: true });
            writeFileSync(join(index, "search.sqlite"), "x".repeat(200));
            writeFileSync(join(index, "search.sqlite-wal"), "x".repeat(2_000));
            writeFileSync(join(index, "other"), "x".repeat(50_000));
            expect(arm.storeBytes()).toEqual({ file: 301, wal: 3_010, shm: 10_000 });
            // The seed of that copy, and one in the making. A generation holds other files too.
            for (const [place, bytes] of [
                ["eidnara/lifecycle/generations/invented", 4_000],
                ["search-lifecycle/replacement/search", 80_000],
            ] as const) {
                const dir = join(root, "host-data", place);
                mkdirSync(dir, { recursive: true });
                writeFileSync(join(dir, "search.sqlite"), "x".repeat(bytes));
                writeFileSync(join(dir, "seed-report.json"), "x".repeat(600_000));
            }
            expect(arm.storeBytes()).toEqual({ file: 84_301, wal: 3_010, shm: 10_000 });
            // Each of the three by its place, with its own log. An arm with no daemon has none, whatever stands there.
            expect(arm.indexes()).toEqual([]);
            arm.host = {} as NonNullable<typeof arm.host>;
            // An index in use is written to all the time, which says nothing of when it was made.
            const written = new Date(Date.now() - 3_600_000);
            utimesSync(join(index, "search.sqlite"), written, written);
            const named = arm.indexes().map(({ name, bytes, made }) => {
                expect(Date.now() - made).toBeWithin(0, 60_000);
                return [name, bytes];
            });
            expect(named).toEqual([
                ["search-families/invented/search", 2_200],
                ["eidnara/lifecycle/generations/invented", 4_000],
                ["search-lifecycle/replacement/search", 80_000],
            ]);
            // An index that the daemon takes away behind its listing counts for nothing, and a store that is away ends the read.
            const held = arm.storeSize();
            const gone = join(index, "search.sqlite");
            const listing = () => {
                rmSync(gone);
                return [gone];
            };
            Object.assign(arm, { indexFiles: listing } as object);
            expect([held, arm.storeSize()]).toEqual([84_301, 101]);
            rmSync(join(stores, "store.db"));
            writeFileSync(gone, "");
            expect(() => arm.storeSize()).toThrow("store.db");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("Pi prompt outcome", () => {
    const text = (t: string, extra: Record<string, unknown> = {}) => ({
        role: "assistant",
        content: [{ type: "text", text: t }],
        ...extra,
    });

    it("reads the answer and the failure from the final assistant message", () => {
        expect(piOutcome([text("draft"), text("final", { stopReason: "stop" })])).toEqual({
            answer: "final",
        });
        expect(
            piOutcome([text("draft"), { role: "assistant", content: [], stopReason: "aborted" }]),
        ).toEqual({ answer: "", error: "aborted" });
        expect(
            piOutcome([
                text("draft"),
                { role: "assistant", content: [], stopReason: "error", errorMessage: "boom" },
            ]),
        ).toEqual({ answer: "", error: "boom" });
        // An error that Pi gives no words for is one all the same, whatever text came first.
        const cut = text("41877", { stopReason: "error", errorMessage: "" });
        expect(piOutcome([cut])).toEqual({ answer: "41877", error: "error" });
    });
});

/**
 * The clock stands still unless a test moves it, so no case here waits or depends on a stall. The timers are the whole
 * process's, so no two cases may run at once.
 */
describe.serial("Pi arm turn", () => {
    const DEADLINE_MS = 120_000;
    const REFUSAL =
        "Agent is already processing. Specify streamingBehavior ('steer' or 'followUp') to queue the message.";
    const COMPACTING =
        "Cannot submit a prompt while compaction is in progress. Wait for compaction to finish and retry.";
    let root: string;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        jest.useFakeTimers();
    });
    afterEach(() => {
        jest.useRealTimers();
        rmSync(root, { recursive: true, force: true });
    });

    /** Moves the clock step by step, with what each step causes behind it: a timer due inside one is heard at its end. */
    const pass = async (ms: number, step = 1_000) => {
        for (let moved = 0; moved <= ms; moved += step) {
            if (moved > 0) jest.advanceTimersByTime(step);
            for (let i = 0; i < 50; i++) await Promise.resolve();
        }
    };

    /**
     * A Pi that sends each event on the test's word, by the order of its docs/rpc.md, docs/rpc-commands.md and
     * docs/json.md: the answer to the prompt, `agent_start` and `agent_end` for each attempt, then one `agent_settled`.
     * It refuses a prompt ahead of the last and during a compaction, answers an abort once it is idle, and starts no
     * run for a prompt that an extension handled.
     */
    const fakePi = () => {
        const protocol = new PiRpcProtocol();
        const say = (event: Record<string, unknown>) =>
            protocol.dispatchLine(JSON.stringify(event));
        const aborts: string[] = [];
        let prompt: string | undefined;
        let isCompacting = false;
        let held: ((isTaken: boolean) => void) | undefined;
        const answerAborts = () => {
            if (prompt !== undefined || isCompacting || pi.isMute) return;
            for (const id of aborts.splice(0))
                say({ id, type: "response", command: "abort", success: true });
        };
        const pi = {
            say,
            heard: [] as string[],
            strayLines: [] as string[],
            status: { exitCode: null as number | null, signalCode: null },
            isMute: false,
            /** What Pi answers to `get_state` in the place of its state, where the test gives one. */
            stateAnswer: undefined as Record<string, unknown> | undefined,
            /** A prompt stays in its preflight, in which Pi is idle by its own word, until `begin` or `refuse`. */
            isSlow: false,
            /** With it off, the run's `agent_start` comes on the test's word and not with Pi's answer to the prompt. */
            isStarter: true,
            begin: () => held?.(true),
            refuse: () => held?.(false),
            onAbort: () => {},
            start: () => say({ type: "agent_start" }),
            end: () => {
                const content = [{ type: "text", text: `Answer to ${prompt}` }];
                const messages = [{ role: "assistant", content, stopReason: "stop" }];
                say({ type: "agent_end", messages, willRetry: false });
            },
            fail: (errorMessage: string, willRetry: boolean) => {
                const last = { role: "assistant", content: [], stopReason: "error", errorMessage };
                say({ type: "agent_end", messages: [last], willRetry });
            },
            /** The model ended the attempt for length. With `behind`, a message of another role stands behind its answer. */
            cut: (behind: Record<string, unknown>[] = []) => {
                const content = [{ type: "text", text: "An answer that is c" }];
                const messages = [{ role: "assistant", content, stopReason: "length" }, ...behind];
                say({ type: "agent_end", messages, willRetry: false });
            },
            /** Pi compacts for the overflow that the attempt before met, to run the turn again. */
            recover: () => say({ type: "compaction_start", reason: "overflow" }),
            settle: () => {
                prompt = undefined;
                say({ type: "agent_settled", aborted: false });
                answerAborts();
            },
            compact: () => {
                isCompacting = true;
                say({ type: "compaction_start", reason: "manual" });
            },
            endCompaction: () => {
                isCompacting = false;
                say({ type: "compaction_end", reason: "manual", aborted: false, willRetry: false });
                answerAborts();
            },
            exit: () => {
                pi.status.exitCode = 1;
                protocol.rejectPending(new Error("Pi RPC process exited"));
            },
            losePipe: () => protocol.rejectPending(new Error("Pi RPC stdin write failed: EPIPE")),
        };
        protocol.onEvent(({ type, line }) => {
            if (type === "rpc_parse_error") pi.strayLines.push(String(line));
        });
        const hear = (line: string) => {
            const { id, type, message } = JSON.parse(line);
            const answer = (rest: Record<string, unknown>) =>
                say({ id, type: "response", command: type, ...rest });
            if (type === "get_state") {
                const data = { isStreaming: prompt !== undefined, isCompacting };
                return answer(pi.stateAnswer ?? { success: true, data });
            }
            pi.heard.push(message ?? type);
            if (type === "abort") {
                aborts.push(id);
                pi.onAbort();
                answerAborts();
                return;
            }
            if (pi.isMute) return;
            if (isCompacting) return answer({ success: false, error: COMPACTING });
            if (prompt !== undefined) return answer({ success: false, error: REFUSAL });
            // The command `/run` starts a run of its own, and `/handled` starts none.
            if (message.startsWith("/")) {
                if (message === "/run") {
                    prompt = message;
                    pi.start();
                }
                return answer({ success: true, data: { disposition: "handled" } });
            }
            held = (isTaken) => {
                held = undefined;
                if (!isTaken) return answer({ success: false, error: REFUSAL });
                prompt = message;
                answer({ success: true, data: { disposition: "started" } });
                if (pi.isStarter) pi.start();
            };
            if (!pi.isSlow) held(true);
        };
        const arm = new PiArm(armSpec("pi-off"), { ...ctx, root });
        (arm as unknown as { rpc: unknown }).rpc = {
            sendCommand: protocol.sendCommand.bind(protocol, hear),
            waitForEvent: protocol.waitForEvent.bind(protocol),
            getMalformedLines: () => pi.strayLines,
            processStatus: () => pi.status,
        };
        /** Sends each prompt as soon as the one ahead of it returns, and tells what came of them so far. */
        const live = (...prompts: string[]) => {
            const told: unknown[] = [];
            const turns = async () => {
                for (const said of prompts) told.push(await arm.prompt(said, DEADLINE_MS));
            };
            turns().catch((error) => told.push(error));
            return told;
        };
        return { pi, live };
    };
    const TIMEOUT = { answer: "", error: "timeout", timedOut: true };

    it("keeps what agent_end brought and sends the next prompt behind agent_settled", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second");
        await pass(100_000);
        pi.end();
        // Pi settles past the turn's deadline and inside its own bound.
        await pass(30_000);
        expect(pi.heard).toEqual(["first"]);
        pi.settle();
        await pass(0);
        expect(pi.heard).toEqual(["first", "second"]);
        pi.end();
        pi.settle();
        await pass(0);
        expect(told).toEqual([
            { answer: "Answer to first", ms: 100_000 },
            { answer: "Answer to second", ms: 0 },
        ]);
    });

    it("records the attempt that ended the run, behind one that Pi retried", async () => {
        const { pi, live } = fakePi();
        const told = live("first");
        await pass(10_000);
        pi.fail("529 overloaded", true);
        pi.start();
        await pass(10_000);
        pi.end();
        await pass(5_000);
        pi.settle();
        await pass(0);
        expect(told).toEqual([{ answer: "Answer to first", ms: 20_000 }]);
    });

    it("marks an answer behind attempts that the model ended for length", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second");
        await pass(1_000);
        // A cut answer can stand ahead of the result of a tool that it called.
        pi.cut([{ role: "toolResult", content: [] }]);
        await pass(2_000);
        pi.start();
        await pass(1_000);
        pi.cut();
        pi.start();
        await pass(2_000);
        pi.end();
        pi.settle();
        await pass(0);
        // One that ends the run stands as Pi gives it, and no mark of the turn before stays.
        pi.cut();
        pi.settle();
        await pass(0);
        expect(told).toEqual([
            { answer: "Answer to first", ms: 6_000, cutAttempts: 2 },
            { answer: "An answer that is c", ms: 0 },
        ]);
    });

    it("takes no record of another run for this turn's, ahead of its run or in it, and marks each", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second");
        pi.end();
        pi.settle();
        pi.isSlow = true;
        await pass(0);
        expect(pi.heard).toEqual(["first", "second"]);
        // A whole run and an answer to a request of the turn before, while Pi has yet to take the prompt.
        const late = { id: "pi-e2e-0", type: "response", command: "abort", success: true };
        const content = [{ type: "text", text: "Answer to first, late" }];
        const messages = [{ role: "assistant", content, stopReason: "stop" }];
        pi.start();
        pi.say({ type: "agent_end", messages, willRetry: false });
        pi.say({ type: "agent_settled", aborted: false });
        pi.say(late);
        await pass(1_000);
        pi.begin();
        // Such an answer is marked behind the run's own `agent_start` too.
        pi.say(late);
        await pass(4_000);
        expect(told.length).toBe(1);
        pi.end();
        pi.settle();
        await pass(0);
        const second = { answer: "Answer to second", ms: 5_000, lateEvents: 5 };
        expect(told).toEqual([{ answer: "Answer to first", ms: 0 }, second]);
        // The mark as the arm's file holds it.
        const mark = '[{"task":"task-2","lateEvents":5}]';
        expect(JSON.stringify(marksOf({ task: "task-2" }, second))).toBe(mark);
    });

    it("records each of two recovered runs in a row on one arm, and the last failure of a third", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second", "third");
        for (const _ of ["first", "second"]) {
            // Pi compacts an overflow of the window and runs the prompt again.
            await pass(1_000);
            pi.fail("400 prompt is too long", false);
            pi.say({ type: "compaction_start", reason: "overflow" });
            await pass(3_000);
            pi.say({ type: "compaction_end", reason: "overflow", aborted: false, willRetry: true });
            pi.start();
            await pass(2_000);
            pi.end();
            pi.settle();
        }
        await pass(1_000);
        pi.fail("529 overloaded", true);
        await pass(2_000);
        pi.start();
        await pass(1_000);
        pi.fail("529 overloaded still", false);
        pi.settle();
        await pass(0);
        expect(told).toEqual([
            { answer: "Answer to first", ms: 6_000 },
            { answer: "Answer to second", ms: 6_000 },
            { answer: "", error: "529 overloaded still", ms: 4_000 },
        ]);
    });

    it("records a timeout where the deadline comes ahead of a retry or a recovery, which then never ends", async () => {
        for (const isCut of [false, true]) {
            const { pi, live } = fakePi();
            pi.onAbort = pi.settle;
            const told = live("first", "second");
            await pass(DEADLINE_MS - 1_000);
            if (isCut) pi.cut();
            else pi.fail("529 overloaded", true);
            if (isCut) pi.recover();
            await pass(1_000);
            // The cut that the deadline met inside its recovery is marked on the timeout's row.
            expect(told).toEqual([
                { ...TIMEOUT, ms: DEADLINE_MS, ...(isCut && { cutAttempts: 1 }) },
            ]);
            expect(pi.heard).toEqual(["first", "abort", "second"]);
        }
    });

    it("gives Pi its deadline to settle where the abort stopped a retry that had yet to start", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second");
        await pass(DEADLINE_MS - 1_000);
        pi.fail("529 overloaded", true);
        await pass(1_000);
        expect(pi.heard).toEqual(["first", "abort"]);
        // Pi settles later than an abort's answer and a drain take: its deadline to settle in has passed by then, and it
        // settles in the drain behind the abort that ends that deadline.
        await pass(2 * DRAIN_MS + 1_000);
        expect([told, pi.heard]).toEqual([[], ["first", "abort", "abort"]]);
        pi.settle();
        await pass(0);
        expect(told).toEqual([{ ...TIMEOUT, ms: DEADLINE_MS + 2 * DRAIN_MS + 1_000 }]);
        expect(pi.heard.at(-1)).toBe("second");
    });

    it("keeps a failure and a cut answer that ended in time where Pi runs no more and settles past the deadline", async () => {
        // The third is cut, and the compaction for its overflow ends with Pi's word that it runs the turn no more.
        for (const end of ["failed", "cut", "unrecovered"]) {
            const { pi, live } = fakePi();
            const told = live("first", "second");
            await pass(DEADLINE_MS - 1_000);
            if (end === "failed") pi.fail("529 overloaded still", false);
            else pi.cut();
            const failed = { reason: "overflow", aborted: false, willRetry: false };
            if (end === "unrecovered") pi.recover();
            if (end === "unrecovered") pi.say({ type: "compaction_end", ...failed });
            await pass(6_000);
            expect([told, pi.heard]).toEqual([[], ["first"]]);
            pi.settle();
            await pass(0);
            const row =
                end === "failed"
                    ? { error: "529 overloaded still" }
                    : { answer: "An answer that is c" };
            expect(told).toEqual([{ answer: "", ...row, ms: DEADLINE_MS - 1_000 }]);
            expect(pi.heard).toEqual(["first", "second"]);
        }
    });

    it("records a timeout where Pi begins past the deadline to recover an attempt that ended in time", async () => {
        const { pi, live } = fakePi();
        pi.onAbort = pi.settle;
        const told = live("first");
        await pass(DEADLINE_MS - 1_000);
        pi.cut();
        await pass(3_000);
        expect(pi.heard).toEqual(["first"]);
        pi.recover();
        await pass(0);
        expect(pi.heard).toEqual(["first", "abort"]);
        expect(told).toEqual([{ ...TIMEOUT, ms: DEADLINE_MS + 2_000, cutAttempts: 1 }]);
    });

    it("takes no further end behind the run's own for the run's, and marks it", async () => {
        const { pi, live } = fakePi();
        const told = live("first");
        await pass(1_000);
        pi.end();
        const content = [{ type: "text", text: "An invented answer of another run." }];
        const messages = [{ role: "assistant", content, stopReason: "stop" }];
        pi.say({ type: "agent_end", messages, willRetry: false });
        pi.settle();
        await pass(0);
        expect(told).toEqual([{ answer: "Answer to first", ms: 1_000, lateEvents: 1 }]);
    });

    it("aborts an attempt behind an answer in time that runs at the deadline or starts past it", async () => {
        for (const [pause, more] of [
            [1_000, 1_000],
            [12_000, 0],
        ] as const) {
            const { pi, live } = fakePi();
            const told = live("first");
            await pass(DEADLINE_MS - 2_000);
            pi.end();
            await pass(pause);
            expect(pi.heard).toEqual(["first"]);
            pi.start();
            await pass(more);
            expect(pi.heard).toEqual(["first", "abort"]);
            pi.fail("Request was aborted", false);
            pi.settle();
            await pass(0);
            expect(told).toEqual([{ ...TIMEOUT, ms: DEADLINE_MS - 2_000 + pause + more }]);
        }
    });

    it("sends a prompt again that Pi refused for a compaction", async () => {
        const { pi, live } = fakePi();
        pi.compact();
        const told = live("first");
        await pass(30_000);
        expect([told, pi.heard]).toEqual([[], ["first"]]);
        pi.endCompaction();
        await pass(10_000);
        expect(pi.heard).toEqual(["first", "first"]);
        pi.end();
        pi.settle();
        await pass(0);
        expect(told).toEqual([{ answer: "Answer to first", ms: 40_000, refusedSends: 1 }]);
    });

    it("records a timeout for a prompt that Pi refuses for a compaction until the deadline", async () => {
        const { pi, live } = fakePi();
        pi.compact();
        // Pi's abort ends a compaction too.
        pi.onAbort = pi.endCompaction;
        const told = live("first", "second");
        await pass(DEADLINE_MS);
        // The mark tells this timeout from one of a turn that Pi took.
        expect(told).toEqual([{ ...TIMEOUT, ms: DEADLINE_MS, refusedSends: 1 }]);
        expect(pi.heard).toEqual(["first", "abort", "second"]);
        pi.end();
        pi.settle();
        await pass(0);
        expect(told[1]).toEqual({ answer: "Answer to second", ms: 0 });
    });

    it("aborts again where Pi answered the abort ahead of the run's start", async () => {
        const { pi, live } = fakePi();
        pi.isSlow = true;
        const told = live("first");
        await pass(DEADLINE_MS + 5_000);
        expect([told, pi.heard]).toEqual([[], ["first", "abort"]]);
        pi.begin();
        await pass(0);
        expect(pi.heard).toEqual(["first", "abort", "abort"]);
        pi.fail("Request was aborted", false);
        await pass(1_000);
        expect(told).toEqual([]);
        pi.settle();
        await pass(0);
        expect(told).toEqual([{ ...TIMEOUT, ms: DEADLINE_MS + 6_000 }]);
    });

    it("tells of a prompt that an extension handled, behind turns that Pi completed", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second", "/handled", "/run", "third");
        for (const _ of ["first", "second"]) {
            pi.end();
            pi.settle();
            await pass(0);
        }
        // The command's own run is no answer to the prompt, and the next prompt waits until Pi has settled.
        expect([told.length, pi.heard.at(-1)]).toEqual([3, "/run"]);
        await pass(9_000);
        pi.end();
        expect(pi.heard.at(-1)).toBe("/run");
        pi.compact();
        pi.settle();
        await pass(1_000);
        expect(pi.heard.at(-1)).toBe("/run");
        pi.endCompaction();
        await pass(0);
        pi.end();
        pi.settle();
        await pass(0);
        const handled = { answer: "", error: expect.stringContaining("extension handled"), ms: 0 };
        expect(told).toEqual([
            { answer: "Answer to first", ms: 0 },
            { answer: "Answer to second", ms: 0 },
            handled,
            // The start, the end and the settling of the command's run are of no run of the prompt's.
            { ...handled, lateEvents: 3 },
            { answer: "Answer to third", ms: 0 },
        ]);
    });

    it("keeps the row of a handled prompt where the command's own run crosses the deadline", async () => {
        const { pi, live } = fakePi();
        const told = live("/run", "second");
        await pass(0);
        // The command's run recovers from an overflow, which is no word on the prompt's turn.
        pi.fail("400 prompt is too long", false);
        pi.recover();
        pi.start();
        // The deadline behind the prompt's answer is Pi's to become idle in, and its abort comes there.
        await pass(DEADLINE_MS + 1_000);
        expect([told, pi.heard]).toEqual([[], ["/run", "abort"]]);
        pi.end();
        pi.settle();
        await pass(0);
        const error = expect.stringContaining("extension handled");
        expect(told).toEqual([{ answer: "", error, ms: 0, lateEvents: 5 }]);
        expect(pi.heard).toEqual(["/run", "abort", "second"]);
        // The same where a compaction alone runs at the deadline, which Pi's abort ends.
        const compacting = fakePi();
        compacting.pi.onAbort = compacting.pi.endCompaction;
        const kept = compacting.live("/handled", "second");
        compacting.pi.compact();
        await pass(DEADLINE_MS - 1_000);
        expect([kept, compacting.pi.heard]).toEqual([[], ["/handled"]]);
        await pass(2_000);
        expect(kept).toEqual([{ answer: "", error, ms: 0 }]);
        expect(compacting.pi.heard).toEqual(["/handled", "abort", "second"]);
    });

    it("ends the arm where Pi refuses to tell its state behind a handled prompt, and sends no other prompt", async () => {
        const { pi, live } = fakePi();
        pi.stateAnswer = { success: false, error: "An invented refusal." };
        const told = live("/run", "second");
        await pass(0);
        expect(told.map(String)).toEqual([expect.stringContaining("get_state failed")]);
        expect(pi.heard).toEqual(["/run"]);
    });

    it("records Pi's refusal of a prompt in time, and a timeout where Pi refuses behind the deadline", async () => {
        // Behind the deadline Pi answers the abort and then refuses the prompt, or refuses it and answers no abort.
        for (const isMute of [false, true]) {
            const { pi, live } = fakePi();
            pi.isSlow = true;
            const told = live("first", "second", "third");
            await pass(3_000);
            pi.refuse();
            await pass(0);
            const error = expect.stringContaining(REFUSAL);
            expect(told).toEqual([{ answer: "", error, ms: 3_000 }]);
            pi.isMute = isMute;
            await pass(DEADLINE_MS);
            expect(pi.heard).toEqual(["first", "second", "abort"]);
            pi.refuse();
            await pass(isMute ? DRAIN_MS : 0);
            pi.isMute = false;
            await pass(0);
            expect(told[1]).toEqual({ ...TIMEOUT, ms: DEADLINE_MS + (isMute ? DRAIN_MS : 0) });
            expect(pi.heard.at(-1)).toBe("third");
        }
    });

    it("takes no end of another run for the stop of a prompt whose run has yet to start at the deadline", async () => {
        // Pi has yet to take the prompt, or has taken it and has yet to start its run.
        for (const isTaken of [false, true]) {
            const { pi, live } = fakePi();
            pi.isSlow = !isTaken;
            pi.isStarter = false;
            const told = live("first", "second");
            await pass(DEADLINE_MS);
            expect(pi.heard).toEqual(["first", "abort"]);
            pi.fail("An invented failure of another run.", false);
            await pass(DRAIN_MS - 1_000);
            expect(told).toEqual([]);
            // The fake answers the abort of a prompt that it took once that prompt's run has settled.
            await pass(isTaken ? DRAIN_MS + 1_000 : 1_000);
            expect(told).toEqual([expect.any(StillRunningError)]);
        }
    });

    it("takes no record ahead of the run's own start for the run's, behind Pi's word that it took the prompt", async () => {
        const { pi, live } = fakePi();
        pi.isStarter = false;
        const told = live("first", "second");
        await pass(0);
        pi.fail("An invented failure of another run.", false);
        pi.say({ type: "agent_settled", aborted: false });
        await pass(2_000);
        expect([told, pi.heard]).toEqual([[], ["first"]]);
        pi.start();
        pi.end();
        pi.settle();
        await pass(0);
        expect(told[0]).toEqual({ answer: "Answer to first", ms: 2_000, lateEvents: 2 });
    });

    it("ends the arm where Pi settles a run whose last attempt it never ended", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second");
        await pass(0);
        pi.cut();
        pi.start();
        pi.settle();
        await pass(0);
        expect(told.map(String)).toEqual([expect.stringContaining("no agent_end")]);
        expect(pi.heard).toEqual(["first"]);
    });

    it("aborts a Pi that has not settled a deadline behind agent_end, and keeps the turn, twice in a row", async () => {
        const { pi, live } = fakePi();
        pi.onAbort = pi.settle;
        const told = live("first", "second", "third");
        const heard = ["first"];
        for (const next of ["second", "third"]) {
            await pass(100_000);
            pi.end();
            await pass(DEADLINE_MS - 1_000);
            expect(pi.heard).toEqual(heard);
            await pass(1_000);
            heard.push("abort", next);
            expect(pi.heard).toEqual(heard);
        }
        pi.end();
        pi.settle();
        await pass(0);
        expect(told).toEqual([
            { answer: "Answer to first", ms: 100_000 },
            { answer: "Answer to second", ms: 100_000 },
            { answer: "Answer to third", ms: 0 },
        ]);
    });

    it("ends the arm on a Pi that exits behind agent_end, by Pi's own error", async () => {
        const { pi, live } = fakePi();
        const told = live("first", "second");
        await pass(0);
        pi.end();
        await pass(1_000);
        pi.exit();
        await pass(0);
        expect(told.map(String)).toEqual(["Error: Pi RPC process exited"]);
        expect(pi.heard).toEqual(["first"]);
    });

    it("fails the arm where the channel to a living Pi breaks, and sends no other prompt", async () => {
        const states: ((pi: ReturnType<typeof fakePi>["pi"]) => Promise<void> | void)[] = [
            () => {},
            (pi) => pi.end(),
            () => pass(DEADLINE_MS + 1_000),
        ];
        for (const reach of states) {
            const { pi, live } = fakePi();
            const told = live("first", "second");
            await pass(0);
            await reach(pi);
            pi.losePipe();
            await pass(0);
            expect(told.map(String)).toEqual(["Error: Pi RPC stdin write failed: EPIPE"]);
            expect(pi.heard).not.toContain("second");
        }
    });

    it("fails the arm on each record that lacks what Pi's documents put there", async () => {
        const ended = (last: Record<string, unknown>) => {
            const messages = [{ role: "assistant", stopReason: "stop", ...last }];
            return { type: "agent_end", messages, willRetry: false };
        };
        const whole = [{ type: "text", text: "An invented answer." }];
        for (const [record, words] of [
            [{ type: "agent_end", willRetry: false }, "no messages"],
            [{ type: "agent_end", messages: [{ content: whole }, null] }, "no role"],
            [{ type: "agent_end", messages: [{ role: "user", content: whole }] }, "no answer"],
            [ended({ content: [{ type: "text" }] }), "no text"],
            [ended({}), "no text"],
            [ended({ content: [...whole, { text: "An invented block." }] }), "no type"],
            [ended({ content: whole, stopReason: undefined }), "no answer that has a stop reason"],
            [ended({ content: whole, stopReason: "deferred" }), "no answer that has a stop reason"],
            [
                ended({ content: [], stopReason: "error", errorMessage: { toString: null } }),
                "a text for its error",
            ],
            [{ said: "nothing of its kind" }, "outside the RPC protocol"],
        ] as const) {
            const { pi, live } = fakePi();
            const told = live("first", "second");
            await pass(0);
            pi.say(record);
            pi.settle();
            await pass(0);
            expect(told).toEqual([expect.any(Error)]);
            expect(String(told[0])).toContain(words);
        }
        const { pi, live } = fakePi();
        pi.isSlow = true;
        const told = live("first", "second");
        // The ids of the client's commands count from 1.
        pi.say({ id: "pi-e2e-1", type: "response", command: "prompt", success: true });
        await pass(0);
        expect(told.map(String)).toEqual([expect.stringContaining("no disposition")]);
        const silent = fakePi();
        silent.pi.isSlow = true;
        const unsaid = silent.live("first", "second");
        const data = { disposition: "started" };
        silent.pi.say({ id: "pi-e2e-1", type: "response", command: "prompt", data });
        await pass(0);
        expect(unsaid.map(String)).toEqual([expect.stringContaining("whether it succeeded")]);
        pi.stateAnswer = { success: true, data: {} };
        const handled = live("/handled", "second");
        await pass(0);
        expect(handled.map(String)).toEqual([expect.stringContaining("get_state")]);
    });

    it("fails a turn on a line outside the RPC protocol that came ahead of agent_settled", async () => {
        const { pi, live } = fakePi();
        const told = live("first");
        await pass(0);
        pi.end();
        await pass(1_000);
        pi.strayLines.push("extension: stray stdout");
        pi.settle();
        await pass(0);
        expect(String(told[0])).toContain("1 line(s) outside the RPC protocol");
    });

    it("records a timeout and sends the next prompt behind agent_settled there too", async () => {
        const { pi, live } = fakePi();
        pi.onAbort = pi.end;
        const told = live("first", "second");
        await pass(DEADLINE_MS);
        expect(pi.heard).toEqual(["first", "abort"]);
        // The arm gives up on the abort's answer and has read `agent_end`, and Pi has yet to settle.
        await pass(DRAIN_MS + 1_000);
        expect([told, pi.heard]).toEqual([[], ["first", "abort"]]);
        // Pi answers that abort late, inside the turn behind this one. The ids of the client's commands count from 1.
        pi.isMute = true;
        pi.settle();
        pi.isMute = false;
        await pass(0);
        // Its time holds the wait for Pi to settle.
        expect(told).toEqual([{ ...TIMEOUT, ms: DEADLINE_MS + DRAIN_MS + 1_000 }]);
        pi.say({ id: "pi-e2e-2", type: "response", command: "abort", success: true });
        pi.end();
        pi.settle();
        await pass(0);
        // The late answer is the abort's own and no mark of the second turn.
        expect(told[1]).toEqual({ answer: "Answer to second", ms: 0 });
    });

    it("ends the arm on a Pi that does not settle behind the abort of a timeout", async () => {
        // `agent_end` comes with the abort, and in the last second of the drain behind it.
        for (const late of [0, 2 * DRAIN_MS - 1_000]) {
            const { pi, live } = fakePi();
            const told = live("first", "second");
            await pass(DEADLINE_MS + late);
            pi.end();
            await pass(Math.max(DRAIN_MS - late, 0) + DEADLINE_MS + 2 * DRAIN_MS - 1_000);
            expect(told).toEqual([]);
            await pass(1_000);
            expect(told).toEqual([expect.any(StillRunningError)]);
            expect(pi.heard).toEqual(["first", "abort", "abort"]);
        }
    });

    it("ends the arm on a Pi that ends no run, or answers no prompt, and answers no abort", async () => {
        for (const isMute of [false, true]) {
            const { pi, live } = fakePi();
            pi.isMute = isMute;
            const told = live("first", "second");
            await pass(DEADLINE_MS - 1_000);
            expect(pi.heard).toEqual(["first"]);
            // The abort gets its time to be answered, and the run the same time again to stop.
            await pass(2 * DRAIN_MS);
            expect([told, pi.heard]).toEqual([[], ["first", "abort"]]);
            await pass(1_000);
            expect(told).toEqual([expect.any(StillRunningError)]);
            // The same in steps of 7 s, each of which hears its timers late: no wait may end ahead of the drain.
            const late = fakePi();
            late.pi.isMute = isMute;
            const lateTold = late.live("first", "second");
            await pass(DEADLINE_MS + 3 * DRAIN_MS, 7_000);
            expect(lateTold).toEqual([expect.any(StillRunningError)]);
            expect([pi.heard, late.pi.heard]).toEqual(Array(2).fill(["first", "abort"]));
        }
    });
});

describe("Pi RPC output", () => {
    it("fails a turn after which Pi wrote lines outside the RPC protocol", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        try {
            const arm = new PiArm(armSpec("pi-off"), {
                root,
                resultsDir: root,
                workdir: root,
                sandboxDir: "",
                enforceWindow: false,
                onCall: () => {},
                fixtureBin: "/nonexistent/fixture",
            });
            const malformed: string[] = [];
            (arm as unknown as { rpc: unknown }).rpc = {
                sendCommand: async () => {
                    malformed.push("plugin: unexpected stdout line");
                    return { success: true, data: { disposition: "started" } };
                },
                waitForEvent: async () => ({ messages: [] }),
                getMalformedLines: () => malformed,
            };
            await expect(arm.prompt("hello", 1_000)).rejects.toThrow(/RPC/);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails a turn whose command rejected while Pi wrote such lines", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        try {
            const arm = new PiArm(armSpec("pi-off"), {
                root,
                resultsDir: root,
                workdir: root,
                sandboxDir: "",
                enforceWindow: false,
                onCall: () => {},
                fixtureBin: "/nonexistent/fixture",
            });
            (arm as unknown as { rpc: unknown }).rpc = {
                sendCommand: async () => {
                    throw new Error("Pi RPC process exited");
                },
                waitForEvent: async () => ({ messages: [] }),
                getMalformedLines: () => ["extension: stray stdout"],
            };
            await expect(arm.prompt("hello", 1_000)).rejects.toThrow(/RPC protocol/);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails the first turn when Pi wrote such lines while starting", async () => {
        const root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        try {
            const arm = new PiArm(armSpec("pi-off"), {
                root,
                resultsDir: root,
                workdir: root,
                sandboxDir: "",
                enforceWindow: false,
                onCall: () => {},
                fixtureBin: "/nonexistent/fixture",
            });
            (arm as unknown as { rpc: unknown }).rpc = {
                sendCommand: async () => ({ success: true, data: { disposition: "started" } }),
                waitForEvent: async () => ({ messages: [] }),
                getMalformedLines: () => ["extension: startup noise"],
            };
            await expect(arm.prompt("hello", 1_000)).rejects.toThrow(/RPC/);
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});

describe("host PID record", () => {
    it("drops a recorded PID that now names another executable", () => {
        const root = mkdtempSync(join(tmpdir(), "ab-host-pid-"));
        try {
            const arm = new FailingTeardownArm(armSpec("pi-on"), {
                root,
                resultsDir: root,
                workdir: root,
                sandboxDir: "",
                enforceWindow: false,
                onCall: () => {},
                fixtureBin: "/nonexistent/fixture",
            });
            const dir = managedSubtreePath(arm.hostDataDir);
            mkdirSync(dir, { recursive: true });
            // This test runner's PID, recorded as if it were the fixture binary.
            writeFileSync(
                join(dir, "rust-e2e-pids.json"),
                JSON.stringify({
                    pids: [
                        {
                            pid: process.pid,
                            role: "host-runtime",
                            executable: "/nonexistent/fixture",
                        },
                    ],
                }),
            );
            expect(arm.hostPid()).toBeUndefined();
            const startedAt = processStartTimeMs(process.pid) as number;
            const record = (createdAtMs: number) =>
                JSON.stringify({
                    createdAtMs,
                    pids: [
                        { pid: process.pid, role: "host-runtime", executable: process.execPath },
                    ],
                });
            writeFileSync(join(dir, "rust-e2e-pids.json"), record(startedAt));
            expect(arm.hostPid()).toBe(process.pid);
            // The same executable at the same PID, recorded an hour earlier, is another process.
            writeFileSync(join(dir, "rust-e2e-pids.json"), record(startedAt - 3_600_000));
            expect(arm.hostPid()).toBeUndefined();
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});
