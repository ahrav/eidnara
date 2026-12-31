/**
 * A rule that the user typed in one OpenCode session, in the requests of a later one: in the first, and in those
 * behind a fold. It goes the way of OpenCode's own plugin from the typed message on. No recorded session of the
 * replay runs in OpenCode, so a rule that is lost there alone changes no count of it.
 *
 * One more session runs with `eidnara_reduce` turned off in OpenCode's configuration, which leaves the tags.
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
    requestsFor,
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

    // A gap and no wanted result: in the user's own session the plugin goes by the tools of the first prompt, which hold
    // no such entry. A subagent's rules hold it.
    it("keeps the tags in each request where OpenCode's configuration turns the reduce tool off", async () => {
        expect(dropsIn(later.requests)).toEqual({ tool: true, tag: true });
        const talk = await start({ tools: { [EIDNARA_REDUCE]: false } });
        await talk.open();
        for (const text of ["What is open?", "What is behind that?", "What is last?"]) {
            await talk.prompt(text);
            const requests = requestsFor(talk.peer, text);
            expect(requests).toHaveLength(1);
            expect(dropsIn(requests)).toEqual({ tool: false, tag: true });
            expect(requests[0]?.toolNames).toContain("eidnara_search");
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
