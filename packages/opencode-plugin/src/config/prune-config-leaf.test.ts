import { describe, expect, it } from "bun:test";

import { pruneConfigLeaves } from "./prune-config-leaf";

function pruneOne(block: Record<string, unknown>, path: readonly PropertyKey[]) {
    const result = pruneConfigLeaves(block, [path]);
    return { block: result.block, removed: result.removed[0] };
}

describe("pruneConfigLeaves", () => {
    it("prunes a 2-level leaf and keeps siblings", () => {
        const block = { enabled: false, injection_budget_tokens: 4000 };
        const result = pruneOne(block, ["injection_budget_tokens"]);
        expect(result.block).toEqual({ enabled: false });
        expect(result.removed).toEqual(["injection_budget_tokens"]);
        // original untouched
        expect(block).toEqual({ enabled: false, injection_budget_tokens: 4000 });
    });

    it("prunes the DEEPEST leaf of a 3-level path, preserving a disabled sibling without sharing references", () => {
        const inner = { enabled: false, since_days: 99999 };
        const block = { enabled: true, git_commit_indexing: inner };
        const result = pruneOne(block, ["git_commit_indexing", "since_days"]);
        expect(result.block).toEqual({
            enabled: true,
            git_commit_indexing: { enabled: false },
        });
        expect(result.removed).toEqual(["git_commit_indexing", "since_days"]);
        expect(result.block.git_commit_indexing).not.toBe(inner);
        expect(block.git_commit_indexing).toEqual({ enabled: false, since_days: 99999 });
    });

    it("prunes the owning field when an intermediate segment is not an object", () => {
        const block = { git_commit_indexing: true, keep_me: { enabled: false } };
        const result = pruneOne(block, ["git_commit_indexing", "since_days"]);
        expect(result.removed).toEqual(["git_commit_indexing"]);
        expect(result.block).toEqual({ keep_me: { enabled: false } });
    });

    it("prunes an invalid array-element leaf to its owning field", () => {
        const block = {
            system_prompt_injection: { enabled: true, skip_signatures: [123] },
        };
        const result = pruneOne(block, ["system_prompt_injection", "skip_signatures", 0]);
        expect(result.removed).toEqual(["system_prompt_injection", "skip_signatures"]);
        expect(result.block).toEqual({ system_prompt_injection: { enabled: true } });
    });

    it("returns null when the leaf is absent or the path is empty", () => {
        const block = { auto_search: { enabled: false } };
        expect(pruneOne(block, ["auto_search", "missing"]).removed).toBeNull();
        expect(pruneOne({ a: 1 }, []).removed).toBeNull();
    });

    it("applies paths in order, so a path under an earlier removal reaches nothing", () => {
        const block = { memory: { enabled: false, auto: { a: 1, b: 2 }, c: 3 } };
        const result = pruneConfigLeaves(block, [
            ["memory", "auto"],
            ["memory", "auto", "a"],
            ["memory", "c"],
        ]);
        expect(result.removed).toEqual([["memory", "auto"], null, ["memory", "c"]]);
        expect(result.block).toEqual({ memory: { enabled: false } });
        expect(block).toEqual({ memory: { enabled: false, auto: { a: 1, b: 2 }, c: 3 } });
    });

    it("copies a wide object once for every sibling leaf it removes", () => {
        const keys = Array.from({ length: 2000 }, (_, index) => `k${index}`);
        const wide: Record<string, unknown> = { enabled: false };
        for (const key of keys) wide[key] = 1;
        let copies = 0;
        const counted = new Proxy(wide, {
            ownKeys(target) {
                copies += 1;
                return Reflect.ownKeys(target);
            },
        });
        const block = { memory: counted };
        const result = pruneConfigLeaves(
            block,
            keys.map((key) => ["memory", key]),
        );
        expect(copies).toBe(1);
        expect(result.block).toEqual({ memory: { enabled: false } });
        expect(Object.keys(wide)).toHaveLength(2001);
    });
});
