#!/usr/bin/env bun
/**
 * The typed road in OpenCode: a real OpenCode types each text as a message of its own, and the daemon reads it for
 * memory by its own call through OpenCode, which a peer that speaks Bedrock's protocol answers by quoting the whole
 * message as the user's statement. The run writes what the store then holds and the block of a later session's first
 * request, as the peer got it.
 *
 *     bun scripts/frame-table/opencode-typed-run.ts --out <dir> [--only t06,t21]
 *
 * Run it from `packages/e2e-tests` with `TMPDIR` set. Each text carries `o` behind `zq`, as in `harness-run.ts`.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { detectHarnessRuntimeSources } from "../../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../../src/bedrock-peer/opencode-talk";
import { startBedrockProduct } from "../../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../../src/bedrock-peer/scenario";
import { createIsolatedEnv, spawnOpencode } from "../../src/opencode-runner/spawn";
import { buildDirectHostFixture } from "../../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../../src/rust-scenario-support";
import { memoryBlock, requestsFor } from "../../src/standing-rules";
import { FRAME_TEXTS } from "./texts";

const ASK = "Please tidy the harbour ledger headings.";

async function main(): Promise<void> {
    const { values } = parseArgs({
        options: { out: { type: "string" }, only: { type: "string" } },
    });
    if (!values.out) throw new Error("usage: opencode-typed-run.ts --out <dir> [--only ids]");
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    const only = values.only?.split(",");
    const texts = FRAME_TEXTS.filter(({ id }) => !only || only.includes(id)).map(
        ({ id, text }) => ({
            id,
            text: text.replaceAll("-zq", "-zqo"),
        }),
    );
    const sources = detectHarnessRuntimeSources();
    if (!rustPrereqs.ok || !sources.ok) {
        throw new Error(`${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`);
    }
    const product = await startBedrockProduct();
    const env = createIsolatedEnv();
    const host = await product.startHost(env.dataDir, await buildDirectHostFixture());
    const { live, sentinel } = product.peers;
    const opencode = await spawnOpencode({
        mockProviderURL: sentinel.http1Url,
        existingEnv: env,
        userHostConnectionFile: host.connectionFile,
        modelContextLimit: 200_000,
        bedrock: {
            baseURL: live.http1Url,
            region: CREDENTIALS.region,
            model: MODEL,
            anthropicSentinelURL: sentinel.http1Url,
        },
        eidnaraConfig: {
            history_summarizer: { model: MODEL_REF },
            memory: {
                auto_capture: true,
                auto_search: { enabled: false },
                injection_budget_tokens: 20_000,
            },
        },
        extraEnv: AWS_ENV,
    });
    try {
        const talk = await opencodeTalk(product.peers, env, host, opencode);
        talk.peer.captures = texts.map(({ text }) => ({ category: "PROJECT_RULES", quote: text }));
        const sessionId = await talk.open();
        const identity = talk.identity(sessionId);
        for (const { text } of texts) await talk.prompt(text);
        // A drain comes with a turn, so further turns are typed while messages wait.
        let status: Record<string, unknown> = {};
        for (let turn = 0; turn < 40; turn += 1) {
            await Bun.sleep(1_500);
            status = await host.contextRequest(identity, {
                method: "memory.capture.status",
                session_id: sessionId,
            });
            if (status.pending === 0) break;
            await talk.prompt("Thanks.");
        }
        const read = await host.contextRequest(identity, {
            method: "kernel.read",
            session_id: sessionId,
            project_root: identity.project_root,
            surface: "explicit_search",
            gated: false,
        });
        writeFileSync(join(out, "rows.json"), `${JSON.stringify(read.rows ?? read)}\n`);
        await talk.open();
        await talk.prompt(ASK);
        const first = requestsFor(talk.peer, ASK).at(0);
        writeFileSync(
            join(out, "later.json"),
            `${JSON.stringify({ status, block: first ? memoryBlock(first) : null })}\n`,
        );
        console.log(JSON.stringify(status));
    } finally {
        await opencode.kill().catch(() => undefined);
        await host.stop().catch(() => undefined);
        await product.stop();
    }
}

if (import.meta.main) {
    await main();
    process.exit(0);
}
