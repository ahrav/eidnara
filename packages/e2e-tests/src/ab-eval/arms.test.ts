import { describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import lock from "../../../../release/production-inputs.lock.json";
import { processStartTimeMs } from "../rust-runner/hermetic-host";
import {
    Arm,
    armSpec,
    inheritedHarnessEnv,
    MODEL_REF,
    OpencodeArm,
    PiArm,
    type PromptResult,
    piArmLaunch,
    piOutcome,
} from "./arms";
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

describe("a Pi turn behind whose first end Pi stays active", () => {
    const FAILED = { role: "assistant", content: [], stopReason: "error", errorMessage: "cut" };
    const ANSWER = { role: "assistant", content: [{ type: "text", text: "44422" }] };

    /**
     * A Pi of the test, whose prompt ends an attempt at once. Where `retried`, that attempt failed, and Pi stays
     * active until it has ended a second one by itself. Else it stays active for two reads of its state, as while
     * it compacts, and ends nothing more.
     */
    function prompted(retried: boolean): Promise<PromptResult> {
        const root = mkdtempSync(join(tmpdir(), "ab-pi-arm-"));
        const arm = new PiArm(armSpec("pi-off"), {
            root,
            resultsDir: root,
            workdir: root,
            sandboxDir: "",
            enforceWindow: false,
            onCall: () => {},
            fixtureBin: "/nonexistent/fixture",
        });
        const waits: Array<(event: unknown) => void> = [];
        const emit = (event: unknown) => waits.shift()?.(event);
        let active = true;
        let reads = 0;
        (arm as unknown as { rpc: unknown }).rpc = {
            sendCommand: async (method: string) => {
                if (method === "prompt") {
                    const first = retried ? FAILED : ANSWER;
                    setTimeout(() => emit({ type: "agent_end", messages: [first] }), 5);
                    if (retried) {
                        setTimeout(() => {
                            emit({ type: "agent_end", messages: [ANSWER] });
                            active = false;
                        }, 250);
                    }
                    return { success: true, data: {} };
                }
                if (!retried && ++reads > 2) active = false;
                return { success: true, data: { isStreaming: active } };
            },
            waitForEvent: () => new Promise((resolve) => waits.push(resolve)),
            getMalformedLines: () => [],
        };
        return arm
            .prompt("which port?", 5_000)
            .finally(() => rmSync(root, { recursive: true, force: true }));
    }

    // A driver that ends the turn at the first `agent_end` answers with the failed attempt, and sends its next
    // prompt into a Pi that takes none.
    it("ends the turn with the attempt that Pi made again by itself", async () => {
        const result = await prompted(true);
        expect(result.answer).toBe("44422");
        expect(result.error).toBeUndefined();
    });

    // A driver that waits for a second `agent_end` behind every active run stands still here, since Pi ends its
    // compaction behind a turn in none.
    it("ends the turn once Pi runs nothing, where no second end comes", async () => {
        expect((await prompted(false)).answer).toBe("44422");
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
