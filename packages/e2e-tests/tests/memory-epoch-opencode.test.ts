import { describe, it } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { DAEMON_CONFIG, MEMORY, memoryEpochWhileToolRuns } from "../src/memory-epoch-binding";
import { createdId } from "../src/memory-tool-results";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

describe.skipIf(!prereqs.ok)("OpenCode project-memory epoch under signed thinking", () => {
    it("keeps m0 and the in-flight signed thinking across a memory admitted mid tool loop", async () => {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000 },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    daemonConfig: DAEMON_CONFIG,
                }),
        );
        try {
            // Eidnara edits no history here, so its block is sent only where that holds something, as a document.
            writeFileSync(join(h.env.workdir, "ARCHITECTURE.md"), "One parser.\n");
            const created = await runScriptedToolCall(h, await h.createSession(), {
                tool: "eidnara_memory",
                input: { action: "create", content: MEMORY.text, category: MEMORY.category },
                prompt: "Record this workspace convention as project memory.",
            });
            const anchor = createdId(created.resultText);
            h.resetMock();
            const sessionId = await h.createSession();
            await memoryEpochWhileToolRuns(
                {
                    mock: h.mock,
                    seed: (...args) => h.host.memorySeed(...args),
                    prompt: (text) => h.sendPrompt(sessionId, text),
                    bash: (command) => ({
                        command,
                        description: "wait for the memory, then print",
                    }),
                    passes: () =>
                        h
                            .readRustPasses()
                            .map((pass) => pass.raw)
                            .filter((raw) => raw.includes(`[${sessionId}] rust pass:`)),
                },
                anchor,
                join(h.env.workdir, ".memory-seeded"),
            );
        } finally {
            await h.dispose();
        }
    }, 600_000);
});
