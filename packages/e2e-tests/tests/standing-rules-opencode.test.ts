/**
 * A rule that the user typed in one OpenCode session, in the requests of a later one: in the first, and in those
 * behind a fold. It goes the way of OpenCode's own plugin from the typed message on. No recorded session of the
 * replay runs in OpenCode, so a rule that is lost there alone changes no count of it.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, REQUIRED } from "../src/bedrock-peer/scenario";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    ASKED,
    CORRECTED,
    CORRECTION,
    changedRules,
    correctedSession,
    foldHeading,
    type LaterSession,
    laterSession,
    memoryBlock,
    RULE,
    RULES,
    shownAs,
    standingRules,
    state,
} from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && sources.ok;

describe.skipIf(!active)("a rule that the user stated once, in a later OpenCode session", () => {
    let product: BedrockProduct | undefined;
    let env: IsolatedEnv | undefined;
    let host: HermeticHostStack | undefined;
    let opencode: SpawnedOpencode | undefined;
    let stored: Map<string, unknown>;
    let later: LaterSession;
    let corrected: Awaited<ReturnType<typeof correctedSession>>;

    // What fails here was not read, and says nothing of the rule.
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
        const talk = await opencodeTalk(product.peers, env, host, opencode);
        stored = await state(talk, RULES);
        later = await laterSession(talk);
        corrected = await correctedSession(talk);
    }, 1_500_000);

    afterAll(async () => {
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
    });

    it("is memory's as the user's own statement, and the sentence behind a question is for the search alone", () => {
        expect(stored.get(shownAs(RULE))).toBe("visible");
        expect(stored.get(shownAs(ASKED))).toBe("labeled");
    });

    it("stands in the first request", () => {
        expect(standingRules(later.first)).toContain(shownAs(RULE));
        expect(memoryBlock(later.first)).not.toContain(ASKED.quote);
    });

    it("stands in each request behind a fold", () => {
        for (const request of later.behindFold)
            expect(standingRules(request)).toContain(shownAs(RULE));
    });

    it("is told of a correction that was made in another session, behind the fold that took the rule's message", () => {
        const { folded, told } = corrected;
        expect(standingRules(folded)).toContain(shownAs(CORRECTED));
        expect(changedRules(folded)).toEqual([]);
        for (const request of told) {
            expect(foldHeading(request)).toBeDefined();
            expect(standingRules(request)).not.toContain(shownAs(CORRECTED));
            expect(standingRules(request)).toContain(shownAs(CORRECTION));
            expect(changedRules(request)).toEqual([
                expect.stringMatching(
                    /^mem_\w+: replaced by mem_\w+; the new rule: "User stated: Name every log file with the prefix kx43\."$/,
                ),
            ]);
        }
    });
});

describe.skipIf(active || !REQUIRED)("standing rules in OpenCode: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`).toBe(
            true,
        );
    });
});
