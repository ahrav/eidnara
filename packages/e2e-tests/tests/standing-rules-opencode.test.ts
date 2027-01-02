/**
 * A rule that the user typed in one OpenCode session, in the requests of a later one: in the first, and in those
 * behind a fold. It goes the way of OpenCode's own plugin from the typed message on. No recorded session of the
 * replay runs in OpenCode, so a rule that is lost there alone changes no count of it.
 *
 * A session with `eidnara_reduce` turned off in OpenCode's configuration is asked the same: it is summarized all the
 * same.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { KernelClient, TokenCache } from "@eidnara/opencode/shared/kernel-client";
import {
    EIDNARA_MEMORY_ACTOR,
    executeEidnaraMemory,
} from "@eidnara/opencode/tools/eidnara-memory/execute";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk, spawnFoldingOpencode } from "../src/bedrock-peer/opencode-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { REQUIRED } from "../src/bedrock-peer/scenario";
import { waitFor } from "../src/harness-primitives";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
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
    type Rule,
    requestsFor,
    scriptedCaptures,
    shownAs,
    standingRules,
    state,
    storedStatements,
    type Talk,
} from "../src/standing-rules";

const rule = (typed: string): Rule => ({ typed, quote: typed, stated: typed });
const USED = rule("Always begin the names of branches with kd31.");
const WAITS = rule("Always begin the titles of issues with mz77.");
const FRESH = rule("Always end the names of tags with pw58.");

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
        opencode = await spawnFoldingOpencode(product.peers, env, host, { openCodeConfigExtra });
        return opencodeTalk(product.peers, env, host, opencode);
    }

    // What fails here was not read, and says nothing of the rule.
    beforeAll(async () => {
        product = await startBedrockProduct();
        env = createIsolatedEnv();
        host = await product.startHost(env.dataDir, await buildDirectHostFixture());
        await awaitStore(host, env.workdir);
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

    it("stands in the next session of a folder that kept it apart before, and of one that kept nothing in the checkout's too, where the user can mark it", async () => {
        if (!product || !env || !host || !opencode) throw new Error("nothing was started");
        const { peers } = product;
        const [e, on, server] = [env, host, opencode];
        const talkIn = async (...path: string[]) => {
            const directory = join(e.workdir, ...path);
            mkdirSync(directory, { recursive: true });
            return opencodeTalk(peers, e, on, server, directory);
        };
        const rulesOfNext = async (talk: Talk, prompt: string): Promise<string[]> => {
            await talk.open();
            await talk.prompt(prompt);
            const [request] = requestsFor(talk.peer, prompt);
            if (!request) throw new Error("the provider got no request");
            return standingRules(request);
        };
        // Until its checkout gets a `.git` a folder is a project of its own, as each one was under an earlier release.
        const used = await talkIn("parts", "used");
        await state(used, [USED]);
        // What was typed last under that release waits in the queue of its folder alone.
        const waits = await talkIn("parts", "waits");
        const queued = { method: "memory.capture", session_id: "typed-last" };
        const messages = [{ id: "m-last", role: "user", text: WAITS.typed }];
        await on.contextRequest(waits.identity("typed-last"), { ...queued, messages });
        mkdirSync(join(e.workdir, ".git"));

        waits.peer.captures = scriptedCaptures([WAITS]);
        await rulesOfNext(waits, "What is left where a message waits?");
        await waitFor(
            "the waiting message read for the folder",
            async () => {
                const held = await storedStatements(on, waits.identity("reads"));
                return held.has(shownAs(WAITS)) || undefined;
            },
            180_000,
            waits.diagnostics,
        );
        expect(await rulesOfNext(waits, "And behind that?")).toContain(shownAs(WAITS));

        expect(await rulesOfNext(used, "What is left in the used folder?")).toContain(
            shownAs(USED),
        );

        const fresh = await talkIn("parts", "fresh");
        let session = "";
        const inFresh: Talk = {
            ...fresh,
            open: async () => {
                session = await fresh.open();
                return session;
            },
            identity: (id) => ({ ...fresh.identity(id), project_root: e.workdir }),
        };
        const inCheckout = await state(inFresh, [FRESH]);
        expect(inCheckout.has(shownAs(FRESH))).toBe(true);
        const atRoot = await rulesOfNext(await talkIn(), "What is left at the root?");
        expect(atRoot).toContain(shownAs(FRESH));
        expect(atRoot).not.toContain(shownAs(USED));

        expect(await rulesOfNext(fresh, "What stands ahead of the mark?")).toContain(
            shownAs(FRESH),
        );
        // The memory tool cannot take the user's own rule out, and names the command that can.
        const body = { method: "kernel.read", surface: "explicit_search", gated: false };
        const identity = inFresh.identity(session);
        const ask = (request: unknown) =>
            on.contextRequest(identity, { ...(request as object), session_id: session });
        const read = await ask({ ...body, project_root: e.workdir });
        const rows = read.rows as { object: { object_id: string }; decision?: unknown }[];
        const id = rows.find((row) => JSON.stringify(row).includes(FRESH.quote))?.object.object_id;
        const client = new KernelClient({
            transport: {
                connectionFileExists: () => true,
                call: (call) => ask(call.body),
                ensureRoute: async () => undefined,
            },
            tokens: new TokenCache(),
            enabled: true,
            sessionId: session,
            projectRoot: e.workdir,
        });
        const use = (action: "archive" | "get", args: { [key: string]: unknown }) =>
            executeEidnaraMemory({
                client,
                action,
                args: { action, ...args },
                identity: { sessionId: session, toolCallId: `call-${action}` },
                actor: EIDNARA_MEMORY_ACTOR,
                disputeAdmitted: false,
            });
        const isStale = async () =>
            JSON.parse(await use("get", { objectIds: [String(id)] })).memories[0].stale;
        expect(await isStale()).toBeUndefined();
        const refused = await use("archive", { objectId: id, reason: "It is done." });
        const [, mark = ""] = /\/eidnara-memory-mark (mark_stale \S+)/.exec(refused) ?? [];
        expect(mark, refused).toBe(`mark_stale ${id}`);
        const said = await fresh.command("eidnara-memory-mark", `${mark} --yes`);
        expect(said).toContain(String(id));
        const next = await rulesOfNext(fresh, "What is left behind the mark?");
        expect(next).not.toContain(shownAs(FRESH));
        // The tool still reads it, and says so.
        expect(await isStale()).toBe(true);
    }, 600_000);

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
    // daemon's opencode_carries_the_words_where_its_configuration_took_the_tool holds the results of tools.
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
