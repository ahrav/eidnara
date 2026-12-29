/**
 * The outside seat h228's driver, no part of the product: two Pi processes, each started in a checkout whose name is
 * no UTF-8 (Müller and Möller as Latin-1 writes them), on the tree's own end-to-end stack: the direct-host fixture,
 * the built Pi extension, Pi's own CLI in RPC mode and the scripted provider. The first Pi's memory tool creates one
 * memory; the second Pi's memory tool lists. It prints one line a step, `H228-E2E`, appends it to the file that
 * `H228_E2E_OUT` names, and asserts nothing of an answer.
 *
 * Run, from `packages/e2e-tests`, with the plugins built and Node.js 24 first on `PATH`:
 *   cp ../../outside-h228/h228-undecodable-directory-pi.test.ts tests/
 *   H228_E2E_OUT=/path/e2e.txt bun test tests/h228-undecodable-directory-pi.test.ts --timeout 900000
 */
import { expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { DAEMON_CONFIG } from "../src/memory-epoch-binding";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, PI_CLI } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, detectRustModePrereqs, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";

const OUT = process.env.H228_E2E_OUT;
const LABEL = process.env.H228_E2E_LABEL ?? "build";
const WRAPPER = join(import.meta.dir, "../../../outside-h228/in-directory.mjs");
const SENTENCE = "The qlossylume kiln is fired on Tuesdays.";

function say(line: string) {
    console.log(`H228-E2E [${LABEL}] ${line}`);
    if (OUT) appendFileSync(OUT, `[${LABEL}] ${line}\n`);
}

it("a memory that Pi creates in one checkout of an undecodable name, and what Pi lists in the other", async () => {
    const rust = detectRustModePrereqs();
    const pi = detectPiPrereqs();
    expect(`${rust.skipReason ?? ""}${pi.skipReason ?? ""}`).toBe("");
    const fixtureBin = await buildDirectHostFixture();
    const env = createPiIsolatedEnv();
    let stack: HermeticHostStack | undefined;
    try {
        const made = spawnSync(
            "sh",
            ["-c", 'for name in "M\\374ller" "M\\366ller"; do mkdir -p "$(printf "$name")/.git" || exit 1; done; ls | od -c | head -4'],
            { cwd: env.workdir, encoding: "utf8" },
        );
        say(`the two checkouts, as od shows their names: ${made.stdout.replace(/\s+/g, " ").trim()}`);
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        stack = await HermeticHostStack.start({ dataDir, fixtureBin, daemonConfig: DAEMON_CONFIG });
        await awaitStore(stack, env.workdir);
        const connection = stack.connectionFile;
        const piIn = async (octal: string, input: Record<string, unknown>) => {
            const harness = await PiTestHarness.create({
                env,
                eidnaraConfig: { host: { connection_file: connection } },
                command: WRAPPER,
                extraEnv: { H228_DIR_OCTAL: octal, H228_PI_CLI: PI_CLI as string },
            });
            try {
                return await runScriptedPiToolCall(harness, "eidnara_memory", input);
            } finally {
                await harness.dispose();
            }
        };
        let objectId = "mem_00000000000000000000000000000000";
        const attempt = async (where: string, octal: string, input: Record<string, unknown>) => {
            try {
                const answer = await piIn(octal, input);
                objectId = /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1] ?? objectId;
                say(`Pi in ${where}, eidnara_memory ${input.action}: holds the sentence: ${answer.includes("qlossylume")}; the answer: ${answer.replace(/\s+/g, " ").slice(0, 300)}`);
            } catch (error) {
                say(`Pi in ${where}, eidnara_memory ${input.action}: Pi did not serve the call: ${String((error as Error).message).replace(/\s+/g, " ").slice(0, 330)}`);
            }
        };
        const create = { action: "create", content: SENTENCE, category: "PROJECT_RULES" };
        if (process.env.H228_E2E_CASE === "twin") {
            // A third checkout, really named with U+FFFD where the first has its byte that is no UTF-8.
            mkdirSync(join(env.workdir, "M\uFFFDller", ".git"), { recursive: true });
            await attempt("M\\xfcller, beside a checkout really named M\\uFFFDller", "M\\374ller", create);
            await attempt("the checkout really named M\\uFFFDller", "M\\357\\277\\275ller", { action: "get", objectIds: [objectId] });
            await attempt("M\\xfcller again", "M\\374ller", { action: "get", objectIds: [objectId] });
        } else {
            await attempt("M\\xfcller", "M\\374ller", create);
            await attempt("M\\xf6ller", "M\\366ller", { action: "get", objectIds: [objectId] });
        }
    } finally {
        await stack?.stop();
        rmSync(env.baseDir, { recursive: true, force: true });
    }
}, 900_000);
