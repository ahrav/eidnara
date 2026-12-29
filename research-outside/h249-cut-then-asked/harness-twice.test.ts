// harness-twice.test.ts: seat h249's end-to-end run of "the model asks again in a new turn" in the two real harnesses.
// A real Pi (RPC mode) and a real OpenCode, each with the plugin's built bundle from this checkout and the suite's mock
// provider, on the fixture daemon. In each, the scripted model calls `eidnara_memory` create with one text in one turn
// and with the same text in the next turn (the harness gives the second call a new tool-call id). The test prints both
// tool results and the count of live memories of that text in the kernel store, and asserts nothing about which count
// is right: it ran once on the tip's bundle and once on the bundle behind the change, and the requests quote both.
//
// Run from packages/e2e-tests (its bunfig and tsconfig), with the plugin bundles built:
//   bun test /data/tsw/checkout/research-outside/h249-cut-then-asked/harness-twice.test.ts
import { Database } from "bun:sqlite";
import { describe, it } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

const E2E = "/data/tsw/checkout/packages/e2e-tests/src";
const { PiTestHarness } = await import(`${E2E}/pi-harness.ts`);
const { awaitStore } = await import(`${E2E}/pi-runner/rust-fixture.ts`);
const { createPiIsolatedEnv } = await import(`${E2E}/pi-runner/spawn.ts`);
const { RustTestHarness } = await import(`${E2E}/rust-harness.ts`);
const { buildDirectHostFixture, HermeticHostStack } = await import(
    `${E2E}/rust-runner/hermetic-host.ts`
);
const { runScriptedPiToolCall } = await import(`${E2E}/scripted-pi-tool-call.ts`);
const { runScriptedToolCall } = await import(`${E2E}/scripted-tool-call.ts`);

const WORD = "twiceprobezq";
const INPUT = {
    action: "create",
    content: `The ${WORD} bridge closes at noon.`,
    category: "PROJECT_RULES",
};

/** Live memories whose stored text holds the word, read from the kernel store's file without a write. */
function liveRows(dataDir: string): number {
    const store = new Database(join(dataDir, "eidnara/context/kernel/kernel.sqlite"), {
        readonly: true,
    });
    try {
        const row = store
            .query(
                "select count(*) as n from decisions where invalidated_commit_seq is null and cast(decision_payload as text) like ?",
            )
            .get(`%${WORD}%`) as { n: number };
        return row.n;
    } finally {
        store.close();
    }
}

const short = (text: string) => text.replace(/"note":"[^"]*",?/, "").slice(0, 200);

describe("a create asked again in a new turn, in a real harness", () => {
    it("Pi", async () => {
        const env = createPiIsolatedEnv();
        const dataDir = join(env.baseDir, "host");
        mkdirSync(dataDir);
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
        });
        let pi: InstanceType<typeof PiTestHarness> | undefined;
        try {
            await awaitStore(stack, env.workdir);
            pi = await PiTestHarness.create({
                env,
                eidnaraConfig: { host: { connection_file: stack.connectionFile } },
            });
            const first = await runScriptedPiToolCall(pi, "eidnara_memory", INPUT);
            console.log(`H249 pi turn 1: ${short(first)}`);
            console.log(`H249 pi live memories of the text behind turn 1: ${liveRows(dataDir)}`);
            const second = await runScriptedPiToolCall(pi, "eidnara_memory", INPUT);
            console.log(`H249 pi turn 2: ${short(second)}`);
            console.log(`H249 pi live memories of the text behind turn 2: ${liveRows(dataDir)}`);
        } finally {
            await pi?.dispose();
            await stack.stop();
            rmSync(env.baseDir, { recursive: true, force: true });
        }
    }, 600_000);

    it("OpenCode", async () => {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000 },
            async (env: { dataDir: string }) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                }),
        );
        try {
            const sessionId = await h.createSession();
            const ask = async () =>
                (
                    await runScriptedToolCall(h, sessionId, {
                        tool: "eidnara_memory",
                        input: INPUT,
                        prompt: "Record this workspace convention as project memory.",
                    })
                ).resultText as string;
            const first = await ask();
            console.log(`H249 opencode turn 1: ${short(first)}`);
            console.log(
                `H249 opencode live memories of the text behind turn 1: ${liveRows(h.env.dataDir)}`,
            );
            const second = await ask();
            console.log(`H249 opencode turn 2: ${short(second)}`);
            console.log(
                `H249 opencode live memories of the text behind turn 2: ${liveRows(h.env.dataDir)}`,
            );
        } finally {
            await h.dispose();
        }
    }, 600_000);
});
