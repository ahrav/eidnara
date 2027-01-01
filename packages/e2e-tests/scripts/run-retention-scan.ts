#!/usr/bin/env bun
/**
 * Shows that a value which a tool returned and the model's first answer repeated, and no later text, stands in no byte
 * that Eidnara wrote below a session's directory, in the forms that the run lists, where the user's own file lists the
 * tool in `retention.transient_tools`, and that no later text of the session does either where the file sets
 * `retention.transient_scope` to `"session"`. It runs one session with
 * the tool listed under each scope and a control session with it unlisted in Pi and in OpenCode, over the fixture daemon and a scripted
 * model, and searches each session's directory behind one turn, a fold, a stop and a start of the daemon, and at its end.
 * Where a payload is built, it runs the six once more with search admission installed.
 *
 * Run it with `TMPDIR` set to a directory of the run. Its real path has 41 bytes at most and does not lie below `/tmp`,
 * whose files a host may keep in memory. Neither it nor a directory above it holds a repository or what Pi or OpenCode
 * would read, or can be written by the group or others. From the repository's root:
 *
 *     bun packages/e2e-tests/scripts/run-retention-scan.ts
 *
 * It builds the fixture daemon, unless `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` names one, and ends where that file changes
 * under it. Build nothing in the tree while it runs. It takes the rest as it was built last:
 *
 *     bun run --cwd packages/shm-native build
 *     bun run --cwd packages/opencode-plugin build
 *     bun run --cwd packages/e2e-tests ensure:pi-dist
 *     cargo +1.98 build -p daemon --bin eidnara-host --locked
 *     bun run inputs:fetch && bun run payload:dev
 *
 * The last two lines build the payload, in `packages/host-linux-x64-gnu`. The run takes it from there, or from the
 * directory that `EIDNARA_E2E_PAYLOAD_DIR` names. `opencode` and `node` on `PATH` have to be the pinned ones. The first
 * run of a machine installs the pinned Pi from the package registry; no session calls an address but the loopback.
 *
 * It prints each place found as file, table and column. The status is 0 where no session shows a fault (`faultsOf` in
 * `src/retention-report.ts`), and 1 otherwise.
 */

import { existsSync, mkdtempSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { requireTrustedAncestors } from "../src/atomic-publish";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    requireStartedOpencode,
} from "../src/bedrock-peer/harness-runtime";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { HARNESSES, linesOf, PREAMBLE, type Shown, verdictOf } from "../src/retention-report";
import { ARMS, runSession, type SessionOptions } from "../src/retention-sessions";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import { missingPayloadFiles, PAYLOAD_DIR_ENV } from "../src/rust-runner/payload-host";
import { isolate } from "./pair-memory";
import { enterOwn } from "./typed-walk";

/** Makes the run's own directory in `TMPDIR`, and throws where that is none for a run. */
function makeOwn(): string {
    const { TMPDIR } = process.env;
    if (!TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const parent = realpathSync(TMPDIR);
    const shared = existsSync("/tmp") ? realpathSync("/tmp") : "/tmp";
    if (`${parent}/`.startsWith(`${shared}/`))
        throw new Error(`TMPDIR is ${parent}: name a directory that does not lie below /tmp`);
    // Another user could add a file there that the harnesses read, also while the sessions run.
    requireTrustedAncestors(parent, false);
    return noteFixtureRoot(mkdtempSync(join(parent, "rs-")));
}

/** The manifest of the built payload, or `undefined` where none is built. One that the environment names has to be. */
function payloadManifest(): string | undefined {
    const named = process.env[PAYLOAD_DIR_ENV];
    const dir = resolve(named || join(import.meta.dir, "../../host-linux-x64-gnu"));
    const missing = missingPayloadFiles(dir);
    if (missing.length === 0) return join(dir, "payload-manifest.json");
    if (named || !missing.includes("payload-manifest.json"))
        throw new Error(`${dir} holds no ${missing.join(", ")}`);
    return undefined;
}

/**
 * Runs a control session, one with the tool listed and one whose list holds to the session's end in each harness, and
 * the six once more over the payload whose
 * manifest is given. Prints what each showed, and returns the run's status: 0 where no session shows a fault, and 1
 * otherwise. `run` runs one session.
 */
export async function runSessions(
    options: Pick<SessionOptions, "fixtureBin" | "stop">,
    manifest: string | undefined,
    run: (options: SessionOptions) => Promise<Shown> = runSession,
): Promise<number> {
    for (const line of PREAMBLE) console.log(line);
    const sessions: Shown[] = [];
    for (const payloadManifest of manifest === undefined ? [undefined] : [undefined, manifest])
        for (const harness of HARNESSES)
            for (const arm of ARMS) {
                const shown = await run({ ...options, harness, ...arm, payloadManifest });
                console.log(linesOf(shown).join("\n"));
                sessions.push(shown);
            }
    if (manifest === undefined)
        console.log("No payload is built, so no session ran with search admission installed.");
    const { line, status } = verdictOf(sessions);
    console.log(line);
    return status;
}

async function main(): Promise<number> {
    const own = makeOwn();
    // The daemon outlives this process, so a signal ends the run at the session's next turn, and the session closes.
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    try {
        enterOwn(own);
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        requireStartedOpencode();
        // Ahead of `isolate`, which keeps npm from the registry.
        ensurePiInstall();
        const manifest = payloadManifest();
        isolate(own);
        // OpenCode's plugin reads messages for memory in a project of its own, which needs a project's configuration.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = await buildDirectHostFixture();
        return await runSessions({ fixtureBin, stop: stop.signal }, manifest);
    } finally {
        // It stays, by name, where a daemon in it did not stop.
        removeFixtureRoot(own);
    }
}

if (import.meta.main) process.exit(await main());
