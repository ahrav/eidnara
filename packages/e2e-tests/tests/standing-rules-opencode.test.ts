/**
 * A rule that the user typed in one OpenCode session, in the requests of a later one: in the first, and in those
 * behind a fold. It goes the way of OpenCode's own plugin from the typed message on. No recorded session of the
 * replay runs in OpenCode, so a rule that is lost there alone changes no count of it.
 *
 * A session with `eidnara_reduce` turned off in OpenCode's configuration is asked the same: it is summarized all the
 * same.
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
    correctionLine,
    dropsIn,
    EIDNARA_REDUCE,
    foldHeading,
    type LaterSession,
    laterSession,
    memoryBlock,
    RULE,
    RULES,
    shownAs,
    standingRules,
    state,
    type Talk,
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

    /** Starts OpenCode anew, with `openCodeConfigExtra` in its own configuration. */
    async function start(openCodeConfigExtra: Record<string, unknown> = {}): Promise<Talk> {
        if (!product || !env || !host) throw new Error("no daemon runs");
        await opencode?.kill();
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
            openCodeConfigExtra,
        });
        return opencodeTalk(product.peers, env, host, opencode);
    }

    // What fails here was not read, and says nothing of the rule.
    beforeAll(async () => {
        product = await startBedrockProduct();
        env = createIsolatedEnv();
        host = await product.startHost(env.dataDir, await buildDirectHostFixture());
        const talk = await start();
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
            const line = correctionLine(folded, request);
            expect(line).toMatch(/^(mem_\w+): replaced by (?!\1;)mem_\w+;/);
            expect(changedRules(request)).toEqual([line]);
        }
    });

    // OpenCode hands the plugin's `config` hook that entry, and the plugin takes the tool as absent from then on. The
    // daemon's a_folding_session_without_the_reduce_tool_renders_no_advice_to_reduce holds the results of tools.
    it("is summarized with neither the reduce tool nor a tag where OpenCode's configuration turns the tool off", async () => {
        const TAG = /§\d+§/;
        // The peer sees each where it is: the tool, a tag in a message, and the tag that the guidance on the tool shows.
        expect(dropsIn(later.requests)).toEqual({ tool: true, tag: true });
        expect(later.requests.some(({ request }) => TAG.test(request?.system ?? ""))).toBe(true);
        const talk = await start({ tools: { [EIDNARA_REDUCE]: false } });
        // It throws where fewer than two requests use a summary.
        const { requests } = await laterSession(talk);
        expect(dropsIn(requests)).toEqual({ tool: false, tag: false });
        for (const request of requests) {
            expect(request.toolNames).toContain("eidnara_search");
            // The guidance of a session without the tool came, and it shows no tag.
            expect(request.request?.system).toContain("## Eidnara");
            expect(request.request?.system).not.toMatch(TAG);
            // No drop was applied: the daemon writes this marker into a message in the place of what it dropped.
            expect(request.request?.messages).not.toContain("[dropped");
        }
        // From the first request that shows a fold on, each one shows it: a fold that comes stays.
        const firstFold = requests.findIndex((request) => foldHeading(request) !== undefined);
        for (const request of requests.slice(firstFold)) {
            expect(foldHeading(request)).toBeDefined();
            expect(standingRules(request)).toContain(shownAs(RULE));
        }
    }, 600_000);
});

describe.skipIf(active || !REQUIRED)("standing rules in OpenCode: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(active, `${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`).toBe(
            true,
        );
    });
});
