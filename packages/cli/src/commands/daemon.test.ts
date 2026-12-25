import { describe, expect, mock, spyOn, test } from "bun:test";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import {
    type DaemonReason,
    type DaemonResultV1,
    HostLifecyclePolicy,
    type LifecycleCommand,
} from "@eidnara/opencode/shared/host-lifecycle";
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
        expect(h.calls).toEqual([command]);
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

    test("a daemon doctor that throws adds no harness storage line", async () => {
        const thrown = await daemonStorageCheck(async () => {
            throw new Error("no lifecycle result");
        });
        expect(thrown).toBeUndefined();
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

    test("a start that a daemon not confirmed as ours refuses names the stop ahead of the advice", async () => {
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
                "Close every harness, run `eidnara daemon stop` with the HOME and XDG_DATA_HOME that the harness has, " +
                "and open the harness again. If this comes back and you use two harnesses, " +
                "install the same release for both.\nRemediation: reinstall_eidnara\n",
        );
        expect(text).toContain(
            "Check artifact.current_generation: fail (native_payload_invalid) remediation=reinstall_eidnara",
        );
        // The JSON object is the lifecycle contract's alone.
        await runDaemonCommand(["start", "--json"], h.dependencies);
        expect(h.stdout.pop()).not.toContain("daemon stop");

        // A restart that finds its own package damaged leaves the daemon that runs in service.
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
            message:
                "The daemon runs but gave no report. Daemon check readiness.transport: warn (host_status_unobserved) remediation=inspect_daemon_process",
        });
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

    test("redacts lifecycle roots and secret-shaped native version text", async () => {
        const root = "/private/home/alice/data";
        const h = harness((command) =>
            result(command, {
                versions: {
                    release: "0.38.0",
                    proof: "Authorization: Bearer abcdefghijklmnopqrstuvwxyz",
                    daemon: `${root}/daemon`,
                    context: `eidnara-host/0.1.0 (payload ${root}/eidnara/bin)`,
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
