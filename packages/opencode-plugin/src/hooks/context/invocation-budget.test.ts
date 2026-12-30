import { describe, expect, it } from "bun:test";
import { chargeInvocation, harnessProfile, validateInvocation } from "./invocation-budget";

const BUDGET = { headroomPermille: 250, profile: "opencode-heuristic" } as const;

describe("invocation budget", () => {
    it("charges UTF-8 bytes with headroom and a fixed heuristic identity", () => {
        const lengths = [40, 120, 7];
        const charge = chargeInvocation(lengths, BUDGET);
        expect(charge.entries).toBe(3);
        expect(charge.bytes).toBe(167);
        expect(charge.estimatedTokens).toBe(Math.ceil(167 / 3.5));
        expect(charge.chargedTokens).toBe(Math.ceil((charge.estimatedTokens * 1250) / 1000));
        expect(charge.profile).toEqual({
            identity: "opencode-heuristic",
            revision: "utf8-bytes-div-3.5-v1",
            authority: "heuristic",
        });
        expect(harnessProfile("pi-heuristic").revision).toBe("utf8-bytes-div-3.5-v1");
        expect(chargeInvocation([lengths[2]!], BUDGET).chargedTokens).toBeLessThan(
            charge.chargedTokens,
        );
    });

    it("admits at the limit, refuses one below it when the surface grows, and never refuses a shrinking surface", () => {
        const candidate = [40, 120, 7];
        const incoming = [40, 120];
        const charged = chargeInvocation(candidate, BUDGET).chargedTokens;
        expect(
            validateInvocation(candidate, incoming, { ...BUDGET, maxTokens: charged }),
        ).toMatchObject({ ok: true, reason: "fits" });
        const over = validateInvocation(candidate, incoming, {
            ...BUDGET,
            maxTokens: charged - 1,
        });
        expect(over.ok).toBe(false);
        if (!over.ok) {
            expect(over.limit).toBe(charged - 1);
            expect(over.incoming.bytes).toBe(160);
            expect(over.candidate.bytes).toBe(167);
        }
        expect(validateInvocation(incoming, candidate, { ...BUDGET, maxTokens: 1 })).toMatchObject({
            ok: true,
            reason: "shrinks",
        });
        expect(validateInvocation(candidate, candidate, { ...BUDGET, maxTokens: 1 })).toMatchObject(
            { ok: true, reason: "shrinks" },
        );
    });

    it("counts the host messages a decline serves before the window against a growing candidate", () => {
        const candidate = [40, 120, 7];
        const incoming = [40, 120];
        const budget = { ...BUDGET, maxTokens: 1 };
        expect(validateInvocation(candidate, incoming, budget, () => 7)).toMatchObject({
            ok: true,
            reason: "shrinks",
        });
        expect(validateInvocation(candidate, incoming, budget, () => 6).ok).toBe(false);
        expect(validateInvocation(candidate, incoming, budget, () => undefined).ok).toBe(false);
        let read = 0;
        validateInvocation(candidate, incoming, { ...budget, maxTokens: 1_000 }, () => ++read);
        expect(read).toBe(0);
    });

    it("asks the before-window reader only for the bytes the candidate grows by", () => {
        const needs: number[] = [];
        const result = validateInvocation(
            [40, 120, 7],
            [40, 120],
            { ...BUDGET, maxTokens: 1 },
            (needed) => {
                needs.push(needed);
                return needed;
            },
        );
        expect(result).toMatchObject({ ok: true, reason: "shrinks" });
        expect(needs).toEqual([7]);
    });

    it("admits a candidate over the limit that adds at most a quarter of it to what a decline serves", () => {
        const incoming = [350_000];
        const budget = { ...BUDGET, maxTokens: 50_000, latestInputBytes: () => 0 };
        // 35,000 bytes are 10,000 estimated tokens and 12,500 with headroom.
        expect(validateInvocation([35_000, ...incoming], incoming, budget)).toMatchObject({
            ok: true,
            reason: "small_growth",
            candidate: { bytes: 385_000 },
        });
        expect(validateInvocation([35_001, ...incoming], incoming, budget).ok).toBe(false);
        expect(validateInvocation([35_001, ...incoming], incoming, budget, () => 1).ok).toBe(true);
        // What was not read ahead of the window can be what the user sent last.
        expect(validateInvocation([7_000, ...incoming], incoming, budget, () => 0).ok).toBe(true);
        expect(validateInvocation([7_000, ...incoming], incoming, budget, () => undefined).ok).toBe(
            false,
        );
    });

    it("grants the quarter from a limit of 48,000 on, beside a known 20,000 tokens of text at most", () => {
        const incoming = [350_000];
        const at = (maxTokens: number, latest: number | undefined) =>
            validateInvocation([7_000, ...incoming], incoming, {
                ...BUDGET,
                maxTokens,
                latestInputBytes: () => latest,
            }).ok;
        expect([at(48_000, 70_000), at(47_999, 70_000)]).toEqual([true, false]);
        expect([at(48_000, 70_001), at(48_000, undefined)]).toEqual([false, false]);
    });

    // 167 bytes are 48 tokens, and 60 charged. Rejects a count that admits by its sign or declines by an endless figure.
    it("goes by the charge where the count is negative, zero or no finite number", () => {
        const candidate = [40, 120, 7];
        for (const counted of [-1, 0, Number.NaN, Number.POSITIVE_INFINITY]) {
            const at = (maxTokens: number) =>
                validateInvocation(candidate, [40, 120], {
                    ...BUDGET,
                    maxTokens,
                    countedTokens: () => counted,
                });
            expect(at(60)).toMatchObject({ ok: true, reason: "fits" });
            expect(at(59)).toMatchObject({ ok: false, limit: 59, countedTokens: undefined });
        }
    });

    it("keeps its rules for a candidate that only the count has over the limit", () => {
        const incoming = [70_000];
        const at = (candidate: number[], before?: () => number, latest?: number) =>
            validateInvocation(
                candidate,
                incoming,
                {
                    ...BUDGET,
                    maxTokens: 50_000,
                    latestInputBytes: () => latest,
                    countedTokens: () => 50_001,
                },
                before,
            );
        const reasons = [
            at([69_999]),
            at([70_007], () => 7),
            at([7_000, ...incoming], undefined, 0),
        ];
        expect(reasons).toMatchObject([
            { ok: true, reason: "shrinks" },
            { ok: true, reason: "shrinks" },
            { ok: true, reason: "small_growth" },
        ]);
        expect(at([7_000, ...incoming])).toMatchObject({ ok: false, countedTokens: 50_001 });
    });

    it("gates nothing when the host has not reported a limit", () => {
        expect(
            validateInvocation([1 << 20], [], { ...BUDGET, maxTokens: undefined }),
        ).toMatchObject({ ok: true, reason: "limit_unknown" });
    });
});
