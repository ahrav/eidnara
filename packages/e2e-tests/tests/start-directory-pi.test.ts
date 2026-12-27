import { describe, expect, it } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { DAEMON_CONFIG, MEMORY } from "../src/memory-epoch-binding";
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
import { checkoutWithOptOut, MEMORY_DISABLED } from "../src/start-directory";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const CREATE = { action: "create", content: MEMORY.text, category: MEMORY.category };

/** The memory tool's answer to `create` in a Pi started in the subdirectory of a checkout with its opt-out at `where`. */
async function createFromSubdirectory(where: "." | "sub"): Promise<string> {
    const fixtureBin = await buildDirectHostFixture();
    const env = createPiIsolatedEnv();
    let stack: HermeticHostStack | undefined;
    let h: PiTestHarness | undefined;
    try {
        const start = checkoutWithOptOut(env.workdir, where);
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        stack = await HermeticHostStack.start({ dataDir, fixtureBin, daemonConfig: DAEMON_CONFIG });
        await awaitStore(stack, env.workdir);
        h = await PiTestHarness.create({
            env: { ...env, workdir: start },
            eidnaraConfig: { host: { connection_file: stack.connectionFile } },
        });
        return await runScriptedPiToolCall(h, "eidnara_memory", CREATE);
    } finally {
        try {
            await h?.dispose();
        } finally {
            await stack?.stop();
            rmSync(env.baseDir, { recursive: true, force: true });
        }
    }
}

describe.skipIf(!(rust.ok && pi.ok))("Pi started in a subdirectory of a checkout", () => {
    it("goes by the opt-out at the checkout's root: the memory tool writes nothing into that project", async () => {
        expect(await createFromSubdirectory(".")).toContain(MEMORY_DISABLED);
    }, 600_000);

    it("does not take a file in the subdirectory for the project's: the memory tool writes", async () => {
        expect(createdId(await createFromSubdirectory("sub"))).toMatch(/^mem_/);
    }, 600_000);
});

describe.skipIf((rust.ok && pi.ok) || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "Pi start-directory prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
        });
    },
);
