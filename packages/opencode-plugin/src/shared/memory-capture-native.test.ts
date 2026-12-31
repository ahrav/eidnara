import { afterEach, beforeEach, describe, expect, it, mock } from "bun:test";
import { join } from "node:path";
import { plain } from "../testing/plain";
import { movedPauseClock, pausesByTheClock } from "../testing/turn-clock";
import {
    createMemoryCaptureDrain,
    flushMemoryCapture,
    type MemoryCaptureScope,
    NativeCaptureError,
    noteLossTold,
    rejectedRepeatNotice,
} from "./memory-capture";

const scope = { sessionId: "s", projectRoot: "/project", model: "custom/model" };
const work = {
    state: "work",
    lease: "a".repeat(32),
    model: "custom/model",
    system: "Extract facts.",
    prompt: "A fact.",
    max_output_tokens: 8192,
    max_output_bytes: 131072,
    max_duration_ms: 90000,
};

describe("native capture exchange", () => {
    it("reaches the extraction of a full window in the flush that reads its sources", async () => {
        // 32 sources, each with a statement reading and a change reading issued twice, then
        // their one extraction.
        const items = 32 * 4 + 1;
        let issued = 0;
        let executed = 0;
        const result = await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    if ((body as Record<string, unknown>).method === "memory.capture.submit")
                        return { state: "processed" };
                    return issued++ < items ? work : { state: "ready" };
                },
            },
            scope,
            async (request) => {
                executed++;
                return { model: request.model, text: '{"version":1}' };
            },
        );
        expect(result).toBe("ready");
        expect(executed).toBe(items);
    });

    // The daemon counts a harness's own call by what the submit says it took. A pump that drops the tally leaves the
    // call without a report, and one that sends a tally the executor did not give states a count nobody took.
    it("hands the daemon what the executor says the call took, and nothing where it says nothing", async () => {
        const usage = { input: 31, output: 17, cache_read: 5, cache_write: 2 };
        const submitted: Array<Record<string, unknown>> = [];
        const answers = [{ usage }, {}];
        const result = await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const request = body as Record<string, unknown>;
                    if (request.method !== "memory.capture.submit")
                        return answers.length > 0 ? work : { state: "ready" };
                    submitted.push(request);
                    return { state: "processed" };
                },
            },
            scope,
            async (request, _signal, reportUsage) => {
                const said = answers.shift()?.usage;
                if (said) reportUsage?.(said);
                return { model: request.model, text: "{}" };
            },
        );
        expect(result).toBe("ready");
        expect(submitted.map((sent) => sent.usage)).toEqual([usage, undefined]);
        const calls: unknown[] = [];
        const cut = flushMemoryCapture(
            {
                call: async ({ body }) => {
                    calls.push(body);
                    return work;
                },
            },
            scope,
            async (_work, _signal, reportUsage) => {
                reportUsage?.(usage);
                throw new NativeCaptureError("output_limit");
            },
        );
        await expect(cut).rejects.toThrow("output_limit");
        const { method, session_id, project_root } = submitted[0] ?? {};
        const common = { method, session_id, project_root };
        expect(calls[1]).toEqual({ ...common, lease: work.lease, error: "output_limit", usage });
    });

    it("uses native model execution but trusts only daemon completion", async () => {
        const calls: Array<Record<string, unknown>> = [];
        const replies = [work, { state: "processed" }, { state: "ready" }];
        await flushMemoryCapture(
            {
                call: async ({ body }) => {
                    calls.push(body as Record<string, unknown>);
                    return replies.shift();
                },
            },
            scope,
            async (request) => {
                expect(request.model).toBe("custom/model");
                return { model: request.model, text: '{"version":1}' };
            },
        );
        expect(calls.map((call) => call.method)).toEqual([
            "memory.capture.next",
            "memory.capture.submit",
            "memory.capture.next",
        ]);
        expect(calls.every((call) => !("v" in call))).toBe(true);
        expect(calls[1]).toMatchObject({ lease: work.lease, output: '{"version":1}' });
    });

    it("does not turn an unconfirmed receipt or model substitution into success", async () => {
        for (const state of ["pending", "stale"]) {
            await expect(
                flushMemoryCapture({ call: async () => ({ state }) }, scope, async () => {
                    throw new Error("must not run");
                }),
            ).resolves.toBe("pending");
        }
        for (const state of ["pending", "stale"]) {
            const replies = [work, { state }];
            await expect(
                flushMemoryCapture(
                    { call: async () => replies.shift() },
                    scope,
                    async (request) => ({ model: request.model, text: "{}" }),
                ),
            ).resolves.toBe("pending");
        }
        await expect(
            flushMemoryCapture({ call: async () => ({ state: "ready" }) }, scope, async () => {
                throw new Error("must not run");
            }),
        ).resolves.toBe("ready");
        await expect(
            flushMemoryCapture({ call: async () => ({ state: "disabled" }) }, scope, async () => {
                throw new Error("must not run");
            }),
        ).resolves.toBe("disabled");
        const calls: unknown[] = [];
        await expect(
            flushMemoryCapture(
                {
                    call: async ({ body }) => {
                        calls.push(body);
                        return work;
                    },
                },
                scope,
                async () => ({ model: "other/model", text: "{}" }),
            ),
        ).rejects.toThrow("model_failed");
        expect(calls[1]).toMatchObject({ method: "memory.capture.submit", error: "model_failed" });
    });

    it("goes on to the next work when the daemon settles a failed work item as processed", async () => {
        // The daemon answers `processed` to the failure of a statement reading, and the
        // next work is another reading of the batch or the batch's extraction.
        const replies = [
            work,
            { state: "processed" },
            work,
            { state: "processed" },
            { state: "ready" },
        ];
        const calls: Array<Record<string, unknown>> = [];
        let executions = 0;
        await expect(
            flushMemoryCapture(
                {
                    call: async ({ body }) => {
                        calls.push(body as Record<string, unknown>);
                        return replies.shift();
                    },
                },
                scope,
                async (request) => {
                    executions += 1;
                    if (executions === 1) throw new NativeCaptureError("model_failed");
                    return { model: request.model, text: "{}" };
                },
            ),
        ).resolves.toBe("ready");
        expect(calls.map((body) => [body.method, body.error])).toEqual([
            ["memory.capture.next", undefined],
            ["memory.capture.submit", "model_failed"],
            ["memory.capture.next", undefined],
            ["memory.capture.submit", undefined],
            ["memory.capture.next", undefined],
        ]);
        // Any other reply to a failure ends the drain with that failure.
        for (const state of ["pending", "stale", "store_failed"]) {
            const refused = [work, { state }];
            await expect(
                flushMemoryCapture({ call: async () => refused.shift() }, scope, async () => {
                    throw new NativeCaptureError("model_failed");
                }),
            ).rejects.toThrow("model_failed");
        }
    });

    it("reports a submission the daemon refused as disabled, not as unfinished work", async () => {
        const replies = [work, { state: "disabled" }];
        await expect(
            flushMemoryCapture({ call: async () => replies.shift() }, scope, async (request) => ({
                model: request.model,
                text: "{}",
            })),
        ).resolves.toBe("disabled");
    });

    it("submits an answer whose executor cleanup ran past the model deadline", async () => {
        const calls: Array<Record<string, unknown>> = [];
        const replies = [
            { ...work, max_duration_ms: 20 },
            { state: "processed" },
            { state: "ready" },
        ];
        await expect(
            flushMemoryCapture(
                {
                    call: async ({ body }) => {
                        calls.push(body as Record<string, unknown>);
                        return replies.shift();
                    },
                },
                scope,
                async (request) => {
                    // The model answered within its deadline; session cleanup finished after it.
                    await new Promise<void>((resolve) => setTimeout(resolve, 40));
                    return { model: request.model, text: "{}" };
                },
            ),
        ).resolves.toBe("ready");
        expect(calls[1]).toMatchObject({ method: "memory.capture.submit", output: "{}" });
    });

    it("stops between batches and cancels in-flight work when its signal aborts", async () => {
        const aborted = new AbortController();
        aborted.abort();
        const calls: unknown[] = [];
        await expect(
            flushMemoryCapture(
                {
                    call: async ({ body }) => {
                        calls.push(body);
                        return work;
                    },
                },
                scope,
                noExecutor,
                aborted.signal,
            ),
        ).resolves.toBe("pending");
        expect(calls).toEqual([]);

        const live = new AbortController();
        const submitted: Array<Record<string, unknown>> = [];
        const replies = [work];
        const flushing = flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const request = body as Record<string, unknown>;
                    if (request.method === "memory.capture.submit") submitted.push(request);
                    return replies.shift() ?? { state: "pending" };
                },
            },
            scope,
            // The interrupted executor reports a word of its stream's, which the close outranks.
            (_work, signal) =>
                new Promise((_resolve, reject) => {
                    signal.addEventListener("abort", () =>
                        reject(new NativeCaptureError("model_failed")),
                    );
                }),
            live.signal,
        );
        await tick();
        live.abort();
        await expect(flushing).rejects.toThrow("cancelled");
        expect(submitted).toEqual([
            expect.objectContaining({ lease: work.lease, error: "cancelled" }),
        ]);

        // A close that lands while `next` is in flight must not start model work.
        const late = new AbortController();
        const next = Promise.withResolvers<unknown>();
        const lateSubmitted: Array<Record<string, unknown>> = [];
        let ran = false;
        const lateFlush = flushMemoryCapture(
            {
                call: async ({ body }) => {
                    const request = body as Record<string, unknown>;
                    if (request.method === "memory.capture.next") return next.promise;
                    lateSubmitted.push(request);
                    return { state: "pending" };
                },
            },
            scope,
            async () => {
                ran = true;
                throw new Error("must not run");
            },
            late.signal,
        );
        await tick();
        late.abort();
        next.resolve(work);
        await expect(lateFlush).rejects.toThrow("cancelled");
        expect(ran).toBe(false);
        expect(lateSubmitted).toEqual([
            expect.objectContaining({ lease: work.lease, error: "cancelled" }),
        ]);
    });

    it("still fails loudly on daemon store failures and malformed replies", async () => {
        for (const state of ["store_failed", "unavailable", "something_secret"]) {
            await expect(
                flushMemoryCapture({ call: async () => ({ state }) }, scope, async () => {
                    throw new Error("must not run");
                }),
            ).rejects.toThrow("unfinished work");
            const replies = [work, { state }];
            await expect(
                flushMemoryCapture(
                    { call: async () => replies.shift() },
                    scope,
                    async (request) => ({ model: request.model, text: "{}" }),
                ),
            ).rejects.toThrow("unfinished work");
        }
        for (const response of [null, {}, "ready"]) {
            await expect(
                flushMemoryCapture({ call: async () => response }, scope, async () => {
                    throw new Error("must not run");
                }),
            ).rejects.toThrow("unfinished work");
        }
    });

    it("accepts daemon bounds at or below the harness ceiling and passes them through", async () => {
        const replies = [
            { ...work, max_output_tokens: 4096, max_output_bytes: 65536, max_duration_ms: 30000 },
            { state: "processed" },
            { state: "ready" },
        ];
        const seen: unknown[] = [];
        await expect(
            flushMemoryCapture({ call: async () => replies.shift() }, scope, async (request) => {
                seen.push(request);
                return { model: request.model, text: "{}" };
            }),
        ).resolves.toBe("ready");
        expect(seen).toEqual([
            {
                model: "custom/model",
                system: "Extract facts.",
                prompt: "A fact.",
                maxOutputTokens: 4096,
                maxOutputBytes: 65536,
                maxDurationMs: 30000,
            },
        ]);
        for (const overrides of [
            { max_output_tokens: 8193 },
            { max_output_bytes: 131073 },
            { max_duration_ms: 90001 },
            { max_output_tokens: 0 },
            { max_output_bytes: -1 },
            { max_duration_ms: 1.5 },
        ]) {
            const calls: Array<Record<string, unknown>> = [];
            await expect(
                flushMemoryCapture(
                    {
                        call: async ({ body }) => {
                            calls.push(body as Record<string, unknown>);
                            return { ...work, ...overrides };
                        },
                    },
                    scope,
                    async () => {
                        throw new Error("must not run");
                    },
                ),
            ).rejects.toThrow("Invalid native capture work response");
            expect(calls.map((call) => call.method)).toEqual([
                "memory.capture.next",
                "memory.capture.submit",
            ]);
            expect(calls[1]).toMatchObject({ lease: work.lease, error: "cancelled" });
        }
    });

    it("releases the lease of a malformed work response before failing", async () => {
        const calls: Array<Record<string, unknown>> = [];
        const { prompt: _prompt, ...withoutPrompt } = work;
        await expect(
            flushMemoryCapture(
                {
                    call: async ({ body }) => {
                        calls.push(body as Record<string, unknown>);
                        return withoutPrompt;
                    },
                },
                scope,
                async () => {
                    throw new Error("must not run");
                },
            ),
        ).rejects.toThrow("Invalid native capture work response");
        expect(calls).toHaveLength(2);
        expect(calls[1]).toMatchObject({
            method: "memory.capture.submit",
            lease: work.lease,
            error: "cancelled",
        });
        expect(calls[1]).not.toHaveProperty("output");
        // A failing release still surfaces the malformed response, not the release failure.
        const failing = [work.lease, "not-a-lease"].map((lease) => ({
            ...withoutPrompt,
            lease,
        }));
        for (const response of failing) {
            const attempted: Array<Record<string, unknown>> = [];
            await expect(
                flushMemoryCapture(
                    {
                        call: async ({ body }) => {
                            const request = body as Record<string, unknown>;
                            attempted.push(request);
                            if (request.method === "memory.capture.submit")
                                throw new Error("transport down");
                            return response;
                        },
                    },
                    scope,
                    async () => {
                        throw new Error("must not run");
                    },
                ),
            ).rejects.toThrow("Invalid native capture work response");
            expect(
                attempted.filter((call) => call.method === "memory.capture.submit"),
            ).toHaveLength(response.lease === work.lease ? 1 : 0);
        }
    });

    // An error that names no code is the provider's, as the pump's own word for it.
    it("reports a failure by its lease and its word, and never forwards native authentication errors or excessive output", async () => {
        for (const failure of [
            new Error("secret-access-token"),
            new NativeCaptureError("provider_unavailable"),
        ]) {
            const calls: unknown[] = [];
            await expect(
                flushMemoryCapture(
                    {
                        call: async ({ body }) => {
                            calls.push(body);
                            return work;
                        },
                    },
                    scope,
                    async () => {
                        throw failure;
                    },
                ),
            ).rejects.toMatchObject({
                code: "provider_unavailable",
                message: "Native memory capture: provider_unavailable",
            });
            expect(calls.slice(1)).toMatchObject([
                { lease: work.lease, error: "provider_unavailable" },
            ]);
            expect(JSON.stringify(calls)).not.toContain("secret-access-token");
        }
        const calls: unknown[] = [];
        await expect(
            flushMemoryCapture(
                {
                    call: async ({ body }) => {
                        calls.push(body);
                        return work;
                    },
                },
                scope,
                async () => ({ model: work.model, text: "x".repeat(work.max_output_bytes + 1) }),
            ),
        ).rejects.toThrow("output_limit");
        expect(calls[1]).toMatchObject({ error: "output_limit" });
        expect(JSON.stringify(calls).length).toBeLessThan(1000);
    });

    it("hands what the user can change to its caller, and the code alone to the daemon", async () => {
        const calls: unknown[] = [];
        const obstacle = "Pi has no model custom/model";
        const flushed = flushMemoryCapture(
            {
                call: async ({ body }) => {
                    calls.push(body);
                    return work;
                },
            },
            scope,
            async () => {
                throw new NativeCaptureError("provider_unavailable", obstacle);
            },
        );
        await expect(flushed).rejects.toMatchObject({ code: "provider_unavailable", obstacle });
        expect(calls[1]).toMatchObject({ error: "provider_unavailable" });
        expect(JSON.stringify(calls)).not.toContain("no model");
    });
});

interface Deferred {
    projectRoot: string;
    resolve(response: unknown): void;
}

/** A daemon stand-in whose `memory.capture.next` replies are released by the test. */
function controlledDaemon() {
    const waiting: Deferred[] = [];
    const drained: string[] = [];
    return {
        waiting,
        drained,
        client: {
            call: ({ projectRoot }: { projectRoot: string }) =>
                new Promise<unknown>((resolve) => {
                    drained.push(projectRoot);
                    waiting.push({ projectRoot, resolve });
                }),
        },
    };
}

const noExecutor = async () => {
    throw new Error("must not run");
};

/** For a drain whose daemon gives no message up. */
const ignoreGivenUp = () => undefined;

async function tick(): Promise<void> {
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
}

describe("memory capture drain", () => {
    let clock: ReturnType<typeof movedPauseClock>;
    beforeEach(() => {
        clock = movedPauseClock();
    });
    afterEach(pausesByTheClock);

    it("hands the rejected memories a drain's end names to the hook, with the session that asked", async () => {
        const [first, second] = ["a", "b"].map((digit) => `mem_${digit.repeat(32)}`);
        const answers = [
            {
                state: "ready",
                rejected_repeats: [first, "mem_short", 7, second, first],
                rejected_repeat_starts: { [first]: "Use tabs", [second]: 7, mem_short: "Use" },
            },
            {
                state: "pending",
                rejected_repeats: [second, first],
                rejected_repeat_starts: { [first]: "Tabs, please", [second]: "Deploy on Fri" },
            },
            { state: "disabled", rejected_repeats: [first] },
            { state: "ready", rejected_repeats: first },
            { state: "ready", rejected_repeats: [] },
            { state: "stale", rejected_repeats: [first] },
            { state: "ready", rejected_repeats: [first] },
        ];
        const repeats: unknown[] = [];
        const failed: unknown[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => answers.shift() }, noExecutor, {
            onSettled: () => undefined,
            onFailed: (_scope, error) => failed.push(error),
            onGivenUp: () => undefined,
            onRepeats: (asked, memories, _isUnattended, starts) =>
                repeats.push([asked.sessionId, memories, [...starts]]),
        });
        for (const sessionId of [
            "first",
            "second",
            "third",
            "fourth",
            "fifth",
            "sixth",
            "seventh",
        ]) {
            drain.schedule({ ...scope, sessionId });
            await drain.settle();
        }
        expect(failed).toEqual([]);
        expect(repeats).toEqual([
            ["first", [first, second], [[first, "Use tabs"]]],
            [
                "second",
                [second, first],
                [
                    [second, "Deploy on Fri"],
                    [first, "Tabs, please"],
                ],
            ],
            ["seventh", [first], []],
        ]);
    });

    // Rejects a notice for one of the two members alone, ids on the line of the sentence, and a word for an absent member.
    it("hands one notice of what an answer tells of corrections to the hook, with the session that asked", async () => {
        const [first, second] = ["a", "b"].map((digit) => `mem_${digit.repeat(32)}`);
        const kept = "Memory kept what you said for search and did not replace";
        const answers: Record<string, unknown>[] = [
            { state: "ready", replaced: [first] },
            {
                state: "pending",
                replaced: [second, "", "\ud83d", 7, first, second],
                not_replaced: [first, first],
            },
            { state: "ready", not_replaced: [second, first] },
            { state: "ready", retired: [first] },
            { state: "ready", not_replaced: ["mem-agent"] },
            { state: "ready", replaced: ["a memo\n\u202e"] },
            { state: "ready", replaced: first, not_replaced: [] },
            { state: "disabled", replaced: [first] },
            { state: "stale", not_replaced: [first] },
        ];
        const told: unknown[] = [];
        const failed: unknown[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => answers.shift() }, noExecutor, {
            onSettled: () => undefined,
            onFailed: (_scope, error) => failed.push(error),
            onGivenUp: ignoreGivenUp,
            onCorrection: (asked, { notice }, isUnattended) =>
                told.push([asked.sessionId, notice, isUnattended]),
        });
        for (let at = 1; answers.length > 0; at++) {
            drain.schedule({ ...scope, sessionId: `s${at}`, isUnattended: () => at === 3 });
            await drain.settle();
        }
        expect(failed).toEqual([]);
        expect(told).toEqual([
            ["s1", `Memory replaced this rule with what you said:\n${first}`, false],
            [
                "s2",
                `Memory replaced these rules with what you said:\n${second}\n${first}\n${kept} this rule, which still stands; a correction in a plain sentence of its own can replace it:\n${first}`,
                false,
            ],
            [
                "s3",
                `${kept} these rules, which still stand; a correction in a plain sentence of its own can replace one:\n${second}\n${first}`,
                true,
            ],
            [
                "s5",
                `${kept} this rule, which still stands; a correction in a plain sentence of its own can replace it:\nmem-agent`,
                false,
            ],
            [
                "s6",
                "Memory replaced this rule with what you said:\n--id=a%20memo%0A%E2%80%AE",
                false,
            ],
        ]);
    });

    it("drops what an answer behind the close tells of a correction", async () => {
        const answer = Promise.withResolvers<unknown>();
        const told: unknown[] = [];
        const drain = createMemoryCaptureDrain({ call: () => answer.promise }, noExecutor, {
            onSettled: () => undefined,
            onFailed: () => undefined,
            onGivenUp: ignoreGivenUp,
            onCorrection: (...heard) => told.push(heard),
        });
        drain.schedule(scope);
        const closed = drain.close();
        const id = `mem_${"a".repeat(32)}`;
        answer.resolve({ state: "ready", replaced: [id], not_replaced: [id] });
        await closed;
        expect(told).toEqual([]);
    });

    it("quotes how each repeat starts, and shows the id alone of one without a start", () => {
        const [first, second] = ["a", "b"].map((digit) => `mem_${digit.repeat(32)}`);
        const back = "/eidnara-memory-mark mark_stale";
        const one = (quoted: string) =>
            `You took this rule out of memory before, so it stays out${quoted}. To bring it back, try this and then state it again:\n${back} ${first}`;
        expect(rejectedRepeatNotice([first])).toBe(one(""));
        expect(rejectedRepeatNotice([first], new Map([[first, 'Use tabs in "Make']]))).toBe(
            one(': "Use tabs in "Make…"'),
        );

        const several = (...lines: string[]) =>
            [
                "You took these rules out of memory before, so they stay out. To bring one back, try this with its id in place of ID and then state it again:",
                `${back} ID`,
                ...lines,
            ].join("\n");
        const both = [first, second];
        const starts = [
            [first, "Use tabs"],
            [second, "Deploy on Fri"],
        ] as const;
        expect(rejectedRepeatNotice(both)).toBe(several(first, second));
        expect(rejectedRepeatNotice(both, new Map(starts))).toBe(
            several(first, '  "Use tabs…"', second, '  "Deploy on Fri…"'),
        );
        expect(rejectedRepeatNotice(both, new Map([starts[1]]))).toBe(
            several(first, second, '  "Deploy on Fri…"'),
        );
    });

    it.each<[string, unknown, boolean]>([
        ["of 80 characters", "é".repeat(80), true],
        ["of 80 characters that take two units each", "\u{1f600}".repeat(80), true],
        ["with a tab and a placeholder", plain("The api_key¦: <REDACTED:api_key>\tprod"), true],
        ["of 81 characters", "é".repeat(81), false],
        ["that is no string", ["Use tabs"], false],
        ["without a character", "", false],
        ["with an emoji of two that are joined", "Ask \u{1f469}\u200d\u{1f4bb} first", true],
        ["with letters that run from right to left", "Use \u05d8\u05d0\u05d1\u200f", true],
        ...[
            ..."\n\r\u0085\u2028\u2029\u001b\u202a\u202b\u202c\u202d\u202e\u2066\u2067\u2068\u2069\ud83d",
        ].map((sign): [string, unknown, boolean] => [
            `with ${JSON.stringify(sign)}`,
            `Use${sign}tabs`,
            false,
        ]),
    ])("reads a start %s as the ruled member allows", async (_what, start, isRead) => {
        const id = `mem_${"a".repeat(32)}`;
        const other = `mem_${"b".repeat(32)}`;
        const heard: unknown[] = [];
        await flushMemoryCapture(
            {
                call: async () => ({
                    state: "ready",
                    rejected_repeats: [id],
                    rejected_repeat_starts: { [id]: start, [other]: "Of no id of the array" },
                }),
            },
            scope,
            noExecutor,
            undefined,
            undefined,
            undefined,
            (memories, isUnattended, starts) => heard.push(memories, isUnattended, [...starts]),
        );
        expect(heard).toEqual([[id], false, isRead ? [[id, start]] : []]);
    });

    it("coalesces schedules for one project into a single rerun", async () => {
        const daemon = controlledDaemon();
        const settled: Array<[MemoryCaptureScope, string]> = [];
        const failed: unknown[] = [];
        const drain = createMemoryCaptureDrain(daemon.client, noExecutor, {
            onGivenUp: ignoreGivenUp,
            onSettled: (scope, result) => settled.push([scope, result]),
            onFailed: (_scope, error) => failed.push(error),
        });
        expect(drain.pending("/project")).toBeUndefined();
        drain.schedule({ ...scope, sessionId: "first" });
        drain.schedule({ ...scope, sessionId: "second" });
        drain.schedule({ ...scope, sessionId: "third" });
        await tick();
        expect(daemon.drained).toEqual(["/project"]);
        const pending = drain.pending("/project");
        expect(pending).toBeDefined();
        let resolved = false;
        void pending?.then(() => {
            resolved = true;
        });
        daemon.waiting.shift()?.resolve({ state: "ready" });
        await tick();
        expect(resolved).toBe(false);
        expect(daemon.drained).toEqual(["/project", "/project"]);
        drain.schedule({ ...scope, sessionId: "fourth" });
        daemon.waiting.shift()?.resolve({ state: "pending" });
        await tick();
        expect(resolved).toBe(false);
        expect(daemon.drained).toEqual(["/project", "/project", "/project"]);
        daemon.waiting.shift()?.resolve({ state: "disabled" });
        await pending;
        expect(resolved).toBe(true);
        await drain.settle();
        expect(daemon.drained).toHaveLength(3);
        expect(settled.map(([passScope, result]) => [passScope.sessionId, result])).toEqual([
            ["first", "ready"],
            ["third", "pending"],
            ["fourth", "disabled"],
        ]);
        expect(failed).toEqual([]);
        expect(drain.pending("/project")).toBeUndefined();
    });

    it("drains different projects concurrently", async () => {
        const daemon = controlledDaemon();
        const settled: string[] = [];
        const drain = createMemoryCaptureDrain(daemon.client, noExecutor, {
            onGivenUp: ignoreGivenUp,
            onSettled: (passScope) => settled.push(passScope.projectRoot),
            onFailed: () => {
                throw new Error("must not fail");
            },
        });
        drain.schedule({ ...scope, projectRoot: "/a" });
        drain.schedule({ ...scope, projectRoot: "/b" });
        await tick();
        expect(daemon.drained).toEqual(["/a", "/b"]);
        expect(daemon.waiting).toHaveLength(2);
        daemon.waiting.pop()?.resolve({ state: "ready" });
        await drain.pending("/b");
        expect(settled).toEqual(["/b"]);
        expect(drain.pending("/a")).toBeDefined();
        daemon.waiting.pop()?.resolve({ state: "ready" });
        await drain.settle();
        expect(settled).toEqual(["/b", "/a"]);
    });

    it("reports thrown failures without blocking the next drain or other projects", async () => {
        const daemon = controlledDaemon();
        const failed: Array<[string, unknown]> = [];
        const settled: string[] = [];
        const drain = createMemoryCaptureDrain(daemon.client, noExecutor, {
            onGivenUp: ignoreGivenUp,
            onSettled: (passScope, result) => {
                settled.push(`${passScope.projectRoot}:${result}`);
                throw new Error("hook bug");
            },
            onFailed: (passScope, error) => {
                failed.push([passScope.projectRoot, error]);
                throw new Error("hook bug");
            },
        });
        drain.schedule({ ...scope, projectRoot: "/a" });
        drain.schedule({ ...scope, projectRoot: "/b" });
        await tick();
        daemon.waiting.shift()?.resolve({ state: "store_failed" });
        await drain.pending("/a");
        expect(failed).toHaveLength(1);
        expect(failed[0]?.[0]).toBe("/a");
        expect(failed[0]?.[1]).toBeInstanceOf(Error);
        expect(drain.pending("/a")).toBeUndefined();
        drain.schedule({ ...scope, projectRoot: "/a" });
        await tick();
        expect(daemon.drained).toEqual(["/a", "/b", "/a"]);
        daemon.waiting.shift()?.resolve({ state: "ready" });
        daemon.waiting.shift()?.resolve({ state: "ready" });
        await drain.settle();
        expect(settled.sort()).toEqual(["/a:ready", "/b:ready"]);
        expect(failed).toHaveLength(1);
    });

    it("reports each count of given-up messages, from any answer, and nothing else in its place", async () => {
        const replies = [
            { ...work, given_up: 2 },
            { state: "pending", given_up: 1 },
            { state: "disabled", given_up: 7 },
            ...[0, -1, 1.5, "3", null].map((given_up) => ({ state: "pending", given_up })),
            { state: "store_failed", given_up: 4 },
        ];
        const passes = replies.length - 1;
        const reported: Array<[string, number]> = [];
        const outcomes: unknown[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => replies.shift() }, noExecutor, {
            onGivenUp: (passScope, { count }) => {
                reported.push([passScope.sessionId, count]);
                throw new Error("hook bug");
            },
            onSettled: (_scope, result) => outcomes.push(result),
            onFailed: (_scope, error) => outcomes.push((error as Error).name),
        });
        for (let pass = 0; pass < passes; pass++) {
            await clock.through(() => drain.schedule({ ...scope, sessionId: `s${pass}` }));
            await drain.settle();
        }
        // The first pass takes work and submits its failure, so it reads two answers.
        expect(reported).toEqual([
            ["s0", 2],
            ["s0", 1],
            ["s1", 7],
            ["s7", 4],
        ]);
        expect(outcomes).toEqual(["Error", "disabled", ...Array(5).fill("pending"), "Error"]);
        expect(replies).toHaveLength(0);
    });

    it("close cancels the running drain, waits for it, and refuses later schedules", async () => {
        const daemon = controlledDaemon();
        const settled: string[] = [];
        const failed: unknown[] = [];
        const drain = createMemoryCaptureDrain(daemon.client, noExecutor, {
            onGivenUp: ignoreGivenUp,
            onSettled: (_scope, result) => settled.push(result),
            onFailed: (_scope, error) => failed.push(error),
        });
        drain.schedule(scope);
        await tick();
        expect(daemon.drained).toEqual(["/project"]);
        let closed = false;
        const closing = drain.close().then(() => {
            closed = true;
        });
        await tick();
        expect(closed).toBe(false);
        daemon.waiting.shift()?.resolve({ state: "ready" });
        await closing;
        expect(drain.pending("/project")).toBeUndefined();
        drain.schedule({ ...scope, projectRoot: "/other" });
        await tick();
        expect(daemon.drained).toEqual(["/project"]);
        expect(settled).toEqual([]);
        expect(failed).toEqual([]);
    });

    it("hands on when the oldest text was queued that no model will read, and only a number", async () => {
        const daemon = controlledDaemon();
        const unread: number[] = [];
        const settled: string[] = [];
        const drain = createMemoryCaptureDrain(daemon.client, noExecutor, {
            onSettled: (_scope, result) => settled.push(result),
            onFailed: () => undefined,
            onGivenUp: ignoreGivenUp,
            onUnread: (_scope, { oldestAtMs, model }) => {
                expect(model).toBeUndefined();
                unread.push(oldestAtMs);
                throw new Error("a notice that fails costs no drain");
            },
        });
        for (const oldest of [1_798_000_000_000, null, undefined, "1798000000000"]) {
            drain.schedule(scope);
            await tick();
            daemon.waiting.shift()?.resolve({ state: "pending", oldest_unread_at_ms: oldest });
            await drain.settle();
        }
        expect(unread).toEqual([1_798_000_000_000]);
        expect(settled).toEqual(["pending", "pending", "pending", "pending"]);
    });

    it("tells of the text that waits ahead of the failure of a call that reached no model", async () => {
        const told: string[] = [];
        const drain = createMemoryCaptureDrain(
            {
                call: async ({ method }) =>
                    method === "memory.capture.next"
                        ? work
                        : { state: "pending", oldest_unread_at_ms: 1_798_000_000_000 },
            },
            async () => {
                throw new NativeCaptureError("provider_unavailable");
            },
            {
                onSettled: () => told.push("settled"),
                onGivenUp: ignoreGivenUp,
                onUnread: ({ projectRoot }, { oldestAtMs, model }) =>
                    told.push(`${projectRoot} ${oldestAtMs} ${model}`),
                onFailed: (_scope, error) => told.push((error as NativeCaptureError).code),
            },
        );
        drain.schedule(scope);
        await drain.settle();
        expect(told).toEqual(["/project 1798000000000 custom/model", "provider_unavailable"]);
    });

    /** The method, the member and the failure of each call that a drain made. */
    const sent = (method: string, body: unknown) => {
        const { unattended, error, output } = body as Record<string, unknown>;
        return [method.replace("memory.capture.", ""), unattended, error ?? output];
    };

    // Rejects a member that the scope fixes ahead of the drain, and one that a submission leaves out.
    it("says with each call whether nobody sees its answer, also with an output and with a failure", async () => {
        const calls: unknown[] = [];
        const heard: unknown[] = [];
        let isUnattended = true;
        const outputs: (string | undefined)[] = ["[]", undefined];
        const drain = createMemoryCaptureDrain(
            {
                call: async ({ method, body }) => {
                    calls.push(sent(method, body));
                    if (method === "memory.capture.next") return work;
                    const { error } = body as { error?: unknown };
                    if (error === undefined) return { state: "processed", given_up: 1 };
                    return { state: "pending", given_up: 2 };
                },
            },
            async (asked) => {
                const text = outputs.shift();
                if (text === undefined) {
                    // A terminal comes while the model is asked.
                    isUnattended = false;
                    throw new NativeCaptureError("model_failed");
                }
                return { model: asked.model, text };
            },
            {
                onSettled: () => undefined,
                onFailed: () => undefined,
                onGivenUp: (_scope, { count }, wasUnattended) => heard.push([count, wasUnattended]),
            },
        );
        drain.schedule({ ...scope, isUnattended: () => isUnattended });
        await drain.settle();
        expect(calls).toStrictEqual([
            ["next", true, undefined],
            ["submit", true, "[]"],
            ["next", true, undefined],
            ["submit", undefined, "model_failed"],
        ]);
        expect(heard).toEqual([
            [1, true],
            [2, false],
        ]);
    });

    it("reports what was given up also where the answer comes behind a close, and nothing else then", async () => {
        const told: string[] = [];
        const next = Promise.withResolvers<unknown>();
        const submitted: unknown[] = [];
        const drain = createMemoryCaptureDrain(
            {
                call: async ({ method, body }) => {
                    if (method === "memory.capture.next") return await next.promise;
                    submitted.push(sent(method, body));
                    return { state: "pending", given_up: 1 };
                },
            },
            async () => {
                told.push("a model was asked");
                throw new NativeCaptureError("cancelled");
            },
            {
                onSettled: (_scope, result) => told.push(result),
                onFailed: () => told.push("failed"),
                onUnread: () => told.push("waits"),
                onGivenUp: (_scope, { count, unopened, elsewhere }, isUnattended) => {
                    const where = `${unopened} unopened, ${elsewhere} elsewhere`;
                    told.push(`${count} given up, ${where}${isUnattended ? ", unattended" : ""}`);
                    throw new Error("the context has ended");
                },
            },
        );
        drain.schedule(scope);
        const closed = drain.close();
        next.resolve({ ...work, given_up: 4, given_up_unopened: 1, given_up_elsewhere: 2 });
        await closed;
        expect(told).toEqual([
            "4 given up, 1 unopened, 2 elsewhere",
            "1 given up, 0 unopened, 0 elsewhere, unattended",
        ]);
        // The screen is gone, or goes ahead of the answer, so the daemon keeps the number for the next one.
        expect(submitted).toEqual([["submit", true, "cancelled"]]);
    });

    // Rejects a count or a time alone, and a pass that is silent on what waits though it told of no loss.
    it("passes over a loss that this process has shown, and no later one, and none that goes to a log", async () => {
        const waits = { state: "pending", oldest_unread_at_ms: 1_798_000_000_000 };
        const loss = (given_up: number, given_up_last_at_ms: number) => ({
            ...waits,
            given_up,
            given_up_last_at_ms,
        });
        const replies = [loss(2, 5), loss(2, 5), loss(2, 7), loss(3, 7), loss(3, 7)];
        const told: string[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => replies.shift() }, noExecutor, {
            onSettled: () => undefined,
            onFailed: () => told.push("failed"),
            onUnread: () => told.push("waits"),
            onGivenUp: (_scope, lost, isUnattended) => {
                told.push(`${lost.count} at ${lost.lastAtMs}${isUnattended ? ", unattended" : ""}`);
                if (!isUnattended) noteLossTold(lost);
            },
        });
        for (const isUnattended of [false, false, false, false, true]) {
            drain.schedule({ ...scope, isUnattended: () => isUnattended });
            await drain.settle();
        }
        expect(told).toEqual(["2 at 5", "waits", "2 at 7", "3 at 7", "3 at 7, unattended"]);
    });

    it("tells what was given up alone, and what waits by a later pass", async () => {
        const waiting = { state: "pending", oldest_unread_at_ms: 1_798_000_000_000 };
        const replies = [{ ...waiting, given_up: 2, given_up_unopened: 1 }, waiting];
        const told: string[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => replies.shift() }, noExecutor, {
            onSettled: (_scope, result) => told.push(result),
            onFailed: () => told.push("failed"),
            onUnread: (_scope, { oldestAtMs }) => told.push(`waits since ${oldestAtMs}`),
            onGivenUp: (_scope, { count, unopened }) =>
                told.push(`${count} given up, ${unopened} unopened`),
        });
        for (const _pass of [1, 2]) {
            drain.schedule(scope);
            await drain.settle();
        }
        expect(told).toEqual([
            "2 given up, 1 unopened",
            "pending",
            "waits since 1798000000000",
            "pending",
        ]);
    });

    describe("behind a provider that refuses", () => {
        type End = "answered" | "answered at length" | NativeCaptureError["code"];

        const REST_MS = 30 * 60 * 1000;

        /** A drain of a queue of `texts` for each project. As the daemon does, the queue gives out the oldest text that is
         * due. It lets one whose call failed wait for a second, twice as long behind each further one, and rest for half an
         * hour behind the third. The calls end as `ends` says, one after another. Behind that each is refused, and from
         * `backAtMs` on answered. */
        function refusing({
            texts = ["A fact.", "A second fact.", "A third fact."],
            ends = [] as End[],
            backAtMs = Number.POSITIVE_INFINITY,
        } = {}) {
            const states = new Map<string, { failed: number; dueAt: number; isRead: boolean }>();
            const stateOf = (project: string, text: string) => {
                const key = `${project} ${text}`;
                const state = states.get(key) ?? { failed: 0, dueAt: 0, isRead: false };
                states.set(key, state);
                return state;
            };
            const asked: string[] = [];
            const askedAt: number[] = [];
            const claims: string[] = [];
            const told: string[] = [];
            let leased = stateOf("", "");
            const drain = createMemoryCaptureDrain(
                {
                    call: async ({ method, body, sessionId, projectRoot }) => {
                        if (method === "memory.capture.next") {
                            claims.push(sessionId);
                            const left = texts.filter((text) => !stateOf(projectRoot, text).isRead);
                            const due = left.find(
                                (text) => stateOf(projectRoot, text).dueAt <= clock.now(),
                            );
                            if (due === undefined)
                                return { state: left.length > 0 ? "pending" : "ready" };
                            leased = stateOf(projectRoot, due);
                            return { ...work, prompt: due };
                        }
                        if ((body as { error?: unknown }).error === undefined) {
                            leased.isRead = true;
                            return { state: "processed" };
                        }
                        const waitMs = leased.failed < 2 ? 1_000 * 2 ** leased.failed : REST_MS;
                        leased.failed += 1;
                        leased.dueAt = clock.now() + waitMs;
                        return { state: "pending" };
                    },
                },
                async ({ model, prompt }) => {
                    asked.push(prompt);
                    askedAt.push(clock.now());
                    const isBack = clock.now() >= backAtMs;
                    const end = ends.shift() ?? (isBack ? "answered" : "provider_unavailable");
                    if (end === "answered") return { model, text: "[]" };
                    if (end === "answered at length")
                        return { model, text: "x".repeat(work.max_output_bytes + 1) };
                    throw new NativeCaptureError(end);
                },
                {
                    onSettled: (_scope, result) => told.push(result),
                    onFailed: (_scope, error) => told.push((error as NativeCaptureError).code),
                    onGivenUp: ignoreGivenUp,
                },
            );
            const trigger = async (of: Partial<MemoryCaptureScope> = {}) => {
                drain.schedule({ ...scope, ...of });
                await drain.settle();
            };
            /** Ends the pause that stands, and gives how long it was. */
            const endPause = async () => {
                const ms = clock.leftMs();
                await clock.move(ms);
                await drain.settle();
                return ms;
            };
            return { drain, texts, ends, asked, askedAt, claims, told, trigger, endPause };
        }
        const NONE = Number.POSITIVE_INFINITY;

        // Rejects a drain for each trigger, which asks five times here, and a pause that outlives an answer.
        it("asks it once a pause, however many triggers come, and at once again when it has answered", async () => {
            const five = [1, 2, 3, 4, 5].map((at) => `Fact ${at}.`);
            const { ends, texts, asked, told, trigger, endPause } = refusing({ texts: [...five] });
            for (let turn = 0; turn < 5; turn++) await trigger();
            expect(asked).toEqual(five.slice(0, 1));
            expect(told).toEqual(["provider_unavailable"]);
            ends.push(...five.map((): End => "answered"));
            await endPause();
            expect(asked.slice(1)).toEqual(five);
            expect(told).toEqual(["provider_unavailable", "ready"]);
            texts.push("Another fact.");
            await trigger();
            expect(asked.at(-1)).toBe("Another fact.");
        });

        // Rejects a pause of one length, one without a most, and an answer that is heard only where a whole drain ends well.
        it("pauses twice as long behind each further refusal, up to a most, and starts again behind an answer", async () => {
            const texts = ["A fact.", "A second fact.", "A third fact.", "A fourth fact."];
            const { ends, asked, askedAt, trigger, endPause } = refusing({ texts });
            await trigger();
            for (let pause = 0; pause < 6; pause++) await endPause();
            // By the ladder of 16, 32, 64 and 128 seconds.
            expect(askedAt.map((ms) => ms / 1000)).toEqual([0, 16, 48, 112, 240, 368, 496]);
            const [first, second, third] = texts;
            expect(asked).toEqual([first, first, first, second, second, second, third]);
            ends.push("answered", "provider_unavailable");
            await endPause();
            expect(clock.leftMs()).toBe(16_000);
        });

        // Rejects a held trigger that puts the pause's end off.
        it("ends when it was to end, though a trigger comes inside it", async () => {
            const { claims, drain, trigger } = refusing();
            await trigger();
            const half = clock.leftMs() / 2;
            await clock.move(half);
            await trigger();
            expect(claims).toHaveLength(1);
            await clock.move(half);
            await drain.settle();
            expect(claims).toHaveLength(2);
        });

        // Rejects steps that start again as a drain ends, whether or not a model answered.
        it("goes on with its steps behind a drain that asked no model", async () => {
            const { texts, asked, trigger, endPause } = refusing({ texts: ["A fact."] });
            await trigger();
            const first = clock.leftMs();
            for (let pause = 0; pause < 3; pause++) await endPause();
            expect([asked.length, clock.leftMs()]).toEqual([3, NONE]);
            texts.push("Another fact.");
            await trigger();
            expect(clock.leftMs()).toBe(first * 8);
        });

        // Rejects a first pause so short that the three ends behind which the daemon rests a text come of one trigger.
        it("reads a lone text of one trigger behind an outage that ends ahead of the third step", async () => {
            const { asked, told, trigger, endPause } = refusing({
                texts: ["A fact."],
                backAtMs: 47_999,
            });
            await trigger();
            while (clock.leftMs() < NONE) await endPause();
            expect(asked).toHaveLength(3);
            expect(told).toEqual(["provider_unavailable", "provider_unavailable", "ready"]);
        });

        // Rejects a pause behind every failure, and an end of the model that counts as no answer.
        it.each<[End, boolean]>([
            ["cancelled", false],
            ["model_failed", true],
            ["output_limit", true],
            ["answered at length", true],
        ])("makes no pause of an end %s", async (end, isAnswer) => {
            const { ends, asked, trigger, endPause } = refusing({ ends: [end, end] });
            await trigger();
            await trigger();
            expect([asked.length, clock.leftMs()]).toEqual([2, NONE]);
            await trigger();
            const first = clock.leftMs();
            ends.push(end);
            await endPause();
            expect([asked.length, clock.leftMs()]).toEqual([4, NONE]);
            await trigger();
            expect(clock.leftMs()).toBe(isAnswer ? first : first * 2);
        });

        // Rejects one pause for the process, one ladder for it, and an answer that ends the ladder of another project.
        it("runs the drain of another project inside the pause, and keeps the steps of each apart", async () => {
            const { ends, asked, trigger, endPause } = refusing();
            await trigger({ projectRoot: "/a" });
            const first = await endPause();
            await trigger({ projectRoot: "/b" });
            await trigger({ projectRoot: "/a" });
            expect(asked).toHaveLength(3);
            expect(clock.leftMs()).toBe(first);
            ends.push("answered", "model_failed");
            await endPause();
            expect(clock.leftMs()).toBe(first);
            await endPause();
            expect(clock.leftMs()).toBe(first * 4);
        });

        // Rejects a pause that leaves the last message of a sitting for the next session, a held trigger that is told as a
        // failed drain, and a correction that is read ahead of a rule that was refused once or twice.
        it.each([
            1, 2,
        ])("offers what is due inside the pause by the one drain at its end, the oldest first, behind %d refusals", async (refusals) => {
            const { ends, texts, asked, claims, told, trigger, endPause } = refusing({
                texts: ["Indent by tabs."],
            });
            await trigger();
            for (let refusal = 1; refusal < refusals; refusal++) await endPause();
            texts.push("No, indent by spaces.");
            await trigger();
            const refused = Array(refusals).fill("provider_unavailable");
            expect([claims.length, told]).toEqual([refusals, refused]);
            ends.push("answered", "answered");
            await endPause();
            expect(asked.slice(refusals)).toEqual(["Indent by tabs.", "No, indent by spaces."]);
            expect(told).toEqual([...refused, "ready"]);
            expect(clock.leftMs()).toBe(NONE);
        });

        // Rejects an end that waits for a trigger, an opening that takes a turn's place, and one whose session is over.
        it("goes on with the last turn that it held or else the one that failed, and then with each opening", async () => {
            const { ends, claims, drain, trigger, endPause } = refusing({
                texts: ["A fact.", "A second fact."],
            });
            const isOpening = true;
            drain.schedule({ ...scope, sessionId: "first" });
            // It comes while the call of the first one is out.
            await trigger({ sessionId: "second" });
            await endPause();
            expect(claims.splice(0)).toEqual(["first", "second"]);
            await endPause();
            expect(claims.splice(0)).toEqual(["second"]);
            await trigger({ sessionId: "third" });
            await trigger({ sessionId: "last" });
            await trigger({ sessionId: "opened", isOpening });
            await trigger({ sessionId: "over", isOpening, isOver: () => true });
            ends.push("answered");
            await endPause();
            // One turn's claim finds the text, its next one and that of the opening find none.
            expect(claims).toEqual(["last", "last", "opened"]);
        });

        // Rejects an opening that is let go of because a turn waits.
        it("goes on with an opening that failed behind the turn that it held", async () => {
            const { drain, ends, claims, trigger, endPause } = refusing({ texts: ["A fact."] });
            drain.schedule({ ...scope, sessionId: "opened", isOpening: true });
            await trigger({ sessionId: "turn" });
            ends.push("answered");
            await endPause();
            expect(claims).toEqual(["opened", "turn", "turn", "opened"]);
        });

        // Rejects an opening that takes the place of the turn that failed.
        it("goes on with a turn that failed ahead of the opening that it held", async () => {
            const { drain, ends, claims, trigger, endPause } = refusing({ texts: ["A fact."] });
            drain.schedule({ ...scope, sessionId: "turn" });
            await trigger({ sessionId: "opened", isOpening: true });
            ends.push("answered");
            await endPause();
            expect(claims).toEqual(["turn", "turn", "turn", "opened"]);
        });

        // Rejects a pause that waits with the scope that began the drain.
        it("goes on with the pass that was refused, and not with the first one of its drain", async () => {
            const { drain, ends, claims, trigger, endPause } = refusing({
                texts: ["A fact.", "A second fact."],
                ends: ["model_failed"],
            });
            drain.schedule({ ...scope, sessionId: "first" });
            await trigger({ sessionId: "second" });
            ends.push("answered", "answered");
            await endPause();
            expect(claims).toEqual(["first", "second", "second", "second", "second"]);
        });

        // Rejects a held turn that takes the drain that failed with it as its session is deleted.
        it("goes on with an earlier turn where the session of the last one is over by then", async () => {
            const { claims, trigger, endPause } = refusing();
            let isGone = false;
            await trigger({ sessionId: "failed" });
            await trigger({ sessionId: "gone", isOver: () => isGone });
            isGone = true;
            await endPause();
            expect(claims).toEqual(["failed", "failed"]);
        });

        // Rejects a turn that is over and takes the opening of its own session with it.
        it("goes on with an earlier turn and then the opening of a session whose own turn is over by then", async () => {
            const { ends, claims, trigger, endPause } = refusing({ texts: ["A fact."] });
            await trigger({ sessionId: "failed" });
            await trigger({ sessionId: "same", isOver: () => true });
            await trigger({ sessionId: "same", isOpening: true });
            ends.push("answered");
            await endPause();
            expect(claims).toEqual(["failed", "failed", "failed", "same"]);
        });

        // Rejects a pause that holds a harness open at its end, and one that asks behind the close.
        it("is waited for by nothing that settles, and is over with a close", async () => {
            const { drain, claims, trigger, endPause } = refusing();
            const isOver = mock(() => false);
            await trigger();
            await trigger({ isOver });
            expect(clock.leftMs()).toBeLessThan(NONE);
            await drain.settle();
            await drain.close();
            await endPause();
            expect(claims).toHaveLength(1);
            expect(isOver).not.toHaveBeenCalled();
        });

        // Rejects a pause whose timer keeps the harness's process alive. Such a child lives to the pause's end, whose drain is
        // refused as well, and is ended at that second word. So no time is measured, and a slow start costs nothing.
        it("lets its process end while it stands", async () => {
            const module = join(import.meta.dir, "memory-capture.ts");
            const child = Bun.spawn({
                cmd: [
                    process.execPath,
                    "-e",
                    `const { createMemoryCaptureDrain, NativeCaptureError } = await import(${JSON.stringify(module)});
                    const work = ${JSON.stringify(work)};
                    const drain = createMemoryCaptureDrain(
                        { call: async ({ method }) => (method === "memory.capture.next" ? work : { state: "pending" }) },
                        async () => { throw new NativeCaptureError("provider_unavailable"); },
                        { onSettled() {}, onGivenUp() {}, onFailed: () => console.log("refused") },
                    );
                    drain.schedule(${JSON.stringify(scope)});
                    await drain.settle();`,
                ],
                stdout: "pipe",
                stderr: "inherit",
            });
            let said = "";
            for await (const chunk of child.stdout.pipeThrough(new TextDecoderStream())) {
                said += chunk;
                if (said.split("refused").length > 2) child.kill();
            }
            expect(said).toBe("refused\n");
            expect(await child.exited).toBe(0);
        }, 120_000);

        // Rejects a flush that goes on behind such an end. The daemon answers `processed` to a reading whose model failed, and
        // `pending` to one that is to be issued again.
        it("pauses behind a reading that it refused", async () => {
            const ends: NativeCaptureError["code"][] = ["model_failed", "provider_unavailable"];
            const calls: unknown[] = [];
            const drain = createMemoryCaptureDrain(
                {
                    call: async ({ method, body }) => {
                        if (method === "memory.capture.next") return work;
                        const { error } = body as { error?: unknown };
                        calls.push(error);
                        return { state: error === "model_failed" ? "processed" : "pending" };
                    },
                },
                async () => {
                    throw new NativeCaptureError(ends.shift() ?? "cancelled");
                },
                {
                    onSettled: () => undefined,
                    onFailed: () => undefined,
                    onGivenUp: ignoreGivenUp,
                },
            );
            for (let turn = 0; turn < 2; turn++) {
                drain.schedule(scope);
                await drain.settle();
            }
            expect(calls).toEqual(["model_failed", "provider_unavailable"]);
            expect(clock.leftMs()).toBeLessThan(NONE);
        });

        // Rejects a pause that hangs on the daemon's receipt of the failure.
        it.each([
            [
                "its report to the daemon is lost",
                new NativeCaptureError("provider_unavailable"),
                false,
            ],
            ["the executor fails with no class of its own", new Error("the socket closed"), true],
        ])("pauses where %s", async (_, failure, isReported) => {
            let calls = 0;
            const drain = createMemoryCaptureDrain(
                {
                    call: async ({ method }) => {
                        if (method === "memory.capture.next") return work;
                        if (isReported) return { state: "pending" };
                        throw new Error("the connection is gone");
                    },
                },
                async () => {
                    calls += 1;
                    throw failure;
                },
                {
                    onSettled: () => undefined,
                    onFailed: () => undefined,
                    onGivenUp: ignoreGivenUp,
                },
            );
            for (let turn = 0; turn < 2; turn++) {
                drain.schedule(scope);
                await drain.settle();
            }
            expect(calls).toBe(1);
        });
    });
});
