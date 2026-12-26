// What the daemon queues for capture from a Pi session beside the project's own configuration file, whose every
// whole version sets memory.enabled to false and which a refused write left at 0 bytes. The setup follows
// typed-capture-pi.test.ts.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const pi = detectPiPrereqs();
const rust = detectRustModePrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;

const TYPED = "Always cut release branches from main on a Tuesday.";
const OFF = '{"memory":{"enabled":false}}';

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

describe.skipIf(!active)("Pi capture beside the project's own configuration file", () => {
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
                // The run's own answer is offered too, so the two states that queue nothing read every role.
                const queued = captureJobs(dataDir)
                    .filter((job) => job.session_id === sessionId)
                    .filter((job) => !state.queued || job.role === "user");
                expect(queued.map((job) => job.text)).toEqual(state.queued ? [TYPED] : []);
            } finally {
                await h?.dispose();
                await stack.stop();
            }
        }, 300_000);
    }
});

describe.skipIf(active || !PI_REQUIRED)(
    "Pi capture beside an emptied project file prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
        });
    },
);
