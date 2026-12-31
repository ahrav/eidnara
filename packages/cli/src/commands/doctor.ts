/**
 * `runDoctor` dispatches to the per-harness doctor selected by `--harness` or auto-detection.
 */
import type { HarnessAdapter } from "../adapters/types";
import { resolveAdaptersForCommand } from "../lib/harness-select";
import { log, promptIO } from "../lib/prompts";
import {
    type DaemonStorageObservation,
    observeDaemonStorage,
    type runDaemonDoctor,
} from "./daemon";
import { runDoctor as runOpenCodeDoctor } from "./doctor-opencode";
import { runDoctor as runPiDoctor } from "./doctor-pi";

export interface RunDoctorOptions {
    force?: boolean;
    issue?: boolean;
    argv?: string[];
    daemonDoctor?: typeof runDaemonDoctor;
}

export async function runDoctor(options: RunDoctorOptions): Promise<number> {
    const argv = options.argv ?? [];
    // A question that nobody can answer ends as a cancelled one, and no report is there.
    if (options.issue && !promptIO.interactive)
        throw new Error(
            "A report asks for a title and a description, and with no terminal nobody can give them. Nothing was written.",
        );
    const adapters = await resolveAdaptersForCommand(argv, {
        // A repair writes, so with no terminal it goes to a harness that is named or the only one.
        allowMulti: promptIO.interactive || !options.force,
        verb: "diagnose",
    });

    if (adapters.length === 0) {
        log.warn("No harness selected.");
        return 0;
    }

    const daemonStorage = observeDaemonStorage(options.daemonDoctor);
    let anyFailure = false;
    for (const adapter of adapters) {
        log.step(`Running doctor for ${adapter.displayName}…`);
        const code = await dispatchDoctor(adapter, options, daemonStorage);
        if (code !== 0) anyFailure = true;
    }
    return anyFailure ? 1 : 0;
}

async function dispatchDoctor(
    adapter: HarnessAdapter,
    options: RunDoctorOptions,
    daemonStorage: DaemonStorageObservation,
): Promise<number> {
    switch (adapter.kind) {
        case "opencode": {
            return runOpenCodeDoctor({
                force: options.force,
                issue: options.issue,
                daemonStorage,
            });
        }
        case "pi":
            return runPiDoctor({
                force: options.force,
                issue: options.issue,
                daemonStorage,
            });
    }
}
