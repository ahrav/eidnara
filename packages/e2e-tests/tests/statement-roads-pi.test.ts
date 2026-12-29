/** Who said a sentence, told by Pi: see `src/statement-roads.ts`. Each session is a Pi process of its own. */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { captureConfig, itTellsWhoSaidIt, type Told, takeRoads } from "../src/statement-roads";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;
const CONFIG = captureConfig("anthropic/claude-haiku-4-5");

describe.skipIf(!prereqs.ok)("a later Pi session", () => {
    let env: PiIsolatedEnv | undefined;
    let host: HermeticHostStack | undefined;
    let pi: PiTestHarness | undefined;
    let told: Told;

    // What fails here was not read, and says nothing of who said what.
    beforeAll(async () => {
        const own = (env = createPiIsolatedEnv());
        const dataDir = join(own.baseDir, "host");
        mkdirSync(dataDir);
        const stack = (host = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: CONFIG.daemon,
        }));
        await awaitStore(stack, own.workdir);
        const eidnaraConfig = { ...CONFIG.plugin, host: { connection_file: stack.connectionFile } };
        const open = async () => {
            await pi?.dispose();
            const next = (pi = await PiTestHarness.create({ env: own, eidnaraConfig }));
            const { sessionId } = await next.getState();
            if (typeof sessionId !== "string") throw new Error("Pi began no session");
            const prompt = (text: string) => next.sendPrompt(text);
            return { id: sessionId, mock: next.mock, prompt };
        };
        told = await takeRoads({ name: "pi", host: stack, workdir: own.workdir, open });
    }, 1_500_000);

    afterAll(async () => {
        await pi?.dispose().catch(() => undefined);
        await host?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
    });

    itTellsWhoSaidIt(() => told);
});

describe.skipIf(prereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "who said it, in Pi: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(prereqs.skipReason ?? "present").toBe("present");
        });
    },
);
