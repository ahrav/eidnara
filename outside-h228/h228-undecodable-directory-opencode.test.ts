/**
 * The outside seat h228's driver, no part of the product: an OpenCode session whose directory is the spelling that a
 * client started in a checkout of an undecodable name sends (each byte that is no UTF-8 as U+FFFD), on the tree's own
 * end-to-end stack: `opencode serve`, the built plugin, the direct-host fixture and the scripted provider. Two
 * checkouts stand, `M\xfcller` and `M\xf6ller`; a client in either sends the one spelling `M\uFFFDller`, at which no
 * directory stands. It prints one line a step, `H228-E2E`, appends it to the file that `H228_E2E_OUT` names, and
 * asserts nothing of an answer.
 *
 * Run, from `packages/e2e-tests`, with the plugins built and Node.js 24 first on `PATH`:
 *   cp ../../outside-h228/h228-undecodable-directory-opencode.test.ts tests/
 *   H228_E2E_OUT=/path/e2e.txt bun test tests/h228-undecodable-directory-opencode.test.ts --timeout 900000
 */
import { expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { join } from "node:path";

import { DAEMON_CONFIG } from "../src/memory-epoch-binding";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const OUT = process.env.H228_E2E_OUT;
const LABEL = process.env.H228_E2E_LABEL ?? "build";

function say(line: string) {
    console.log(`H228-E2E [${LABEL}] ${line}`);
    if (OUT) appendFileSync(OUT, `[${LABEL}] ${line}\n`);
}

it("an OpenCode session at the spelling that two checkouts of undecodable names share", async () => {
    expect(RustTestHarness.detectPrereqs().ok).toBe(true);
    const h = await RustTestHarness.createWithHost({ modelContextLimit: 200_000 }, async (env) =>
        HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            daemonConfig: DAEMON_CONFIG,
        }),
    );
    try {
        await awaitStore(h.host, h.env.workdir);
        const made = spawnSync(
            "sh",
            ["-c", 'for name in "M\\374ller" "M\\366ller"; do mkdir -p "$(printf "$name")/.git" || exit 1; done; ls | od -c | head -4'],
            { cwd: h.env.workdir, encoding: "utf8" },
        );
        say(`OpenCode: the two checkouts, as od shows their names: ${made.stdout.replace(/\s+/g, " ").trim()}`);
        const spelling = join(h.env.workdir, "M\uFFFDller");
        let objectId = "mem_00000000000000000000000000000000";
        const step = async (who: string, input: Record<string, unknown>) => {
            try {
                const call = await runScriptedToolCall(h, await h.createSession(spelling), {
                    tool: "eidnara_memory",
                    input,
                    prompt: "Record this workspace convention as project memory.",
                });
                objectId = /"objectId":"(mem_[0-9a-f]{32})"/.exec(call.resultText)?.[1] ?? objectId;
                say(`OpenCode session as a client in ${who} names it, eidnara_memory ${input.action}: holds the sentence: ${call.resultText.includes("qlossylume")}; the answer: ${call.resultText.replace(/\s+/g, " ").slice(0, 300)}`);
            } catch (error) {
                say(`OpenCode session as a client in ${who} names it, eidnara_memory ${input.action}: not served: ${String((error as Error).message).replace(/\s+/g, " ").slice(0, 330)}`);
            }
        };
        await step("M\\xfcller", { action: "create", content: "The qlossylume kiln is fired on Tuesdays.", category: "PROJECT_RULES" });
        await step("M\\xf6ller", { action: "get", objectIds: [objectId] });
    } finally {
        await h.dispose();
    }
}, 900_000);
