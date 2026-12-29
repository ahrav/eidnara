import { describe, expect, it } from "bun:test";
import {
    type CaptureCallTally,
    captureCallsText,
    createMemoryCaptureDrain,
    flushMemoryCapture,
    type MemoryCaptureScope,
    NativeCaptureError,
    newCaptureCallTally,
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
    it("hands the rejected memories a drain's end names to the hook, with the session that asked", async () => {
        const [first, second] = ["a", "b"].map((digit) => `mem_${digit.repeat(32)}`);
        const answers = [
            { state: "ready", rejected_repeats: [first, "mem_short", 7, second, first] },
            { state: "pending", rejected_repeats: [second] },
            { state: "disabled", rejected_repeats: [first] },
            { state: "ready", rejected_repeats: first },
            { state: "ready", rejected_repeats: [] },
            { state: "stale", rejected_repeats: [first] },
        ];
        const repeats: unknown[] = [];
        const failed: unknown[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => answers.shift() }, noExecutor, {
            onSettled: () => undefined,
            onFailed: (_scope, error) => failed.push(error),
            onGivenUp: () => undefined,
            onRepeats: (asked, memories) => repeats.push([asked.sessionId, memories]),
        });
        for (const sessionId of ["first", "second", "third", "fourth", "fifth", "sixth"]) {
            drain.schedule({ ...scope, sessionId });
            await drain.settle();
        }
        expect(failed).toEqual([]);
        expect(repeats).toEqual([
            ["first", [first, second]],
            ["second", [second]],
        ]);
        expect(rejectedRepeatNotice([first])).toBe(
            `You took this rule out of memory before, so it stays out. To bring it back, try this and then state it again:\n/eidnara-memory-mark mark_stale ${first}`,
        );
        expect(rejectedRepeatNotice([first, second])).toBe(
            `You took these rules out of memory before, so they stay out. To bring one back, try this with its id in place of ID and then state it again:\n/eidnara-memory-mark mark_stale ID\n${first}\n${second}`,
        );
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
            onGivenUp: (passScope, count) => {
                reported.push([passScope.sessionId, count]);
                throw new Error("hook bug");
            },
            onSettled: (_scope, result) => outcomes.push(result),
            onFailed: (_scope, error) => outcomes.push((error as Error).name),
        });
        for (let pass = 0; pass < passes; pass++) {
            drain.schedule({ ...scope, sessionId: `s${pass}` });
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
                onGivenUp: (_scope, count, _unopened, _elsewhere, wasUnattended) =>
                    heard.push([count, wasUnattended]),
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
                onGivenUp: (_scope, count, unopened, elsewhere, isUnattended) => {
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

    it("tells what was given up alone, and what waits by a later pass", async () => {
        const waiting = { state: "pending", oldest_unread_at_ms: 1_798_000_000_000 };
        const replies = [{ ...waiting, given_up: 2, given_up_unopened: 1 }, waiting];
        const told: string[] = [];
        const drain = createMemoryCaptureDrain({ call: async () => replies.shift() }, noExecutor, {
            onSettled: (_scope, result) => told.push(result),
            onFailed: () => told.push("failed"),
            onUnread: (_scope, { oldestAtMs }) => told.push(`waits since ${oldestAtMs}`),
            onGivenUp: (_scope, count, unopened) =>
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
});

describe("the count of capture's own model calls", () => {
    const exchange = (works: number) => {
        let issued = 0;
        return {
            call: async ({ body }: { body: unknown }) => {
                if ((body as Record<string, unknown>).method === "memory.capture.submit")
                    return { state: "processed" };
                return issued++ < works ? work : { state: "ready" };
            },
        };
    };
    /** The count that `flush` filled, without the time it began. */
    async function counted(
        flush: (calls: CaptureCallTally) => Promise<unknown>,
    ): Promise<Omit<CaptureCallTally, "sinceMs">> {
        const { sinceMs: _since, ...calls } = await (async () => {
            const tally = newCaptureCallTally();
            await flush(tally).catch(() => undefined);
            return tally;
        })();
        return calls;
    }
    const none = { answered: 0, unreported: 0, cut: 0, unanswered: 0, input: 0, output: 0 };
    const unused = [undefined, undefined, undefined, undefined] as const;

    it("holds each answered call once, with the tokens its harness reported and no others", async () => {
        const usages = [{ input: 3018, output: 27 }, undefined, { input: 15325, output: 47 }];
        const calls = await counted((tally) =>
            flushMemoryCapture(
                exchange(3),
                scope,
                async (request, _signal, reportUsage) => {
                    const usage = usages.shift();
                    if (usage) reportUsage?.(usage);
                    return { model: request.model, text: '{"version":1}' };
                },
                ...unused,
                tally,
            ),
        );
        // 3018 + 15325 and 27 + 47, worked by hand; the call with no report adds a call and no token.
        expect(calls).toEqual({ ...none, answered: 3, unreported: 1, input: 18343, output: 74 });
    });

    it("holds a refused call as one without an answer, and a call that a close ended as cut", async () => {
        const refused = await counted((tally) =>
            flushMemoryCapture(
                exchange(1),
                scope,
                async () => {
                    throw new NativeCaptureError("provider_unavailable");
                },
                ...unused,
                tally,
            ),
        );
        expect(refused).toEqual({ ...none, unanswered: 1 });

        const live = new AbortController();
        const cut = await counted(async (tally) => {
            const flushing = flushMemoryCapture(
                exchange(1),
                scope,
                // The interrupted executor reports a word of its stream's, which the close outranks.
                (_work, signal) =>
                    new Promise((_resolve, reject) => {
                        signal.addEventListener("abort", () =>
                            reject(new NativeCaptureError("provider_unavailable")),
                        );
                    }),
                live.signal,
                undefined,
                undefined,
                undefined,
                tally,
            ).catch(() => undefined);
            await tick();
            live.abort();
            await flushing;
        });
        expect(cut).toEqual({ ...none, cut: 1 });
    });

    it("holds an answer that the pump refuses once, as the answered call it was", async () => {
        const calls = await counted((tally) =>
            flushMemoryCapture(
                exchange(1),
                scope,
                async (_work, _signal, reportUsage) => {
                    reportUsage?.({ input: 40, output: 2 });
                    return { model: "another/model", text: "{}" };
                },
                ...unused,
                tally,
            ),
        );
        expect(calls).toEqual({ ...none, answered: 1, input: 40, output: 2 });
    });

    it("counts in the drain's own count, which another drain does not share", async () => {
        const answering = async (request: { model: string }) => ({
            model: request.model,
            text: '{"version":1}',
        });
        const hooks = { onSettled: () => {}, onFailed: () => {}, onGivenUp: () => {} };
        const one = createMemoryCaptureDrain(exchange(2), answering, hooks);
        const other = createMemoryCaptureDrain(exchange(0), answering, hooks);
        one.schedule(scope);
        other.schedule(scope);
        await Promise.all([one.settle(), other.settle()]);
        expect(one.calls.answered).toBe(2);
        expect(other.calls.answered).toBe(0);
    });

    it("says in one line what was called, and nothing where no call was made", () => {
        const empty = { ...none, sinceMs: Date.UTC(2026, 11, 29, 5, 17, 6) };
        expect(captureCallsText(empty)).toBeUndefined();
        expect(
            captureCallsText({
                ...empty,
                answered: 52,
                unreported: 1,
                cut: 4,
                unanswered: 29,
                input: 542635,
                output: 2350,
            }),
        ).toBe(
            "Memory capture made 85 model calls from this harness since 05:17 UTC: 52 answered (542,635 tokens in, 2,350 out, 1 with no count), 4 cut by a close, 29 without an answer. Your harness's session totals leave them out.",
        );
        expect(captureCallsText({ ...empty, cut: 1 })).toBe(
            "Memory capture made 1 model call from this harness since 05:17 UTC: 0 answered, 1 cut by a close. Your harness's session totals leave them out.",
        );
    });
});
