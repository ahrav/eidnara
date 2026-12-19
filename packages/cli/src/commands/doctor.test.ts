import { afterEach, describe, expect, spyOn, test } from "bun:test";
import type { DaemonResultV1 } from "@eidnara/opencode/shared/host-lifecycle";
import { log } from "../lib/prompts";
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
});
