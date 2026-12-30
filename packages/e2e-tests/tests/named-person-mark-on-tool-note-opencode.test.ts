/**
 * Outside seat h383 (use, usability): a mark that a named person types in OpenCode on a memory of the project's which
 * the memory tool wrote. It stands on the seat's own branch and belongs to no pull request.
 *
 * The README's Configuration says of a session that names a person: "a mark on one of the project's says before you
 * confirm that it holds for all of them". Here the agent of a real OpenCode session, under `principal` bob, writes a
 * note for the project with `eidnara_memory` (`forProject: true`), and `opencode run --command eidnara-memory-mark`
 * marks it stale with no `--yes`. A mark on a rule of the block answers `Confirmation Needed` there
 * (`command-run-opencode.test.ts`); the expectation here is the same answer, with the sentence on whom the mark reaches.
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
const NOTE = "The release branch of the heron service is named cut-monthly.";
const REACH =
    'This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.';

describe.skipIf(!prereqs.ok)(
    "a named person's mark on a note of the project's, in OpenCode",
    () => {
        let h: RustTestHarness<HermeticHostStack>;

        /** One `opencode run --command eidnara-memory-mark -- <words>` of the installed OpenCode; what it printed behind `Error:`. */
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

        beforeAll(async () => {
            h = await RustTestHarness.createWithHost(
                {
                    mockDefault: { text: "Done." },
                    eidnaraConfig: {
                        principal: "bob",
                        history_summarizer: { model: "fixture/deterministic" },
                    },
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

        it("asks before it writes, and says in the answer that the mark holds for every session of the project", async () => {
            const { resultText } = await runScriptedToolCall(h, await h.createSession(), {
                tool: "eidnara_memory",
                input: { action: "create", content: NOTE, category: "NAMING", forProject: true },
                prompt: "Record this for the whole project.",
            });
            expect(resultText).toContain('"note":"Kept for the project and stored for search');
            const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(resultText)?.[1] ?? "";
            expect(id, resultText).not.toBe("");
            h.resetMock();

            const list = await mark();
            expect(list).toContain(
                'This session reads as "bob": 0 of them are kept under that name',
            );
            expect(list).toContain(`- ${id}\n`);
            expect(list).toContain(`the project's: ${NOTE}`);
            expect(list).toContain("You confirm it first");

            const asked = await mark("mark_stale", id);
            // The README: "a mark on one of the project's says before you confirm that it holds for all of them".
            expect(asked.slice(asked.indexOf("Error: "))).toStartWith(
                "Error: Eidnara Memory: Confirmation Needed\n",
            );
            expect(asked).toContain(REACH);
        }, 300_000);
    },
);
