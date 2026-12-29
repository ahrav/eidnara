import { describe, expect, it } from "bun:test";
import { DAEMON_CONFIG, MEMORY } from "../src/memory-epoch-binding";
import { createdId } from "../src/memory-tool-results";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";
import { checkoutWithOptOut, MEMORY_DISABLED } from "../src/start-directory";

const prereqs = RustTestHarness.detectPrereqs();
const CREATE = { action: "create", content: MEMORY.text, category: MEMORY.category };

/** The memory tool's answer to `create` in a new session in the subdirectory of a checkout with its opt-out at `where`. */
async function createFromSubdirectory(where: "." | "sub"): Promise<string> {
    const h = await RustTestHarness.createWithHost({ modelContextLimit: 200_000 }, async (env) =>
        HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            daemonConfig: DAEMON_CONFIG,
        }),
    );
    try {
        await awaitStore(h.host, h.env.workdir);
        const start = checkoutWithOptOut(h.env.workdir, where);
        const call = await runScriptedToolCall(h, await h.createSession(start), {
            tool: "eidnara_memory",
            input: CREATE,
            prompt: "Record this workspace convention as project memory.",
        });
        return call.resultText;
    } finally {
        await h.dispose();
    }
}

describe.skipIf(!prereqs.ok)("OpenCode session in a subdirectory of a checkout", () => {
    it("goes by the opt-out at the checkout's root: the memory tool writes nothing into that project", async () => {
        expect(await createFromSubdirectory(".")).toContain(MEMORY_DISABLED);
    }, 600_000);

    it("does not take a file in the subdirectory for the project's: the memory tool writes", async () => {
        expect(createdId(await createFromSubdirectory("sub"))).toMatch(/^mem_/);
    }, 600_000);
});
