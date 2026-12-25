import { expect, test } from "bun:test";
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import hostRelease from "../../../../../release/host-release.json";
import { HostLifecyclePolicy } from "./policy";

const AGGREGATE_MS = 500;
const STAGING_MS = 1_200;

function result(ok: boolean, reason: string, remediation: string | null): string {
    return JSON.stringify({
        schema: "eidnara.daemon/v1",
        command: "start",
        ok,
        state: ok ? "running" : "stopped",
        reason,
        remediation,
        effects: null,
        readiness: ok ? { transport: { state: "ready", reason: "healthy" } } : null,
        checks: [],
        versions: {
            release: hostRelease.release.version,
            proof: ok ? "current" : null,
            daemon: ok ? hostRelease.versions.daemon : null,
            context: null,
            local_embeddings: null,
            model_execution: null,
        },
    });
}

// A stand-in for `eidnara-host` that stages as the launcher was measured to on a volume slower than its
// aggregate: a `start` with no generation staged copies for longer than the aggregate, keeps the generation it
// staged, and answers `startup_timeout`; a `start` that finds the generation copies nothing and starts. The real
// launcher, left alone with every write delayed, answered `startup_timeout` after 71 s with the generation
// selected, and its next start took 3 s.
function slowLauncher(dir: string): string {
    const staged = path.join(dir, "generation-staged");
    const binary = path.join(dir, "slow-eidnara-host.sh");
    writeFileSync(
        binary,
        [
            "#!/bin/sh",
            `if [ "$1" != start ]; then echo '${result(false, "not_running", "run_daemon_start")}'; exit 1; fi`,
            `if [ -e ${staged} ]; then echo '${result(true, "started", null)}'; exit 0; fi`,
            `sleep ${STAGING_MS / 1_000}`,
            `: > ${staged}`,
            `echo '${result(false, "startup_timeout", "inspect_daemon_process")}'`,
            "exit 1",
            "",
        ].join("\n"),
    );
    chmodSync(binary, 0o700);
    return binary;
}

test("a start whose staging outlasts the aggregate is finished by a later start", async () => {
    const root = mkdtempSync(path.join(os.tmpdir(), "eidnara-slow-staging-"));
    try {
        const policy = new HostLifecyclePolicy({
            platformReaders: {
                platform: "linux",
                arch: "x64",
                kernelRelease: () => "6.1.0",
                glibcVersion: () => "2.34",
                procSelfFdUsable: () => true,
            },
            compatibilityProbe: async () => ({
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
            }),
            env: { XDG_DATA_HOME: path.join(root, "data") },
            launchTarget: { kind: "test-binary", path: slowLauncher(root) },
            outerAggregateMs: AGGREGATE_MS,
        });

        // Six starts span more than twice the staging time, so a launcher that was let finish, or whose copy a
        // later start took up, has a generation by the last of them.
        const reasons: string[] = [];
        for (let attempt = 0; attempt < 6 && reasons.at(-1) !== "started"; attempt++) {
            reasons.push((await policy.start()).reason);
        }
        expect(reasons.at(-1)).toBe("started");
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
}, 20_000);
