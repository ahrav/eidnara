// What the daemon queues for capture from a Pi session beside the project's own configuration file, whose every
// whole version sets memory.enabled to false and which a refused write left at 0 bytes. The setup follows
// typed-capture-pi.test.ts.
import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const piPrereqs = detectPiPrereqs();
const rustPrereqs = detectRustModePrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

const TYPED = "Always cut release branches from main on a Tuesday.";
const OFF = '{"memory":{"enabled":false}}';

/** The texts of the user's messages that the daemon queued for capture from `sessionId`, read from its store file. */
function queuedUserTexts(dataDir: string, sessionId: string): string[] {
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
                    "SELECT text FROM memory_capture_jobs WHERE session_id = ? AND role = 'user' ORDER BY rowid",
                )
                .all(sessionId)
                .map((job) => job.text);
        } finally {
            db.close();
        }
    }
    return [];
}

/** The project's own file when Pi starts, and whether the daemon is to queue what the user types. */
const STATES = [
    { name: "no file of its own", bytes: null, queued: true },
    { name: "a whole file that sets memory.enabled to false", bytes: OFF, queued: false },
    {
        name: "the file left at 0 bytes by a refused write of that document",
        bytes: "",
        queued: false,
    },
] as const;

describe.skipIf(!prereqs.ok)("Pi capture beside the project's own configuration file", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
    });

    for (const state of STATES) {
        it(`${state.name}: the typed message is queued for capture is ${state.queued}`, async () => {
            const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-capture-")));
            roots.push(hostRoot);
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            const stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin,
                startTimeoutMs: 120_000,
                daemonConfig: {
                    history_summarizer: { module_model: "fixture/deterministic" },
                    memory: { auto_capture: true },
                },
            });
            const env = createPiIsolatedEnv();
            roots.push(env.baseDir);
            let h: PiTestHarness | undefined;
            try {
                if (state.bytes !== null) {
                    mkdirSync(join(env.workdir, ".eidnara"), { recursive: true });
                    writeFileSync(join(env.workdir, ".eidnara/eidnara.jsonc"), state.bytes);
                }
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
                    mockDefault: {
                        text: "Noted.",
                        usage: {
                            input_tokens: 100,
                            output_tokens: 10,
                            cache_creation_input_tokens: 100,
                        },
                    },
                });
                const sessionId = (await h.getState()).sessionId;
                if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
                const turn = await h.sendPrompt(TYPED, { timeoutMs: 120_000 });
                expect(turn.assistantText).toBe("Noted.");
                // A queued source is in the store by the run's end; a second of grace covers its write.
                await Bun.sleep(1_000);
                expect(queuedUserTexts(dataDir, sessionId)).toEqual(state.queued ? [TYPED] : []);
            } finally {
                await h?.dispose();
                await stack.stop();
            }
        }, 300_000);
    }
});
