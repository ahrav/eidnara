/** Who said a sentence, told by OpenCode: see `src/statement-roads.ts`. One server holds both sessions. */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { captureConfig, itTellsWhoSaidIt, type RoadsRun, takeRoads } from "../src/statement-roads";

const CONFIG = captureConfig(`mock-anthropic/${MOCK_MODEL_ID}`);

describe.skipIf(!rustPrereqs.ok)("a later OpenCode session", () => {
    let h: RustTestHarness | undefined;
    let run: RoadsRun;

    // Fails ahead of the tests where a process did not start or stop, or something was not offered or not read.
    beforeAll(async () => {
        const server = await RustTestHarness.createWithHost(
            { eidnaraConfig: CONFIG.plugin },
            async ({ dataDir }) =>
                HermeticHostStack.start({
                    dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: CONFIG.daemon,
                }),
        );
        h = server;
        const { host, mock, env } = server;
        await awaitStore(host, env.workdir);
        const open = async () => {
            const id = await server.createSession();
            return { id, mock, prompt: (text: string) => server.sendPrompt(id, text) };
        };
        run = await takeRoads({ name: "opencode", host, workdir: env.workdir, open });
    }, 1_500_000);

    afterAll(async () => {
        await h?.dispose();
    });

    itTellsWhoSaidIt(() => run);
});

describe.skipIf(rustPrereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "who said it, in OpenCode: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rustPrereqs.ok, rustPrereqs.skipReason).toBe(true);
        });
    },
);
