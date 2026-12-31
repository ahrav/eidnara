/**
 * OpenCode's own compaction inside a session that Eidnara serves.
 *
 * `POST /session/:id/summarize` is what OpenCode's `/compact` runs. OpenCode 1.19.6 keeps a tail
 * of the newest turns under a budget of tokens, summarizes what stands before it, and from then on
 * hands over the compaction's user message, its summary message and the tail. The daemon's
 * OpenCode codec keeps that summary message in the window when it is the first or second message
 * (`derive_opencode_window`):
 *
 * - With Eidnara's compaction off, which is also every install with no summarizer model, OpenCode's
 *   compaction is the session's only one, and the requests behind it hold its summary.
 * - With Eidnara folding, the array no longer holds the rendered boundary's message once OpenCode's
 *   tail starts behind it, so the daemon resets the session's history (host-wire-protocol 7.10.4,
 *   the `null` boundary that matches no segment): the requests hold OpenCode's summary until the
 *   next fold, which is written with the summary as input.
 * - With the rendered boundary's message in the tail, the requests hold the fold and no summary of
 *   OpenCode's. After a second such compaction the first one's summary message stands inside the
 *   tail, third or later in the window, and the codec leaves it out.
 *
 * So each later request holds OpenCode's summary, or a fold over what it summarized. With Eidnara
 * disabled, the control, the same session's requests carry the summary.
 */

import { afterEach, describe, expect, it } from "bun:test";

import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const TOKEN = "zq17";
const STATEMENT = `From now on, name every temporary file with the prefix ${TOKEN}.`;
const OWN_SUMMARY = `OC-OWN-SUMMARY. The user's standing rule, word for word: ${STATEMENT}`;
const BEHIND = "behind the compaction, turn";
const REFUSED = "the turn the provider refuses for its length";
const CONTINUE = "Continue if you have next steps";

type Request = { body: Record<string, unknown> };

/**
 * `RustTestHarness.create` gives `eidnaraConfig` to the plugin alone, and the daemon of the harness
 * keeps its default user tier, which names a summarizer. A product install reads one file for both.
 * With `daemonConfig`, the daemon reads that as its user tier, so the two can be made to agree.
 */
function createHarness(
    daemonConfig: Record<string, unknown> | undefined,
    options: NonNullable<Parameters<typeof RustTestHarness.create>[0]>,
): Promise<RustTestHarness> {
    if (daemonConfig === undefined) return RustTestHarness.create(options);
    return RustTestHarness.createWithHost(options, async (env) =>
        HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            daemonConfig,
        }),
    );
}

/**
 * The range in the heading of the first history segment that the request's messages hold. Eidnara's
 * guidance names `<session-history>` in the system prompt, so that tag shows no fold.
 */
function foldHeading(request: Request | undefined): string | undefined {
    return /## (\d+-\d+) /.exec(JSON.stringify(request?.body.messages ?? []))?.[1];
}

/** What one provider request holds: a fold, OpenCode's summary, and the words of the statement. */
function held(request: Request | undefined) {
    const wire = JSON.stringify(request?.body ?? {});
    return {
        fold: foldHeading(request) !== undefined,
        ownSummary: wire.includes("OC-OWN-SUMMARY"),
        statement: wire.includes(TOKEN),
    };
}

interface Stored {
    id: string;
    summary: boolean;
    text: string;
    tailStartId: string | undefined;
}

async function storedMessages(h: RustTestHarness, sessionId: string): Promise<Stored[]> {
    const listed = await fetch(`${h.opencode.url}/session/${sessionId}/message`);
    const messages = (await listed.json()) as {
        info: { id: string; summary?: unknown };
        parts: { type: string; text?: string; tail_start_id?: string }[];
    }[];
    return messages.map((message) => ({
        id: message.info.id,
        summary: message.info.summary === true,
        text: message.parts.map((part) => (part.type === "text" ? (part.text ?? "") : "")).join(""),
        tailStartId: message.parts.find((part) => part.type === "compaction")?.tail_start_id,
    }));
}

function turnOf(h: RustTestHarness, sessionId: string) {
    return async (prompt: string, inputTokens: number) => {
        h.mock.setDefault({
            text: "ok",
            usage: {
                input_tokens: inputTokens,
                output_tokens: 20,
                cache_creation_input_tokens: 2_000,
            },
        });
        await h.sendPrompt(sessionId, prompt);
        await Bun.sleep(200);
    };
}

/**
 * Runs OpenCode's own compaction with a summary that carries the statement word for word, checks
 * that OpenCode's session holds the statement in the summary and ahead of the tail, sends three
 * turns, and returns what each of their requests holds.
 */
async function compactAndGoOn(h: RustTestHarness, sessionId: string) {
    h.mock.setDefault({
        text: OWN_SUMMARY,
        usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
    });
    const summarized = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
    });
    expect(summarized.status).toBe(200);

    const stored = await storedMessages(h, sessionId);
    const typedAt = stored.findIndex((message) => message.text === STATEMENT);
    const tailStartId = stored.find((message) => message.tailStartId)?.tailStartId;
    const tailAt = stored.findIndex((message) => message.id === tailStartId);
    expect(typedAt).toBeGreaterThanOrEqual(0);
    expect(tailAt).toBeGreaterThan(typedAt);
    expect(stored.find((message) => message.summary)?.text).toContain(STATEMENT);

    const turn = turnOf(h, sessionId);
    for (let i = 1; i <= 3; i += 1) await turn(`${BEHIND} ${i}`, 2_000);
    const behind = (h.mock.requests() as Request[])
        .filter((request) => JSON.stringify(request.body.messages ?? []).includes(BEHIND))
        .map(held);
    expect(behind).toHaveLength(3);
    return behind;
}

describe.skipIf(!rustPrereqs.ok)(
    "opencode's own compaction inside a session Eidnara serves",
    () => {
        let h: RustTestHarness | undefined;

        afterEach(async () => {
            await h?.dispose();
            h = undefined;
        });

        it("with Eidnara folding, keeps what the user typed ahead of OpenCode's own compaction in the requests behind it", async () => {
            // The configuration of `rust-fold-under-pressure`: a fold lands by the tenth turn.
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    execute_threshold_percentage: 25,
                    protected_tags: 1,
                },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            for (let i = 1; i <= 10; i += 1)
                await turn(`fold turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
            const passes = await h.waitForRustPasses(5);
            expect(passes.some((pass) => pass.decision.toUpperCase() === "HARD")).toBe(true);

            // The statement stands behind the fold, in the turns the daemon still serves as typed. The
            // reported usage stays low from here on, so the daemon folds no further and the rendered
            // boundary stays where it is while the conversation grows past OpenCode's tail.
            await turn(STATEMENT, 2_000);
            for (let i = 12; i <= 17; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);
            expect(held(h.mainRequests().at(-1) as Request)).toEqual({
                fold: true,
                ownSummary: false,
                statement: true,
            });

            const behind = await compactAndGoOn(h, sessionId);
            // OpenCode's summary is made from OpenCode's own messages.
            const summaryCall = (h.mock.requests() as Request[]).find((request) =>
                JSON.stringify(request.body).includes("anchored summary"),
            );
            expect(held(summaryCall)).toEqual({ fold: false, ownSummary: false, statement: true });
            // Each request behind the compaction holds the statement: in Eidnara's fold, in
            // OpenCode's summary, or as the user typed it.
            expect(behind.map((request) => request.statement)).toEqual([true, true, true]);
            expect(behind.every((request) => request.fold || request.ownSummary)).toBe(true);
        }, 600_000);

        it("with Eidnara's compaction off, keeps OpenCode's own summary in the requests behind its compaction", async () => {
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                eidnaraConfig: { compaction: { enabled: false } },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            await turn(STATEMENT, 2_000);
            for (let i = 2; i <= 8; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);
            expect(held(h.mainRequests().at(-1) as Request).statement).toBe(true);

            const behind = await compactAndGoOn(h, sessionId);
            expect(behind.map((request) => request.ownSummary)).toEqual([true, true, true]);
            expect(behind.map((request) => request.statement)).toEqual([true, true, true]);
        }, 600_000);

        it("with Eidnara's compaction off, keeps OpenCode's own summary behind the compaction OpenCode starts at a refusal for length", async () => {
            // What `eidnara setup` writes for OpenCode while Eidnara's compaction is off.
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                openCodeConfigExtra: { compaction: { auto: true } },
                eidnaraConfig: { compaction: { enabled: false } },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            await turn(STATEMENT, 2_000);
            for (let i = 2; i <= 8; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);

            const sent = h.mock.requests().length;
            h.mock.enqueue({
                error: {
                    status: 400,
                    type: "invalid_request_error",
                    message: "prompt is too long: 30100 tokens > 30000 maximum",
                },
            });
            h.mock.enqueue({
                text: OWN_SUMMARY,
                usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            await turn(REFUSED, 2_000);
            for (let i = 1; i <= 3; i += 1) await turn(`${BEHIND} ${i}`, 2_000);

            const stored = await storedMessages(h, sessionId);
            expect(stored.find((message) => message.summary)?.text).toContain(STATEMENT);
            // The refused request, OpenCode's summary call, the turn again, and three more turns.
            const requests = (h.mock.requests() as Request[]).slice(sent);
            expect(requests).toHaveLength(6);
            const behind = requests.slice(2).map(held);
            expect(behind.map((request) => request.ownSummary)).toEqual([true, true, true, true]);
            expect(behind.map((request) => request.statement)).toEqual([true, true, true, true]);
        }, 600_000);

        it("with Eidnara disabled, OpenCode's requests behind its own compaction hold its summary", async () => {
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                eidnaraConfig: { enabled: false },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            await turn(STATEMENT, 2_000);
            for (let i = 2; i <= 8; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);

            const behind = await compactAndGoOn(h, sessionId);
            expect(behind).toEqual([
                { fold: false, ownSummary: true, statement: true },
                { fold: false, ownSummary: true, statement: true },
                { fold: false, ownSummary: true, statement: true },
            ]);
            // Eidnara is off: no request of the session offers a tool of its own.
            const offered = (h.mock.requests() as Request[]).flatMap(({ body }) =>
                ((body.tools ?? []) as { name: string }[]).map(({ name }) => name),
            );
            expect(offered).toContain("bash");
            expect(offered.filter((name) => name.startsWith("eidnara"))).toEqual([]);
        }, 600_000);

        it("with Eidnara folding, keeps the fold and the statement where OpenCode's tail starts at the rendered boundary", async () => {
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                eidnaraConfig: {
                    history_summarizer: { model: "fixture/deterministic" },
                    execute_threshold_percentage: 25,
                    protected_tags: 1,
                },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            for (let i = 1; i <= 10; i += 1)
                await turn(`fold turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
            const passes = await h.waitForRustPasses(5);
            expect(passes.some((pass) => pass.decision.toUpperCase() === "HARD")).toBe(true);

            // Three short turns behind the fold: OpenCode's budget of tokens keeps them all, so its
            // tail starts no later than the first message the daemon still serves as typed.
            await turn(STATEMENT, 8_000);
            for (let i = 12; i <= 13; i += 1)
                await turn(`later turn ${i}: ${h.ballast(300)}`, 8_000);

            h.mock.setDefault({
                text: "OC-OWN-SUMMARY of what stands ahead of the tail.",
                usage: { input_tokens: 8_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            const summarized = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, {
                method: "POST",
                headers: { "content-type": "application/json" },
                body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
            });
            expect(summarized.status).toBe(200);
            const stored = await storedMessages(h, sessionId);
            const typedAt = stored.findIndex((message) => message.text === STATEMENT);
            const tailStartId = stored.find((message) => message.tailStartId)?.tailStartId;
            const tailAt = stored.findIndex((message) => message.id === tailStartId);
            expect(tailAt).toBeGreaterThanOrEqual(0);
            expect(tailAt).toBeLessThan(typedAt);

            for (let i = 1; i <= 3; i += 1) await turn(`${BEHIND} ${i}`, 2_000);
            const behind = (h.mock.requests() as Request[])
                .filter((request) => JSON.stringify(request.body.messages ?? []).includes(BEHIND))
                .map(held);
            // The window starts at the rendered boundary, behind the summary row; the fold and the
            // tail hold what the row covered.
            expect(behind).toEqual([
                { fold: true, ownSummary: false, statement: true },
                { fold: true, ownSummary: false, statement: true },
                { fold: true, ownSummary: false, statement: true },
            ]);
        }, 600_000);

        /**
         * OpenCode compacts by itself once a completed answer has filled the window, and then
         * sends a message of its own, "Continue if you have next steps, …", for the model to go
         * on from. Returns the last message of the request that follows OpenCode's summary call,
         * and whether OpenCode's session holds that message of its own.
         */
        async function behindThresholdCompaction(
            eidnaraConfig: Record<string, unknown>,
            daemonConfig?: Record<string, unknown>,
        ) {
            h = await createHarness(daemonConfig, {
                modelContextLimit: 30_000,
                // What `eidnara setup` writes for OpenCode while Eidnara's compaction is off.
                openCodeConfigExtra: { compaction: { auto: true } },
                eidnaraConfig,
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            for (let i = 1; i <= 8; i += 1) await turn(`turn ${i}: ${h.ballast(2_500)}`, 2_000);

            const sent = h.mock.requests().length;
            // The answer of this turn reports a full window; OpenCode's summary call follows it.
            h.mock.enqueue({
                text: "ok",
                usage: { input_tokens: 31_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            h.mock.enqueue({
                text: "OC-OWN-SUMMARY of what stands ahead of the tail.",
                usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            await turn("the turn that fills the window", 2_000);
            const harness = h;
            await harness.waitFor(() => harness.mock.requests().length >= sent + 3, {
                label: "the request behind OpenCode's compaction",
            });

            const stored = await storedMessages(h, sessionId);
            const requests = (h.mock.requests() as Request[]).slice(sent);
            const summaryCall = requests.findIndex((request) =>
                JSON.stringify(request.body).includes("anchored summary"),
            );
            expect(summaryCall).toBe(1);
            const messages = (requests[summaryCall + 1]?.body.messages ?? []) as {
                role?: string;
                content?: unknown;
            }[];
            const last = messages.at(-1);
            return {
                stored: stored.some((message) => message.text.startsWith(CONTINUE)),
                lastRole: last?.role,
                lastHoldsContinue: JSON.stringify(last?.content ?? "").includes(CONTINUE),
            };
        }

        it("with Eidnara disabled, the request behind OpenCode's compaction at a full window ends with OpenCode's message to go on", async () => {
            expect(await behindThresholdCompaction({ enabled: false })).toEqual({
                stored: true,
                lastRole: "user",
                lastHoldsContinue: true,
            });
        }, 600_000);

        // The four tests below give the setting to the daemon and the plugin alike.
        const OFF_AT_BOTH = { compaction: { enabled: false }, memory: { auto_capture: false } };

        it("with compaction off at the daemon and the plugin alike, keeps OpenCode's own summary in the requests behind its compaction", async () => {
            h = await createHarness(OFF_AT_BOTH, {
                modelContextLimit: 30_000,
                eidnaraConfig: { compaction: { enabled: false } },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            await turn(STATEMENT, 2_000);
            for (let i = 2; i <= 8; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);
            expect(held(h.mainRequests().at(-1) as Request).statement).toBe(true);

            const behind = await compactAndGoOn(h, sessionId);
            expect(behind.map((request) => request.ownSummary)).toEqual([true, true, true]);
            expect(behind.map((request) => request.statement)).toEqual([true, true, true]);
        }, 600_000);

        it("with no summarizer named at the daemon or the plugin, keeps OpenCode's own summary in the requests behind its compaction", async () => {
            h = await createHarness(
                { memory: { auto_capture: false } },
                { modelContextLimit: 30_000 },
            );
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            await turn(STATEMENT, 2_000);
            for (let i = 2; i <= 8; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);
            expect(held(h.mainRequests().at(-1) as Request).statement).toBe(true);

            const behind = await compactAndGoOn(h, sessionId);
            expect(behind.map((request) => request.ownSummary)).toEqual([true, true, true]);
            expect(behind.map((request) => request.statement)).toEqual([true, true, true]);
        }, 600_000);

        it("with compaction off at the daemon and the plugin alike, keeps OpenCode's own summary behind the compaction OpenCode starts at a refusal for length", async () => {
            h = await createHarness(OFF_AT_BOTH, {
                modelContextLimit: 30_000,
                openCodeConfigExtra: { compaction: { auto: true } },
                eidnaraConfig: { compaction: { enabled: false } },
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            await turn(STATEMENT, 2_000);
            for (let i = 2; i <= 8; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);

            const sent = h.mock.requests().length;
            h.mock.enqueue({
                error: {
                    status: 400,
                    type: "invalid_request_error",
                    message: "prompt is too long: 30100 tokens > 30000 maximum",
                },
            });
            h.mock.enqueue({
                text: OWN_SUMMARY,
                usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            await turn(REFUSED, 2_000);
            for (let i = 1; i <= 3; i += 1) await turn(`${BEHIND} ${i}`, 2_000);

            const requests = (h.mock.requests() as Request[]).slice(sent);
            expect(requests).toHaveLength(6);
            const behind = requests.slice(2).map(held);
            expect(behind.map((request) => request.ownSummary)).toEqual([true, true, true, true]);
            expect(behind.map((request) => request.statement)).toEqual([true, true, true, true]);
        }, 600_000);

        it("with compaction off at the daemon and the plugin alike, the request behind OpenCode's compaction at a full window ends with OpenCode's message to go on", async () => {
            expect(
                await behindThresholdCompaction({ compaction: { enabled: false } }, OFF_AT_BOTH),
            ).toEqual({ stored: true, lastRole: "user", lastHoldsContinue: true });
        }, 600_000);

        const FOLDING = {
            history_summarizer: { model: "fixture/deterministic" },
            execute_threshold_percentage: 25,
            protected_tags: 1,
        };

        async function summarize(harness: RustTestHarness, sessionId: string, text: string) {
            harness.mock.setDefault({
                text,
                usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
            });
            const answer = await fetch(`${harness.opencode.url}/session/${sessionId}/summarize`, {
                method: "POST",
                headers: { "content-type": "application/json" },
                body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
            });
            expect(answer.status).toBe(200);
        }

        it("with the fold kept through two compactions of OpenCode's own, holds the fold and neither summary in the requests behind the second", async () => {
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                // A tail that keeps the rendered boundary's message through both compactions.
                openCodeConfigExtra: {
                    compaction: { auto: false, prune: false, preserve_recent_tokens: 12_000 },
                },
                eidnaraConfig: FOLDING,
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            for (let i = 1; i <= 10; i += 1)
                await turn(`fold turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
            const passes = await h.waitForRustPasses(5);
            expect(passes.some((pass) => pass.decision.toUpperCase() === "HARD")).toBe(true);
            await turn(STATEMENT, 8_000);
            for (let i = 12; i <= 13; i += 1)
                await turn(`later turn ${i}: ${h.ballast(300)}`, 8_000);

            const heading = foldHeading(h.mainRequests().at(-1) as Request);
            expect(heading).toBeDefined();
            await summarize(h, sessionId, "OC-OWN-SUMMARY of what stands ahead of the first tail.");
            await turn("between the compactions", 8_000);
            await summarize(
                h,
                sessionId,
                "OC-OWN-SUMMARY of what stands ahead of the second tail.",
            );

            // OpenCode's second tail starts ahead of the statement, which stands ahead of the first
            // compaction's summary: that summary is inside the window, behind the boundary's message.
            const stored = await storedMessages(h, sessionId);
            const typedAt = stored.findIndex((message) => message.text === STATEMENT);
            const summaries = stored.flatMap((message, at) => (message.summary ? [at] : []));
            expect(summaries).toHaveLength(2);
            const tailStartId = stored.filter((message) => message.tailStartId).at(-1)?.tailStartId;
            const tailAt = stored.findIndex((message) => message.id === tailStartId);
            expect(tailAt).toBeGreaterThanOrEqual(0);
            expect(tailAt).toBeLessThan(typedAt);
            expect(typedAt).toBeLessThan(summaries[0] as number);

            const sent = h.mock.requests().length;
            for (let i = 1; i <= 3; i += 1) await turn(`${BEHIND} ${i}`, 2_000);
            const requests = (h.mock.requests() as Request[]).slice(sent);
            expect(requests.map(foldHeading)).toEqual([heading, heading, heading]);
            const behind = requests.map(held);
            expect(behind).toEqual([
                { fold: true, ownSummary: false, statement: true },
                { fold: true, ownSummary: false, statement: true },
                { fold: true, ownSummary: false, statement: true },
            ]);
        }, 600_000);

        it("under Eidnara's floor for a window, sends Eidnara's tools in each request of a turn, folds nothing in eight turns, and leaves a compaction that the user asks for to OpenCode", async () => {
            const eightTurns = async (modelContextLimit: number) => {
                h = await RustTestHarness.create({ modelContextLimit, eidnaraConfig: FOLDING });
                const sessionId = await h.createSession();
                const turn = turnOf(h, sessionId);
                await turn(STATEMENT, 3_000);
                for (let i = 2; i <= 8; i += 1)
                    await turn(`later turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
                const ahead = h.mainRequests() as Request[];
                expect(ahead).toHaveLength(8);
                return { h, sessionId, ahead };
            };
            // The same turns bring a fold at the smallest window that Eidnara reads.
            const read = await eightTurns(16_000);
            expect(held(read.ahead.at(-1)).fold).toBe(true);
            await read.h.dispose();
            const { h: harness, sessionId, ahead } = await eightTurns(12_000);
            const typed = { fold: false, ownSummary: false, statement: true };
            expect(ahead.map(held)).toEqual(ahead.map(() => typed));
            const status = await harness.host.primaryStatus(
                sessionId,
                harness.env.workdir,
                "session.status",
                { include_history_segments_after_seq: -1 },
            );
            expect(status.history_segments).toEqual([]);

            harness.mock.enqueue({
                error: {
                    status: 400,
                    type: "invalid_request_error",
                    message: "prompt is too long: 12100 tokens > 12000 maximum",
                },
            });
            await turnOf(harness, sessionId)(REFUSED, 2_000);
            const behind = await compactAndGoOn(harness, sessionId);
            const own = { fold: false, ownSummary: true, statement: true };
            expect(behind).toEqual([own, own, own]);
            const summarizes = ({ body }: Request) =>
                JSON.stringify(body).includes("anchored summary");
            // OpenCode's summary is made from what the user typed. Its call offers the model no tools.
            const requests = harness.mainRequests() as Request[];
            expect(requests.filter(summarizes).map(held)).toEqual([typed]);
            const turns = requests.filter((request) => !summarizes(request));
            expect(turns).toHaveLength(12);
            for (const { body } of turns) {
                const tools = body.tools as { name: string }[] | undefined;
                expect(tools?.map(({ name }) => name)).toEqual(
                    expect.arrayContaining([
                        "eidnara_memory",
                        "eidnara_note",
                        "eidnara_reduce",
                        "eidnara_search",
                    ]),
                );
            }
        }, 600_000);

        it("with Eidnara folding, writes the first fold behind OpenCode's own compaction over its summary", async () => {
            h = await RustTestHarness.create({
                modelContextLimit: 30_000,
                eidnaraConfig: FOLDING,
            });
            const sessionId = await h.createSession();
            const turn = turnOf(h, sessionId);
            for (let i = 1; i <= 10; i += 1)
                await turn(`fold turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
            await h.waitForRustPasses(5);
            await turn(STATEMENT, 2_000);
            for (let i = 12; i <= 17; i += 1)
                await turn(`later turn ${i}: ${h.ballast(2_500)}`, 2_000);
            await summarize(h, sessionId, OWN_SUMMARY);

            const sent = h.mock.requests().length;
            const behind = () => (h?.mock.requests() as Request[]).slice(sent);
            let foldAt = -1;
            for (let i = 1; i <= 14 && foldAt < 0; i += 1) {
                await turn(`${BEHIND} ${i}: ${h.ballast(2_500)}`, 3_000 * i);
                foldAt = behind().findIndex((request) => foldHeading(request) !== undefined);
            }

            // Each request holds the summary until the fold. The compaction's message is 1, the
            // summary 2 and the five messages of OpenCode's tail 3 to 7.
            expect(foldAt).toBeGreaterThan(0);
            const ahead = behind().slice(0, foldAt).map(held);
            expect(ahead.every((request) => request.ownSummary)).toBe(true);
            const first = behind()[foldAt] as Request;
            expect(held(first)).toEqual({ fold: true, ownSummary: false, statement: false });
            expect(foldHeading(first)).toBe("1-7");
            // The fixture's summarizer repeats its input, so the stored text shows what it read.
            const status = await h.host.primaryStatus(sessionId, h.env.workdir, "session.status", {
                include_history_segments_after_seq: -1,
            });
            const segments = status.history_segments as {
                start_message: number;
                end_message: number;
                p1: string | null;
            }[];
            const fold = segments.find((row) => row.start_message === 1 && row.end_message === 7);
            expect(fold?.p1).toContain("OC-OWN-SUMMARY");
        }, 600_000);
    },
);

/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
describe.skipIf(rustPrereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "opencode's own compaction prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rustPrereqs.skipReason ?? "present").toBe("present");
        });
    },
);
