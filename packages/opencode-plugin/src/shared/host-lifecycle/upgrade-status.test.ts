import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { HostLifecyclePolicy } from "./policy";

// A data root as it stands once a new build is installed beside an earlier one: the coordination and runtime
// directories of the earlier build's daemon, and under `eidnara/host-bootstrap/<version>` the earlier build's
// launcher alone. `status` and `doctor` stage nothing, so the new build's policy has no launch target for this
// root until its first start, stop or restart. The daemon of the earlier build serves, and answers its report.
test("status and doctor behind an upgrade do not call a daemon that answers wedged, nor name a restart", async () => {
    const root = mkdtempSync(path.join(os.tmpdir(), "eidnara-upgrade-status-"));
    try {
        const coordination = path.join(root, ".eidnara-coordination");
        mkdirSync(coordination, { mode: 0o700 });
        for (const name of ["transaction.lock", "lifetime.lock"]) {
            writeFileSync(path.join(coordination, name), "", { mode: 0o600 });
        }
        mkdirSync(path.join(root, "eidnara", "run"), { recursive: true, mode: 0o700 });
        const bootstrap = path.join(root, "eidnara", "host-bootstrap", hostRelease.release.version);
        mkdirSync(bootstrap, { recursive: true, mode: 0o700 });
        writeFileSync(path.join(bootstrap, "e".repeat(64)), "the earlier build's launcher", {
            mode: 0o500,
        });

        const policy = new HostLifecyclePolicy({
            platformReaders: {
                platform: "linux",
                arch: "x64",
                kernelRelease: () => "6.1.0",
                glibcVersion: () => "2.34",
                procSelfFdUsable: () => true,
            },
            env: { XDG_DATA_HOME: root },
            readinessProbe: async () => ({
                authenticatedPeer: {
                    daemonVer: hostRelease.versions.daemon,
                    daemonId: new Uint8Array([7]),
                    proof: "current" as const,
                },
                catalog: ["context", "local_embeddings", "model_execution"].map((module_id) => ({
                    module_id,
                    module_version: "0.1.0",
                    roles: [],
                    control_ops: [],
                })),
                epochs: { ...hostRelease.epochs },
                readiness: {
                    transport: { state: "ready", reason: "healthy" },
                    storage: { state: "ready", reason: "healthy" },
                    local_embeddings: { state: "idle", reason: "healthy" },
                },
            }),
        });

        for (const result of [await policy.status(), await policy.doctor()]) {
            expect({ command: result.command, state: result.state }).not.toEqual({
                command: result.command,
                state: "wedged",
            });
            expect({ command: result.command, remediation: result.remediation }).not.toEqual({
                command: result.command,
                remediation: "run_daemon_restart",
            });
        }
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
});
