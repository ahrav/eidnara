import { afterEach, describe, expect, spyOn, test } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { DaemonResultV1 } from "@eidnara/opencode/shared/host-lifecycle";
import { log } from "../lib/prompts";
import { observeDaemon } from "./daemon";
import { type DoctorDependencies, runDoctor } from "./doctor";

function observation(overrides: Partial<DaemonResultV1> = {}): DaemonResultV1 {
    return {
        schema: "eidnara.daemon/v1",
        command: "doctor",
        ok: true,
        state: "running",
        reason: "healthy",
        remediation: null,
        effects: null,
        readiness: { transport: { state: "ready", reason: "healthy" } },
        checks: [
            { id: "readiness.transport", status: "pass", reason: "healthy", remediation: null },
        ],
        versions: {
            release: "0.1.0",
            proof: null,
            daemon: "eidnara-host/0.1.0",
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
        ...overrides,
    };
}

const STORE_DID_NOT_OPEN = observation({
    ok: false,
    reason: "storage_unavailable",
    remediation: "inspect_storage",
    readiness: {
        transport: { state: "ready", reason: "healthy" },
        storage: { state: "unavailable", reason: "storage_unavailable" },
    },
    checks: [
        {
            id: "readiness.storage",
            status: "fail",
            reason: "storage_unavailable",
            remediation: "inspect_storage",
        },
        { id: "readiness.transport", status: "pass", reason: "healthy", remediation: null },
    ],
});

const CONNECTION_TABLE_FULL = observation({
    ok: false,
    reason: "connection_limit",
    remediation: "close_another_harness_process",
    readiness: { transport: { state: "unavailable", reason: "connection_limit" } },
    checks: [
        {
            id: "readiness.transport",
            status: "fail",
            reason: "connection_limit",
            remediation: "close_another_harness_process",
        },
    ],
});

const restores: Array<() => void> = [];

afterEach(() => {
    for (const restore of restores.splice(0)) restore();
});

function captureLog(): Record<"error" | "warn" | "info" | "success", string[]> {
    const lines = {
        error: [] as string[],
        warn: [] as string[],
        info: [] as string[],
        success: [] as string[],
    };
    for (const level of ["error", "warn", "info", "success"] as const) {
        const spy = spyOn(log, level).mockImplementation((message: string) => {
            lines[level].push(message);
        });
        restores.push(() => spy.mockRestore());
    }
    const step = spyOn(log, "step").mockImplementation(() => {});
    restores.push(() => step.mockRestore());
    return lines;
}

function dependencies(result: DaemonResultV1, observed: string[] = []): DoctorDependencies {
    return {
        observeDaemon: async () => {
            observed.push("daemon");
            return result;
        },
        dispatchDoctor: async (adapter) => {
            observed.push(adapter.kind);
            return 0;
        },
    };
}

describe("eidnara doctor daemon checks", () => {
    test("a memory store that did not open fails the doctor with the readiness.storage check", async () => {
        const lines = captureLog();
        const observed: string[] = [];

        const code = await runDoctor(
            { argv: ["--harness", "pi"] },
            dependencies(STORE_DID_NOT_OPEN, observed),
        );

        expect(code).toBe(1);
        expect(observed).toEqual(["daemon", "pi"]);
        expect(lines.info).toContain("Daemon: running (storage_unavailable)");
        expect(lines.error).toEqual([
            "Daemon check readiness.storage: storage_unavailable; suggested fix: inspect storage",
        ]);
    });

    test("a full connection table fails the doctor with the readiness.transport check", async () => {
        const lines = captureLog();

        const code = await runDoctor(
            { argv: ["--harness", "opencode"] },
            dependencies(CONNECTION_TABLE_FULL),
        );

        expect(code).toBe(1);
        expect(lines.error).toEqual([
            "Daemon check readiness.transport: connection_limit; suggested fix: close another harness process",
        ]);
    });

    test("a healthy or stopped daemon adds no failure", async () => {
        const lines = captureLog();

        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(observation()))).toBe(0);
        expect(lines.success).toContain("Daemon: running (healthy)");

        const stopped = observation({
            ok: false,
            state: "stopped",
            reason: "not_running",
            remediation: "run_daemon_start",
            readiness: null,
            checks: [],
        });
        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(stopped))).toBe(0);
        expect(lines.info).toContain("Daemon: stopped (not_running)");
        expect(lines.error).toEqual([]);
    });

    test("the issue flow skips the daemon observation", async () => {
        captureLog();
        const observed: string[] = [];

        const code = await runDoctor(
            { issue: true, argv: ["--harness", "pi"] },
            dependencies(STORE_DID_NOT_OPEN, observed),
        );

        expect(code).toBe(0);
        expect(observed).toEqual(["pi"]);
    });

    const lifecycleChecks = [
        { id: "lifecycle.fences", status: "pass", reason: "healthy", remediation: null },
        { id: "lifecycle.publication", status: "pass", reason: "healthy", remediation: null },
    ] as DaemonResultV1["checks"];

    test("a failed verdict that no failing check explains fails the doctor with its remediation", async () => {
        const lines = captureLog();
        const incompatible = observation({
            ok: false,
            reason: "incompatible_daemon",
            remediation: "align_versions",
            readiness: null,
            checks: lifecycleChecks,
        });
        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(incompatible))).toBe(1);
        expect(lines.error).toEqual([
            "Daemon: running (incompatible_daemon); suggested fix: align versions",
        ]);

        const unsupported = observation({
            ok: false,
            state: "stopped",
            reason: "unsupported_filesystem",
            remediation: "set_data_directory",
            readiness: null,
            checks: [],
        });
        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(unsupported))).toBe(1);
        expect(lines.error.at(-1)).toBe(
            "Daemon: stopped (unsupported_filesystem); suggested fix: set data directory",
        );
    });

    test("transitional verdicts stay informational", async () => {
        const lines = captureLog();
        for (const [state, reason] of [
            ["starting", "starting"],
            ["stopping", "stopping"],
        ] as const) {
            const moving = observation({
                ok: false,
                state,
                reason,
                remediation: "wait_and_retry",
                readiness: null,
                checks: lifecycleChecks,
            });
            expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(moving))).toBe(0);
        }
        expect(lines.info).toEqual(["Daemon: starting (starting)", "Daemon: stopping (stopping)"]);
        expect(lines.error).toEqual([]);
    });

    test("a warning daemon check is reported without failing the doctor", async () => {
        const lines = captureLog();
        const lagging = observation({
            checks: [
                {
                    id: "readiness.kernel",
                    status: "warn",
                    reason: "kernel_lagging",
                    remediation: "inspect_kernel_projector",
                },
                { id: "readiness.transport", status: "pass", reason: "healthy", remediation: null },
            ],
        });
        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(lagging))).toBe(0);
        expect(lines.warn).toEqual([
            "Daemon check readiness.kernel: kernel_lagging; suggested fix: inspect kernel projector",
        ]);
        expect(lines.error).toEqual([]);
    });

    test("a running daemon whose readiness was not observed warns without failing", async () => {
        const lines = captureLog();
        const unobserved = observation({ readiness: null, checks: lifecycleChecks });
        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(unobserved))).toBe(0);
        expect(lines.success).toEqual(["Daemon: running (healthy)"]);
        expect(lines.warn).toEqual(["Daemon readiness was not observed."]);
        expect(lines.error).toEqual([]);
    });

    test("every failing and warning check prints at its own level", async () => {
        const lines = captureLog();
        const several = observation({
            ok: false,
            reason: "storage_unavailable",
            remediation: "inspect_storage",
            checks: [
                {
                    id: "readiness.kernel",
                    status: "fail",
                    reason: "kernel_unavailable",
                    remediation: null,
                },
                {
                    id: "readiness.local_embeddings",
                    status: "warn",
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
        });
        expect(await runDoctor({ argv: ["--harness", "pi"] }, dependencies(several))).toBe(1);
        expect(lines.error).toEqual([
            "Daemon check readiness.kernel: kernel_unavailable",
            "Daemon check readiness.storage: storage_unavailable; suggested fix: inspect storage",
        ]);
        expect(lines.warn).toEqual([
            "Daemon check readiness.local_embeddings: local_embeddings_degraded; suggested fix: inspect local embeddings",
        ]);
        expect(lines.info).toContain("Daemon: running (storage_unavailable)");
    });

    test("an unreadable daemon state warns and still runs the harness doctor", async () => {
        const lines = captureLog();
        const observed: string[] = [];
        const code = await runDoctor(
            { argv: ["--harness", "pi"] },
            {
                observeDaemon: async () => {
                    throw new Error("probe failed");
                },
                dispatchDoctor: async (adapter) => {
                    observed.push(adapter.kind);
                    return 0;
                },
            },
        );
        expect(code).toBe(0);
        expect(observed).toEqual(["pi"]);
        expect(lines.warn).toHaveLength(1);
        expect(lines.error).toEqual([]);
    });

    test("the default observation runs the doctor command", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-doctor-observe-"));
        try {
            const result = await observeDaemon({ XDG_DATA_HOME: join(root, "data") });
            expect(result.command).toBe("doctor");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});
