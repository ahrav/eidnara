import { describe, expect, it, mock, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import * as formatting from "@eidnara/opencode/hooks/context/read-session-formatting";
import {
    clearPiSystemPromptSession,
    observePiSystemPrompt,
    piSystemPromptStateFor,
} from "./system-prompt";
import { PiBranchIndex } from "./transform/pi-branch";

describe("Pi system prompt observation", () => {
    it("replays only when the projected system entries or observation settings can have changed", () => {
        const manager = SessionManager.inMemory();
        const branch = new PiBranchIndex();
        const id = manager.getSessionId();
        const read = mock(() => "prompt");
        const config = { enabled: true, skip_signatures: [] as string[] };
        const observe = (preset: "full" | "light" = "full") =>
            observePiSystemPrompt(id, config, preset, read, () =>
                branch.systemPromptRevision(manager),
            );
        try {
            const first = manager.appendMessage({ role: "system", content: "one", timestamp: 1 });
            const digest = observe();
            expect(digest).toBe(createHash("md5").update("prompt").digest("hex"));
            const user = manager.appendMessage({
                role: "user",
                content: "ordinary turn",
                timestamp: 2,
            });
            expect(observe()).toBe(digest);
            expect(read).toHaveBeenCalledTimes(1);
            manager.appendMessage({ role: "system", content: "two", timestamp: 3 });
            observe();
            expect(read).toHaveBeenCalledTimes(2);
            manager.appendCompaction("summary", first, 10);
            observe();
            expect(read).toHaveBeenCalledTimes(3);
            manager.appendContextEdit(user, null);
            observe();
            expect(read).toHaveBeenCalledTimes(4);
            manager.branch(first);
            observe();
            expect(read).toHaveBeenCalledTimes(5);
            expect(observe("light")).not.toBe(digest);
            config.skip_signatures.push("prompt");
            expect(observe("light")).toBe("");
            expect(piSystemPromptStateFor(id)).toBeUndefined();
            expect(observe("light")).toBe("");
            expect(read).toHaveBeenCalledTimes(7);
        } finally {
            clearPiSystemPromptSession(id);
        }
    });

    it("retries an unavailable count and reuses a known count on identical turns", () => {
        const id = "ses-prompt-count";
        const revision = Symbol();
        const observe = () =>
            observePiSystemPrompt(
                id,
                undefined,
                "full",
                () => "Same prompt",
                () => revision,
            );
        const count = spyOn(formatting, "estimateTokens")
            .mockImplementationOnce(() => {
                throw new Error("tokenizer unavailable");
            })
            .mockReturnValue(8);
        try {
            observe();
            expect(piSystemPromptStateFor(id)?.systemPromptTokens).toBeNull();
            observe();
            expect(piSystemPromptStateFor(id)?.systemPromptTokens).toBe(8);
            observe();
            expect(count).toHaveBeenCalledTimes(2);
            observePiSystemPrompt(id, undefined, "full", () => "Changed prompt");
            expect(count).toHaveBeenCalledTimes(3);
        } finally {
            count.mockRestore();
            clearPiSystemPromptSession(id);
        }
    });
});
