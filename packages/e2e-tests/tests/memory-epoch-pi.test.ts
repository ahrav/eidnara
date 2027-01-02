import { describe, expect, it } from "bun:test";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { DAEMON_CONFIG, MEMORY, memoryEpochWhileToolRuns } from "../src/memory-epoch-binding";
import { createdId } from "../src/memory-tool-results";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();

describe.skipIf(!(rust.ok && pi.ok))("Pi project-memory epoch under signed thinking", () => {
    it("keeps m0 and the in-flight signed thinking across a memory admitted mid tool loop", async () => {
        const env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        const fixtureBin = await buildDirectHostFixture();
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            daemonConfig: DAEMON_CONFIG,
        });
        let h: PiTestHarness | undefined;
        try {
            await awaitStore(stack, env.workdir);
            // Eidnara edits no history here, so its block is sent only where that holds something, as a document.
            writeFileSync(join(env.workdir, "ARCHITECTURE.md"), "One parser.\n");
            h = await PiTestHarness.create({
                env,
                eidnaraConfig: { host: { connection_file: stack.connectionFile } },
            });
            const pi = h;
            const input = { action: "create", content: MEMORY.text, category: MEMORY.category };
            const anchor = createdId(await runScriptedPiToolCall(pi, "eidnara_memory", input));
            pi.mock.reset();
            const run = {
                mock: pi.mock,
                seed: stack.memorySeed.bind(stack),
                prompt: (text: string) => pi.sendPrompt(text),
                bash: (command: string) => ({ command }),
            };
            await memoryEpochWhileToolRuns(run, anchor, join(env.baseDir, ".memory-seeded"));
        } finally {
            await h?.dispose();
            await stack.stop();
            rmSync(env.baseDir, { recursive: true, force: true });
        }
    }, 600_000);
});

describe.skipIf((rust.ok && pi.ok) || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "Pi project-memory epoch prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
        });
    },
);
