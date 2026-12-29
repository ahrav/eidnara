/** Who said a sentence, told by OpenCode: see `src/statement-roads.ts`. One server holds both sessions. */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { captureConfig, itTellsWhoSaidIt, type Told, takeRoads } from "../src/statement-roads";

const CONFIG = captureConfig(`mock-anthropic/${MOCK_MODEL_ID}`);

describe.skipIf(!rustPrereqs.ok)("a later OpenCode session", () => {
    let h: RustTestHarness | undefined;
    let told: Told;

    // What fails here was not read, and says nothing of who said what.
    beforeAll(async () => {
        const { host, mock, env } = (h = await RustTestHarness.createWithHost(
            { eidnaraConfig: CONFIG.plugin },
            async ({ dataDir }) =>
                HermeticHostStack.start({
                    dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: CONFIG.daemon,
                }),
        ));
        const server = h;
        const open = async () => {
            const id = await server.createSession();
            return { id, mock, prompt: (text: string) => server.sendPrompt(id, text) };
        };
        told = await takeRoads({ name: "opencode", host, workdir: env.workdir, open });
    }, 1_500_000);

    afterAll(async () => {
        await h?.dispose();
    });

    itTellsWhoSaidIt(() => told);
});

describe.skipIf(rustPrereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "who said it, in OpenCode: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rustPrereqs.skipReason ?? "present").toBe("present");
        });
    },
);
