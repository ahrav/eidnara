/**
 * Sessions past the execute threshold must materialize a fold: the served wire shrinks and a materialized m0 leads
 * the messages array. Tool output that is marked before a first summary leaves with it, or behind a pause.
 * A session that the provider refuses under a wrong limit folds once OpenCode starts with the right one,
 * and one whose request the model refused as too long is answered within two further prompts.
 */

import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { MockResponse } from "../src/mock-provider/server";
import { RustTestHarness } from "../src/rust-harness";
import {
    FOLD_SKIP_REASON,
    foldInfraEnabled,
    printSkip,
    rustPrereqs,
} from "../src/rust-scenario-support";

const active = rustPrereqs.ok && foldInfraEnabled();

describe.skipIf(!rustPrereqs.ok)("rust invariant: fold under pressure", () => {
    it.skipIf(active)("is gated on a history_summarizer-capable qualification runner", () => {
        printSkip("fold-under-pressure", FOLD_SKIP_REASON);
        expect(foldInfraEnabled()).toBe(false);
    });

    let h: RustTestHarness;

    beforeEach(async () => {
        if (!active) return;
        // A 30,000-token context limit and 25% execute threshold force the test session past the execute threshold.
        h = await RustTestHarness.create({
            modelContextLimit: 30_000,
            eidnaraConfig: {
                history_summarizer: { model: "fixture/deterministic" },
                execute_threshold_percentage: 25,
                protected_tags: 1,
            },
        });
    });

    afterEach(async () => {
        await h?.dispose();
    });

    it.skipIf(!active)(
        "lands a fold when the session grows past the execute threshold (wire shrinks, m0 present)",
        async () => {
            const sessionId = await h.createSession();

            let peakWireBytes = 0;
            for (let i = 1; i <= 10; i += 1) {
                h.mock.setDefault({
                    text: `assistant ${i}`,
                    usage: {
                        input_tokens: 3_000 * i,
                        output_tokens: 20,
                        cache_creation_input_tokens: 2_000,
                    },
                });
                await h.sendPrompt(sessionId, `fold-under-pressure turn ${i}: ${h.ballast(2_500)}`);
                peakWireBytes = Math.max(peakWireBytes, h.lastMainWireBytes());
                await Bun.sleep(200);
            }

            // The daemon reports every fold plan as `HARD` on the wire.
            const passes = await h.waitForRustPasses(5);
            const foldPass = passes.find((p) => p.decision.toUpperCase() === "HARD");
            expect(foldPass).toBeDefined();

            for (let i = 11; i <= 13; i += 1) {
                h.mock.setDefault({
                    text: `post-fold ${i}`,
                    usage: {
                        input_tokens: 8_000,
                        output_tokens: 20,
                        cache_creation_input_tokens: 2_000,
                    },
                });
                await h.sendPrompt(sessionId, `fold-under-pressure turn ${i}: ${h.ballast(300)}`);
                await Bun.sleep(200);
            }
            await Bun.sleep(500);

            const foldedWireBytes = h.lastMainWireBytes();

            expect(foldedWireBytes).toBeLessThan(peakWireBytes);

            const firstMessage = JSON.stringify(h.lastMainMessages()[0]);
            expect(firstMessage).toContain("<session-history>");
            expect(firstMessage).not.toContain("<session-history></session-history>");
        },
        300_000,
    );
});

describe.skipIf(!rustPrereqs.ok)("rust invariant: a limit that the user corrects", () => {
    it("folds a session that the provider refuses once OpenCode starts with the right limit", async () => {
        const window = 32_000;
        const eidnaraConfig = {
            execute_threshold_percentage: 65,
            history_summarizer: { model: "fixture/deterministic" },
        };
        const corrected = await RustTestHarness.create({
            modelContextLimit: 128_000,
            eidnaraConfig,
        });
        try {
            /** Whether the provider refused each request of the conversation as too long. */
            const refused: boolean[] = [];
            corrected.mock.addMatcher(({ system, tools, messages }) => {
                if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
                const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
                const tokens = Math.ceil(bytes / 4);
                refused.push(tokens > window);
                return tokens > window
                    ? {
                          error: {
                              status: 400,
                              type: "invalid_request_error",
                              message: `This model's maximum context length is ${window} tokens. However, you requested ${tokens} tokens.`,
                          },
                      }
                    : { text: "ok", usage: { input_tokens: tokens, output_tokens: 10 } };
            });
            const sessionId = await corrected.createSession();
            for (let turn = 1; turn <= 40 && refused.at(-1) !== true; turn += 1)
                await corrected.sendPrompt(sessionId, `turn ${turn}: ${corrected.ballast(1_000)}`);
            expect(refused.filter(Boolean)).toHaveLength(1);
            expect(refused.length).toBeGreaterThan(2);
            // By the wrong limit the window is a quarter full.
            await corrected.sendPrompt(sessionId, "Go on, in short.");
            expect(refused.at(-1)).toBe(true);

            await corrected.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            await corrected.restart({ eidnaraConfig, modelContextLimit: window });
            await corrected.waitForSavedLimit(sessionId, window);
            const before = refused.length;
            await corrected.sendPrompt(sessionId, "Go on, in short, please.");
            expect(refused.slice(before)).toEqual([false]);
            expect(JSON.stringify(corrected.lastMainMessages()[0])).toContain("Fixture-authored");
        } finally {
            await corrected.dispose();
        }
    }, 300_000);
});

describe.skipIf(!rustPrereqs.ok)(
    "rust invariant: a request that would pass the model's limit",
    () => {
        it("waits for the summary that makes room, and the provider refuses none", async () => {
            const modelContextLimit = 60_000;
            // What the model's context holds beside the answer that OpenCode asks for.
            const window = modelContextLimit - 8_192;
            // Longer than the daemon holds a pass for a run by itself.
            const latencyMs = 6_000;
            const h = await RustTestHarness.create({
                modelContextLimit,
                eidnaraConfig: {
                    execute_threshold_percentage: 65,
                    history_summarizer: { model: "fixture/deterministic" },
                },
                daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS: String(latencyMs) },
            });
            try {
                /** The size of each request of the conversation, as the provider counts it. */
                const sizes: number[] = [];
                h.mock.addMatcher(({ system, tools, messages }) => {
                    if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
                    const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
                    const tokens = Math.ceil(bytes / 4);
                    sizes.push(tokens);
                    if (tokens <= window)
                        return { text: "ok", usage: { input_tokens: tokens, output_tokens: 10 } };
                    const message = `prompt is too long: ${tokens} tokens > ${window} maximum`;
                    return { error: { status: 400, type: "invalid_request_error", message } };
                });
                await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
                const sessionId = await h.createSession();
                const size = () => sizes.at(-1) ?? 0;
                for (let turn = 1; turn <= 40 && size() < window * 0.5; turn += 1)
                    await h.sendPrompt(sessionId, `turn ${turn}: ${h.ballast(2_000)}`);
                const { length } = sizes;
                // Below the threshold, so no summary was begun, and one step from the end of the window.
                expect(size()).toBeGreaterThanOrEqual(window * 0.5);
                expect(size()).toBeLessThan(window * 0.6);
                expect(JSON.stringify(h.lastMainMessages()[0])).not.toContain("Fixture-authored");

                const startedAt = performance.now();
                // As much as is left by the count of the provider, and 2,000 tokens more.
                const step = h.ballast(window).slice(0, (window - size() + 2_000) * 4);
                await h.sendPrompt(sessionId, `Go on: ${step}`);
                expect(sizes.slice(length).every((tokens) => tokens <= window)).toBe(true);
                expect(sizes).toHaveLength(length + 1);
                expect(performance.now() - startedAt).toBeGreaterThan(latencyMs);
                expect(JSON.stringify(h.lastMainMessages()[0])).toContain("Fixture-authored");
            } finally {
                await h.dispose();
            }
        }, 300_000);
    },
);

/** What one request shows of the files that the agent has read, each by its number. */
interface Shown {
    /** The last message that a summary in the request covers; 0 without a summary. */
    covered: number;
    /** The files whose output stands. */
    whole: number[];
    /** The files whose mark the daemon has answered as queued. */
    marked: number[];
    /** The highest tag in the request. */
    newestTag: number;
}

/** How many rows each file holds. */
const ROWS = 560;
const rowOf = (file: number) =>
    `worker ${file} took a job from the queue and went on with the next one`;

/** The results of the reads or of the marks in the request, each by the number in its call's id. */
function toolResults(messages: unknown, call: "narrow" | "mark"): [number, string][] {
    const blocks = (messages as { content: unknown }[]).flatMap(({ content }) =>
        Array.isArray(content) ? (content as { tool_use_id?: string; content?: unknown }[]) : [],
    );
    return blocks.flatMap(({ tool_use_id, content }) => {
        const [, kind, file] = /^toolu_(narrow|mark)_(\d+)$/.exec(tool_use_id ?? "") ?? [];
        return kind === call ? [[Number(file), JSON.stringify(content)]] : [];
    });
}

/** A provider that refuses a request above `window` tokens and says no word of its size. */
class NarrowProvider {
    readonly refused: boolean[] = [];
    readonly shown: Shown[] = [];
    /** Whether the agent marks each output with `eidnara_reduce` in the step that reads the next file. */
    marks = false;
    /** The files that a request has shown with some of their rows and not with all. */
    readonly partial: number[] = [];
    /** The tag of each file's output. */
    readonly tagOf = new Map<number, number>();
    private readonly asked = new Set<number>();
    private readonly marked = new Set<number>();
    /** How many files the agent reads in its next step; 0 ends the turn. */
    reads: (tokens: number) => number = () => 0;
    private files = 0;

    constructor(
        private readonly h: RustTestHarness,
        private readonly window: number,
    ) {
        h.mock.addMatcher((body) => this.answer(body));
    }

    private answer({ system, tools, messages }: Record<string, unknown>): MockResponse | null {
        if (!JSON.stringify(system ?? "").includes("## Eidnara")) return null;
        const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
        const tokens = Math.ceil(bytes / 4);
        this.refused.push(tokens > this.window);
        const whole = this.noteOutputs(messages);
        for (const [, answer] of toolResults(messages, "mark")) {
            const tag = Number(/Queued: (?:deferred )?drop §(\d+)§/.exec(answer)?.[1]);
            for (const [file, own] of this.tagOf) if (own === tag) this.marked.add(file);
        }
        const wire = JSON.stringify(messages);
        const last = (pattern: RegExp) =>
            Math.max(0, ...[...wire.matchAll(pattern)].map(([, number]) => Number(number)));
        this.shown.push({
            covered: last(/Fixture-authored filler for messages \d+ to (\d+)/g),
            whole,
            marked: [...this.marked],
            newestTag: last(/§(\d+)§/g),
        });
        if (tokens > this.window) {
            const message = "Your input exceeds the context window of this model.";
            return { error: { status: 400, type: "invalid_request_error", message } };
        }
        const usage = { input_tokens: tokens, output_tokens: 10 };
        const reads = this.reads(tokens);
        if (reads === 0) return { text: "ok", usage };
        const spent = this.marks ? whole.filter((file) => !this.asked.has(file)) : [];
        const content: unknown[] = Array.from({ length: reads }, () => {
            this.files += 1;
            const filePath = join(this.h.env.workdir, `worker-${this.files}.log`);
            const line = rowOf(this.files);
            writeFileSync(
                filePath,
                Array.from({ length: ROWS }, (_, n) => `${n} ${line}`).join("\n"),
            );
            const id = `toolu_narrow_${this.files}`;
            return { type: "tool_use", id, name: "read", input: { filePath } };
        });
        if (spent.length > 0) {
            const drop = spent.map((file) => this.tagOf.get(file)).join(",");
            const id = `toolu_mark_${this.files}`;
            content.push({ type: "tool_use", id, name: "eidnara_reduce", input: { drop } });
            for (const file of spent) this.asked.add(file);
        }
        return { content, stop_reason: "tool_use", usage };
    }

    /** Notes the tag of each output that stands in the request, and returns their files. */
    private noteOutputs(messages: unknown): number[] {
        return toolResults(messages, "narrow").flatMap(([file, output]) => {
            const rows = output.split(rowOf(file)).length - 1;
            if (rows === 0) return [];
            if (rows !== ROWS) this.partial.push(file);
            const tag = /§(\d+)§/.exec(output)?.[1];
            if (tag !== undefined) this.tagOf.set(file, Number(tag));
            return [file];
        });
    }
}

async function withProvider(
    window: number,
    {
        config,
        ...limit
    }: ({ modelContextLimit: number } | { omitModelLimit: true }) & {
        config?: Record<string, unknown>;
    },
    body: (h: RustTestHarness, sessionId: string, provider: NarrowProvider) => Promise<void>,
): Promise<void> {
    const h = await RustTestHarness.create({
        ...limit,
        eidnaraConfig: {
            execute_threshold_percentage: 65,
            history_summarizer: { model: "fixture/deterministic" },
            ...config,
        },
    });
    try {
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const provider = new NarrowProvider(h, window);
        await body(h, await h.createSession(), provider);
        expect(provider.partial).toEqual([]);
    } finally {
        await h.dispose();
    }
}

describe.skipIf(!rustPrereqs.ok)(
    "rust invariant: a session goes on behind a refusal for length",
    () => {
        /** The prompts behind the refusal up to the first answer, six at the most. */
        async function promptsUntilAnswered(
            h: RustTestHarness,
            sessionId: string,
            provider: NarrowProvider,
        ): Promise<number> {
            for (let prompt = 1; prompt <= 6; prompt += 1) {
                await h.sendPrompt(sessionId, `Go on, in short (${prompt}).`);
                if (provider.refused.at(-1) === false) return prompt;
            }
            return Number.POSITIVE_INFINITY;
        }

        // A request above the named limit is counted ahead and waits for a summary, so the model has to
        // refuse one that lies below it.
        it("where the model takes less than its named limit, and a turn ends in a large step", async () => {
            const window = 150_000;
            await withProvider(
                window,
                { modelContextLimit: 2 * window },
                async (h, sessionId, provider) => {
                    provider.reads = (tokens) => (tokens < window * 0.55 ? 1 : 7);
                    await h.sendPrompt(sessionId, "Read the worker logs and say what went wrong.");
                    expect(provider.refused.at(-1)).toBe(true);
                    provider.reads = () => 0;
                    expect(await promptsUntilAnswered(h, sessionId, provider)).toBeLessThanOrEqual(
                        2,
                    );
                },
            );
        }, 300_000);

        it("where nobody has named the model's limit", async () => {
            await withProvider(32_000, { omitModelLimit: true }, async (h, sessionId, provider) => {
                for (let turn = 1; turn <= 40 && provider.refused.at(-1) !== true; turn += 1)
                    await h.sendPrompt(sessionId, `turn ${turn}: ${h.ballast(1_000)}`);
                expect(provider.refused.at(-1)).toBe(true);
                expect(await promptsUntilAnswered(h, sessionId, provider)).toBeLessThanOrEqual(2);
            });
        }, 300_000);
    },
);

describe.skipIf(!rustPrereqs.ok)(
    "rust invariant: marked tool output before a first summary",
    () => {
        const modelContextLimit = 200_000;
        // What the model's context holds beside the answer that OpenCode asks for.
        const window = modelContextLimit - 8_192;

        /** One turn in which the agent reads a file and marks the output of the turn before. */
        async function readNext(
            h: RustTestHarness,
            sessionId: string,
            provider: NarrowProvider,
        ): Promise<void> {
            const steps = [1];
            provider.reads = () => steps.pop() ?? 0;
            await h.sendPrompt(sessionId, "Read the next worker log.");
        }

        /** The message that reads a file: each turn is a prompt, a step with the calls, and an answer. */
        const messageOf = (file: number) => 3 * file - 1;

        it("leaves with the summary that a session with no pause gets ahead of the provider's refusal", async () => {
            await withProvider(
                window,
                { modelContextLimit, config: { protected_tags: 1 } },
                async (h, sessionId, provider) => {
                    provider.marks = true;
                    const { refused, shown } = provider;
                    const first = () => shown.findIndex(({ covered }) => covered > 0);
                    for (let turn = 1; turn <= 40 && !refused.at(-1) && first() < 0; turn += 1)
                        await readNext(h, sessionId, provider);
                    expect(refused).not.toContain(true);
                    expect(first()).toBeGreaterThan(0);

                    const ahead = shown.slice(0, first());
                    expect(ahead.at(-1)?.marked.length).toBeGreaterThan(1);
                    // A request without a summary takes no marked output out.
                    for (const { marked, whole } of ahead)
                        expect(marked.filter((file) => !whole.includes(file))).toEqual([]);
                    // None is left. The forced level cuts old output by itself too, so this does not say what took each.
                    const behind = shown[first()] as Shown;
                    expect(behind.whole.filter((file) => behind.marked.includes(file))).toEqual([]);
                },
            );
        }, 300_000);

        it("stays through that rewrite among the newest 20 tags, as the default keeps them, and leaves at a later one", async () => {
            await withProvider(window, { modelContextLimit }, async (h, sessionId, provider) => {
                provider.marks = true;
                const { refused, shown, tagOf } = provider;
                const first = () => shown.findIndex(({ covered }) => covered > 0);
                for (let turn = 1; turn <= 40 && !refused.at(-1) && first() < 0; turn += 1)
                    await readNext(h, sessionId, provider);
                expect(refused).not.toContain(true);
                expect(first()).toBeGreaterThan(0);

                // The daemon counts the tags that are still active, so what lies near the 20th is left out.
                const { covered, marked, newestTag, whole } = shown[first()] as Shown;
                const age = (file: number) => newestTag - (tagOf.get(file) as number);
                const inside = marked.filter((file) => age(file) < 16);
                const outside = marked.filter(
                    (file) => age(file) > 24 && messageOf(file) > covered,
                );
                expect(inside.length).toBeGreaterThan(0);
                expect(inside.filter((file) => !whole.includes(file))).toEqual([]);
                expect(outside.length).toBeGreaterThan(0);
                expect(outside.filter((file) => whole.includes(file))).toEqual([]);

                const newest = inside.at(-1) as number;
                const left = () => shown.slice(first()).find((one) => !one.whole.includes(newest));
                for (let turn = 1; turn <= 40 && !refused.at(-1) && !left(); turn += 1)
                    await readNext(h, sessionId, provider);
                expect(refused).not.toContain(true);
                // No summary covers the read yet.
                expect(left()?.covered).toBeLessThan(messageOf(newest));
            });
        }, 300_000);

        it("leaves with a summary that covers it, also among the newest 20 tags", async () => {
            // In a small window a summary covers output of a session that holds fewer than 20 tags in all.
            const limit = 60_000;
            await withProvider(
                limit - 8_192,
                { modelContextLimit: limit },
                async (h, sessionId, provider) => {
                    provider.marks = true;
                    const { refused, shown } = provider;
                    const left = () => {
                        const read = shown.findIndex(({ whole }) => whole.includes(1));
                        return shown.slice(read).find(({ whole }) => !whole.includes(1));
                    };
                    for (let turn = 1; turn <= 8 && (turn === 1 || !left()); turn += 1)
                        await readNext(h, sessionId, provider);
                    expect(refused).not.toContain(true);
                    const { covered, marked, newestTag, whole } = left() as Shown;
                    expect(marked).toContain(1);
                    expect(covered).toBeGreaterThanOrEqual(messageOf(1));
                    expect(newestTag).toBeGreaterThan(0);
                    expect(newestTag).toBeLessThan(20);
                    const others = marked.filter((file) => messageOf(file) > covered);
                    expect(others.length).toBeGreaterThan(0);
                    expect(others.filter((file) => !whole.includes(file))).toEqual([]);
                },
            );
        }, 300_000);

        it("leaves at the next request behind a pause longer than the provider's cache lasts", async () => {
            await withProvider(
                window,
                { modelContextLimit, config: { protected_tags: 1, cache_ttl: "10s" } },
                async (h, sessionId, provider) => {
                    provider.marks = true;
                    for (let turn = 1; turn <= 3; turn += 1) await readNext(h, sessionId, provider);
                    const marked = [1, 2];
                    expect(provider.shown.at(-1)).toMatchObject({ marked, whole: [1, 2, 3] });
                    await Bun.sleep(10_500);
                    await h.sendPrompt(sessionId, "Go on, in short.");
                    expect(provider.shown.at(-1)).toMatchObject({
                        marked,
                        whole: [3],
                        covered: 0,
                    });
                },
            );
        }, 300_000);
    },
);

describe.skipIf(!rustPrereqs.ok)("the harness of these scenarios", () => {
    it("names no model limit through a restart, until a restart names one", async () => {
        const h = await RustTestHarness.create({ omitModelLimit: true });
        try {
            const limit = (): unknown => {
                const config = JSON.parse(
                    readFileSync(join(h.env.configDir, "opencode.json"), "utf8"),
                );
                const [model] = Object.values(config.provider["mock-anthropic"].models);
                return (model as { limit?: unknown }).limit;
            };
            expect(limit()).toBeUndefined();
            await h.restart();
            expect(limit()).toBeUndefined();
            await h.restart({ modelContextLimit: 64_000 });
            expect(limit()).toEqual({ context: 64_000, output: 8_192 });
            await h.restart();
            expect(limit()).toEqual({ context: 64_000, output: 8_192 });
        } finally {
            await h.dispose();
        }
    }, 300_000);
});
