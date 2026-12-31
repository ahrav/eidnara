/**
 * A rule that the user stated in one Pi session, in the requests of a later one: in the first, and in those behind a
 * fold. The replay of recorded sessions counts what stands in a first request, so a rule that is lost only behind
 * it changes no count there.
 *
 * A session of a Pi that starts without `eidnara_reduce` is asked the same: it is summarized all the same.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { REQUIRED, waitFor } from "../src/bedrock-peer/scenario";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    ASKED,
    CHANGED_AHEAD_OF_A_RESTART,
    CHANGED_IN_PLACE,
    CORRECTED,
    CORRECTION,
    changedRules,
    correctedSession,
    correctionLine,
    dropsIn,
    EIDNARA_REDUCE,
    foldHeading,
    goneOn,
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
    storedRows,
    storedStatements,
} from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok;

const PLAIN: Rule = {
    typed: "Write each changelog entry in the past tense.",
    quote: "Write each changelog entry in the past tense.",
    stated: "Write each changelog entry in the past tense.",
};
/** The same sentence behind the name of the project's prompt template, whose body holds no word of it. */
const BEHIND_A_NAME: Rule = { ...PLAIN, typed: `/changelog ${PLAIN.typed}` };
/** Typed last: a session's messages are read in order, so once it is stored the others were read. */
const LAST: Rule = {
    typed: "Keep each commit to one topic.",
    quote: "Keep each commit to one topic.",
    stated: "Keep each commit to one topic.",
};

describe.skipIf(!active)("a rule that the user stated once, in a later Pi session", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    let stored: Map<string, unknown>;
    let later: LaterSession;
    let corrected: Awaited<ReturnType<typeof correctedSession>>;

    // What fails here was not read, and says nothing of the rule.
    beforeAll(async () => {
        product = await startBedrockProduct();
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-standing-pi-"));
        env = createPiIsolatedEnv();
        mkdirSync(join(env.workdir, ".pi", "prompts"), { recursive: true });
        writeFileSync(join(env.workdir, ".pi", "prompts", "changelog.md"), "List what is new.\n");
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        talk = piTalk(product.peers, env, host);
        stored = await state(talk, RULES);
        later = await laterSession(talk);
        corrected = await correctedSession(talk);
    }, 1_500_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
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

    it("holds a correction that was made in another session, behind the user's old sentence", async () => {
        if (!talk || !product || !env || !host) throw new Error("no harness runs");
        const [stated, corrected] = CHANGED_IN_PLACE;
        const elsewhere = piTalk(product.peers, env, host);
        const request = await goneOn(talk, CHANGED_IN_PLACE, { elsewhere }).finally(() =>
            elsewhere.close(),
        );
        const messages = request.request?.messages ?? "";
        expect(messages).toContain(stated.typed);
        const told = messages.slice(messages.lastIndexOf(stated.typed));
        expect(told).toContain("<project-memory-added>");
        expect(told).toContain(shownAs(corrected));
    }, 600_000);

    it("holds it in the first request behind a restart of the daemon", async () => {
        if (!talk || !host || !env) throw new Error("no harness runs");
        const [daemon, { workdir }] = [host, env];
        const [stated, corrected] = CHANGED_AHEAD_OF_A_RESTART;
        const request = await goneOn(talk, CHANGED_AHEAD_OF_A_RESTART, {
            restart: async () => {
                await daemon.restartHost();
                await awaitStore(daemon, workdir);
            },
        });
        expect(request.request?.messages ?? "").toContain(stated.typed);
        expect(standingRules(request)).toContain(shownAs(corrected));
        expect(standingRules(request)).not.toContain(shownAs(stated));
    }, 600_000);

    /** The rows that hold the sentence, in the store and in the block of a new session's first request. */
    async function heldOf(sentence: string) {
        if (!talk) throw new Error("no harness runs");
        const identity = talk.identity(await talk.open());
        const question = "What comes next?";
        await talk.prompt(question);
        const request = requestsFor(talk.peer, question).at(-1);
        if (!request) throw new Error(`the provider got no request\n${talk.diagnostics()}`);
        const rows = await storedRows(talk.host, identity);
        return {
            stored: rows.filter(({ summary }) => summary.includes(sentence)),
            shown: standingRules(request).filter((row) => row.includes(sentence)),
        };
    }

    it("is one row and one line where it is typed behind a prompt template's name and then plainly, and stays out once it was rejected", async () => {
        if (!talk) throw new Error("no harness runs");
        const { host, peer } = talk;
        peer.captures = scriptedCaptures([PLAIN, LAST]);
        const identity = talk.identity(await talk.open());
        for (const { typed } of [BEHIND_A_NAME, PLAIN, LAST]) await talk.prompt(typed);
        await waitFor(
            "the last rule read for memory",
            async () => (await storedStatements(host, identity)).get(shownAs(LAST)),
            180_000,
            talk.diagnostics,
        );
        const { stored, shown } = await heldOf(PLAIN.quote);
        expect(stored.map(({ summary, visibility }) => [summary, visibility])).toEqual([
            [shownAs(PLAIN), "visible"],
        ]);
        expect(shown).toEqual([shownAs(PLAIN)]);

        const id = String(stored[0]?.id);
        await host.memoryAdmission(id, "explicit_reject");
        await talk.open();
        await talk.prompt(BEHIND_A_NAME.typed);
        await waitFor(
            "the notice of a repeat",
            () => talk?.notices.find((notice) => notice.includes(id)),
            60_000,
            talk.diagnostics,
        );
        expect(await heldOf(PLAIN.quote)).toEqual({ stored: [], shown: [] });
    }, 600_000);

    // The daemon's a_folding_session_without_the_reduce_tool_renders_no_advice_to_reduce holds the results of tools.
    it("is summarized with neither the reduce tool nor a tag in a message's text where Pi starts without the tool", async () => {
        if (!product || !env || !host) throw new Error("no harness runs");
        // The peer sees both where they are.
        expect(dropsIn(later.requests)).toEqual({ tool: true, tag: true });
        await talk?.close();
        talk = piTalk(product.peers, env, host, {
            extraArgs: ["--exclude-tools", EIDNARA_REDUCE],
        });
        // It throws where fewer than two requests use a summary.
        const { requests } = await laterSession(talk);
        expect(dropsIn(requests)).toEqual({ tool: false, tag: false });
        for (const { toolNames } of requests) expect(toolNames).toContain("eidnara_search");
    }, 900_000);
});

describe.skipIf(active || !REQUIRED)("standing rules in Pi: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(
            active,
            `${rustPrereqs.skipReason ?? ""} ${piPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`,
        ).toBe(true);
    });
});
