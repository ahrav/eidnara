#!/usr/bin/env bun
/**
 * Runs hermetic Pi and OpenCode sessions whose tool returns a planted value, and looks for the value in all that they
 * leave. `scripts/retention-sessions.ts` holds the sessions, and `src/retention-scan.ts` the scan. It ends with 0 where
 * each session shows what `faultsOf` asks of it, and else with 1: a listed tool's value stands in no place that the daemon
 * or a plugin wrote, and the control's stands in each place where the daemon stores a text.
 *
 * `TMPDIR=<dir> bun packages/e2e-tests/scripts/run-retention-scan.ts [--harness pi|opencode] [--list
 * listed|unreadable|unlisted]`, from any directory. `TMPDIR` names a short directory outside `/tmp` and outside every
 * checkout, which no other user can exchange.
 *
 * It builds the daemon's fixture where that is out of date, unless `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` names one, and
 * runs the plugins as they were last built. Build them first, in `packages/e2e-tests`: `bun run --cwd ../shm-native
 * build:native`, `bun run --cwd ../opencode-plugin build` and `bun run ensure:pi-dist`. Where a payload is built, in
 * `EIDNARA_E2E_PAYLOAD_DIR` or in its package, the listed sessions and the controls run once more with search admission
 * installed.
 */

import { mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { requireTrustedAncestors } from "../src/atomic-publish";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_PACKAGE_JSON,
    REPO_ROOT,
} from "../src/pi-runner/spawn";
import { lineOf, NOT_SEEN, type Place } from "../src/retention-scan";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import { missingPayloadFiles, PAYLOAD_DIR_ENV } from "../src/rust-runner/payload-host";
import { isolate, requireNoProjectAbove, requireShortRoot } from "./pair-memory";
import {
    ADMITTED_LISTS,
    faultsOf,
    HARNESSES,
    LISTS,
    type Look,
    runSession,
    type SessionOptions,
    type SessionReport,
} from "./retention-sessions";

/** A look, line by line: each place as file, table and column, and no content of the session. */
export function linesOf({ step, isDaemonUp, found, transcript, pending }: Look): string[] {
    const state = isDaemonUp ? "the daemon runs" : "the daemon has stopped";
    const lines = [`  ${step} (${state}, ${pending} messages wait in the capture queue)`];
    const list = (name: string, places: readonly Place[], isShort = false) => {
        lines.push(`    ${name}: ${places.length}`);
        if (!isShort) lines.push(...places.map((place) => `      ${lineOf(place)}`));
    };
    for (const [name, { places, further }] of Object.entries(found)) {
        const isPrompt = name === "prompt";
        list(isPrompt ? "what the user said first" : `the ${name}`, places, isPrompt);
        if (further.length > 0 && !isPrompt) list(`the ${name} in further forms`, further);
        const raw = places.filter(
            ({ file, at }) => at === "bytes" && /\/store\.db(-wal)?$/.test(file),
        );
        if (isPrompt)
            lines.push(
                `      its raw bytes: ${raw.map(({ file }) => file).join(", ") || "nowhere"}`,
            );
    }
    list("in the harness's own transcript", transcript);
    return lines;
}

function printSession(report: SessionReport): void {
    const { answers, harnessSummary, later } = report;
    console.log(
        `  ${report.seconds} s, ${report.requests} requests of ${report.requestBytes} bytes in all`,
    );
    const late = report.list === "unlisted" ? "" : " late";
    console.log(
        `  answers of the model with text: ${answers.queued} queued for memory${late}, ${answers.never} never`,
    );
    const repeat = later.found["later answer"]?.places.length ?? 0;
    console.log(`  the later answer, which is kept as any text is, stands in ${repeat} places`);
    const summed = harnessSummary?.found["result-only value"]?.places.length;
    console.log(
        summed === undefined
            ? "  Pi was asked for no summary of its own: Eidnara answers /compact while it folds"
            : `  behind a summary that the harness made itself, the content stands in ${summed} places`,
    );
}

/**
 * The directory of the run. Throws where `TMPDIR` names none, one below `/tmp`, one that another user can exchange, one
 * below a checkout or a file that a harness goes by, or one too long for a data root in it.
 */
function ownDirectory(): string {
    const { TMPDIR } = process.env;
    if (!TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const parent = realpathSync(TMPDIR);
    if (`${parent}/`.startsWith(`${realpathSync("/tmp")}/`))
        throw new Error(`TMPDIR is ${parent}, and no data root is written below /tmp`);
    requireTrustedAncestors(parent);
    requireNoProjectAbove(parent);
    const own = noteFixtureRoot(mkdtempSync(join(parent, "rs-")));
    try {
        process.env.TMPDIR = own;
        requireShortRoot(createPiIsolatedEnv().dataDir);
        return own;
    } catch (error) {
        removeFixtureRoot(own);
        throw error;
    }
}

/** The manifest of a built payload, or `undefined` where none is built. One that is named has to be whole. */
function payloadManifest(): string | undefined {
    const named = process.env[PAYLOAD_DIR_ENV];
    const payload = resolve(named || join(REPO_ROOT, "packages/host-linux-x64-gnu"));
    const missing = missingPayloadFiles(payload);
    if (missing.length === 0) return join(payload, "payload-manifest.json");
    if (named) throw new Error(`${payload} lacks ${missing.join(", ")}`);
    return undefined;
}

/** The value of `option` among `known`, or all of them where it is left out. */
function chosen<T extends string>(option: string, known: readonly T[], value?: string): T[] {
    const found = known.filter((name) => value === undefined || name === value);
    if (found.length === 0) throw new Error(`--${option} is one of ${known.join(", ")}`);
    return found;
}

/** OpenCode makes its directories for its version too, so it gets `home` for them. */
function openCodeVersion(home: string): string {
    const env = { PATH: process.env.PATH, HOME: home, TMPDIR: home };
    const asked = Bun.spawnSync(["opencode", "--version"], { env });
    return `OpenCode ${asked.stdout.toString().trim()}`;
}

/**
 * What an error says itself. Behind its first line stands what the harness printed, and behind the exit status of a
 * daemon that never got ready what the daemon did.
 */
export const reasonOf = (error: unknown): string =>
    String((error as Error).message).split(/\n|(?<=signal=\w+\)): /, 1)[0] ?? "";

/** Runs one session and prints it. Returns its faults, of which one is that it did not come to its end. */
async function faultsIn(session: SessionOptions): Promise<string[]> {
    const { harness, list, searchManifest, stop } = session;
    const admission = searchManifest === undefined ? "" : ", search admission installed";
    console.log(`\n${harness}, the tool ${list}${admission}`);
    let step = "at its beginning";
    try {
        // Each look is printed as it is made, so that a session that ends early keeps what it found.
        const report = await runSession(session, (look) => {
            step = look.step;
            console.log(linesOf(look).join("\n"));
        });
        printSession(report);
        return faultsOf(report);
    } catch (error) {
        stop?.throwIfAborted();
        return [`${step}: the session did not come to its end: ${reasonOf(error)}`];
    }
}

async function main(): Promise<number> {
    const { values } = parseArgs({
        options: { harness: { type: "string" }, list: { type: "string" } },
    });
    const harnesses = chosen("harness", HARNESSES, values.harness);
    const lists = chosen("list", LISTS, values.list);
    const own = ownDirectory();
    // A repository that the caller's Git goes by is not the sessions'.
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    isolate(own);
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const)
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    try {
        const hasPi = harnesses.includes("pi");
        for (const detect of [detectRustModePrereqs, ...(hasPi ? [detectPiPrereqs] : [])]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const versions = [
            ...(hasPi
                ? [`Pi ${JSON.parse(readFileSync(PI_PACKAGE_JSON as string, "utf8")).version}`]
                : []),
            ...(harnesses.includes("opencode") ? [openCodeVersion(own)] : []),
        ];
        console.log(versions.join(", "));
        console.log(`The scan does not see:\n${NOT_SEEN.map((line) => `  ${line}`).join("\n")}`);

        const fixtureBin = await buildDirectHostFixture();
        const searchManifest = payloadManifest();
        const sessions: SessionOptions[] = harnesses.flatMap((harness) =>
            lists.map((list) => ({ harness, list, fixtureBin, stop: stop.signal })),
        );
        if (searchManifest === undefined)
            console.log("No payload is built, so no session runs with search admission installed.");
        else
            for (const session of [...sessions])
                if (ADMITTED_LISTS.some((list) => list === session.list))
                    sessions.push({ ...session, searchManifest });

        let faults = 0;
        for (const session of sessions)
            for (const fault of await faultsIn(session)) {
                faults += 1;
                console.log(`  FAULT ${fault}`);
            }
        console.log(`\n${sessions.length} sessions, ${faults} faults`);
        return faults === 0 ? 0 : 1;
    } finally {
        // It stays, by name, where a daemon in it did not stop.
        removeFixtureRoot(own);
    }
}

if (import.meta.main) {
    const status = await main().catch((error: unknown) => {
        console.error(error instanceof Error ? error.message : error);
        return 1;
    });
    // `RustTestHarness.sendPrompt` leaves a timer of three minutes, which would hold the process open.
    process.exit(status);
}
