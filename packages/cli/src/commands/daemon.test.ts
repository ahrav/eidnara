import { describe, expect, mock, onTestFinished, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import {
    type DaemonReason,
    type DaemonResultV1,
    HostLifecyclePolicy,
    type LifecycleCommand,
} from "@eidnara/opencode/shared/host-lifecycle";
import { WIRE_DIGEST } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import * as hostContract from "@eidnara/opencode/shared/host-lifecycle/contract";
import {
    newStoreNotice,
    OTHER_INSTALL_REMEDY,
} from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import { shellQuote } from "@eidnara/opencode/shared/shell-quote";
import { mountTable, noProgramRuns } from "@eidnara/opencode/testing/mount-table";
import hostRelease from "../../../../release/host-release.json";
import {
    type DaemonCommandDependencies,
    daemonStorageCheck,
    PARENT_PACKAGE_NAME,
    renderDaemonHuman,
    runDaemonCommand,
} from "./daemon";

function result(
    command: LifecycleCommand,
    overrides: Partial<DaemonResultV1> = {},
): DaemonResultV1 {
    return {
        schema: "eidnara.daemon/v1",
        command,
        ok: true,
        state: "running",
        reason: "healthy",
        remediation: null,
        effects: command === "restart" ? { stop_committed: true, start_committed: true } : null,
        readiness: null,
        checks: [],
        versions: {
            release: "0.38.0",
            proof: "2",
            daemon: "eidnara-host/0.1.0",
            context: "0.1.0",
            local_embeddings: "0.1.0",
            model_execution: "0.1.0",
        },
        ...overrides,
    };
}

function harness(nextResult: (command: LifecycleCommand) => DaemonResultV1) {
    const calls: LifecycleCommand[] = [];
    const stdout: string[] = [];
    const stderr: string[] = [];
    const policy = {
        start: async () => {
            calls.push("start");
            return nextResult("start");
        },
        stop: async () => {
            calls.push("stop");
            return nextResult("stop");
        },
        restart: async () => {
            calls.push("restart");
            return nextResult("restart");
        },
        status: async () => {
            calls.push("status");
            return nextResult("status");
        },
        doctor: async () => {
            calls.push("doctor");
            return nextResult("doctor");
        },
    };
    const dependencies: DaemonCommandDependencies = {
        createPolicy: () => policy,
        stdout: (line) => stdout.push(line),
        stderr: (line) => stderr.push(line),
        env: {},
    };
    return { calls, stdout, stderr, dependencies };
}

/**
 * The commands over the whole policy. Its launcher finds its daemon well, or refuses it with `refusal`, and the look at the
 * daemon finds the wire word `wire`, which the launcher names as well.
 */
function behindLauncher(wire: string, refusal?: Partial<DaemonResultV1>) {
    const scratch = realpathSync(mkdtempSync(join(tmpdir(), "behind-launcher-")));
    onTestFinished(() => rmSync(scratch, { recursive: true, force: true }));
    const launcher = join(scratch, "launcher.sh");
    const env = { XDG_DATA_HOME: join(scratch, "data") };
    const answers = (command: LifecycleCommand, reason: DaemonReason) => {
        const made = result(command, { reason, ...refusal });
        const proof = command === "status" || refusal ? null : ("current" as const);
        return JSON.stringify({ ...made, versions: { ...made.versions, proof, wire } });
    };
    writeFileSync(
        launcher,
        `#!/bin/sh\ncase "$1" in\nprobe) echo '${answers("status", "healthy")}';;\n` +
            `restart) echo '${answers("restart", "started")}';;\n*) echo '${answers("start", "started")}';;\nesac\n` +
            (refusal ? "exit 1\n" : ""),
        { mode: 0o700 },
    );
    const h = harness(result);
    h.dependencies.env = env;
    h.dependencies.createPolicy = () =>
        new HostLifecyclePolicy({
            env,
            launchTarget: { kind: "test-binary", path: launcher },
            platformReaders: {
                platform: "linux",
                arch: "x64",
                kernelRelease: () => "6.1.0",
                glibcVersion: () => "2.34",
                procSelfFdUsable: () => true,
            },
            readinessProbe: async () => ({
                authenticatedPeer: {
                    daemonVer: "eidnara-host/0.1.0",
                    daemonId: new Uint8Array([7]),
                    proof: "current",
                },
                wireDigest: wire,
                catalog: [],
                epochs: {},
                evaluatedThrough: "daemon",
                readiness: { transport: { state: "ready", reason: "healthy" } },
            }),
        });
    return { h, env, scratch };
}

describe("daemon command contract", () => {
    test("the CLI parent package is a member of the host release contract's packages.parents", () => {
        const parents: readonly string[] = hostRelease.packages.parents;
        expect(PARENT_PACKAGE_NAME).toBe("@eidnara/cli");
        expect(parents).toContain("@eidnara/cli");
        expect(parents).toContain(PARENT_PACKAGE_NAME);
    });

    test.each([
        "start",
        "stop",
        "restart",
        "status",
        "doctor",
    ] as const)("%s invokes exactly one shared lifecycle operation", async (command) => {
        const h = harness((called) => result(called));

        const exit = await runDaemonCommand([command, "--json"], h.dependencies);

        expect(exit).toBe(0);
        // A restart looks first where the running daemon's Bedrock calls go.
        expect(h.calls).toEqual(command === "restart" ? ["status", "restart"] : [command]);
        expect(h.stderr).toEqual([]);
        expect(h.stdout).toHaveLength(1);
        expect(JSON.parse(h.stdout[0] ?? "")).toEqual(result(command));
    });

    test("operational failure emits one v1 JSON object and exits 1", async () => {
        const h = harness((command) =>
            result(command, {
                ok: false,
                state: "wedged",
                reason: "native_probe_unavailable",
                remediation: "run_daemon_restart",
            }),
        );

        const exit = await runDaemonCommand(["status", "--json"], h.dependencies);

        expect(exit).toBe(1);
        expect(h.stdout).toHaveLength(1);
        expect(h.stderr).toEqual([]);
        expect(JSON.parse(h.stdout[0] ?? "")).toMatchObject({
            schema: "eidnara.daemon/v1",
            command: "status",
            ok: false,
            state: "wedged",
            reason: "native_probe_unavailable",
            remediation: "run_daemon_restart",
            effects: null,
        });
    });

    test.each([
        "start",
        "stop",
        "restart",
        "status",
        "doctor",
    ] as const)("%s preserves the shared policy no_data_dir result and effects", async (command) => {
        const h = harness((called) => result(called));
        h.dependencies.env = {
            XDG_DATA_HOME: "relative",
            EIDNARA_TEST_DATA_DIR: "relative",
            HOME: "relative",
        };
        h.dependencies.createPolicy = (env) => new HostLifecyclePolicy({ env });

        const exit = await runDaemonCommand([command, "--json"], h.dependencies);

        expect(exit).toBe(1);
        const output = JSON.parse(h.stdout[0] ?? "") as DaemonResultV1;
        expect(output).toMatchObject({
            command,
            ok: false,
            state: "unavailable",
            reason: "no_data_dir",
            remediation: "set_data_directory",
            effects:
                command === "restart" ? { stop_committed: false, start_committed: false } : null,
        });
    });

    test("status alone names the data root it used, on the line behind its first, and its JSON object names none", async () => {
        const stopped = { ok: false, state: "stopped", reason: "not_running" } as const;
        const ends = { running: result("status"), stopped: result("status", stopped) };
        const shown = async (env: Record<string, string>, args: string[], end = ends.running) => {
            const h = harness((command) => ({ ...end, command }));
            h.dependencies.env = env;
            await runDaemonCommand(args, h.dependencies);
            expect(h.stderr).toEqual([]);
            return h.stdout.join("\n");
        };
        const scratch = realpathSync(mkdtempSync(join(tmpdir(), "status-root-")));
        onTestFinished(() => rmSync(scratch, { recursive: true, force: true }));
        // The home directory is named through a link, and the root by the directory behind it.
        mkdirSync(join(scratch, "home"));
        symlinkSync("home", join(scratch, "linked"));
        const HOME = join(scratch, "linked");
        const given = { XDG_DATA_HOME: join(scratch, "b"), HOME };
        const spelled = (name: string) => ({ ...given, XDG_DATA_HOME: `${scratch}/${name}` });
        // The first of these is the case that matters: the variable is left out. The last two are
        // two roots.
        for (const [env, root] of [
            [{ HOME }, `${scratch}/home/.local/share`],
            [given, `${scratch}/b`],
            [spelled("linked"), `${scratch}/home`],
            [spelled("a\n\u001b[2Kb"), `${scratch}/a\\n\\u001b[2Kb`],
            [spelled("a\\n\\u001b[2Kb"), `${scratch}/a\\\\n\\\\u001b[2Kb`],
        ] as const) {
            for (const end of [ends.running, ends.stopped]) {
                const lines = (await shown(env, ["status"], end)).split("\n");
                expect(lines[0]).toStartWith(`Daemon status: ${end.state} (`);
                expect(lines[1]).toBe(`Data root: ${root}`);
                expect(lines.filter((line) => line.includes("Data root"))).toHaveLength(1);
            }
        }
        const json = await shown(given, ["status", "--json"]);
        expect(JSON.parse(json)).toEqual(ends.running);
        for (const action of ["start", "stop", "restart", "doctor"]) {
            expect(await shown(given, [action])).not.toContain("Data root");
        }
        // Where no root resolves there is none to name.
        for (const env of [{ HOME: "relative" }, spelled("a/../b")]) {
            expect(await shown(env, ["status"])).not.toContain("Data root");
        }
    });

    test("start and restart say on their second line that they begin a new store, and a second start says nothing", async () => {
        const scratch = realpathSync(mkdtempSync(join(tmpdir(), "new-store-")));
        onTestFinished(() => rmSync(scratch, { recursive: true, force: true }));
        const answer = (command: LifecycleCommand, reason: DaemonReason, proof: "current" | null) =>
            result(command, {
                reason,
                versions: { ...result(command).versions, proof, wire: WIRE_DIGEST },
            });
        const started = {
            start: answer("start", "started", "current"),
            // No daemon ran, so this one stopped none.
            restart: {
                ...answer("restart", "started", "current"),
                effects: { stop_committed: false, start_committed: true },
            },
        };
        const stopped = {
            ...answer("status", "not_running", null),
            ok: false,
            state: "stopped",
            remediation: "run_daemon_start",
        };
        const launcher = join(scratch, "launcher.sh");
        writeFileSync(
            launcher,
            `#!/bin/sh\ncase "$1" in\nprobe) echo '${JSON.stringify(stopped)}'; exit 1;;\n` +
                `restart) echo '${JSON.stringify(started.restart)}';;\n*) echo '${JSON.stringify(started.start)}';;\nesac\n`,
            { mode: 0o700 },
        );
        const printed = async (env: Record<string, string>, ...args: string[]) => {
            const h = harness(result);
            h.dependencies.env = env;
            h.dependencies.createPolicy = () =>
                new HostLifecyclePolicy({
                    env,
                    launchTarget: { kind: "test-binary", path: launcher },
                    platformReaders: {
                        platform: "linux",
                        arch: "x64",
                        kernelRelease: () => "6.1.0",
                        glibcVersion: () => "2.34",
                        procSelfFdUsable: () => true,
                    },
                });
            expect(await runDaemonCommand(args, h.dependencies)).toBe(0);
            expect(h.stderr).toEqual([]);
            return h.stdout.join("\n");
        };
        // The data home is a link to a directory that is not there.
        symlinkSync(join(scratch, "unmounted"), join(scratch, "data-home"));
        const linked = { XDG_DATA_HOME: join(scratch, "data-home") };
        const stop = (root: string) => `\`XDG_DATA_HOME='${scratch}/${root}' eidnara daemon stop\``;
        const unnamed = "`eidnara daemon stop` with its HOME and XDG_DATA_HOME";
        for (const [env, command, root, stops = stop(root)] of [
            [linked, "start", "unmounted"],
            [linked, "restart", "unmounted"],
            [{ HOME: join(scratch, "home") }, "start", "home/.local/share"],
            [{ XDG_DATA_HOME: join(scratch, "a\u001b[2Kb") }, "start", "a\\u001b[2Kb", unnamed],
            [{ XDG_DATA_HOME: join(scratch, "it's") }, "start", "it's", unnamed],
        ] as const) {
            const [first, second, ...rest] = (await printed(env, command)).split("\n");
            expect(first).toBe(`Daemon ${command}: running (started)`);
            expect(second).toBe(
                `Eidnara found no store at ${scratch}/${root}/eidnara/context and begins a new, empty one. If you had memory ` +
                    "here before, its disk may not be mounted, or `XDG_DATA_HOME` is not set as it was then: close every " +
                    `harness and run ${stops}. Once it says \`(stopped)\` or \`(already_stopped)\`, mount the disk or set the variable, and ` +
                    "open the harness again. What was saved until then stays in the new store.",
            );
            expect(rest.join("\n")).not.toContain("store");
            expect(JSON.parse(await printed(env, command, "--json"))).toEqual(started[command]);
        }
        mkdirSync(join(scratch, "unmounted/eidnara/context"), { recursive: true });
        writeFileSync(join(scratch, "unmounted/eidnara/context/store.db"), "");
        for (const command of ["start", "restart"] as const)
            expect(await printed(linked, command)).not.toContain("Eidnara found");
    });

    // Rejects a notice that waits for a word which the stop of a daemon that somebody stopped ahead never says, and one that
    // takes the answer of a stop that failed.
    test("a stop says what the notice of a new store waits for where no daemon runs, and not where it failed", async () => {
        const named = newStoreNotice("/srv/eidnara/context").matchAll(/`(\(\w+\))`/g);
        const words = [...named].map(([, word]) => String(word));
        for (const [reason, line, isOver] of [
            ["stopped", "Daemon stop: stopped (stopped)", true],
            ["already_stopped", "Daemon stop: stopped (already_stopped)", true],
            ["internal_error", "Daemon stop: stopped (internal_error)", false],
        ] as const) {
            const h = harness((command) =>
                result(command, { ok: isOver, state: "stopped", reason }),
            );
            expect(await runDaemonCommand(["stop"], h.dependencies)).toBe(isOver ? 0 : 1);
            expect(h.stdout[0]?.split("\n")[0]).toBe(line);
            expect([reason, words.some((word) => line.endsWith(word))]).toEqual([reason, isOver]);
        }
    });

    test("default human output reports an operational failure and exits 1", async () => {
        const h = harness((command) =>
            result(command, {
                ok: false,
                state: "wedged",
                reason: "native_probe_unavailable",
                remediation: "run_daemon_restart",
            }),
        );

        const exit = await runDaemonCommand(["status"], h.dependencies);

        expect(exit).toBe(1);
        expect(h.stderr).toEqual([]);
        expect(h.stdout).toHaveLength(1);
        const rendered = h.stdout[0] ?? "";
        expect(() => JSON.parse(rendered)).toThrow();
        expect(rendered).toContain("Daemon status: wedged (native_probe_unavailable)");
        expect(rendered).toContain("Remediation: run_daemon_restart");
    });

    test.each([
        { args: [] },
        { args: ["bogus"] },
        { args: ["start", "stop"] },
        { args: ["start", "--verbose"] },
        { args: ["start", "extra"] },
        { args: ["start", "--json", "--json"] },
    ])("usage error %# exits 2 without lifecycle invocation", async ({ args }) => {
        const h = harness((command) => result(command));

        const exit = await runDaemonCommand(args, h.dependencies);

        expect(exit).toBe(2);
        expect(h.calls).toEqual([]);
        expect(h.stdout).toEqual([]);
        expect(h.stderr.join("\n")).toContain("Usage:");
        expect(() => JSON.parse(h.stderr.join("\n"))).toThrow();
    });

    test("human rendering is defined for every closed reason and remediation", () => {
        const reasons = [
            ...hostRelease.cli.reasons.failing_by_precedence.map((entry) => entry.id),
            ...hostRelease.cli.reasons.non_failing,
        ] as DaemonReason[];

        for (const reason of reasons) {
            const rendered = renderDaemonHuman(
                result("doctor", {
                    ok: !hostRelease.cli.reasons.failing_by_precedence.some(
                        (entry) => entry.id === reason,
                    ),
                    reason,
                    remediation:
                        hostRelease.cli.reasons.failing_by_precedence.find(
                            (entry) => entry.id === reason,
                        )?.remediation ?? null,
                }),
            );
            expect(rendered).toContain(reason);
        }

        for (const remediation of hostRelease.cli.remediations) {
            const rendered = renderDaemonHuman(
                result("doctor", {
                    ok: false,
                    reason: "internal_error",
                    remediation,
                }),
            );
            expect(rendered).toContain(remediation);
        }
    });

    test("human output renders the advisory AWS credential observation, unknown when absent", () => {
        const readiness = { transport: { state: "ready" as const, reason: "healthy" as const } };
        expect(renderDaemonHuman(result("status", { readiness }))).toContain(
            "AWS credentials: unknown",
        );
        expect(
            renderDaemonHuman(
                result("status", {
                    readiness,
                    aws_credentials: {
                        kind: "profile",
                        state: "login_required",
                        consecutive_failures: 1,
                    },
                }),
            ),
        ).toContain("AWS credentials: profile login_required, 1 consecutive failure");
    });

    test("human output tells the summarizer's failed models by their place", () => {
        const readiness = { transport: { state: "ready" as const, reason: "healthy" as const } };
        const rendered = renderDaemonHuman(
            result("doctor", {
                readiness,
                summarizer_failures: {
                    pi: {
                        model_chain_digest: "0a".repeat(32),
                        models: [
                            { position: 1, cause: "credential_refused" },
                            { position: 3, cause: "unavailable" },
                        ],
                    },
                },
            }),
        );
        expect(rendered.split("\n")).toContain(
            "Summarizer: last try failed for pi, by the place in the model chain: model 1 (credential_refused), model 3 (unavailable)",
        );
        expect(renderDaemonHuman(result("doctor", { readiness }))).not.toContain("Summarizer:");
    });

    test("human output tells a limit on open files that is too low, with both numbers and the way out", () => {
        const readiness = { transport: { state: "ready" as const, reason: "healthy" as const } };
        const rendered = renderDaemonHuman(
            result("doctor", { readiness, open_files: { limit: 700, needed: 864 } }),
        );
        expect(rendered.split("\n")).toContainEqual(
            expect.stringMatching(
                /^The daemon may open 700 files at once and needs 864 .*`ulimit -Hn`.*`eidnara daemon restart`\.$/,
            ),
        );
        expect(renderDaemonHuman(result("doctor", { readiness }))).not.toContain("files at once");
    });

    test("status and doctor tell the capture queue in two lines and hold its twelve counts in --json", async () => {
        const readiness = { transport: { state: "ready" as const, reason: "healthy" as const } };
        const memory_capture = {
            waiting: 3,
            leased: 1,
            retrying: 2,
            paused: 1,
            prepared: 0,
            oldest_pending_age_ms: 93_600_000,
            next_pause_end_in_ms: 1_767_000,
            stored: 12,
            given_up: 1,
            ended: 0,
            refused: 16,
            // Three hours and a half ago, so that the line does not depend on how fast this test runs.
            sampled_at_ms: Date.now() - 12_600_000,
        };
        for (const command of ["status", "doctor"] as const) {
            const told = harness((called) => result(called, { readiness, memory_capture }));
            await runDaemonCommand([command], told.dependencies);
            expect(
                told.stdout
                    .join("\n")
                    .split("\n")
                    .filter((line) => line.startsWith("Capture")),
            ).toEqual([
                "Capture queue: waiting 3, leased 1, retrying 2, paused 1 (next pause ends 29 min after the sample), prepared 0; oldest 26 h; sampled 3 h ago",
                "Capture outcomes: given up 1 that the store still holds; since the daemon started, stored 12, ended by a delete of their session 0, offers refused by a full queue 16",
            ]);
            told.stdout.length = 0;
            await runDaemonCommand([command, "--json"], told.dependencies);
            expect(JSON.parse(told.stdout.join("")).memory_capture).toEqual(memory_capture);

            const untold = harness((called) => result(called, { readiness }));
            expect(await runDaemonCommand([command], untold.dependencies)).toBe(0);
            expect(await runDaemonCommand([command, "--json"], untold.dependencies)).toBe(0);
            expect(untold.stdout[0]).toStartWith(`Daemon ${command}: running (healthy)`);
            expect(untold.stdout).toHaveLength(2);
            expect(untold.stdout.join("\n")).not.toMatch(/capture/i);
        }
    });

    test("human output always renders a kernel readiness line", () => {
        const withoutKernel = renderDaemonHuman(
            result("status", {
                readiness: {
                    transport: { state: "ready", reason: "healthy" },
                    storage: { state: "ready", reason: "healthy" },
                    local_embeddings: { state: "ready", reason: "healthy" },
                },
            }),
        );
        expect(withoutKernel.split("\n")).toContain("Readiness kernel: unknown");

        const withKernel = renderDaemonHuman(
            result("status", {
                readiness: {
                    transport: { state: "ready", reason: "healthy" },
                    kernel: { state: "ready", reason: "kernel_lagging" },
                },
                checks: [
                    {
                        id: "readiness.kernel",
                        status: "warn",
                        reason: "kernel_lagging",
                        remediation: "inspect_kernel_projector",
                    },
                ],
            }),
        );
        const lines = withKernel.split("\n");
        expect(lines).toContain("Readiness kernel: ready (kernel_lagging)");
        expect(lines).not.toContain("Readiness kernel: unknown");
        expect(lines).toContain(
            "Check readiness.kernel: warn (kernel_lagging) remediation=inspect_kernel_projector",
        );

        // No readiness block at all (start/stop results) renders no readiness lines.
        expect(renderDaemonHuman(result("stop"))).not.toContain("Readiness");
    });

    test("status tells a kernel with no required consumer as a warning and exits 0", async () => {
        const told = harness((command) =>
            result(command, {
                readiness: {
                    transport: { state: "ready", reason: "healthy" },
                    kernel: { state: "ready", reason: "no_required_consumer" },
                },
                checks: [
                    {
                        id: "readiness.kernel",
                        status: "warn",
                        reason: "no_required_consumer",
                        remediation: null,
                    },
                ],
            }),
        );

        expect(await runDaemonCommand(["status"], told.dependencies)).toBe(0);
        const lines = told.stdout.join("\n").split("\n");
        expect(lines).toContain("Daemon status: running (healthy)");
        expect(lines).toContain("Check readiness.kernel: warn (no_required_consumer)");
        expect(told.stderr).toEqual([]);
    });

    test("a daemon doctor that throws adds no harness storage line", async () => {
        const thrown = await daemonStorageCheck(async () => {
            throw new Error("no lifecycle result");
        });
        expect(thrown).toBeUndefined();
    });

    test("status and doctor call no daemon of another build healthy, and name the step", async () => {
        const storage = {
            id: "readiness.storage",
            status: "pass",
            reason: "healthy",
            remediation: null,
        } as const;
        for (const command of ["status", "doctor"] as const) {
            const another = result(command, {
                ok: false,
                reason: "native_payload_invalid",
                remediation: "reinstall_eidnara",
                checks: [storage],
            });
            const text = renderDaemonHuman(another);
            expect(text).toStartWith(
                `Daemon ${command}: running (native_payload_invalid)\nThe daemon `,
            );
            expect(text).toContain("run `eidnara daemon stop`");
            const check = await daemonStorageCheck(async () => another);
            expect(check?.status).toBe("fail");
            expect(check?.message).toContain("run `eidnara daemon stop`");
            expect(check?.message).toEndWith(
                " The remediation is the next step, where that does not end it. Remediation: reinstall_eidnara.",
            );
        }
    });

    // The launcher answers that it started its daemon, as it does where one of the two packages was left at the old build.
    // Rejects a command that says `started` or ends with 0 there, the advice of an upgrade, whose acts all lead back to this
    // state, a doctor that says that no daemon can start, and a new store that is not told beside it.
    test("each command that meets the daemon of an install of two builds names both packages and the one way out", async () => {
        const { h, env, scratch } = behindLauncher("0".repeat(64));
        const advice =
            "The packages of this install are of two Eidnara builds: `@eidnara/host-linux-x64-gnu` is of another one than " +
            "`@eidnara/cli`. Close every harness, load all five packages of one release, remove `node_modules` and " +
            "`package-lock.json` in the install directory, run `npm install`, and then `eidnara daemon stop` with the HOME and " +
            "XDG_DATA_HOME that the harness has.";
        const begun = `Eidnara found no store at ${scratch}/data/eidnara/context and begins a new, empty one.`;
        // The daemon's record names the generation that it runs, and a newer one stands beside it.
        const [running, newer] = ["a".repeat(64), "b".repeat(64)];
        const at = (file: string) => join(env.XDG_DATA_HOME, "eidnara", file);
        for (const [digest, name] of [
            [running, "eidnara-2026.12.29"],
            [newer, "eidnara-2027.01.03"],
        ] as const) {
            mkdirSync(at(`lifecycle/generations/${digest}/payload`), { recursive: true });
            writeFileSync(at(`lifecycle/generations/${digest}/payload/build-name`), `${name}\n`);
        }
        mkdirSync(at("run"));
        const record = JSON.stringify({ phase: "running", payload_manifest_digest: running });
        writeFileSync(at("run/host-lifecycle.json"), record);
        for (const command of ["start", "restart", "status", "doctor"] as const) {
            expect(await runDaemonCommand([command], h.dependencies)).toBe(1);
            const lines = (h.stdout.pop() ?? "").split("\n");
            expect(lines.shift()).toBe(`Daemon ${command}: running (incompatible_daemon)`);
            if (command === "status") expect(lines.shift()).toBe(`Data root: ${scratch}/data`);
            expect(lines.shift()).toBe(advice);
            if (command === "start" || command === "restart")
                expect(lines.shift()).toStartWith(begun);
            expect(lines.shift()).toBe("Remediation: align_versions");
            // No package stands beside these sources, and they are no build.
            const builds = lines.findIndex((line) => line.startsWith("Versions: ")) + 1;
            expect(lines[builds]).toBe("Builds: command=unnamed running=eidnara-2026.12.29");
            const rest = lines.join("\n");
            expect(rest).toContain("Check compatibility.daemon: fail (incompatible_daemon)");
            // The daemon that a restart ended told nothing of its settings, and the new one has this terminal's.
            const isReplaced = rest.includes(
                "did not tell its Bedrock address and network settings",
            );
            expect(isReplaced).toBe(command === "restart");
            expect(await runDaemonCommand([command, "--json"], h.dependencies)).toBe(1);
            expect(JSON.parse(h.stdout.pop() ?? "")).toMatchObject({
                ok: false,
                state: "running",
                reason: "incompatible_daemon",
                remediation: "align_versions",
            });
        }
        const policy = h.dependencies.createPolicy(env, "doctor");
        const doctor = async () => {
            const found = await policy.doctor();
            return { ...found, obstacle: policy.obstacle?.(found) };
        };
        expect(await daemonStorageCheck(doctor)).toEqual({
            status: "fail",
            reason: "incompatible_daemon",
            message: `Daemon running (incompatible_daemon). ${advice} Remediation: align_versions.`,
        });
        expect(h.stderr).toEqual([]);
    });

    // A script, and the reader of each published build, holds a reason to the one remediation that the release contract has for
    // it. Rejects an object with the act of its own text in its place, as `run_daemon_restart` beside a daemon that an upgrade
    // left, in the result or in a check, and a reader that takes such an object.
    test("each object that a command prints of a daemon of another build pairs its reasons as the release contract does", async () => {
        const published = new Map(
            hostRelease.cli.reasons.failing_by_precedence.map(({ id, remediation }) => [
                id,
                remediation,
            ]),
        );
        const refusedFor = (reason: "native_payload_invalid" | "incompatible_daemon") => {
            const remediation = hostContract.remediationForReason(reason);
            const check = { id: "artifact.current_generation", status: "fail" } as const;
            return { ok: false, reason, remediation, checks: [{ ...check, reason, remediation }] };
        };
        const seen = new Set<string>();
        for (const [reason, { h }] of [
            // The daemon of another payload, which shares the wire word.
            [
                "native_payload_invalid",
                behindLauncher(WIRE_DIGEST, refusedFor("native_payload_invalid")),
            ],
            // A daemon of another wire word, which the launcher refuses, or calls its own in an install of two builds.
            [
                "incompatible_daemon",
                behindLauncher("0".repeat(64), refusedFor("incompatible_daemon")),
            ],
            ["incompatible_daemon", behindLauncher("0".repeat(64))],
        ] as const)
            for (const command of ["start", "restart", "status", "doctor"] as const) {
                expect(await runDaemonCommand([command, "--json"], h.dependencies)).toBe(1);
                const printed = h.stdout.pop() ?? "";
                const { state, checks, ...top } = JSON.parse(printed);
                expect([command, state, top.reason]).toEqual([command, "running", reason]);
                const failed = checks.filter(({ status }: { status: string }) => status === "fail");
                expect(failed).not.toEqual([]);
                for (const told of [top, ...failed]) {
                    expect([told.reason, told.remediation]).toEqual([
                        told.reason,
                        published.get(told.reason),
                    ]);
                    seen.add(told.reason);
                }
                expect(hostContract.parseDaemonResult(printed).reason).toBe(reason);
                const restart = JSON.stringify({
                    ...JSON.parse(printed),
                    remediation: "run_daemon_restart",
                });
                expect(() => hostContract.parseDaemonResult(restart)).toThrow(
                    "remediation does not match its reason",
                );
            }
        expect([...seen].sort()).toEqual(["incompatible_daemon", "native_payload_invalid"]);
    });

    test("status calls the state unknown where this build has not run yet, and names no restart", () => {
        const unread = result("status", {
            ok: false,
            state: "wedged",
            reason: "native_probe_unavailable",
            remediation: "run_daemon_restart",
        });
        const text = renderDaemonHuman(unread, "It has not run here yet.");
        expect(text).toStartWith(
            "Daemon status: unknown (native_probe_unavailable)\nIt has not run here yet.",
        );
        expect(text).not.toContain("restart");
    });

    test("doctor fails where no daemon can start, and one that merely does not run is no fault", async () => {
        const line = (state: DaemonResultV1["state"], reason: DaemonReason, obstacle?: string) => {
            const failing = hostRelease.cli.reasons.failing_by_precedence;
            const entry = failing.find((candidate) => candidate.id === reason);
            const remediation = (entry?.remediation ?? null) as DaemonResultV1["remediation"];
            const refused = result("doctor", { ok: false, state, reason, remediation });
            return daemonStorageCheck(async () => ({ ...refused, obstacle }));
        };
        for (const [state, reason, remediation] of [
            ["unavailable", "no_data_dir", "set_data_directory"],
            ["stopped", "unsupported_platform", "use_supported_platform"],
            ["wedged", "internal_error", "report_bug"],
        ] as const) {
            expect(await line(state, reason)).toEqual({
                status: "fail",
                reason,
                message: `No daemon can start (${reason}). Remediation: ${remediation}.`,
            });
        }
        // A daemon from before an upgrade keeps the daemon of this install from starting. Doctor says how to replace the old one, as a refused start does.
        const older = await line("running", "incompatible_daemon");
        expect(older?.status).toBe("fail");
        expect(older?.message).toStartWith(
            "No daemon can start (incompatible_daemon). The daemon ",
        );
        expect(older?.message).toContain(OTHER_INSTALL_REMEDY);
        // Every harness uses Eidnara's directories, so a closed directory is a failure whichever package found it. A new install would meet the same closed directory, so doctor advises no reinstall.
        for (const [reason, advice] of [
            ["data_dir_insecure", " Remediation: secure_data_directory."],
            ["native_payload_invalid", ""],
        ] as const) {
            expect(await line("wedged", reason, "What its step knew.")).toEqual({
                status: "fail",
                reason,
                message: `No daemon can start (${reason}). What its step knew.${advice}`,
            });
        }
        // A harness starts the daemon from the package beside its plugin, so a damaged package beside this command is a warning.
        for (const reason of [
            "native_payload_invalid",
            "native_payload_missing",
            "unsupported_install_layout",
        ] as const) {
            // This check has not asked the daemon, which can be running without a fault.
            const own = await line("wedged", reason);
            expect(own?.status).toBe("warn");
            expect(own?.message).toStartWith(
                `The package beside this command cannot be used (${reason}). `,
            );
        }
        const unread = await line("wedged", "native_probe_unavailable");
        // The warning also comes where no daemon runs, and it advises no restart there, because that restart starts a daemon by hand, which holds no harness.
        expect(unread).toEqual({
            status: "warn",
            reason: "native_probe_unavailable",
            message:
                "The daemon's state could not be read (native_probe_unavailable), as behind an upgrade. If Eidnara is off, " +
                "close every harness. After an update of Eidnara alone with the daemon left running, run `eidnara daemon restart` " +
                "with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; it keeps the harness release " +
                "the daemon was started with. In every other case, or where the restart answers `harness_unavailable`, run `eidnara daemon stop`. Then open the harness again.",
        });
        // The notice of a plugin gives the same two commands in the same order, so neither text changes them alone.
        const commands = (text?: string) => text?.match(/`eidnara [^`]+`/g);
        expect(commands(OTHER_INSTALL_REMEDY)).toEqual([
            "`eidnara daemon restart`",
            "`eidnara daemon stop`",
        ]);
        expect(commands(unread?.message)).toEqual(commands(OTHER_INSTALL_REMEDY));
        const notRun = await line("wedged", "native_probe_unavailable", "It has not run here yet.");
        expect(notRun).toMatchObject({ status: "warn", message: "It has not run here yet." });
        expect(await line("starting", "starting")).toEqual({
            status: "info",
            reason: "starting",
            message: "Daemon starting (starting).",
        });
        const stopped = await line("stopped", "not_running");
        expect(stopped?.status).toBe("info");
        expect(stopped?.message).toContain("its notice names the reason");
    });

    test("the text names what the refused step knew, and the JSON object does not", async () => {
        const h = harness((command) =>
            result(command, {
                ok: false,
                state: "unavailable",
                reason: "data_dir_insecure",
                remediation: "secure_data_directory",
            }),
        );
        const { createPolicy } = h.dependencies;
        h.dependencies.createPolicy = (env, action) => ({
            ...createPolicy(env, action),
            obstacle: ({ reason }) => `What ${reason} knew of '/srv/\u001b[2Kdata'.`,
        });
        for (const command of ["start", "doctor"] as const) {
            expect(await runDaemonCommand([command], h.dependencies)).toBe(1);
            expect((h.stdout.pop() ?? "").split("\n").slice(0, 3)).toEqual([
                `Daemon ${command}: unavailable (data_dir_insecure)`,
                "What data_dir_insecure knew of '/srv/\\u001b[2Kdata'.",
                "Remediation: secure_data_directory",
            ]);
            expect(await runDaemonCommand([command, "--json"], h.dependencies)).toBe(1);
            expect(h.stdout.pop()).not.toContain("/srv/");
        }
        // The JSON object asks for no text that it does not hold.
        h.dependencies.createPolicy = (env, action) => ({
            ...createPolicy(env, action),
            obstacle: () => {
                throw new Error("no text can be made");
            },
        });
        expect(await runDaemonCommand(["doctor", "--json"], h.dependencies)).toBe(1);
        expect(JSON.parse(h.stdout.pop() ?? "")).toMatchObject({ reason: "data_dir_insecure" });
        expect(h.stderr).toEqual([]);
        // The launcher's directory is not mended by a new install, and the JSON object keeps the reason's own advice.
        const launcher = result("start", {
            ok: false,
            state: "wedged",
            reason: "native_payload_invalid",
            remediation: "reinstall_eidnara",
        });
        expect(renderDaemonHuman(launcher)).toContain("Remediation: reinstall_eidnara");
        expect(renderDaemonHuman(launcher, "What its step knew.")).not.toContain("reinstall");
    });

    test("the production reader hands on what the policy knew of a refusal", async () => {
        const refused = result("doctor", {
            ok: false,
            state: "unavailable",
            reason: "data_dir_insecure",
            remediation: "secure_data_directory",
        });
        const factory = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            doctor: async () => refused,
            obstacle: () => "What its step knew of '/srv/\u001b[2Kdata'.",
        } as never);
        try {
            expect(await daemonStorageCheck()).toEqual({
                status: "fail",
                reason: "data_dir_insecure",
                message:
                    "No daemon can start (data_dir_insecure). What its step knew of '/srv/\\u001b[2Kdata'. Remediation: secure_data_directory.",
            });
        } finally {
            factory.mockRestore();
        }
    });

    // The launcher's copy without the right to execute stands for a file system that lets no program run. Rejects a surface
    // that names no path or says to report a bug.
    test.each([
        ["the system refuses to run the launcher's copy", 0o600, "rw"],
        ["the mount table has it as noexec", 0o700, "rw,noexec"],
    ])("a start and each doctor name the data root on which nothing may run, where %s", async (_, mode, options) => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-cli-exec-")));
        onTestFinished(() => rmSync(root, { recursive: true, force: true }));
        const launcher = join(root, "launcher");
        writeFileSync(launcher, "#!/bin/sh\nexit 1\n", { mode });
        const policy = new HostLifecyclePolicy({
            env: { XDG_DATA_HOME: root },
            platformReaders: {
                platform: "linux",
                arch: "x64",
                kernelRelease: () => "6.1.0",
                glibcVersion: () => "2.34",
                procSelfFdUsable: () => true,
            },
            launchTarget: { kind: "test-binary", path: launcher },
            admissionIo: { platform: "linux", readMounts: () => mountTable(root, options) },
        });
        const said = noProgramRuns(shellQuote(root));
        const factory = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(
            policy as never,
        );
        onTestFinished(() => factory.mockRestore());
        const h = harness((command) => result(command));
        h.dependencies.createPolicy = () => policy;
        for (const command of ["start", "doctor"] as const) {
            expect(await runDaemonCommand([command], h.dependencies)).toBe(1);
            expect((h.stdout.pop() ?? "").split("\n").slice(0, 3)).toEqual([
                `Daemon ${command}: stopped (unsupported_filesystem)`,
                said,
                "Remediation: set_data_directory",
            ]);
        }
        expect(await daemonStorageCheck()).toEqual({
            status: "fail",
            reason: "unsupported_filesystem",
            message: `No daemon can start (unsupported_filesystem). ${said} Remediation: set_data_directory.`,
        });
    });

    test("the harness storage line is the readiness.storage check of a full doctor report", async () => {
        const failed = result("doctor", {
            ok: false,
            reason: "storage_unavailable",
            remediation: "inspect_storage",
            checks: [
                {
                    id: "compatibility.daemon",
                    status: "pass",
                    reason: "healthy",
                    remediation: null,
                },
                {
                    id: "readiness.local_embeddings",
                    status: "fail",
                    reason: "local_embeddings_degraded",
                    remediation: "inspect_local_embeddings",
                },
                {
                    id: "readiness.storage",
                    status: "fail",
                    reason: "storage_unavailable",
                    remediation: "inspect_storage",
                },
            ],
        } as never);
        expect(await daemonStorageCheck(async () => failed)).toEqual({
            status: "fail",
            reason: "storage_unavailable",
            message:
                "Daemon check readiness.storage: fail (storage_unavailable) remediation=inspect_storage",
        });
        const noStorage = result("doctor", {
            checks: [
                {
                    id: "compatibility.daemon",
                    status: "pass",
                    reason: "healthy",
                    remediation: null,
                },
            ],
        } as never);
        expect(await daemonStorageCheck(async () => noStorage)).toBeUndefined();
    });

    test("a start that a daemon not confirmed as ours refuses names how to replace it ahead of the advice", async () => {
        const refused = (command: LifecycleCommand) =>
            result(command, {
                ok: false,
                state: "running",
                reason: "native_payload_invalid",
                remediation: "reinstall_eidnara",
                checks: [
                    {
                        id: "artifact.current_generation",
                        status: "fail",
                        reason: "native_payload_invalid",
                        remediation: "reinstall_eidnara",
                    },
                ],
            });
        const h = harness(refused);
        expect(await runDaemonCommand(["start"], h.dependencies)).toBe(1);
        const text = h.stdout.pop();
        expect(text).toContain(
            "\nThe daemon that runs is not confirmed as this install's. It can be from before an upgrade. " +
                "Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` with the HOME, XDG variables, " +
                "API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. " +
                "If you updated Pi or OpenCode, or the restart answers `harness_unavailable`, run `eidnara daemon stop` instead. Then open the harness. If this comes back and you use two harnesses, " +
                "install the same release for both. The remediation is the next step, where that does not end it.\n" +
                "Remediation: reinstall_eidnara\n",
        );
        expect(text).toContain(
            "Check artifact.current_generation: fail (native_payload_invalid) remediation=reinstall_eidnara",
        );
        // The JSON object holds the fields of the lifecycle contract, and this advice is none of them.
        await runDaemonCommand(["start", "--json"], h.dependencies);
        expect(h.stdout.pop()).not.toContain("daemon stop");

        // A restart with a damaged package leaves the running daemon in service, so its text names no stop.
        await runDaemonCommand(["restart"], h.dependencies);
        const restart = h.stdout.pop();
        expect(restart).toContain("\nRemediation: reinstall_eidnara");
        expect(restart).not.toContain("daemon stop");
    });

    test("a running daemon that gave no report is not called healthy", async () => {
        const silent = (command: LifecycleCommand) =>
            result(command, {
                checks: [
                    {
                        id: "lifecycle.publication",
                        status: "pass",
                        reason: "healthy",
                        remediation: null,
                    },
                    {
                        id: "readiness.transport",
                        status: "warn",
                        reason: "host_status_unobserved",
                        remediation: "inspect_daemon_process",
                    },
                ],
            });
        for (const command of ["status", "doctor"] as const) {
            const h = harness(silent);
            expect(await runDaemonCommand([command], h.dependencies)).toBe(0);
            const lines = (h.stdout[0] ?? "").split("\n");
            expect(lines[0]).toBe(`Daemon ${command}: running (no report)`);
            expect(lines).toContain(
                "Check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process",
            );
        }
        expect(await daemonStorageCheck(async () => silent("doctor"))).toEqual({
            status: "warn",
            reason: "host_status_unobserved",
            message:
                "The daemon runs but gave no report. Daemon check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process",
        });
    });

    test("doctor names where the daemon's Bedrock calls go, and warns where this terminal names another host", async () => {
        const storage = {
            id: "readiness.storage",
            status: "pass",
            reason: "healthy",
            remediation: null,
        } as const;
        const h = harness((command) =>
            result(command, { bedrock_endpoint: "https://gw.corp", checks: [storage] }),
        );
        const line = "Bedrock calls that the daemon makes through Pi go to https://gw.corp.";
        h.dependencies.env = { AWS_ENDPOINT_URL: "https://u:hunter-two@gw.corp/v1" };
        expect(await runDaemonCommand(["doctor"], h.dependencies)).toBe(0);
        expect(h.stdout.pop()).toEndWith(`\n${line}`);
        await runDaemonCommand(["doctor", "--json"], h.dependencies);
        expect(JSON.parse(h.stdout.pop() ?? "").bedrock_endpoint).toBe("https://gw.corp");
        await runDaemonCommand(["status"], h.dependencies);
        expect(h.stdout.pop()).not.toContain("Bedrock");

        // `eidnara doctor` has one line for the daemon.
        const doctor = async () => h.dependencies.createPolicy({}, "doctor").doctor();
        expect(await daemonStorageCheck(doctor, h.dependencies.env)).toEqual({
            status: "pass",
            reason: "healthy",
            message: `Daemon check readiness.storage: pass (healthy). ${line}`,
        });
        const other = await daemonStorageCheck(doctor, {});
        expect(other?.status).toBe("warn");
        expect(other?.message).toContain(
            `${line} The environment of this terminal names the public address of the region.`,
        );
    });

    test("a restart that would lose the address of the daemon's Bedrock calls is not made", async () => {
        const told = (address: string | null | undefined) =>
            harness((command) =>
                result(command, {
                    ...(command === "status" && address !== undefined
                        ? { bedrock_endpoint: address }
                        : {}),
                    versions: { ...result(command).versions, proof: null },
                }),
            );
        const gateway = { AWS_ENDPOINT_URL: "https://gw.corp" };
        for (const env of [{}, { AWS_ENDPOINT_URL: "https://other.corp" }]) {
            const h = told("https://gw.corp");
            h.dependencies.env = env;
            expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(1);
            const text = h.stdout.pop() ?? "";
            expect(text).toStartWith("Daemon restart: running (harness_unavailable)\n");
            expect(text).toContain("Effects: stop_committed=false start_committed=false\n");
            expect(text).toContain(
                "Run it in a terminal that has that address.\n" +
                    "Bedrock calls that the daemon makes through Pi go to https://gw.corp. ",
            );
            await runDaemonCommand(["restart", "--json"], h.dependencies);
            const json = h.stdout.pop() ?? "";
            expect(hostContract.parseDaemonResult(json)).toMatchObject({
                command: "restart",
                ok: false,
                bedrock_endpoint: "https://gw.corp",
            });
            expect(h.calls).toEqual(["status", "status"]);
        }
        // An address that the daemon cannot show can be the terminal's or another.
        const hidden = told("not_shown");
        hidden.dependencies.env = gateway;
        expect(await runDaemonCommand(["restart"], hidden.dependencies)).toBe(1);
        expect(hidden.calls).toEqual(["status"]);
        const said = hidden.stdout.pop() ?? "";
        expect(said).toContain("Bedrock could be lost. Run `eidnara daemon stop`, and start again");
        expect(said).not.toContain("Run it in a terminal");
        // The same host, a daemon that has no address to lose, and one that does not tell.
        for (const daemon of ["https://gw.corp", null, undefined]) {
            const h = told(daemon);
            h.dependencies.env = gateway;
            expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(0);
            expect(h.calls).toEqual(["status", "restart"]);
            expect(h.stdout.pop()).not.toContain("Bedrock");
        }
    });

    test("a start that the policy refuses over the AWS selection names its cause", async () => {
        const h = harness((command) => result(command));
        const env = { XDG_DATA_HOME: "/srv/data", HOME: "/home/u", AWS_PROFILE: "corp" };
        h.dependencies.env = env;
        const refusing = (startupRefusal: DaemonReason) => () =>
            new HostLifecyclePolicy({ env, startupRefusal });
        const cause =
            "The AWS source selection is not admissible (AWS_REGION: missing). Set AWS_REGION, or unset AWS_PROFILE.";

        h.dependencies.createPolicy = refusing("harness_unavailable");
        expect(await runDaemonCommand(["start"], h.dependencies)).toBe(1);
        expect((h.stdout.pop() ?? "").split("\n").slice(0, 2)).toEqual([
            "Daemon start: unavailable (harness_unavailable)",
            cause,
        ]);
        expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(1);
        expect((h.stdout.pop() ?? "").split("\n").slice(0, 3)).toEqual([
            "Daemon restart: unavailable (harness_unavailable)",
            cause,
            "Effects: stop_committed=false start_committed=false",
        ]);
        await runDaemonCommand(["start", "--json"], h.dependencies);
        const json = h.stdout.pop() ?? "";
        expect(hostContract.parseDaemonResult(json).reason).toBe("harness_unavailable");
        expect(json).not.toContain("AWS");

        h.dependencies.createPolicy = refusing("native_payload_missing");
        expect(await runDaemonCommand(["start"], h.dependencies)).toBe(1);
        expect((h.stdout.pop() ?? "").split("\n").slice(0, 2)).toEqual([
            "Daemon start: unavailable (native_payload_missing)",
            "Remediation: install_native_payload",
        ]);

        const refused = { ok: false, reason: "harness_unavailable" } as const;
        for (const [command, answer] of [
            ["start", { ...refused, state: "stopped" }],
            ["start", { ...refused, state: "running" }],
            ["restart", { state: "starting", bedrock_endpoint: "https://gw.corp" }],
        ] as const) {
            const other = harness((asked) => result(asked, answer));
            other.dependencies.env = env;
            expect(await runDaemonCommand([command], other.dependencies)).toBe(1);
            const text = other.stdout.pop() ?? "";
            expect(text).toStartWith(`Daemon ${command}: ${answer.state} (harness_unavailable)\n`);
            expect(text).not.toContain(cause);
        }
    });

    test("doctor names the daemon's proxy and certificates, and what this terminal has beside them", async () => {
        const network = {
            taken: ["HTTPS_PROXY"],
            left_out: { NODE_EXTRA_CA_CERTS: "file_missing" },
        } as const;
        const storage = {
            id: "readiness.storage",
            status: "pass",
            reason: "healthy",
            remediation: null,
        } as const;
        const h = harness((command) => result(command, { network, checks: [storage] }));
        h.dependencies.env = { NO_PROXY: "intern.corp", HTTPS_PROXY: "http://u:hunter-two@p" };
        expect(await runDaemonCommand(["doctor"], h.dependencies)).toBe(0);
        const text = h.stdout.pop() ?? "";
        expect(text).toContain(
            "\nProxy and certificate settings of the daemon's model calls: HTTPS_PROXY\n",
        );
        expect(text).toContain("NODE_EXTRA_CA_CERTS (file_missing)");
        expect(text).toContain("this terminal has NO_PROXY and the daemon has not.");
        expect(text).not.toContain("hunter-two");
        await runDaemonCommand(["doctor", "--json"], h.dependencies);
        expect(JSON.parse(h.stdout.pop() ?? "").network).toEqual(network);
        await runDaemonCommand(["status"], h.dependencies);
        expect(h.stdout.pop()).not.toContain("Proxy and certificates");

        // `eidnara doctor` has one line for the daemon.
        const check = await daemonStorageCheck(async () =>
            h.dependencies.createPolicy({}, "doctor").doctor(),
        );
        expect(check?.status).toBe("warn");
        expect(check?.message).toStartWith(
            "Daemon check readiness.storage: pass (healthy). Eidnara's daemon started without the certificates ",
        );
    });

    test("a restart that takes the daemon's proxy or certificates away is made, and says so", async () => {
        const proxy = { HTTPS_PROXY: "http://u:hunter-two@p" };
        const certificates = { NODE_EXTRA_CA_CERTS: "/corp.pem" };
        const awsKeys = {
            AWS_ACCESS_KEY_ID: "made-id",
            AWS_SECRET_ACCESS_KEY: "made-key",
            AWS_REGION: "us-east-1",
        };
        const taken = ["https_proxy", "NODE_EXTRA_CA_CERTS"];
        const effects = { stop_committed: false, start_committed: false };
        const refused = { ok: false, reason: "startup_timeout", effects } as const;
        const notMade = { ok: false, reason: "harness_unavailable", effects } as const;
        const had = (kind: "environment" | "profile" | "none") => ({
            aws_credentials: { kind, state: "ready", consecutive_failures: 0 } as const,
        });
        const cases: [
            names: string[] | undefined,
            env: Record<string, string>,
            told: string | undefined,
            outcome?: Partial<DaemonResultV1>,
            before?: Partial<DaemonResultV1>,
        ][] = [
            [taken, {}, "had a proxy setting and certificates; this terminal sets none. "],
            [taken, { ...proxy, NO_PROXY: "a" }, "had certificates; this terminal sets none. "],
            [
                taken,
                { ...certificates, HTTPS_PROXY: "" },
                "had a proxy setting; this terminal sets none. ",
            ],
            [taken, { ...proxy, ...certificates }, undefined],
            [["NO_PROXY"], {}, undefined],
            [undefined, {}, undefined],
            [taken, {}, undefined, refused],
            [
                undefined,
                { AWS_REGION: "us-east-1" },
                "had AWS credentials; this terminal sets none. ",
                undefined,
                { ...had("environment"), ok: false, reason: "storage_unavailable" },
            ],
            ...Object.keys(awsKeys).map((name): (typeof cases)[number] => [
                undefined,
                { ...awsKeys, [name]: "" },
                "had AWS credentials; this terminal sets none. ",
                undefined,
                had("environment"),
            ]),
            [undefined, awsKeys, undefined, undefined, had("environment")],
            [undefined, {}, undefined, undefined, had("profile")],
            [undefined, {}, undefined, undefined, had("none")],
            [undefined, {}, undefined, notMade, had("environment")],
            [undefined, {}, undefined, { ...notMade, effects: null }, had("environment")],
            [
                undefined,
                {},
                "had AWS credentials; this terminal sets none. ",
                { ok: false, reason: "shutdown_timeout", remediation: "inspect_daemon_process" },
                had("environment"),
            ],
            [
                taken,
                certificates,
                "had a proxy setting and AWS credentials; this terminal sets none. ",
                undefined,
                had("environment"),
            ],
            [
                taken,
                {},
                "had a proxy setting, certificates and AWS credentials; this terminal sets none. ",
                undefined,
                had("environment"),
            ],
        ];
        for (const [names, env, told, outcome, before] of cases) {
            const h = harness((command) =>
                result(command, {
                    ...(command === "restart" ? { reason: "started", ...outcome } : before),
                    ...(command === "status" && names
                        ? { network: { taken: names, left_out: {} } }
                        : {}),
                }),
            );
            h.dependencies.env = env;
            const exit = outcome ? 1 : 0;
            expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(exit);
            expect(h.calls).toEqual(["status", "restart"]);
            const text = h.stdout.pop() ?? "";
            expect([...h.stdout, ...h.stderr]).toEqual([]);
            expect(text).not.toContain("hunter-two");
            expect(text).not.toMatch(/made-(id|key)/);
            if (told === undefined) expect(text).not.toContain("this terminal sets none");
            else {
                expect(text).toContain(`\nThe daemon ${told}`);
                expect(text).toEndWith("start it from a terminal or a harness that does.");
                expect(text.split("\n").filter((line) => line.startsWith("The daemon "))).toEqual([
                    `The daemon ${told}Stop it with \`eidnara daemon stop\`, and start it from a terminal or a harness that does.`,
                ]);
                expect(await runDaemonCommand(["restart", "--json"], h.dependencies)).toBe(exit);
                expect(h.stderr).toEqual([]);
                const made = result("restart", { reason: "started", ...outcome });
                expect(h.stdout.map((line) => JSON.parse(line))).toEqual([made]);
            }
        }
    });

    test("a restart in the place of another build's daemon says that its settings were not read", async () => {
        for (const [reason, made] of [
            ["incompatible_daemon", true],
            ["incompatible_module", true],
            ["incompatible_daemon", false],
            ["healthy", true],
        ] as const) {
            const h = harness((command) =>
                result(command, {
                    ...(command === "status" && { ok: reason === "healthy", reason }),
                    ...(command === "restart" && !made && { ok: false, reason, state: "stopped" }),
                }),
            );
            expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(made ? 0 : 1);
            expect(h.calls).toEqual(["status", "restart"]);
            const told = h.stdout.pop()?.includes("and did not tell its");
            expect(told).toBe(reason !== "healthy" && made);
        }
    });

    test("a restart that would lose the address of another build's daemon is not made", async () => {
        for (const reason of ["incompatible_daemon", "incompatible_module"] as const) {
            let network: DaemonResultV1["network"] = { taken: [], left_out: {} };
            const h = harness((command) =>
                result(command, {
                    ...(command === "status" && {
                        ok: false,
                        reason,
                        bedrock_endpoint: "https://gw.corp",
                        ...(network && { network }),
                    }),
                }),
            );
            h.dependencies.env = {};
            expect(await runDaemonCommand(["restart", "--json"], h.dependencies)).toBe(1);
            expect(h.calls).toEqual(["status"]);
            expect(JSON.parse(h.stdout.pop() ?? "")).toMatchObject({
                ok: false,
                reason: "harness_unavailable",
                bedrock_endpoint: "https://gw.corp",
                effects: { stop_committed: false, start_committed: false },
            });
            h.dependencies.env = { AWS_ENDPOINT_URL: "https://gw.corp" };
            expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(0);
            expect(h.stdout.pop()).not.toContain("did not tell its");
            network = undefined;
            expect(await runDaemonCommand(["restart"], h.dependencies)).toBe(0);
            expect(h.stdout.pop()).toContain("did not tell its network settings. ");
        }
    });

    test("the production storage reader runs one observational doctor for the CLI", async () => {
        const doctor = mock(async () =>
            result("doctor", {
                checks: [
                    {
                        id: "readiness.storage",
                        status: "pass",
                        reason: "healthy",
                        remediation: null,
                    },
                ],
            } as never),
        );
        const factory = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue({
            doctor,
        } as never);
        try {
            expect(await daemonStorageCheck()).toEqual({
                status: "pass",
                reason: "healthy",
                message: "Daemon check readiness.storage: pass (healthy)",
            });
            expect(factory).toHaveBeenCalledTimes(1);
            expect(factory.mock.calls[0]?.[0]).toMatchObject({
                mode: "observational",
                parentPackageName: PARENT_PACKAGE_NAME,
            });
            expect(doctor).toHaveBeenCalledTimes(1);
        } finally {
            factory.mockRestore();
        }
    });

    test("human restart output reports both committed effects", () => {
        const rendered = renderDaemonHuman(
            result("restart", {
                ok: false,
                state: "stopping",
                reason: "shutdown_timeout",
                remediation: "inspect_daemon_process",
                effects: { stop_committed: true, start_committed: false },
            }),
        );

        expect(rendered).toContain("stop_committed=true");
        expect(rendered).toContain("start_committed=false");
    });

    test("prints the running daemon's wire word, and nothing where it names none", async () => {
        const wire = "0123456789abcdef".repeat(4);
        for (const [versions, line] of [
            [{ wire }, ` wire=${wire}`],
            [{ wire: null }, ""],
            [{}, ""],
        ] as const) {
            const h = harness((command) => {
                const plain = result(command, {});
                return { ...plain, versions: { ...plain.versions, ...versions } };
            });
            await runDaemonCommand(["status"], h.dependencies);
            const shown = h.stdout.join("\n");
            expect(shown.includes("wire=")).toBe(line !== "");
            expect(shown).toContain(line);
        }
    });

    test("redacts lifecycle roots and secret-shaped native version text", async () => {
        const root = "/private/home/alice/data";
        const h = harness((command) =>
            result(command, {
                versions: {
                    release: "0.38.0",
                    proof: "Authorization: Bearer abcdefghijklmnopqrstuvwxyz",
                    daemon: `${root}/daemon`,
                    context: `eidnara-host/0.1.0 (payload ${root}/eidnara/bin)`,
                    wire: `${root}/wire`,
                    local_embeddings: null,
                    model_execution: null,
                },
            }),
        );
        h.dependencies.env = { XDG_DATA_HOME: root, HOME: "/private/home/alice" };

        await runDaemonCommand(["status", "--json"], h.dependencies);

        const output = h.stdout.join("\n");
        expect(output).not.toContain(root);
        expect(output).not.toContain("abcdefghijklmnopqrstuvwxyz");
        expect(output).toContain("<data-root>");
        expect(output).toContain("<REDACTED:bearer>");
        expect(output).toContain("payload <data-root>/eidnara/bin");
    });

    test("the spelling of a refused data root remains sensitive", async () => {
        const root = "/private/refused-root";
        const resolve = spyOn(hostLifecycle, "resolveLifecycleDataRoot").mockReturnValue({
            ok: false,
            reason: "data_dir_insecure",
            root,
        });
        const h = harness((command) =>
            result(command, {
                ok: false,
                state: "unavailable",
                reason: "data_dir_insecure",
                remediation: "secure_data_directory",
                versions: {
                    ...result(command).versions,
                    daemon: `${root}/daemon`,
                },
            }),
        );
        try {
            expect(await runDaemonCommand(["status", "--json"], h.dependencies)).toBe(1);
            const output = h.stdout.join("\n");
            expect(output).not.toContain(root);
            expect(output).toContain("<data-root>/daemon");
        } finally {
            resolve.mockRestore();
        }
    });

    test("neutralizes control characters and bounds peer version text", async () => {
        const h = harness((command) =>
            result(command, {
                versions: {
                    release: "0.38.0",
                    proof: "2",
                    daemon: `eidnara-host/0.1.0\u001b[2K\u001b[1;31m\nforged: line${"x".repeat(4096)}`,
                    context: null,
                    local_embeddings: null,
                    model_execution: null,
                },
            }),
        );

        const exit = await runDaemonCommand(["status"], h.dependencies);

        expect(exit).toBe(0);
        const output = h.stdout.join("\n");
        expect(output).not.toContain("\u001b");
        // The embedded newline must not mint a standalone forged output line.
        expect(output.split("\n").some((line) => line.startsWith("forged:"))).toBe(false);
        const versionsLine = output.split("\n").find((line) => line.startsWith("Versions:"));
        expect(versionsLine).toBeDefined();
        const daemonValue = /daemon=(.*)$/.exec(versionsLine ?? "")?.[1] ?? "";
        expect(daemonValue.length).toBeLessThanOrEqual(128);
    });

    test("redaction failures fall back per value instead of rejecting", async () => {
        const h = harness((command) =>
            result(command, {
                versions: {
                    release: "0.38.0",
                    // A non-string version value must produce a placeholder without aborting the v1 response.
                    proof: 10n as unknown as string,
                    daemon: "eidnara-host/0.1.0",
                    context: null,
                    local_embeddings: null,
                    model_execution: null,
                },
            }),
        );

        const exit = await runDaemonCommand(["status", "--json"], h.dependencies);

        expect(exit).toBe(0);
        expect(h.stdout).toHaveLength(1);
        expect(h.stderr).toEqual([]);
        const output = JSON.parse(h.stdout[0] ?? "") as DaemonResultV1;
        expect(output.versions.proof).toBe("<REDACTED>");
        expect(output.versions.daemon).toBe("eidnara-host/0.1.0");
    });

    test("rendering failures produce bounded stderr without a partial v1 object", async () => {
        const h = harness((command) =>
            result(command, {
                // A BigInt outside `versions` prevents JSON rendering.
                checks: [10n] as unknown as DaemonResultV1["checks"],
            }),
        );

        const exit = await runDaemonCommand(["status", "--json"], h.dependencies);

        expect(exit).toBe(1);
        expect(h.stdout).toEqual([]);
        expect(h.stderr).toEqual([
            "Daemon status produced a result that could not be rendered safely.",
        ]);
    });

    test("policy exceptions produce bounded stderr without a partial v1 object", async () => {
        const h = harness((command) => result(command));
        h.dependencies.createPolicy = () => ({
            start: async () => {
                throw new Error("/private/home/alice token=super-secret-value");
            },
            stop: async () => result("stop"),
            restart: async () => result("restart"),
            status: async () => result("status"),
            doctor: async () => result("doctor"),
        });

        const exit = await runDaemonCommand(["start", "--json"], h.dependencies);

        expect(exit).toBe(1);
        expect(h.stdout).toEqual([]);
        expect(h.stderr).toEqual([
            "Daemon start failed before a lifecycle result could be formed.",
        ]);
    });
});
