/**
 * The forger (outside seat h305), end to end in Pi: a real Pi process with the built extension writes each forgery of
 * the search answer's grammar with `eidnara_memory`, then searches for it, and the text of the search's `tool_result`
 * is read as the next request to the mock provider holds it.
 *
 * Run: `FORGER_OUT=<dir> bun test forger/forger-pi.test.ts` in `packages/e2e-tests`, behind the daemon's
 * `forger_block` and the plugin's `forger.test.ts`, which write `<dir>/search.jsonl`. The texts are that file's.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { forgeOverSearch, forgeOverToolResults } from "../src/forger";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";

const OUT = process.env.FORGER_OUT;
const active = OUT !== undefined && detectRustModePrereqs().ok && detectPiPrereqs().ok;

describe.skipIf(!active)("the forger, end to end in Pi", () => {
    let env: PiIsolatedEnv | undefined;
    let stack: HermeticHostStack | undefined;
    let pi: PiTestHarness | undefined;

    beforeAll(async () => {
        env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: { memory: { auto_capture: false } },
        });
        await awaitStore(stack, env.workdir);
        pi = await PiTestHarness.create({
            env,
            eidnaraConfig: { host: { connection_file: stack.connectionFile } },
        });
    }, 600_000);

    afterAll(async () => {
        await pi?.dispose();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
    });

    it("writes each forgery with the memory tool and reads the search's answer at the provider", async () => {
        const line = await forgeOverSearch(OUT as string, "pi", (tool, input) =>
            runScriptedPiToolCall(pi as PiTestHarness, tool, input),
        );
        console.log(line);
        expect(line).toContain("forgeries=");
    }, 3_600_000);

    it("prints and reads each forgery of the conversation's grammar with a tool and reads the result at the provider", async () => {
        const lines = await forgeOverToolResults(
            OUT as string,
            "pi",
            (env as PiIsolatedEnv).workdir,
            (tool, input) => runScriptedPiToolCall(pi as PiTestHarness, tool, input),
            {
                "printed by a command": (file) => ["bash", { command: `cat ${file}` }],
                "read from a file": (file) => ["read", { path: file }],
            },
        );
        console.log(lines);
        expect(lines).toContain("forgeries=");
    }, 3_600_000);
});
