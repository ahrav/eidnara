import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

/**
 * An outside seat's failing test (h700, explore, fields): capture goes off in the daemon's file, the daemon is
 * restarted while it is off, and capture comes on again, all under one Pi process.
 *
 * The README says of the switch that "once capture is on again, each session is read from the last change of your
 * file on", and the notice for a file that cannot be read says that Eidnara takes nothing "until that file is right".
 * So a rule that the user types behind the change is queued in the process that typed it. With no restart it is.
 * With the restart inside the off it is not: the session is bound anew while the switch is off, and the daemon then
 * answers its offers from that binding's configuration (`capture_enabled` in `memory_capture.rs`) until the process
 * ends. The two cases named "a restart inside" fail at the revision that adds this file.
 *
 * No summarizer is named, so each queued row keeps its text. What is typed while capture is off is passed over by
 * design and stands in no expectation.
 */

const piPrereqs = detectPiPrereqs();
const rustPrereqs = detectRustModePrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

const BEFORE = "Use port 4000 for the staging server.";
const WHILE_OFF = "Use yarn for every install in this project.";
const BEHIND = "Use two spaces in YAML files in this project.";

/** The daemon's file while capture is off, made from the file `whole` that says yes. */
const OFF: { name: string; of: (whole: string) => string }[] = [
    { name: "a file cut short", of: (whole) => whole.slice(0, whole.lastIndexOf("}")) },
    {
        name: '"memory": { "auto_capture": false }',
        of: (whole) => {
            const settings = JSON.parse(whole) as { memory?: Record<string, unknown> };
            return JSON.stringify({
                ...settings,
                memory: { ...settings.memory, auto_capture: false },
            });
        },
    },
];

/** The texts of the user's rows that the daemon queued for `sessionId`, in the queue's order. */
function typedRows(dataDir: string, sessionId: string): string[] {
    const db = new Database(join(dataDir, "eidnara", "context", "store.db"), { readonly: true });
    try {
        return db
            .query<{ text: string }, [string]>(
                "SELECT text FROM memory_capture_jobs WHERE session_id = ? AND role = 'user' ORDER BY created_at_ms, rowid",
            )
            .all(sessionId)
            .map((row) => row.text);
    } finally {
        db.close();
    }
}

interface Run {
    stack: HermeticHostStack;
    env: PiIsolatedEnv;
    hostRoot: string;
    dataDir: string;
    h?: PiTestHarness;
}

async function close(run: Run): Promise<void> {
    await run.h?.dispose().catch((error) => console.error("Pi did not stop:", error));
    try {
        await run.stack.stop();
        rmSync(run.hostRoot, { recursive: true, force: true });
    } catch (error) {
        console.error(`the daemon of ${run.hostRoot} did not stop:`, error);
    }
    rmSync(run.env.baseDir, { recursive: true, force: true });
}

/** The user's queued rows once `BEHIND` was typed behind the yes, with the daemon restarted inside the off or not. */
async function queuedBehindTheYes(
    off: (whole: string) => string,
    restarts: boolean,
): Promise<string[]> {
    // The harness's sweep of fixtures that an ended run left reads the roots of this prefix.
    const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-pi-restart-")));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir, { recursive: true });
    const env = createPiIsolatedEnv();
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonConfig: {
            history_summarizer: { module_model: "fixture/deterministic" },
            memory: { auto_capture: true },
        },
    }).catch((error) => {
        rmSync(env.baseDir, { recursive: true, force: true });
        throw error;
    });
    const run: Run = { stack, env, hostRoot, dataDir };
    try {
        await awaitStore(stack, env.workdir);
        const h = await PiTestHarness.create({
            env,
            eidnaraConfig: {
                host: { connection_file: stack.connectionFile },
                memory: {
                    enabled: true,
                    auto_capture: true,
                    auto_search: { enabled: false },
                    git_commit_indexing: { enabled: false },
                },
            },
            mockDefault: {
                text: "Noted.",
                usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
            },
        });
        run.h = h;
        const sessionId = (await h.getState()).sessionId;
        if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
        const rows = () => typedRows(dataDir, sessionId);
        await h.sendPrompt(BEFORE, { timeoutMs: 120_000 });
        await waitFor(
            "the first rule's row",
            () => (rows().includes(BEFORE) ? true : undefined),
            60_000,
            () => JSON.stringify(rows()),
        );
        // The fixture writes its file under the data root and reads it as the daemon's user file.
        const file = join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc");
        const whole = readFileSync(file, "utf8");
        writeFileSync(file, off(whole));
        await h.sendPrompt(WHILE_OFF, { timeoutMs: 120_000 });
        if (restarts) {
            await stack.restartHost();
            // The fixture writes the whole file at each start: the off stands again before a session reaches the daemon.
            writeFileSync(file, off(whole));
            await awaitStore(stack, env.workdir);
            await h.sendPrompt("Thanks.", { timeoutMs: 120_000 });
        }
        writeFileSync(file, whole);
        // The daemon counts a change of the file until 20 ms behind its stamp, and a second more on a coarse clock.
        await Bun.sleep(1_100);
        await h.sendPrompt(BEHIND, { timeoutMs: 120_000 });
        return await waitFor(
            "the row of the rule typed behind the yes",
            () => (rows().includes(BEHIND) ? rows() : undefined),
            30_000,
            () => JSON.stringify(rows()),
        ).catch(() => rows());
    } finally {
        await close(run);
    }
}

describe.skipIf(!prereqs.ok)("a Pi process across capture off and on again", () => {
    for (const { name, of } of OFF) {
        for (const restarts of [false, true]) {
            const road = restarts ? "a restart inside" : "no restart";
            it(`${name}, ${road}: the rule typed behind the yes is queued by the same process`, async () => {
                const queued = await queuedBehindTheYes(of, restarts);
                expect(queued).toContain(BEFORE);
                expect(queued).not.toContain(WHILE_OFF);
                expect(queued).toContain(BEHIND);
            }, 600_000);
        }
    }
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi on-again prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
