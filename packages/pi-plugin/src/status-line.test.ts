import { describe, expect, it } from "bun:test";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import { MEMORY_STATUS_KEY, registerStatusLine, renderStatusText, showWrapup } from "./status-line";

function reservedWindowContext(sessionId: string, tokens: number) {
    return {
        ...fakeContext(sessionId),
        model: { provider: "anthropic", id: "claude", contextWindow: 100_000, maxTokens: 20_000 },
        getContextUsage: () => ({ tokens, percent: tokens / 1_000, contextWindow: 100_000 }),
    };
}

describe("Pi footer status", () => {
    it("reports live usage against the output-reserved usable window", () => {
        const sessionId = "ses-footer-usable";
        const text = renderStatusText(reservedWindowContext(sessionId, 50_000) as never, sessionId);
        expect(text).toContain("eidnara: 50K (63%)");
        expect(text).not.toContain("(50%)");
        expect(text).toEndWith("· idle");
    });

    it("preserves valid zero-valued usage fields", () => {
        const sessionId = "ses-footer-zero";
        const text = renderStatusText(reservedWindowContext(sessionId, 0) as never, sessionId);
        expect(text).toContain("eidnara: 0 (0%)");
        expect(text).not.toContain("--");
    });

    it("renders placeholders when Pi exposes no usage", () => {
        const sessionId = "ses-footer-no-usage";
        const ctx = { ...fakeContext(sessionId), getContextUsage: undefined };
        expect(renderStatusText(ctx as never, sessionId)).toBe("eidnara: -- (--) · idle");
    });

    it("names a wrapup of the session while its call runs, and a second one ends no word of the first", async () => {
        const sessionId = "ses-footer-wrapup";
        const { ctx, statuses, keys } = statusRecordingContext(sessionId, 50_000);
        const other = statusRecordingContext("ses-footer-other", 50_000);
        const answer = await showWrapup(ctx as never, sessionId, async () => {
            expect(statuses).toEqual(["eidnara: 50K (63%) · wrapup"]);
            expect(renderStatusText(other.ctx as never, "ses-footer-other")).toEndWith("· idle");
            // The daemon refuses a second wrapup at once, and the first goes on.
            const second = showWrapup(ctx as never, sessionId, () =>
                Promise.reject(new Error("busy")),
            );
            await expect(second).rejects.toThrow("busy");
            expect(statuses.at(-1)).toBe("eidnara: 50K (63%) · wrapup");
            return "answer";
        });
        expect(answer).toBe("answer");
        expect(statuses.at(-1)).toBe("eidnara: 50K (63%) · idle");
        expect(new Set(keys)).toEqual(new Set(["eidnara"]));
    });

    it("gives the answer of a wrapup whose context Pi replaced meanwhile", async () => {
        const sessionId = "ses-footer-replaced";
        const { ctx } = statusRecordingContext(sessionId, 50_000);
        const answer = await showWrapup(ctx as never, sessionId, async () => {
            ctx.ui.setStatus = () => {
                throw new Error("This extension ctx is stale");
            };
            return "answer";
        });
        expect(answer).toBe("answer");
    });
});

describe("Pi footer per-turn work", () => {
    it("paints from the reported response usage without reading the branch", async () => {
        const sessionId = "ses-footer-reported";
        const counting = createCountingPi();
        registerStatusLine(counting.pi as never, { projectIdentity: "" });
        const { ctx, statuses } = statusRecordingContext(sessionId, 50_000);
        let usageReads = 0;
        const counted = {
            ...ctx,
            getContextUsage: () => {
                usageReads += 1;
                return ctx.getContextUsage();
            },
        };
        const messageEnd = counting.handlers.get("message_end") as (
            event: unknown,
            context: unknown,
        ) => Promise<void>;
        const agentEnd = counting.handlers.get("agent_end") as (
            event: unknown,
            context: unknown,
        ) => Promise<void>;
        await messageEnd(
            {
                message: {
                    role: "assistant",
                    stopReason: "stop",
                    usage: {
                        input: 10,
                        output: 5,
                        cacheRead: 30_000,
                        cacheWrite: 0,
                        totalTokens: 30_015,
                    },
                },
            },
            counted,
        );
        await agentEnd({}, counted);
        expect(statuses.at(-1)).toBe("eidnara: 30K (38%) · idle");
        expect(usageReads).toBe(0);

        // A response reporting no count leaves the last reported one.
        await messageEnd(
            {
                message: {
                    role: "assistant",
                    stopReason: "stop",
                    usage: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, totalTokens: 0 },
                },
            },
            counted,
        );
        expect(statuses.at(-1)).toBe("eidnara: 30K (38%) · idle");
        // Navigation measures again from Pi's estimate.
        const tree = counting.handlers.get("session_tree") as (
            event: unknown,
            context: unknown,
        ) => Promise<void>;
        await tree({}, counted);
        expect(usageReads).toBe(1);
        expect(statuses.at(-1)).toBe("eidnara: 50K (63%) · idle");
    });
});

describe("Pi footer memory notice", () => {
    it("paints the notice under its own key at session start and clears it at shutdown", async () => {
        for (const notice of ["Memory extraction waits", undefined]) {
            const counting = createCountingPi();
            registerStatusLine(counting.pi as never, {
                projectIdentity: "",
                memoryNotice: () => notice,
            });
            const { ctx, statuses, keys } = statusRecordingContext("ses-footer-memory", 50_000);
            const start = counting.handlers.get("session_start") as (
                event: unknown,
                context: unknown,
            ) => Promise<void>;
            const shutdown = counting.handlers.get("session_shutdown") as (
                event: unknown,
                context: unknown,
            ) => Promise<void>;
            await start({}, ctx);
            expect(keys.at(-1)).toBe(MEMORY_STATUS_KEY);
            expect(statuses.at(-1)).toBe(notice);
            await shutdown({}, ctx);
            expect(keys.at(-1)).toBe(MEMORY_STATUS_KEY);
            expect(statuses.at(-1)).toBeUndefined();
        }
    });

    it("clears a notice that stands where the read of the project's configuration throws", async () => {
        const off = "Memory is off, by a file.";
        let refused = false;
        const counting = createCountingPi();
        const paint = registerStatusLine(counting.pi as never, {
            projectIdentity: "",
            memoryNotice: () => {
                if (refused) throw new Error("the project's file is refused");
                return off;
            },
        });
        const { ctx, statuses, keys } = statusRecordingContext("ses-footer-refused", 50_000);
        paint(ctx as never);
        expect(statuses.at(-1)).toBe(off);
        // The root is now one whose file does not load: the sentence of the earlier project must not stand over it.
        refused = true;
        paint(ctx as never);
        expect(keys.at(-1)).toBe(MEMORY_STATUS_KEY);
        expect(statuses.at(-1)).toBeUndefined();
    });
});

function statusRecordingContext(sessionId: string, tokens: number) {
    const statuses: Array<string | undefined> = [];
    const keys: string[] = [];
    const base = reservedWindowContext(sessionId, tokens);
    const ctx = {
        ...base,
        ui: {
            ...base.ui,
            setStatus: (key: string, text: string | undefined) => {
                keys.push(key);
                statuses.push(text);
            },
        },
    };
    return { ctx, statuses, keys };
}
