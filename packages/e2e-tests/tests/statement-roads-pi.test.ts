/** Who said a sentence, told by Pi: see `src/statement-roads.ts`. Each session is a Pi process of its own. */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { captureConfig, itTellsWhoSaidIt, type RoadsRun, takeRoads } from "../src/statement-roads";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;
const CONFIG = captureConfig("anthropic/claude-haiku-4-5");

describe.skipIf(!prereqs.ok)("a later Pi session", () => {
    const roots: string[] = [];
    let host: HermeticHostStack | undefined;
    let pi: PiTestHarness | undefined;
    /** Kept, since a second `dispose` of a Pi that did not stop succeeds. */
    let closing: Promise<void> | undefined;
    let run: RoadsRun;

    // Fails ahead of the tests where a process did not start or stop, or something was not offered or not read.
    beforeAll(async () => {
        const env = createPiIsolatedEnv();
        roots.push(noteFixtureRoot(env.baseDir));
        // The harness's sweep of fixtures that an ended run left reads the roots of this prefix.
        const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-pi-roads-")));
        roots.push(noteFixtureRoot(hostRoot));
        host = await HermeticHostStack.start({
            dataDir: join(hostRoot, "data"),
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: CONFIG.daemon,
        });
        await awaitStore(host, env.workdir);
        const eidnaraConfig = { ...CONFIG.plugin, host: { connection_file: host.connectionFile } };
        const open = async () => {
            closing = pi?.dispose();
            await closing;
            const next = await PiTestHarness.create({ env, eidnaraConfig });
            pi = next;
            const { sessionId } = await next.getState();
            if (typeof sessionId !== "string") throw new Error("Pi began no session");
            const prompt = (text: string) => next.sendPrompt(text);
            return { id: sessionId, mock: next.mock, prompt };
        };
        run = await takeRoads({ name: "pi", host, workdir: env.workdir, open });
    }, 1_500_000);

    // A process that did not stop fails the file and keeps its directories.
    afterAll(async () => {
        try {
            await closing;
            await pi?.dispose();
        } finally {
            await host?.stop();
        }
        for (const root of roots) removeFixtureRoot(root);
    });

    itTellsWhoSaidIt(() => run);
});

describe.skipIf(prereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "who said it, in Pi: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(prereqs.ok, prereqs.skipReason).toBe(true);
        });
    },
);
