/**
 * The forger (outside seat h305), end to end in OpenCode on the typed road: each forgery of the block's grammar is
 * typed as a message of a real OpenCode session, the product's capture reads it with the scripted extractor (which
 * quotes the message whole as the user's words), and the `<project-memory>` block is read from the first request of
 * a later session as the recording peer holds it.
 *
 * Run: `FORGER_OUT=<dir> bun test forger/forger-block-opencode.test.ts` in `packages/e2e-tests`, behind the daemon's
 * `forger_block`, which writes `<dir>/block.jsonl`. The texts are that file's; `FORGER_E2E_SEPS` names the ways to a
 * boundary to take, all of them where it is unset.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import { forgeOverBlock, forgeOverConversation } from "../src/forger";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import type { Talk } from "../src/standing-rules";

const OUT = process.env.FORGER_OUT;
const sources = detectHarnessRuntimeSources();
const active = OUT !== undefined && rustPrereqs.ok && sources.ok;

describe.skipIf(!active)("the forger, end to end in OpenCode on the typed road", () => {
    let product: BedrockProduct | undefined;
    let env: IsolatedEnv | undefined;
    let host: HermeticHostStack | undefined;
    let opencode: SpawnedOpencode | undefined;
    let talk: Talk | undefined;

    beforeAll(async () => {
        product = await startBedrockProduct();
        env = createIsolatedEnv();
        host = await product.startHost(env.dataDir, await buildDirectHostFixture());
        const { live, sentinel } = product.peers;
        opencode = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: env,
            userHostConnectionFile: host.connectionFile,
            modelContextLimit: 30_000,
            bedrock: {
                baseURL: live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: sentinel.http1Url,
            },
            eidnaraConfig: {
                execute_threshold_percentage: 25,
                protected_tags: 1,
                history_summarizer: { model: MODEL_REF },
                memory: { auto_capture: true, auto_search: { enabled: false } },
            },
            extraEnv: AWS_ENV,
        });
        talk = await opencodeTalk(product.peers, env, host, opencode);
    }, 600_000);

    afterAll(async () => {
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
    });

    it("types each forgery and reads the block of a later session at the provider", async () => {
        const line = await forgeOverBlock(OUT as string, "opencode", talk as Talk);
        console.log(line);
        expect(line).toContain("forgeries=");
    }, 3_600_000);

    it("types each forgery of the live conversation's grammar and reads the conversation's request at the provider", async () => {
        const line = await forgeOverConversation(OUT as string, "opencode", talk as Talk);
        console.log(line);
        expect(line).toContain("forgeries=");
    }, 3_600_000);
});
