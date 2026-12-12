import { describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as formatting from "@eidnara/opencode/hooks/context/read-session-formatting";
import {
    createPromptSurfaceGuidanceEpochCache,
    createPromptSurfaceRuntime,
} from "@eidnara/opencode/shared/prompt-surface-runtime";
import {
    clearPiSystemPromptSession,
    piSystemPromptStateFor,
    recordPiSystemPrompt,
} from "./system-prompt";

describe("Pi prompt-surface guidance epochs", () => {
    it("keeps the observed hash stable within a preset and distinguishes authored light", () => {
        const directory = mkdtempSync(join(tmpdir(), "pi-prompt-epoch-"));
        const sessionId = "ses-prompt-surface-epoch";
        const warnings: string[] = [];
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: directory,
            warn: (warning) => warnings.push(warning),
        });
        const epochs = createPromptSurfaceGuidanceEpochCache(runtime);
        const config = { default: "full" as const, models: { "provider/light": "light" as const } };
        const observe = (model: string) => {
            const selection = epochs.resolve(sessionId, config, model);
            recordPiSystemPrompt(sessionId, "Base prompt", selection.preset);
            return piSystemPromptStateFor(sessionId);
        };
        try {
            const full = observe("provider/full");
            expect(full?.systemPromptTokens ?? 0).toBeGreaterThan(0);
            expect(observe("provider/full")).toEqual(full);
            const light = observe("provider/light");
            expect(light?.systemPromptHash).not.toBe(full?.systemPromptHash);
            expect(observe("provider/light")).toEqual(light);
            expect(warnings).toEqual([]);
        } finally {
            clearPiSystemPromptSession(sessionId);
            rmSync(directory, { recursive: true, force: true });
        }
        expect(piSystemPromptStateFor(sessionId)).toBeUndefined();
    });

    it("retries an unavailable count and reuses a known count on identical turns", () => {
        const sessionId = "ses-prompt-count";
        const count = spyOn(formatting, "estimateTokens")
            .mockImplementationOnce(() => {
                throw new Error("tokenizer unavailable");
            })
            .mockReturnValue(8);
        try {
            recordPiSystemPrompt(sessionId, "Same prompt", "full");
            expect(piSystemPromptStateFor(sessionId)?.systemPromptTokens).toBeNull();
            recordPiSystemPrompt(sessionId, "Same prompt", "full");
            expect(piSystemPromptStateFor(sessionId)?.systemPromptTokens).toBe(8);
            recordPiSystemPrompt(sessionId, "Same prompt", "full");
            expect(count).toHaveBeenCalledTimes(2);
            recordPiSystemPrompt(sessionId, "Changed prompt", "full");
            expect(count).toHaveBeenCalledTimes(3);
        } finally {
            count.mockRestore();
            clearPiSystemPromptSession(sessionId);
        }
    });

    it("records the date as supplied by Pi instead of substituting an earlier date", () => {
        const sessionId = "ses-current-date";
        try {
            for (const date of ["Mon Jan 01 2024", "Tue Jan 02 2024"]) {
                const prompt = `Base prompt\nToday's date: ${date}`;
                recordPiSystemPrompt(sessionId, prompt, "full");
                expect(piSystemPromptStateFor(sessionId)?.systemPromptHash).toBe(
                    createHash("md5").update(prompt).digest("hex"),
                );
            }
        } finally {
            clearPiSystemPromptSession(sessionId);
        }
    });
});
