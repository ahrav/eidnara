// harness-cancel.test.ts: seat h249's run of "cancelled halfway, then asked again" with the cancel key of each real
// harness. A real Pi (RPC mode) and a real OpenCode with the plugin's built bundle, the suite's mock provider, the
// fixture daemon. Turn 1: the scripted model calls `eidnara_memory` create; as the provider hands the call out, the
// daemon is stopped (SIGSTOP), so the tool's request waits; 1.5 s later the harness's own cancel is sent (Pi's RPC
// command `abort`, OpenCode's `session.abort`); the daemon goes on (SIGCONT) once the turn has ended. Turn 2: the model
// asks again with the same text. Printed: live memories of the text at each step, what turn 2's request to the model
// holds of the cancelled call, and turn 2's tool result. The test asserts nothing; the requests quote what it printed.
//
//   cd packages/e2e-tests && bun test /data/tsw/checkout/research-outside/h249-cut-then-asked/harness-cancel.test.ts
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
const { runScriptedToolCall, publishedToolName, DEFAULT_SCRIPTED_TOOL_USAGE } = await import(
    `${E2E}/scripted-tool-call.ts`
);

const WORD = "cancelprobezq";
const INPUT = {
    action: "create",
    content: `The ${WORD} bridge closes at noon.`,
    category: "PROJECT_RULES",
};
const WARM = { action: "create", content: "The warm bridge opens at dawn.", category: "PROJECT_RULES" };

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

const short = (text: string) => text.replace(/"note":"[^"]*",?/, "").slice(0, 220);
const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms));

/** What the requests that the mock provider saw hold of the cancelled call: each text near its call id, cut short. */
function toldOf(requests: Array<{ body: unknown }>, callId: string): string[] {
    const found = new Set<string>();
    for (const { body } of requests) {
        const text = JSON.stringify(body);
        let at = text.indexOf(callId);
        while (at >= 0) {
            const piece = text.slice(at, at + 420);
            if (piece.includes("tool_result")) found.add(piece.slice(0, 420));
            at = text.indexOf(callId, at + 1);
        }
    }
    return [...found];
}

/** Scripts the mock so that its next answer hands out one create under `callId` and stops the daemon as it does. */
function scriptCancelledCall(
    mock: { reset(): void; addMatcher(m: (body: unknown) => unknown): void; setDefault(d: unknown): void },
    callId: string,
    pause: () => Promise<void>,
): { handedOut: () => boolean } {
    let published = false;
    mock.reset();
    mock.addMatcher((body: unknown) => {
        if (published) return null;
        const name = publishedToolName(body, "eidnara_memory");
        if (!name) return null;
        published = true;
        void pause();
        return {
            content: [{ type: "tool_use", id: callId, name, input: INPUT }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    return { handedOut: () => published };
}

describe("the cancel key of a real harness on a create, then the same create again", () => {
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
            await runScriptedPiToolCall(pi, "eidnara_memory", WARM);
            const callId = "toolu_h249_cancelled_pi";
            const script = scriptCancelledCall(pi.mock, callId, () => stack.pauseHost());
            const ended = pi.rpc.waitForEvent((event: { type: string }) => event.type === "agent_end", {
                timeoutMs: 120_000,
                label: "agent_end",
            });
            const started = Date.now();
            await pi.rpc.sendCommand(
                "prompt",
                { message: "Run eidnara_memory." },
                { timeoutMs: 60_000, label: "prompt response" },
            );
            while (!script.handedOut()) await sleep(20);
            await sleep(1_500);
            console.log(`H249 pi: live memories while the call waits on the stopped daemon: ${liveRows(dataDir)}`);
            const abort = await pi.rpc.sendCommand("abort", {}, { timeoutMs: 30_000, label: "abort" });
            console.log(`H249 pi: abort answered ${JSON.stringify(abort).slice(0, 160)}`);
            const settled = await Promise.race([ended.then(() => "agent_end"), sleep(20_000).then(() => "no agent_end in 20 s")]);
            console.log(`H249 pi: ${settled} ${Date.now() - started} ms after the prompt; daemon still stopped; live memories: ${liveRows(dataDir)}`);
            await stack.resumeHost();
            await sleep(2_000);
            console.log(`H249 pi: live memories 2 s behind the daemon's SIGCONT: ${liveRows(dataDir)}`);
            const second = await runScriptedPiToolCall(pi, "eidnara_memory", INPUT);
            for (const piece of toldOf(pi.mock.requests(), callId))
                console.log(`H249 pi: turn 2's request holds of the cancelled call: ${piece}`);
            console.log(`H249 pi turn 2: ${short(second)}`);
            console.log(`H249 pi: live memories behind turn 2: ${liveRows(dataDir)}`);
        } finally {
            await stack.resumeHost().catch(() => undefined);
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
            const dataDir = h.env.dataDir as string;
            const sessionId = await h.createSession();
            await runScriptedToolCall(h, sessionId, {
                tool: "eidnara_memory",
                input: WARM,
                prompt: "Record this workspace convention as project memory.",
            });
            const callId = "toolu_h249_cancelled_oc";
            h.resetMock();
            const script = scriptCancelledCall(h.mock, callId, () => h.host.pauseHost());
            const started = Date.now();
            const turn = h.client.session
                .prompt({
                    path: { id: sessionId },
                    body: {
                        model: { providerID: "mock-anthropic", modelID: h.modelId },
                        parts: [{ type: "text", text: "Record this workspace convention as project memory." }],
                    },
                })
                .then(
                    () => "the prompt returned",
                    (error: unknown) => `the prompt threw ${String(error).slice(0, 120)}`,
                );
            while (!script.handedOut()) await sleep(20);
            await sleep(1_500);
            console.log(`H249 opencode: live memories while the call waits on the stopped daemon: ${liveRows(dataDir)}`);
            const abort = await h.client.session.abort({ path: { id: sessionId } });
            console.log(`H249 opencode: session.abort answered ${JSON.stringify(abort?.data ?? abort?.error ?? null).slice(0, 160)}`);
            const settled = await Promise.race([turn, sleep(20_000).then(() => "the prompt had not returned in 20 s")]);
            console.log(`H249 opencode: ${settled} ${Date.now() - started} ms after the prompt; daemon still stopped; live memories: ${liveRows(dataDir)}`);
            await h.host.resumeHost();
            await sleep(2_000);
            console.log(`H249 opencode: live memories 2 s behind the daemon's SIGCONT: ${liveRows(dataDir)}`);
            const second = await runScriptedToolCall(h, sessionId, {
                tool: "eidnara_memory",
                input: INPUT,
                prompt: "Record this workspace convention as project memory.",
            });
            for (const piece of toldOf(h.mock.requests(), callId))
                console.log(`H249 opencode: turn 2's request holds of the cancelled call: ${piece}`);
            console.log(`H249 opencode turn 2: ${short(second.resultText as string)}`);
            console.log(`H249 opencode: live memories behind turn 2: ${liveRows(dataDir)}`);
        } finally {
            await h.host.resumeHost().catch(() => undefined);
            await h.dispose();
        }
    }, 600_000);
});
