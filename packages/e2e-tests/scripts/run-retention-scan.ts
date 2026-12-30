#!/usr/bin/env bun
/**
 * Runs hermetic Pi and OpenCode sessions whose tool returns a planted value, and looks for the value in all that they
 * leave. `scripts/retention-sessions.ts` holds the sessions, and `src/retention-scan.ts` the scan. It ends with 0 where
 * each session shows what `faultsOf` asks of it, and else with 1: a listed tool's value stands in no place that the daemon
 * or a plugin wrote, and the control's stands in each place where the daemon stores a text.
 *
 * `bun scripts/run-retention-scan.ts [--harness pi|opencode] [--list listed|unreadable|unlisted]`
 *
 * It builds the daemon's fixture where that is out of date, unless `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` names one, and
 * runs the plugins as they were last built: build them first with `bun run --cwd ../opencode-plugin build` and
 * `bun run ensure:pi-dist`. Where a payload is built, in `EIDNARA_E2E_PAYLOAD_DIR` or in its package, the listed sessions
 * and the controls run once more with search admission installed.
 */

import { mkdtempSync, readFileSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_PACKAGE_JSON,
    REPO_ROOT,
} from "../src/pi-runner/spawn";
import { NOT_SEEN, type Place } from "../src/retention-scan";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import { missingPayloadFiles, PAYLOAD_DIR_ENV } from "../src/rust-runner/payload-host";
import { requireShortRoot } from "./pair-memory";
import {
    faultsOf,
    HARNESSES,
    LISTS,
    type Look,
    runSession,
    type SessionOptions,
    type SessionReport,
} from "./retention-sessions";

/** One line for each place, without what differs from run to run: the names of a session, a digest and a generation. */
export function placeLines(places: readonly Place[]): string[] {
    const lines = places.map(({ file, at, form }) => {
        const stable = file
            .replace(/\/[0-9a-f]{2}\/[0-9a-f]{62}$/, "/<digest>")
            .replace(/[0-9a-f]{64}/, "<generation>")
            .replace(/sessions\/.*\.jsonl$/, "sessions/<session>.jsonl");
        return `${stable}: ${at}: ${form}`;
    });
    return [...new Set(lines)].map((line) => {
        const count = lines.filter((other) => other === line).length;
        return count > 1 ? `${line} (${count} files)` : line;
    });
}

function printLook(look: Look): void {
    const { step, isDaemonUp, eidnara, further, transcript, kept, pending } = look;
    const state = isDaemonUp ? "the daemon runs" : "the daemon has stopped";
    console.log(`  ${step} (${state}, ${pending} messages wait in the capture queue)`);
    console.log(`    what the user said first: ${kept.length} places`);
    const groups = { "Eidnara's places": eidnara, "in further forms": further };
    for (const [name, places] of Object.entries({ ...groups, "the harness's own": transcript })) {
        console.log(`    ${name}: ${places.length}`);
        for (const line of placeLines(places)) console.log(`      ${line}`);
    }
}

function printSession(report: SessionReport): void {
    const { answers, harnessSummary, later } = report;
    const isControl = report.list === "unlisted";
    const admission = report.isAdmitted ? ", search admission installed" : "";
    const size = `${report.requests} requests of ${report.requestBytes} bytes in all`;
    console.log(
        `\n${report.harness}, the tool ${report.list}${admission}: ${report.seconds} s, ${size}`,
    );
    for (const look of report.looks) printLook(look);
    console.log(
        `  answers of the model: ${answers.queued} queued for memory${isControl ? "" : " late"}, ${answers.never} never`,
    );
    printLook(later);
    if (!isControl)
        console.log(
            `    A later answer is kept as any text is: its repeat of the value stands in ${later.eidnara.length} places.`,
        );
    if (harnessSummary) {
        printLook(harnessSummary);
        if (!isControl)
            console.log(
                `    A summary the harness itself makes brings the content back: it stands in ${harnessSummary.eidnara.length} places.`,
            );
    } else {
        console.log(
            "  Pi was asked for no summary of its own: Eidnara answers /compact while it folds.",
        );
    }
}

/** The directory of the run. Throws where `TMPDIR` names none, one below `/tmp`, or one too long for a data root in it. */
function ownDirectory(): string {
    const { TMPDIR } = process.env;
    if (!TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const parent = realpathSync(TMPDIR);
    if (`${parent}/`.startsWith(`${realpathSync("/tmp")}/`))
        throw new Error(`TMPDIR is ${parent}, and no data root is written below /tmp`);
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

async function main(): Promise<number> {
    const { values } = parseArgs({
        options: { harness: { type: "string" }, list: { type: "string" } },
    });
    const harnesses = chosen("harness", HARNESSES, values.harness);
    const lists = chosen("list", LISTS, values.list);
    const own = ownDirectory();
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const)
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    try {
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const pi = JSON.parse(readFileSync(PI_PACKAGE_JSON as string, "utf8")).version;
        console.log(
            harnesses.includes("opencode") ? `Pi ${pi}, ${openCodeVersion(own)}` : `Pi ${pi}`,
        );
        const notSeen = [...NOT_SEEN, "what a plugin writes into the harness's own transcript"];
        console.log(`The scan does not see:\n${notSeen.map((line) => `  ${line}`).join("\n")}`);

        const fixtureBin = resolve(await buildDirectHostFixture());
        const searchManifest = payloadManifest();
        const sessions: SessionOptions[] = harnesses.flatMap((harness) =>
            lists.map((list) => ({ harness, list, fixtureBin, stop: stop.signal })),
        );
        if (searchManifest === undefined)
            console.log("No payload is built, so no session runs with search admission installed.");
        else
            for (const session of [...sessions])
                if (session.list !== "unreadable") sessions.push({ ...session, searchManifest });

        let faults = 0;
        for (const session of sessions) {
            const report = await runSession(session, console.error);
            printSession(report);
            for (const fault of faultsOf(report)) {
                faults += 1;
                console.log(`  FAULT ${fault}`);
            }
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
