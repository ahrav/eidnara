import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync } from "node:fs";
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
 * An outside seat's probe (h107, attack, faults): a Pi session that outlives its daemon.
 *
 * The daemon is ended with SIGKILL behind one turn, stays away for the next, and is started again
 * under the same data root. The user types one statement in each of three turns: ahead of the end,
 * while no daemon runs, and behind the return. The capture queue is read from the daemon's store.
 *
 * Each statement is queued once, which holds: an offer the daemon did not take leaves the session's
 * stored leaf where it was, so the next checkpoint offers the entry again, and the daemon keeps one
 * row for a message. The order does not hold: the statement typed behind the return goes out at its
 * submit, alone, and the one typed while no daemon ran follows at that turn's end. The daemon reads
 * its queue in the order of the rows (`created_at_ms`, the enqueue time, then `rowid`), so the
 * earlier statement is extracted behind the later one.
 */

const piPrereqs = detectPiPrereqs();
const rustPrereqs = detectRustModePrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

const BEFORE = "Use port 4000 for the staging server.";
const WHILE_AWAY = "Use port 4321 for the staging server, not 4000.";
const BEHIND = "Use port 5000 for the staging server, not 4321.";

/** The texts of the user's capture sources the daemon queued for `sessionId`, in the queue's order. */
function typedRows(dataDir: string, sessionId: string): string[] {
    for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
        if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
        const db = new Database(join(dataDir, name), { readonly: true });
        try {
            const table = db
                .query(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                )
                .get();
            if (!table) continue;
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
    return [];
}

describe.skipIf(!prereqs.ok)("a Pi session whose daemon ends and comes back", () => {
    let h: PiTestHarness;
    let env: PiIsolatedEnv;
    let stack: HermeticHostStack | undefined;
    let hostRoot: string | undefined;
    /** The user's rows once the three statements are queued, in the queue's order. */
    let queued: string[] = [];

    beforeAll(async () => {
        hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-restart-host-")));
        const dataDir = join(hostRoot, "data");
        mkdirSync(dataDir, { recursive: true });
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: true },
            },
        });
        env = createPiIsolatedEnv();
        await awaitStore(stack, env.workdir);
        h = await PiTestHarness.create({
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
            // The mock's answer forms no extraction, so each queued row keeps its text.
            mockDefault: {
                text: "Noted.",
                usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
            },
        });
        const sessionId = (await h.getState()).sessionId;
        if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
        const rows = () => typedRows(dataDir, sessionId);

        await h.sendPrompt(BEFORE, { timeoutMs: 120_000 });
        await waitFor(
            "the first statement's row",
            () => (rows().includes(BEFORE) ? true : undefined),
            30_000,
            () => JSON.stringify(rows()),
        );
        await stack.crashHost();
        await h.sendPrompt(WHILE_AWAY, { timeoutMs: 120_000 });
        await stack.restartHost();
        await awaitStore(stack, env.workdir);
        await h.sendPrompt(BEHIND, { timeoutMs: 120_000 });
        queued = await waitFor(
            "the rows of the statements typed while no daemon ran and behind its return",
            () => {
                const now = rows();
                return now.includes(WHILE_AWAY) && now.includes(BEHIND) ? now : undefined;
            },
            60_000,
            () => JSON.stringify(rows()),
        );
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        if (hostRoot) rmSync(hostRoot, { recursive: true, force: true });
    });

    // Holds today: nothing typed is lost, and nothing is queued twice.
    it("queues each typed statement once, the one typed while no daemon ran among them", () => {
        expect([...queued].sort()).toEqual([BEFORE, WHILE_AWAY, BEHIND].sort());
    });

    // Fails today: the statement typed behind the daemon's return stands ahead of the one typed
    // while it was away, so the daemon extracts the correction first and the corrected rule second.
    it("queues the statements in the order the user typed them", () => {
        expect(queued).toEqual([BEFORE, WHILE_AWAY, BEHIND]);
    });
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi daemon-restart prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
