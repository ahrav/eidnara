import { describe, expect, test } from "bun:test";
import {
    chmodSync,
    closeSync,
    constants,
    existsSync,
    mkdtempSync,
    openSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import {
    letProcessEndAheadOfStarts,
    NativeLaunchError,
    type NativeNetworkSettings,
    type NativeStartupEnvelope,
    runNativeLifecycle,
    withNetworkSettings,
} from "./native-launcher";
import { networkSettings } from "./network-settings";

const SECRET = "hunter2-credential-canary";

let counter = 0;

function scriptBinary(dir: string, body: string): string {
    counter += 1;
    const file = path.join(dir, `fake-eidnara-host-${counter}.sh`);
    writeFileSync(file, `#!/bin/sh\n${body}\n`);
    chmodSync(file, 0o700);
    return file;
}

/** The line of a script that waits until the command `until` is true and asks each `pause` seconds. It gives up by
 * itself behind 1,800 turns, so that no script runs on where its test has failed or was stopped. */
function shellWait(until: string, pause = 0.05): string {
    return `n=0; until ${until}; do n=$((n + 1)); [ $n -lt 1800 ] || exit 1; sleep ${pause}; done`;
}

function probeResultJson(ok: boolean): string {
    // The fixture omits `readiness` because the native binary's result does not include it.
    return JSON.stringify({
        schema: "eidnara.daemon/v1",
        // The `probe` argv is answered as `status`: that is the contracted name
        // for the read-only observation, and the command union has no `probe`.
        command: "status",
        ok,
        state: ok ? "running" : "stopped",
        reason: ok ? "healthy" : "not_running",
        remediation: ok ? null : "run_daemon_start",
        effects: null,
        checks: [],
        versions: {
            release: "0.38.0",
            proof: null,
            daemon: null,
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
    });
}

function successfulResultJson(command: "start" | "stop"): string {
    return JSON.stringify({
        schema: "eidnara.daemon/v1",
        command,
        ok: true,
        state: command === "start" ? "running" : "stopped",
        reason: command === "start" ? "started" : "stopped",
        remediation: null,
        effects: null,
        checks: [],
        versions: {
            release: "0.38.0",
            proof: command === "start" ? "current" : null,
            daemon: "eidnara-host/0.1.0",
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
    });
}

describe("native launcher output handling (U3 scenario 17)", () => {
    const dir = mkdtempSync(path.join(os.tmpdir(), "eidnara-native-launcher-"));
    process.on("exit", () => rmSync(dir, { recursive: true, force: true }));

    test("a retained executable descriptor runs through the inherited child fd", async () => {
        const binary = scriptBinary(dir, `echo '${probeResultJson(false)}'\nexit 1`);
        const fd = openSync(binary, constants.O_RDONLY | constants.O_NOFOLLOW);
        try {
            const result = await runNativeLifecycle(
                { kind: "retained-fd", fd },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
            expect(result.reason).toBe("not_running");
        } finally {
            closeSync(fd);
        }
    });

    test("a conforming single JSON object with agreeing exit parses", async () => {
        const binary = scriptBinary(dir, `echo '${probeResultJson(false)}'\nexit 1`);
        const result = await runNativeLifecycle(
            { kind: "test-binary", path: binary },
            { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
        );
        expect(result.state).toBe("stopped");
        expect(result.reason).toBe("not_running");
        expect(result.readiness).toBeNull();
    });

    test("a result for a different command is rejected even when exit and JSON agree", async () => {
        // A `start` that receives a contract-valid successful `stop` result would
        // otherwise be reported as a started daemon.
        const binary = scriptBinary(dir, `echo '${successfulResultJson("stop")}'\nexit 0`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("command_mismatch");
        // The same object answers a `stop` invocation.
        const stopped = await runNativeLifecycle(
            { kind: "test-binary", path: binary },
            { command: "stop", dataRoot: dir, deadlineMs: 10_000 },
        );
        expect(stopped.command).toBe("stop");
    });

    test("a successful start result binds to the start invocation", async () => {
        const binary = scriptBinary(dir, `echo '${successfulResultJson("start")}'\nexit 0`);
        const started = await runNativeLifecycle(
            { kind: "test-binary", path: binary },
            { command: "start", dataRoot: dir, deadlineMs: 10_000 },
        );
        expect(started.versions.proof).toBe("current");
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "restart", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("command_mismatch");
    });

    test("extra stdout bytes after the object fail closed", async () => {
        const binary = scriptBinary(
            dir,
            `echo '${probeResultJson(false)}'\necho '{"second":1}'\nexit 1`,
        );
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("malformed_output");
    });

    test("unknown fields, empty output, and non-JSON output fail closed", async () => {
        const bodies = [
            `echo '{"schema":"eidnara.daemon/v1","surprise":1}'\nexit 1`,
            `exit 1`,
            `echo 'plain text failure'\nexit 1`,
        ];
        for (const body of bodies) {
            const binary = scriptBinary(dir, body);
            let error: NativeLaunchError | null = null;
            try {
                await runNativeLifecycle(
                    { kind: "test-binary", path: binary },
                    { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
                );
            } catch (caught) {
                error = caught as NativeLaunchError;
            }
            expect(error?.code).toBe("malformed_output");
        }
    });

    test("exit/result disagreement is rejected even when the JSON is valid", async () => {
        const binary = scriptBinary(dir, `echo '${probeResultJson(false)}'\nexit 0`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("exit_disagreement");
    });

    test("stderr is tainted: its bytes never appear in the typed failure", async () => {
        const binary = scriptBinary(dir, `echo "${SECRET}" >&2\necho 'not json'\nexit 1`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error).toBeInstanceOf(NativeLaunchError);
        expect(error?.message).not.toContain(SECRET);
        expect(error?.stack ?? "").not.toContain(SECRET);
    });

    test("a signal exit is typed, never parsed", async () => {
        const binary = scriptBinary(dir, `kill -KILL $$`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("signal_exit");
    });

    test("a start that the launcher ends for too long an answer names the cap and not the signal", async () => {
        const binary = scriptBinary(dir, "head -c 300000 /dev/zero | tr '\\0' a\nexec sleep 30");
        await expect(
            runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 10_000 },
            ),
        ).rejects.toMatchObject({ code: "output_cap_exceeded" });
    });

    test("a hung child is killed at the deadline (KTD22 bound)", async () => {
        // A backgrounded grandchild keeps stdout open after the child exits, so
        // `close` waits for the stdio grace timer instead of EOF.
        const binary = scriptBinary(dir, `sleep 30 &\nsleep 30`);
        const deadlineMs = 500;
        const started = performance.now();
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("timeout");
        expect(error?.childMayHaveActed).toBe(true);
        // An uncapped 250ms stdio grace after the kill would land near 750ms.
        expect(performance.now() - started).toBeLessThan(deadlineMs + 150);
    }, 10_000);

    test("a child that may run late is answered for at the deadline, goes on, and is killed at its own time", async () => {
        const [pid, told, done] = ["pid", "told", "done"].map((name) =>
            path.join(dir, `late.${name}`),
        ) as [string, string, string];
        const binary = scriptBinary(
            dir,
            `trap '' PIPE\ntrap 'touch ${told}' USR1\necho $$ > ${pid}\nsleep 0.5\necho late\ntouch ${done}\nexec sleep 30`,
        );
        const isAlive = () => {
            try {
                return process.kill(Number(readFileSync(pid, "utf8")), 0);
            } catch {
                return false;
            }
        };
        const until = async (reached: () => boolean) => {
            while (!reached()) await Bun.sleep(10);
        };
        const started = performance.now();
        const answered = runNativeLifecycle(
            { kind: "test-binary", path: binary },
            { command: "start", dataRoot: dir, deadlineMs: 250, killAfterMs: 1_500 },
        );
        await expect(answered).rejects.toMatchObject({ code: "timeout", childMayHaveActed: true });
        expect(performance.now() - started).toBeLessThan(450);
        expect(existsSync(done)).toBe(false);
        await until(() => existsSync(done));
        expect(existsSync(told)).toBe(true);
        expect(isAlive()).toBe(true);
        await until(() => !isAlive());
        expect(performance.now() - started).toBeGreaterThan(1_450);
    }, 10_000);

    test("a start has a session of its own, and what stops with its caller has none", async () => {
        // The sixth field of its line in /proc, behind a name that holds no blank.
        const binary = scriptBinary(
            dir,
            `cut -d' ' -f1,6 /proc/$$/stat > ${path.join(dir, "session")}-$1; exit 3`,
        );
        for (const command of ["start", "stop", "restart", "probe"] as const) {
            const late = command === "start" ? { killAfterMs: 10_000 } : {};
            await expect(
                runNativeLifecycle(
                    { kind: "test-binary", path: binary },
                    { command, dataRoot: dir, deadlineMs: 10_000, ...late },
                ),
            ).rejects.toMatchObject({ code: "malformed_output" });
            const [pid, session] = readFileSync(path.join(dir, `session-${command}`), "utf8")
                .trim()
                .split(" ");
            expect([command, session === pid]).toEqual([command, command === "start"]);
        }
    }, 60_000);

    // `script` holds the other end of a terminal, which goes with it.
    test.skipIf(Bun.which("script") === null)(
        "a late start goes on when the terminal of its harness is closed",
        async () => {
            const at = (name: string) => path.join(dir, `hangup-${name}`);
            const start = scriptBinary(
                dir,
                `trap '' USR1\ntouch ${at("copies")}\n${shellWait(`[ -e ${at("closed")} ]`)}\nsleep 0.2\ntouch ${at("copied")}`,
            );
            // It stands beside the start in the terminal, and shows that the end of that was heard there.
            const beside = scriptBinary(
                dir,
                `trap 'touch ${at("heard")}; exit' HUP\ntouch ${at("listens")}\n${shellWait("false")}`,
            );
            const harness = path.join(dir, "hangup-harness.ts");
            writeFileSync(
                harness,
                `import { spawn } from "node:child_process";
            import { writeFileSync } from "node:fs";
            import { runNativeLifecycle } from ${JSON.stringify(path.join(import.meta.dir, "native-launcher.ts"))};
            spawn(${JSON.stringify(beside)}, { stdio: "ignore" });
            const options = { command: "start", dataRoot: ${JSON.stringify(dir)}, deadlineMs: 1_000, killAfterMs: 60_000 } as const;
            await runNativeLifecycle({ kind: "test-binary", path: ${JSON.stringify(start)} }, options).catch(() => undefined);
            writeFileSync(${JSON.stringify(at("answered"))}, "");
            setTimeout(() => undefined, 90_000);`,
            );
            const until = async (...names: string[]) => {
                const end = performance.now() + 30_000;
                while (!names.every((name) => existsSync(at(name)))) {
                    if (performance.now() > end) throw new Error(`no ${names.join(", ")}`);
                    await Bun.sleep(20);
                }
            };
            const terminal = Bun.spawn(
                ["script", "-qfc", `'${process.execPath}' '${harness}'`, "/dev/null"],
                { stdin: "ignore", stdout: "ignore", stderr: "ignore" },
            );
            try {
                await until("copies", "listens", "answered");
                terminal.kill("SIGKILL");
                await terminal.exited;
                await until("heard");
            } finally {
                terminal.kill("SIGKILL");
                // Behind a wait that failed as well, or the start would stand until it gives up.
                writeFileSync(at("closed"), "");
            }
            await until("copied");
        },
        90_000,
    );

    // Rejects a start, and a wait for one, that holds a process which has nothing else to do, as at the end of a run of Pi
    // without a terminal; a start that ends with that process; and one that answers nobody in a process that stays.
    test("a process that lets its start go ends ahead of it, and the start runs to its end", async () => {
        const at = (name: string) => path.join(dir, `released-${name}`);
        const start = scriptBinary(
            dir,
            `touch '${at("begun")}'\n${shellWait(`[ -e '${at("go")}' ]`)}\ntouch '${at("ended")}'\nprintf '%s\\n' '${successfulResultJson("start")}'`,
        );
        const harness = path.join(dir, "released-harness.ts");
        writeFileSync(
            harness,
            `import { existsSync } from "node:fs";
            import { letProcessEndAheadOfStarts } from ${JSON.stringify(path.join(import.meta.dir, "native-launcher.ts"))};
            import { HostLifecyclePolicy } from ${JSON.stringify(path.join(import.meta.dir, "policy.ts"))};
            const policy = new HostLifecyclePolicy({
                env: { XDG_DATA_HOME: ${JSON.stringify(dir)} },
                launchTarget: { kind: "test-binary", path: ${JSON.stringify(start)} },
                outerAggregateMs: 60_000,
                platformReaders: { platform: "linux", arch: "x64", kernelRelease: () => "6.1.0", glibcVersion: () => "2.34", procSelfFdUsable: () => true },
            });
            void policy.demandStart({ origin: "managed-default", capability: "context" });
            while (!existsSync(${JSON.stringify(at("begun"))})) await new Promise((resolve) => setTimeout(resolve, 20));
            letProcessEndAheadOfStarts();`,
        );
        const pi = Bun.spawn([process.execPath, harness], {
            stdio: ["ignore", "ignore", "ignore"],
        });
        try {
            // The start waits for a file that this test writes behind the end of the process.
            expect(await Promise.race([pi.exited, Bun.sleep(20_000)])).toBe(0);
            expect(existsSync(at("ended"))).toBe(false);
        } finally {
            pi.kill("SIGKILL");
            writeFileSync(at("go"), "");
        }
        const end = performance.now() + 30_000;
        while (!existsSync(at("ended"))) {
            if (performance.now() > end) throw new Error("the start did not go on");
            await Bun.sleep(20);
        }

        const answered = runNativeLifecycle(
            { kind: "test-binary", path: start },
            { command: "start", dataRoot: dir, deadlineMs: 60_000, killAfterMs: 80_000 },
        );
        letProcessEndAheadOfStarts();
        expect((await answered).state).toBe("running");
    }, 50_000);

    test("a process that lets its starts go still ends a command that is no start at its deadline", async () => {
        const pidFile = path.join(dir, "stop-pid");
        const stop = scriptBinary(dir, `echo $$ > '${pidFile}'\n${shellWait("false")}`);
        const harness = path.join(dir, "stop-harness.ts");
        writeFileSync(
            harness,
            `import { existsSync } from "node:fs";
            import { letProcessEndAheadOfStarts, runNativeLifecycle } from ${JSON.stringify(path.join(import.meta.dir, "native-launcher.ts"))};
            const options = { command: "stop", dataRoot: ${JSON.stringify(dir)}, deadlineMs: 2_000 } as const;
            runNativeLifecycle({ kind: "test-binary", path: ${JSON.stringify(stop)} }, options).catch(() => undefined);
            while (!existsSync(${JSON.stringify(pidFile)})) await new Promise((resolve) => setTimeout(resolve, 20));
            letProcessEndAheadOfStarts();`,
        );
        const pi = Bun.spawn([process.execPath, harness], {
            stdio: ["ignore", "ignore", "ignore"],
        });
        expect(await pi.exited).toBe(0);
        const pid = Number(readFileSync(pidFile, "utf8"));
        expect(() => process.kill(pid, 0)).toThrow("ESRCH");
    }, 30_000);

    test("a time for a late child is a start's alone and no less than its deadline, or no child is spawned", async () => {
        const sentinel = path.join(dir, "late-budget-ran");
        const target = {
            kind: "test-binary",
            path: scriptBinary(dir, `touch ${sentinel}`),
        } as const;
        const asked = [
            ...(["stop", "restart", "probe"] as const).map((command) => ({ command, late: 2_000 })),
            ...[Number.NaN, Number.POSITIVE_INFINITY, 2 ** 31, 999, -1].map((late) => ({
                command: "start" as const,
                late,
            })),
        ];
        for (const { command, late } of asked) {
            const options = { command, dataRoot: dir, deadlineMs: 1_000, killAfterMs: late };
            await expect(runNativeLifecycle(target, options)).rejects.toMatchObject({
                code: "usage_error",
            });
        }
        await Bun.sleep(300);
        expect(existsSync(sentinel)).toBe(false);
    }, 10_000);

    test("a start hears a moment ahead of the deadline that it is answered for, and can still say that its daemon stands", async () => {
        const start = (onTold: string) => {
            const marker = path.join(dir, "told-ahead");
            rmSync(marker, { force: true });
            const binary = scriptBinary(
                dir,
                `${onTold}\ntouch ${marker}\n${shellWait("false", 0.01)}`,
            );
            const answered = runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 2_000, killAfterMs: 4_000 },
            );
            return { answered, ran: () => existsSync(marker) };
        };
        const stands = start(
            `trap "echo '${successfulResultJson("start").replaceAll('"', '\\"')}'; exit 0" USR1`,
        );
        expect((await stands.answered).reason).toBe("started");
        // One that has no ear for it yet ends by it, and that is no other failure than the deadline's.
        const deaf = start("trap - USR1");
        await expect(deaf.answered).rejects.toMatchObject({
            code: "timeout",
            childMayHaveActed: true,
        });
        expect(deaf.ran()).toBe(true);
    }, 10_000);

    test("the deadline clock starts at entry, so slow pre-spawn work spawns no child", async () => {
        // `toJSON` consumes the deadline budget before child spawning.
        const sentinel = path.join(dir, "late-spawn-ran");
        const binary = scriptBinary(dir, `touch ${sentinel}`);
        const busyWaitMs = 150;
        const envelope = {
            toJSON() {
                const until = performance.now() + busyWaitMs;
                while (performance.now() < until) {
                    // spin
                }
                return { probe: true };
            },
        };
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 50, envelope },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("timeout");
        expect(error?.message).toContain("before the child was spawned");
        // No process existed, so the failure must not read as one that ran.
        expect(error?.childMayHaveActed).toBe(false);
        expect(existsSync(sentinel)).toBe(false);
    }, 10_000);

    test("the child receives only the budget remaining after pre-spawn work", async () => {
        const busyWaitMs = 700;
        const deadlineMs = 1_000;
        const envelope = {
            toJSON() {
                const until = performance.now() + busyWaitMs;
                while (performance.now() < until) {
                    // spin
                }
                return { probe: true };
            },
        };
        const binary = scriptBinary(dir, `sleep 30`);
        const started = performance.now();
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs, envelope },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("timeout");
        expect(performance.now() - started).toBeLessThan(busyWaitMs + deadlineMs);
    }, 10_000);

    test("an exhausted deadline is rejected before any child is spawned", async () => {
        // setTimeout coerces a nonpositive or non-finite delay to 1ms, so
        // without a pre-spawn check a mutating transaction would start and be
        // SIGKILLed a millisecond later, leaving effects behind for a call that
        // had no budget. The sentinel proves no child ran.
        const sentinel = path.join(dir, "exhausted-deadline-ran");
        const binary = scriptBinary(dir, `touch ${sentinel}`);
        for (const deadlineMs of [
            0,
            -1,
            Number.NaN,
            Number.POSITIVE_INFINITY,
            2_147_483_648,
            Number.MAX_SAFE_INTEGER,
        ]) {
            let error: NativeLaunchError | null = null;
            try {
                await runNativeLifecycle(
                    { kind: "test-binary", path: binary },
                    { command: "start", dataRoot: dir, deadlineMs },
                );
            } catch (caught) {
                error = caught as NativeLaunchError;
            }
            expect(error?.code).toBe("usage_error");
        }
        expect(existsSync(sentinel)).toBe(false);
    }, 10_000);

    test("relative launch paths are rejected before a child is spawned", async () => {
        // The child runs with cwd: "/", so a relative value silently changes
        // meaning instead of failing. A first segment colliding with a real root
        // entry is the dangerous case: "bin/echo" resolves to /bin/echo and
        // executes the WRONG binary, surfacing later as malformed output.
        const sentinel = path.join(dir, "relative-path-ran");
        const absolute = scriptBinary(dir, `touch ${sentinel}\necho '${probeResultJson(false)}'`);
        const relative = path.relative(process.cwd(), absolute);
        expect(path.isAbsolute(relative)).toBe(false);

        let targetError: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: relative },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            targetError = caught as NativeLaunchError;
        }
        expect(targetError?.code).toBe("usage_error");
        expect(targetError?.message).toContain("not absolute");

        let payloadError: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: absolute },
                { command: "start", dataRoot: dir, deadlineMs: 10_000, payloadDir: "./dist" },
            );
        } catch (caught) {
            payloadError = caught as NativeLaunchError;
        }
        expect(payloadError?.code).toBe("usage_error");
        expect(payloadError?.message).toContain("payload directory is not absolute");

        // Neither call reached a child.
        expect(existsSync(sentinel)).toBe(false);
    }, 10_000);

    test("byte-invalid stdout fails closed instead of decoding to U+FFFD", async () => {
        // Buffer.toString("utf8") substitutes U+FFFD for an invalid byte, so a
        // corrupt byte inside an otherwise well-formed JSON string would parse,
        // validate, and be accepted as a conforming result carrying a silently
        // mangled value. The payload here is contract-valid except that one byte
        // of `versions.release` is 0xFF, which is not legal UTF-8.
        const valid = probeResultJson(false);
        const marker = '"release":"0.38.0"';
        expect(valid).toContain(marker);
        const [head, tail] = valid.split(marker) as [string, string];
        const payload = Buffer.concat([
            Buffer.from(head, "utf8"),
            Buffer.from('"release":"0.3', "utf8"),
            Buffer.from([0xff]),
            Buffer.from('8.0"', "utf8"),
            Buffer.from(tail, "utf8"),
        ]);
        // Sanity: lossy decoding really would accept this, which is the bug.
        expect(() => JSON.parse(payload.toString("utf8"))).not.toThrow();

        const payloadFile = path.join(dir, "corrupt-stdout.bin");
        writeFileSync(payloadFile, payload);
        const binary = scriptBinary(dir, `cat ${payloadFile}\nexit 1`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error).toBeInstanceOf(NativeLaunchError);
        expect(error?.code).toBe("malformed_output");
        expect(error?.message).toContain("not valid UTF-8");
    }, 10_000);

    test("usage exits (2) are a typed contract failure with no lifecycle result", async () => {
        const binary = scriptBinary(dir, `exit 2`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("usage_error");
        // Argument parsing fails before command dispatch, so no command can act.
        expect(error?.childMayHaveActed).toBe(false);
    });

    test("the child receives the envelope on stdin and only the data root in its environment", async () => {
        // `eidnara-host` reads `XDG_DATA_HOME` and `HOME` when resolving its data directory.
        const binary = scriptBinary(
            dir,
            `input=$(cat)\nif [ "$input" = '{"probe":true}' ] && [ "$XDG_DATA_HOME" = '${dir}' ] && [ -z "$HOME" ] && [ -z "$LD_PRELOAD" ]; then\n  echo '${probeResultJson(false)}'\n  exit 1\nfi\nexit 2`,
        );
        const result = await runNativeLifecycle(
            { kind: "test-binary", path: binary },
            { command: "probe", dataRoot: dir, deadlineMs: 10_000, envelope: { probe: true } },
        );
        expect(result.reason).toBe("not_running");
    });

    test("a relative data root or an env override of it is rejected before a child is spawned", async () => {
        const sentinel = path.join(dir, "data-root-ran");
        const binary = scriptBinary(dir, `touch ${sentinel}`);
        let relativeError: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: "share", deadlineMs: 10_000 },
            );
        } catch (caught) {
            relativeError = caught as NativeLaunchError;
        }
        expect(relativeError?.code).toBe("usage_error");
        expect(relativeError?.message).toContain("data root is not absolute");

        let overrideError: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                {
                    command: "start",
                    dataRoot: dir,
                    deadlineMs: 10_000,
                    env: { XDG_DATA_HOME: "/elsewhere" },
                },
            );
        } catch (caught) {
            overrideError = caught as NativeLaunchError;
        }
        expect(overrideError?.code).toBe("usage_error");
        expect(overrideError?.message).toContain("may not override the data root");
        expect(existsSync(sentinel)).toBe(false);
    });

    test("an envelope that cannot be serialized fails before a child exists", async () => {
        const sentinel = path.join(dir, "unserializable-envelope-child-ran");
        const binary = scriptBinary(dir, `: > "${sentinel}"\nsleep 2`);
        const envelope: Record<string, unknown> = {};
        envelope.self = envelope;
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "probe", dataRoot: dir, deadlineMs: 250, envelope },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error).toBeInstanceOf(NativeLaunchError);
        expect(error?.code).toBe("usage_error");
        // Serializing after the spawn would let the raw serialization throw
        // escape with a live child that nothing collects or kills; the absent
        // marker proves no child ever ran.
        await new Promise((resolve) => setTimeout(resolve, 500));
        expect(existsSync(sentinel)).toBe(false);
    }, 10_000);

    test("an envelope with no JSON form is typed, not a silently empty stdin", async () => {
        const binary = scriptBinary(dir, `echo '${probeResultJson(false)}'\nexit 1`);
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                {
                    command: "probe",
                    dataRoot: dir,
                    deadlineMs: 10_000,
                    envelope: () => "no json form",
                },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error).toBeInstanceOf(NativeLaunchError);
        expect(error?.code).toBe("usage_error");
    });

    test("network settings that do not fit beside the rest are left out by name", () => {
        const network: NativeNetworkSettings = {
            variables: { HTTPS_PROXY: "http://proxy.corp", NO_PROXY: "x".repeat(4_096) },
            extra_ca_file: "/etc/corp.pem",
            left_out: { ALL_PROXY: "value_too_long" },
        };
        const withKey = (length: number): NativeStartupEnvelope => {
            const key = "k".repeat(length);
            return { schema: 2, credentials: { OPENAI_API_KEY: key } };
        };
        const cap = 64 * 1024;
        const size = (envelope: object) => Buffer.byteLength(JSON.stringify(envelope));
        // The longest key beside which `added` still fits.
        const longest = (added: NativeNetworkSettings) =>
            cap - size({ ...withKey(0), network: added });
        const named: NativeNetworkSettings = {
            left_out: {
                ALL_PROXY: "value_too_long",
                HTTPS_PROXY: "no_room",
                NO_PROXY: "no_room",
                NODE_EXTRA_CA_CERTS: "no_room",
            },
        };

        expect(withNetworkSettings(withKey(1), undefined)).toEqual(withKey(1));
        for (const [length, expected] of [
            [longest(network), network],
            [longest(network) + 1, named],
            [longest(named), named],
        ] as const) {
            const envelope = withNetworkSettings(withKey(length), network);
            expect(envelope).toEqual({ ...withKey(length), network: expected });
            expect(size(envelope)).toBeLessThanOrEqual(cap);
        }
        // Where the names alone do not fit, the start goes as it would without them.
        expect(withNetworkSettings(withKey(longest(named) + 1), network)).toEqual(
            withKey(longest(named) + 1),
        );
    });

    test("maximum-size bypass lists reach the launcher or are left out by name", async () => {
        const variables = {
            NO_PROXY: "é".repeat(8_192),
            no_proxy: "x".repeat(16_384),
            HTTPS_PROXY: "http://one.proxy.invalid:3128",
            http_proxy: "http://two.proxy.invalid:3128",
        };
        const extra_ca_file = "/fixtures/extra-ca.pem";
        const network = networkSettings({ ...variables, NODE_EXTRA_CA_CERTS: extra_ca_file });
        expect(network).toEqual({ variables, extra_ca_file });
        if (!network) throw new Error("the fixture must have network settings");
        const withPadding = (length: number): NativeStartupEnvelope => ({
            schema: 2,
            credentials: {
                OPENAI_API_KEY: "a".repeat(16_384),
                ANTHROPIC_API_KEY: "b".repeat(length),
            },
        });
        const cap = 64 * 1024;
        const room = cap - Buffer.byteLength(JSON.stringify({ ...withPadding(0), network }));
        expect(room).toBeGreaterThan(0);
        expect(room + 1).toBeLessThanOrEqual(16_384);

        const input = path.join(dir, "network-envelope-input");
        const binary = scriptBinary(
            dir,
            `cat > '${input}'\necho '${successfulResultJson("start")}'`,
        );
        const named: NativeNetworkSettings = {
            left_out: {
                NO_PROXY: "no_room",
                no_proxy: "no_room",
                HTTPS_PROXY: "no_room",
                http_proxy: "no_room",
                NODE_EXTRA_CA_CERTS: "no_room",
            },
        };
        for (const [length, expected] of [
            [room, network],
            [room + 1, named],
        ] as const) {
            const envelope = withNetworkSettings(withPadding(length), network);
            const result = await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 10_000, envelope },
            );
            expect(result.ok).toBe(true);
            const bytes = readFileSync(input);
            if (length === room) expect(bytes.byteLength).toBe(cap);
            else expect(bytes.byteLength).toBeLessThan(cap);
            expect(JSON.parse(bytes.toString("utf8"))).toEqual({
                ...withPadding(length),
                network: expected,
            });
        }
    });

    test("an envelope over the native 64 KiB cap is rejected before a child is spawned", async () => {
        const sentinel = path.join(dir, "oversized-envelope-ran");
        const binary = scriptBinary(dir, `touch ${sentinel}\ncat > /dev/null`);
        const cap = 64 * 1024;
        // `{"pad":"…"}` wraps the payload in 10 bytes, so the string length sets
        // the serialized size exactly.
        const atCap = { pad: "x".repeat(cap - 10) };
        const overCap = { pad: "x".repeat(cap - 10 + 1) };
        expect(Buffer.byteLength(JSON.stringify(atCap), "utf8")).toBe(cap);
        expect(Buffer.byteLength(JSON.stringify(overCap), "utf8")).toBe(cap + 1);

        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 10_000, envelope: overCap },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("usage_error");
        expect(error?.message).toContain("byte cap");
        expect(existsSync(sentinel)).toBe(false);

        // Exactly at the cap is accepted and reaches the child.
        let atCapError: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: binary },
                { command: "start", dataRoot: dir, deadlineMs: 10_000, envelope: atCap },
            );
        } catch (caught) {
            atCapError = caught as NativeLaunchError;
        }
        expect(atCapError?.code).not.toBe("usage_error");
        expect(existsSync(sentinel)).toBe(true);
    }, 10_000);

    test("stderr past the cap is discarded without killing a healthy child", async () => {
        // Stderr must stay drained, not closed: this child writes far past the
        // cap and then its conforming object, so a closed read end would take
        // the write side down with EPIPE/SIGPIPE before stdout ever arrives.
        const binary = scriptBinary(
            dir,
            [
                "chunk=xxxxxxxxxxxxxxxx",
                "chunk=$chunk$chunk$chunk$chunk",
                "chunk=$chunk$chunk$chunk$chunk",
                "chunk=$chunk$chunk$chunk$chunk",
                "i=0",
                "while [ $i -lt 512 ]; do",
                '  echo "$chunk" >&2',
                "  i=$((i + 1))",
                "done",
                `echo '${probeResultJson(false)}'`,
                "exit 1",
            ].join("\n"),
        );
        const result = await runNativeLifecycle(
            { kind: "test-binary", path: binary },
            { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
        );
        expect(result.reason).toBe("not_running");
    }, 15_000);

    test("spawn failure for a missing binary is typed", async () => {
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "test-binary", path: path.join(dir, "does-not-exist") },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000 },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error?.code).toBe("spawn_failed");
    });

    test("a platform with no descriptor exec path is a typed platform failure, not a spawn error", async () => {
        let error: NativeLaunchError | null = null;
        try {
            await runNativeLifecycle(
                { kind: "retained-fd", fd: 0 },
                { command: "probe", dataRoot: dir, deadlineMs: 10_000, platform: "win32" },
            );
        } catch (caught) {
            error = caught as NativeLaunchError;
        }
        expect(error).toBeInstanceOf(NativeLaunchError);
        expect(error?.code).toBe("unsupported_platform");
    });
});
