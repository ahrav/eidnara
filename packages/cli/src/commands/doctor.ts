/**
 * `runDoctor` dispatches to the per-harness doctor selected by `--harness` or auto-detection.
 * With at least one adapter selected and `options.issue` falsy, `runDoctor` reports daemon checks once before
 * running the selected doctors.
 */
import type { DaemonResultV1 } from "@eidnara/opencode/shared/host-lifecycle";
import type { HarnessAdapter } from "../adapters/types";
import { resolveAdaptersForCommand } from "../lib/harness-select";
import { log } from "../lib/prompts";
import { daemonDoctorLines, observeDaemon } from "./daemon";
import { runDoctor as runOmpDoctor } from "./doctor-omp";
import { runDoctor as runOpenCodeDoctor } from "./doctor-opencode";
import { runDoctor as runPiDoctor } from "./doctor-pi";

export interface RunDoctorOptions {
    force?: boolean;
    issue?: boolean;
    argv?: string[];
}

export interface DoctorDependencies {
    observeDaemon: () => Promise<DaemonResultV1>;
    dispatchDoctor: (adapter: HarnessAdapter, options: RunDoctorOptions) => Promise<number>;
}

const defaultDependencies: DoctorDependencies = {
    observeDaemon: () => observeDaemon(),
    dispatchDoctor,
};

export async function runDoctor(
    options: RunDoctorOptions,
    dependencies: DoctorDependencies = defaultDependencies,
): Promise<number> {
    const argv = options.argv ?? [];
    const adapters = await resolveAdaptersForCommand(argv, {
        allowMulti: true,
        verb: "diagnose",
    });

    if (adapters.length === 0) {
        log.warn("No harness selected.");
        return 0;
    }

    let anyFailure = false;
    if (!options.issue && (await reportDaemon(dependencies.observeDaemon))) anyFailure = true;
    for (const adapter of adapters) {
        log.step(`Running doctor for ${adapter.displayName}…`);
        const code = await dependencies.dispatchDoctor(adapter, options);
        if (code !== 0) anyFailure = true;
    }
    return anyFailure ? 1 : 0;
}

/** Only a `fail` line counts toward exit code 1; an observation error prints a warning. */
async function reportDaemon(observe: () => Promise<DaemonResultV1>): Promise<boolean> {
    log.step("Checking the Eidnara daemon…");
    let result: DaemonResultV1;
    try {
        result = await observe();
    } catch {
        log.warn("The daemon state could not be read; run `eidnara daemon doctor` for details.");
        return false;
    }
    let failed = false;
    for (const line of daemonDoctorLines(result)) {
        if (line.status === "fail") {
            log.error(line.message);
            failed = true;
        } else if (line.status === "warn") {
            log.warn(line.message);
        } else if (line.status === "pass") {
            log.success(line.message);
        } else {
            log.info(line.message);
        }
    }
    return failed;
}

async function dispatchDoctor(adapter: HarnessAdapter, options: RunDoctorOptions): Promise<number> {
    switch (adapter.kind) {
        case "opencode": {
            return runOpenCodeDoctor({
                force: options.force,
                issue: options.issue,
            });
        }
        case "pi":
            return runPiDoctor({
                force: options.force,
                issue: options.issue,
            });
        case "omp":
            return runOmpDoctor({
                force: options.force,
                issue: options.issue,
            });
    }
}
