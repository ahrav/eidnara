// An OpenCode session beside the project's own configuration file, whose every whole version sets memory.enabled to
// false and which a refused write left at 0 bytes. The setup follows rust-native-delivery.test.ts;
// pi-emptied-project-file.test.ts holds the same states for Pi.
import { describe, expect, it } from "bun:test";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { memoryId, occurrences } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

const PROJECT_MEMORY = "<project-memory>";
const RULE = { category: "PROJECT_RULES", text: "Serve every OpenCode message after m0 and m1." };
const OFF = '{"memory":{"enabled":false}}';

/** The project's own file when `opencode serve` starts, and whether the session's request is to carry project memory. */
const STATES = [
    { name: "no file of its own", bytes: null, served: true },
    { name: "a whole file that sets memory.enabled to false", bytes: OFF, served: false },
    {
        name: "the file left at 0 bytes by a refused write of that document",
        bytes: "",
        served: false,
    },
] as const;

describe.skipIf(!prereqs.ok)(
    "an OpenCode session beside the project's own configuration file",
    () => {
        for (const state of STATES) {
            it(`${state.name}: project memory in the request is ${state.served}`, async () => {
                const h = await RustTestHarness.createWithHost(
                    {
                        modelContextLimit: 200_000,
                        openCodeConfigExtra: { compaction: { auto: true } },
                    },
                    async (env) =>
                        HermeticHostStack.start({
                            dataDir: env.dataDir,
                            fixtureBin: await buildDirectHostFixture(),
                            daemonConfig: { memory: { auto_capture: false } },
                        }),
                );
                try {
                    // With no file of its own the project's memory is on: one memory is written and verified.
                    const created = await runScriptedToolCall(h, await h.createSession(), {
                        tool: "eidnara_memory",
                        input: { action: "create", content: RULE.text, category: RULE.category },
                        prompt: "Record this workspace convention as project memory.",
                    });
                    const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created.resultText)?.[1];
                    if (!anchor)
                        throw new Error(`memory create returned no object: ${created.resultText}`);
                    const id = memoryId("opencode-emptied-project-file");
                    const admitted = await h.host.memorySeed(anchor, id, RULE.category, RULE.text);
                    expect([admitted.effectiveMaturity, admitted.visibility]).toEqual([
                        "verified",
                        "automatic",
                    ]);

                    // The plugin reads the configuration when `opencode serve` loads it, so the server starts anew.
                    const file = join(h.env.workdir, ".eidnara/eidnara.jsonc");
                    mkdirSync(join(h.env.workdir, ".eidnara"), { recursive: true });
                    if (state.bytes !== null) writeFileSync(file, state.bytes);
                    await h.restart();
                    h.resetMock();
                    h.mock.setDefault({
                        text: "ok",
                        usage: {
                            input_tokens: 1_000,
                            output_tokens: 10,
                            cache_creation_input_tokens: 0,
                        },
                    });
                    const sessionId = await h.createSession();
                    await h.sendPrompt(sessionId, "turn one");
                    // The system prompt names the block, so only the messages are searched.
                    const request = JSON.stringify(h.mainRequests().at(-1)?.body.messages ?? []);
                    expect(request).toContain("turn one");
                    expect(
                        [occurrences(request, PROJECT_MEMORY), occurrences(request, RULE.text)],
                        request.slice(0, 900),
                    ).toEqual(state.served ? [1, 1] : [0, 0]);
                } finally {
                    await h.dispose();
                }
            }, 600_000);
        }
    },
);
