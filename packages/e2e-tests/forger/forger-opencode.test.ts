/**
 * The forger (outside seat h305), end to end in OpenCode: a real `opencode serve` with the built plugin writes each
 * forgery of the search answer's grammar with `eidnara_memory`, then searches for it, and the text of the search's
 * `tool_result` is read as the next request to the mock provider holds it.
 *
 * Run: `FORGER_OUT=<dir> bun test forger/forger-opencode.test.ts` in `packages/e2e-tests`, behind the daemon's
 * `forger_block` and the plugin's `forger.test.ts`, which write `<dir>/search.jsonl`. The texts are that file's.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { forgeOverSearch } from "../src/forger";
import { RustTestHarness } from "../src/rust-harness";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const OUT = process.env.FORGER_OUT;
const active = OUT !== undefined && RustTestHarness.detectPrereqs().ok;

describe.skipIf(!active)("the forger, end to end in OpenCode", () => {
    let h: RustTestHarness | undefined;

    beforeAll(async () => {
        h = await RustTestHarness.create({ modelContextLimit: 100_000 });
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    it("writes each forgery with the memory tool and reads the search's answer at the provider", async () => {
        const harness = h as RustTestHarness;
        const session = await harness.createSession();
        const line = await forgeOverSearch(OUT as string, "opencode", async (tool, input) => {
            const call = await runScriptedToolCall(harness, session, {
                tool,
                input,
                prompt: `Run ${tool}.`,
            });
            return call.resultText;
        });
        console.log(line);
        expect(line).toContain("forgeries=");
    }, 3_600_000);
});
