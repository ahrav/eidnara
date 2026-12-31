import { afterEach, beforeEach, describe, expect, it, jest } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import lock from "../../../../release/production-inputs.lock.json";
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

/** The clock stands still unless a test moves it, so no case here waits or depends on a stall. */
describe("Pi arm turn", () => {
    const DEADLINE_MS = 120_000;
    const REFUSAL =
        "Agent is already processing. Specify streamingBehavior ('steer' or 'followUp') to queue the message.";
    let root: string;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        jest.useFakeTimers();
    });
    afterEach(() => {
        jest.useRealTimers();
        rmSync(root, { recursive: true, force: true });
    });

    /** Moves the clock second by second, with what each second causes behind it. */
    const pass = async (ms: number) => {
        for (let moved = 0; moved <= ms; moved += 1_000) {
            if (moved > 0) jest.advanceTimersByTime(1_000);
            for (let i = 0; i < 50; i++) await Promise.resolve();
        }
    };

    /**
     * A Pi that sends each event on the test's word, by the order of its docs/rpc.md and docs/rpc-commands.md: the
     * answer to the prompt, `agent_end`, then `agent_settled`. It refuses a prompt ahead of the last, answers an abort
     * behind it, and starts no run for a prompt that an extension handled.
     */
    const fakePi = () => {
        const protocol = new PiRpcProtocol();
        const say = (event: Record<string, unknown>) =>
            protocol.dispatchLine(JSON.stringify(event));
        const pi = {
            heard: [] as string[],
            strayLines: [] as string[],
            isMute: false,
            onAbort: () => {},
            end: () => {
                const content = [{ type: "text", text: `Answer to ${prompt}` }];
                const messages = [{ role: "assistant", content, stopReason: "stop" }];
                say({ type: "agent_end", messages, willRetry: false });
            },
            settle: () => {
                prompt = undefined;
                say({ type: "agent_settled", aborted: false });
                for (const id of aborts.splice(0))
                    say({ id, type: "response", command: "abort", success: true });
            },
            exit: () => protocol.rejectPending(new Error("Pi RPC process exited")),
        };
        let prompt: string | undefined;
        const aborts: string[] = [];
        const hear = (line: string) => {
            const { id, type, message } = JSON.parse(line);
            pi.heard.push(message ?? type);
            if (type === "abort") {
                aborts.push(id);
                return pi.onAbort();
            }
            const answer = (rest: Record<string, unknown>) =>
                say({ id, type: "response", command: "prompt", ...rest });
            if (pi.isMute) return;
            if (prompt !== undefined) return answer({ success: false, error: REFUSAL });
            const isHandled = message === "/handled";
            if (!isHandled) prompt = message;
            const disposition = isHandled ? "handled" : "started";
            answer({ success: true, data: { disposition } });
        };
        const arm = new PiArm(armSpec("pi-off"), { ...ctx, root });
        (arm as unknown as { rpc: unknown }).rpc = {
            sendCommand: protocol.sendCommand.bind(protocol, hear),
            waitForEvent: protocol.waitForEvent.bind(protocol),
            getMalformedLines: () => pi.strayLines,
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

    it("waits for no event of a prompt that an extension handled", async () => {
        const { live } = fakePi();
        const told = live("/handled");
        await pass(0);
        expect(told).toEqual([{ answer: "", ms: 0 }]);
    });

    it("aborts a Pi that has not settled a deadline behind agent_end, and keeps the turn", async () => {
        const { pi, live } = fakePi();
        pi.onAbort = pi.settle;
        const told = live("first", "second");
        await pass(100_000);
        pi.end();
        await pass(DEADLINE_MS - 1_000);
        expect(pi.heard).toEqual(["first"]);
        await pass(1_000);
        expect(told).toEqual([{ answer: "Answer to first", ms: 100_000 }]);
        expect(pi.heard).toEqual(["first", "abort", "second"]);
        pi.end();
        pi.settle();
        await pass(0);
        expect(told[1]).toEqual({ answer: "Answer to second", ms: 0 });
    });

    it("keeps the turn of a Pi that exits behind agent_end", async () => {
        const { pi, live } = fakePi();
        const told = live("first");
        await pass(0);
        pi.end();
        await pass(1_000);
        pi.exit();
        await pass(0);
        expect(told).toEqual([{ answer: "Answer to first", ms: 0 }]);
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
        pi.settle();
        await pass(0);
        const ms = DEADLINE_MS + DRAIN_MS;
        expect(told).toEqual([{ answer: "", error: "timeout", timedOut: true, ms }]);
        pi.end();
        pi.settle();
        await pass(0);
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
            await pass(DEADLINE_MS + 2 * DRAIN_MS);
            expect(told).toEqual([expect.any(StillRunningError)]);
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
                    return { success: true, data: {} };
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
                sendCommand: async () => ({ success: true, data: {} }),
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
