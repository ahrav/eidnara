import { afterEach, describe, expect, it } from "bun:test";
import {
    applyCapturePause,
    CAPTURE_PAUSED_STATUS_LINE,
    captureNotBefore,
    capturePausedForWindow,
    forgetCapturePause,
    isCapturePaused,
    parseCapturePauseArgs,
    resetCapturePausesForTest,
} from "./capture-pause";

afterEach(() => resetCapturePausesForTest());

describe("capture pause", () => {
    it("parses pause, resume, and an empty argument, and refuses any other word", () => {
        expect(parseCapturePauseArgs(" Pause ")).toBe("pause");
        expect(parseCapturePauseArgs("resume")).toBe("resume");
        expect(parseCapturePauseArgs("")).toBe("show");
        expect(parseCapturePauseArgs("stop")).toBeUndefined();
    });

    it("pauses and resumes one session and answers each change with one notice", () => {
        const paused = applyCapturePause("a", "pause");
        expect(paused.level).toBe("warning");
        expect(paused.text).toContain("paused for this session");
        expect(paused.text).toContain("stay queued");
        expect(isCapturePaused("a")).toBe(true);
        expect(isCapturePaused("b")).toBe(false);
        expect(applyCapturePause("a", "pause").text).toContain("already paused");
        expect(applyCapturePause("a", "show").text).toContain(CAPTURE_PAUSED_STATUS_LINE);

        expect(applyCapturePause("a", "resume", 5_000).text).toContain("on again");
        expect(isCapturePaused("a")).toBe(false);
        expect(applyCapturePause("a", "resume").text).toContain("already on");
        expect(applyCapturePause("a", "show").text).toContain("on for this session");
    });

    it("offers a resumed session only messages written after its latest resume", () => {
        expect(captureNotBefore("a", 100)).toBe(100);
        applyCapturePause("a", "pause");
        applyCapturePause("a", "resume", 5_000);
        expect(captureNotBefore("a", 100)).toBe(5_001);
        expect(captureNotBefore("a", 9_000)).toBe(9_000);
        applyCapturePause("a", "pause");
        expect(captureNotBefore("a", 100)).toBe(5_001);
        applyCapturePause("a", "resume", 7_000);
        expect(captureNotBefore("a", 100)).toBe(7_001);
    });

    it("holds a window out while paused and while it holds a message from before the resume", () => {
        const times = (values: Array<number | undefined>) => (index: number) => values[index];
        expect(capturePausedForWindow("a", 2, times([1, 2]))).toBe(false);
        applyCapturePause("a", "pause");
        expect(capturePausedForWindow("a", 1, times([9_999]))).toBe(true);
        applyCapturePause("a", "resume", 5_000);
        expect(capturePausedForWindow("a", 2, times([4_000, 6_000]))).toBe(true);
        expect(capturePausedForWindow("a", 1, times([5_000]))).toBe(true);
        expect(capturePausedForWindow("a", 2, times([6_000, undefined]))).toBe(true);
        expect(capturePausedForWindow("a", 2, times([5_001, 6_000]))).toBe(false);
        expect(capturePausedForWindow("b", 1, times([1]))).toBe(false);
    });

    it("forgets a session's pause and its resume bound", () => {
        applyCapturePause("a", "pause");
        applyCapturePause("a", "resume", 5_000);
        forgetCapturePause("a");
        expect(captureNotBefore("a", 100)).toBe(100);
        expect(capturePausedForWindow("a", 1, () => 1)).toBe(false);
    });

    it("shares one registry across module instances through globalThis", async () => {
        applyCapturePause("a", "pause");
        const copy = await import(`./capture-pause.ts?instance=${Date.now()}`);
        expect(copy.isCapturePaused).not.toBe(isCapturePaused);
        expect(copy.isCapturePaused("a")).toBe(true);
    });
});
