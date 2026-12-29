// Seat h264's walk of a message that a memory cites. Run from packages/e2e-tests:
//   H264_CAPTURE=0|1 XDG_CACHE_HOME=<scratch> bun test ../../outside/h264/rig/walk-cited.test.ts --timeout 900000
// After tests/standing-rules-opencode.test.ts: OpenCode on the repository's Bedrock peer, whose scripted extractor
// quotes one sentence of what the user typed. The user types two sentences in one message: a rule (the word Q) and a
// remainder that the extractor does not quote (the word S). Once the message is read for memory the daemon is
// stopped and the snapshot is scanned: where does the remainder of the cited message stand, with source capture off
// (H264_CAPTURE=0) and on?
import { expect, it } from "bun:test";
import { existsSync, rmSync } from "node:fs";
import { join } from "node:path";

import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "../../../packages/e2e-tests/src/bedrock-peer/harness-runtime.ts";
import { opencodeTalk } from "../../../packages/e2e-tests/src/bedrock-peer/opencode-talk.ts";
import { startBedrockProduct } from "../../../packages/e2e-tests/src/bedrock-peer/product.ts";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../../../packages/e2e-tests/src/bedrock-peer/scenario.ts";
import { createIsolatedEnv, spawnOpencode } from "../../../packages/e2e-tests/src/opencode-runner/spawn.ts";
import { buildDirectHostFixture, HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { type Rule, state } from "../../../packages/e2e-tests/src/standing-rules.ts";
import { record, snapshot } from "./lib.ts";
import { citedText } from "./markers.ts";

const capture = process.env.H264_CAPTURE === "1";
const name = capture ? "oc-cited-on" : "oc-cited-off";

it(`reads a typed message for memory and looks for the rest of it (${name})`, async () => {
    const text = citedText();
    const rule: Rule = {
        typed: `Name every temporary file with the prefix ${text.q}. The harbor chart of this project is filed under ${text.s} in the old cabinet.`,
        quote: `Name every temporary file with the prefix ${text.q}.`,
        stated: `Name every temporary file with the prefix ${text.q}.`,
    };
    let runtime = "";
    const product = await startBedrockProduct((dir, peers) => {
        const detected = detectHarnessRuntimeSources();
        if (!detected.ok) throw new Error(detected.reason);
        runtime = writeHarnessRuntime({
            dir,
            sources: detected.sources,
            piInstall: ensurePiInstall(),
            opencodeBaseUrl: peers.closure.http1Url,
            piBaseUrl: peers.closure.h2Url,
            anthropicSentinelUrl: peers.sentinel.http1Url,
            credentials: CREDENTIALS,
        });
        return runtime;
    });
    const env = createIsolatedEnv();
    const base = join(env.dataDir, "..");
    const config = { memory: { enabled: true, auto_capture: true, auto_search: { enabled: false } }, source_capture: { enabled: capture } };
    const host = await HermeticHostStack.start({
        dataDir: env.dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 180_000,
        harnessRuntime: runtime,
        credentialSource: AWS_ENV,
        daemonConfig: { history_summarizer: { module_model: MODEL_REF }, ...config },
    });
    const { live, sentinel } = product.peers;
    const opencode = await spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 200_000,
        bedrock: { baseURL: live.http1Url, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: sentinel.http1Url },
        eidnaraConfig: { history_summarizer: { model: MODEL_REF }, ...config },
        extraEnv: AWS_ENV,
    });
    const facts: Record<string, unknown> = { name, capture, typed: rule.typed, quote: rule.quote };
    try {
        const talk = await opencodeTalk(product.peers, env, host, opencode);
        const stored = await state(talk, [rule]);
        facts.stored = [...stored.entries()];
        await talk.prompt("One more turn, so that the first message has passed a pass behind its capture.");
        await host.settledSourceCapture();
        facts.descriptors = await host.liveSourceDescriptors();
        facts.counters = await host.settledSourceCapture();
        await host.terminateHost();
        snapshot(name, "snap1", base);
        facts.hostLogTail = host.hostLog().slice(-3_000);
    } finally {
        record(name, "facts.json", facts);
        record(name, "texts.json", [{ ...text, body: undefined }]);
        await opencode.kill().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop();
        if (existsSync(base) && process.env.H264_KEEP !== "1") rmSync(base, { recursive: true, force: true });
    }
    expect(Object.keys(facts).length).toBeGreaterThan(3);
}, 900_000);
