/**
 * An outside seat's failing test (h468, use, usability), on a branch of its own that no ticket lands.
 *
 * An OpenCode session states a rule and is not folded. The user corrects the rule in another session and goes on in the
 * first one, as `opencode -c` does. The next request of that session holds the correction in its block and, behind the
 * block, the user's own message with the old rule. `standing-rules-opencode.test.ts` holds that a session whose message
 * a fold took is told of the correction; this file asks the same of a session whose message still stands.
 *
 * The second case fails at the default branch's `77cc66a206`: the block has no line of the change.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    CORRECTED,
    CORRECTION,
    changedRules,
    goneOnWith,
    shownAs,
    standingRules,
} from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && sources.ok;

describe.skipIf(!active)(
    "an OpenCode session that stated a rule, goes on, and was not folded",
    () => {
        let product: BedrockProduct | undefined;
        let env: IsolatedEnv | undefined;
        let host: HermeticHostStack | undefined;
        let opencode: SpawnedOpencode | undefined;
        let request: CapturedBedrockRequest;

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
            request = await goneOnWith(await opencodeTalk(product.peers, env, host, opencode));
        }, 600_000);

        afterAll(async () => {
            await opencode?.kill().catch(() => undefined);
            await host?.stop().catch(() => undefined);
            await product?.stop();
        });

        it("holds the correction in its block, and the user's message with the old rule behind the block", () => {
            expect(standingRules(request)).toContain(shownAs(CORRECTION));
            expect(standingRules(request)).not.toContain(shownAs(CORRECTED));
            const messages = request.request?.messages ?? "";
            const block = messages.lastIndexOf("</project-memory>");
            expect(block).toBeGreaterThan(-1);
            expect(messages.indexOf(CORRECTED.typed, block)).toBeGreaterThan(block);
        });

        it("is told of the correction that was made in another session", () => {
            expect(changedRules(request)).not.toEqual([]);
        });
    },
);
