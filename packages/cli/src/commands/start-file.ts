/**
 * `eidnara daemon start-file`: what a harness started in this terminal would hand a daemon at its start. A daemon under a
 * user of its own is started by root, who takes it from this file (`own-user.sh models` of the daemon's package).
 */

import { realpathSync } from "node:fs";
import { AwsSourceError } from "@eidnara/opencode/shared/host-client/aws-source";
import type { NativeStartupEnvelope } from "@eidnara/opencode/shared/host-lifecycle";
import {
    buildManagedCredentialEnvelope,
    withStartedSettings,
} from "@eidnara/opencode/shared/host-lifecycle/managed-policy";
import { harnessHint } from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import {
    type ClosureHarness,
    lockedHarnessClosures,
    runnerOffer,
} from "@eidnara/opencode/shared/runner-offer";
import { withPiProxy } from "@eidnara/pi/network-environment";
import { findOnPath } from "../lib/find-on-path";
import { detectPiBinary, getPiNodeProgram, piEntrypoint } from "../lib/pi-helpers";
import { versionOf } from "../lib/pi-runner";

/** A harness as it runs for this user: its program, and for Pi the file that its program is handed. */
export interface InstalledHarness {
    readonly executable: string;
    readonly entrypoint?: string;
    readonly interpreterVersion: string;
}

export interface StartFileDependencies {
    env: Record<string, string | undefined>;
    installed: (harness: ClosureHarness) => InstalledHarness | undefined;
    /** Standard output is a terminal, which would show the keys. */
    isTerminal: boolean;
    stdout: (line: string) => void;
    stderr: (line: string) => void;
}

function installedHarness(harness: ClosureHarness): InstalledHarness | undefined {
    if (harness === "opencode") {
        const executable = findOnPath("opencode");
        return executable === null
            ? undefined
            : { executable, interpreterVersion: process.versions.node };
    }
    const pi = detectPiBinary();
    if (pi === null) return undefined;
    const [executable, entrypoint] = [getPiNodeProgram(pi.path), piEntrypoint(pi.path)];
    if (executable === null || entrypoint === undefined) return undefined;
    return { executable, entrypoint, interpreterVersion: versionOf(executable) };
}

const defaults: StartFileDependencies = {
    env: process.env,
    installed: installedHarness,
    isTerminal: process.stdout.isTTY === true,
    stdout: (line) => console.log(line),
    stderr: (line) => console.error(line),
};

const NAMES = { opencode: "OpenCode", pi: "Pi" } as const;

export function runStartFile(dependencies: StartFileDependencies = defaults): number {
    const { env, installed, isTerminal, stdout, stderr } = dependencies;
    if (isTerminal) {
        stderr(
            "This prints your API keys. Send it into a file: (umask 077; eidnara daemon start-file > start.json)",
        );
        return 2;
    }
    const harnesses = { opencode: installed("opencode"), pi: installed("pi") };
    let envelope: NativeStartupEnvelope;
    try {
        const started =
            harnesses.pi === undefined ? env : withPiProxy(env, env.PI_CODING_AGENT_DIR);
        envelope = withStartedSettings(buildManagedCredentialEnvelope(env), started);
    } catch (error) {
        if (!(error instanceof AwsSourceError)) throw error;
        stderr(harnessHint(env));
        return 1;
    }
    for (const harness of ["opencode", "pi"] as const) {
        const own = harnesses[harness];
        if (own === undefined) {
            stderr(`${NAMES[harness]}: not found here, so its long sessions get no summary`);
            continue;
        }
        const { candidate, withheld } = runnerOffer(
            lockedHarnessClosures(harness),
            own.executable,
            own.entrypoint,
            realpathSync.native,
            own.interpreterVersion,
        );
        if (candidate !== undefined) envelope[harness] = candidate;
        stderr(
            withheld === undefined
                ? `${NAMES[harness]}: ${Object.values(candidate?.source_roots ?? {}).join(", ")}`
                : `${NAMES[harness]}: the daemon goes on with a copy that it has, if any: ${withheld.reason}`,
        );
    }
    const keys = Object.keys(envelope.credentials ?? {});
    stderr(`Keys: ${keys.length === 0 ? "none" : keys.join(", ")}`);
    if (envelope.aws_source !== undefined) stderr(`AWS profile: ${envelope.aws_source.profile}`);
    stdout(JSON.stringify(envelope));
    return 0;
}
