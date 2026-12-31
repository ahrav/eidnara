/**
 * Outside seat h383 (use, usability): the words of a note that the person rejected, written again by the agent's
 * memory tool. It stands on the seat's own branch and belongs to no pull request.
 *
 * The README says of `explicit_reject`: "a memory stored for search alone is only hidden, and the same words are
 * normally kept out when the agent reports them again". A note that the agent wrote with `eidnara_memory` is stored
 * for search alone. Here the agent of a real OpenCode session writes one, `opencode run --command eidnara-memory-mark`
 * rejects it with `--yes`, and the agent of a second session writes the same words again. The expectation is the
 * sentence as a person reads it: the words are kept out, so the list holds no memory behind the second write.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { openCodeChildEnv, stopChild } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

/** Far more than a start of OpenCode and one answer of the daemon take. */
const ENDS_WITHIN_MS = 60_000;
const NOTE = "The kowari cache is flushed every night at two.";

describe.skipIf(!prereqs.ok)(
    "the words of a rejected note of the memory tool's, in OpenCode",
    () => {
        let h: RustTestHarness<HermeticHostStack>;

        /** One `opencode run --command eidnara-memory-mark -- <words>` of the installed OpenCode; what it printed on standard error. */
        async function mark(...words: string[]): Promise<string> {
            const child = spawn(
                "opencode",
                [
                    "run",
                    "--command",
                    "eidnara-memory-mark",
                    ...(words.length ? ["--", ...words] : []),
                ],
                {
                    cwd: h.env.workdir,
                    env: openCodeChildEnv(h.env, {
                        fixtureKey: true,
                        extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: h.env.workdir },
                    }),
                    stdio: ["ignore", "pipe", "pipe"],
                },
            );
            let stderr = "";
            child.stderr.on("data", (chunk) => {
                stderr += String(chunk);
            });
            child.stdout.resume();
            const exited = new Promise<boolean>((resolve) => {
                child.once("exit", () => resolve(true));
                child.once("error", () => resolve(false));
            });
            const ended = await Promise.race([exited, Bun.sleep(ENDS_WITHIN_MS).then(() => false)]);
            await stopChild(child);
            await Bun.sleep(100);
            child.stdout.destroy();
            child.stderr.destroy();
            expect(ended, stderr).toBe(true);
            return Bun.stripANSI(stderr);
        }

        /** The agent of a new session writes `NOTE` with the memory tool; the tool's answer. */
        async function written(prompt: string): Promise<string> {
            const { resultText } = await runScriptedToolCall(h, await h.createSession(), {
                tool: "eidnara_memory",
                input: { action: "create", content: NOTE, category: "CONFIG_VALUES" },
                prompt,
            });
            h.resetMock();
            return resultText;
        }

        beforeAll(async () => {
            h = await RustTestHarness.createWithHost(
                {
                    mockDefault: { text: "Done." },
                    eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" } },
                },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        startTimeoutMs: 120_000,
                    }),
            );
        }, 600_000);

        afterAll(async () => {
            await h?.dispose();
        });

        it("are kept out when the agent writes them again", async () => {
            const first = await written("Record this setting.");
            expect(first).toContain('"outcome":"applied"');
            const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(first)?.[1] ?? "";
            expect(id, first).not.toBe("");

            const rejected = await mark("explicit_reject", id, "--yes");
            expect(rejected).toContain("Error: Eidnara Memory: Applied\n");
            expect(rejected).toContain("explicit_reject: you do not want it.");
            expect(await mark()).toContain("has no memory to list");

            const second = await written("Record this setting once more.");
            const list = await mark();
            // The README: "the same words are normally kept out when the agent reports them again".
            expect({ second, list }).toEqual({
                second: expect.not.stringContaining('"outcome":"applied"'),
                list: expect.stringContaining("has no memory to list"),
            });
        }, 300_000);
    },
);
