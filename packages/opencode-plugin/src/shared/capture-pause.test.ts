import { afterEach, describe, expect, it } from "bun:test";
import {
    applyCapturePause,
    CAPTURE_PAUSED_STATUS_LINE,
    CAPTURE_RESUMED_STATUS_LINE,
    captureGeneration,
    captureNotBefore,
    captureResumeBound,
    captureStatusLine,
    forgetCapturePause,
    isCapturePaused,
    noteSubmittedUserMessage,
    parseCapturePauseArgs,
    resetCapturePausesForTest,
    transformCapturePaused,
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
        expect(applyCapturePause("a", "show").text).toContain("on for this session");
        const paused = applyCapturePause("a", "pause");
        expect(paused.level).toBe("warning");
        expect(paused.text).toContain("paused for this session");
        expect(paused.text).toContain("end of this harness process");
        expect(paused.text).toContain("stay queued");
        expect(paused.text).toContain("`eidnara_memory`");
        expect(paused.text).toContain("a fork of the session");
        expect(isCapturePaused("a")).toBe(true);
        expect(isCapturePaused("b")).toBe(false);
        expect(applyCapturePause("a", "pause").text).toContain("already paused");
        expect(applyCapturePause("a", "show").text).toContain(CAPTURE_PAUSED_STATUS_LINE);

        const resumed = applyCapturePause("a", "resume", 5_000);
        expect(resumed.text).toContain("pause lifted");
        expect(resumed.text).toContain("only the user messages written from now on");
        expect(resumed.text).toContain("agent's answers");
        expect(isCapturePaused("a")).toBe(false);
        expect(applyCapturePause("a", "resume").text).toContain(CAPTURE_RESUMED_STATUS_LINE);
        expect(applyCapturePause("a", "show").text).toContain(CAPTURE_RESUMED_STATUS_LINE);
    });

    it("fits both status lines in the Pi status dialog's inner width", () => {
        expect(CAPTURE_PAUSED_STATUS_LINE.length).toBeLessThanOrEqual(74);
        expect(CAPTURE_RESUMED_STATUS_LINE.length).toBeLessThanOrEqual(74);
        expect(captureStatusLine("a")).toBeUndefined();
        applyCapturePause("a", "pause");
        expect(captureStatusLine("a")).toBe(CAPTURE_PAUSED_STATUS_LINE);
        applyCapturePause("a", "resume");
        expect(captureStatusLine("a")).toBe(CAPTURE_RESUMED_STATUS_LINE);
    });

    it("marks every transform pass from the first pause on, after a resume as well", () => {
        expect(transformCapturePaused("a")).toBe(false);
        applyCapturePause("a", "pause");
        expect(transformCapturePaused("a")).toBe(true);
        applyCapturePause("a", "resume", 5_000);
        expect(transformCapturePaused("a")).toBe(true);
        expect(transformCapturePaused("b")).toBe(false);
    });

    it("bounds a resumed session's checkpoints by its latest resume", () => {
        expect(captureNotBefore("a", 100)).toBe(100);
        expect(captureResumeBound("a")).toBeUndefined();
        applyCapturePause("a", "pause");
        expect(captureResumeBound("a")?.resumedAtMs).toBe(Number.POSITIVE_INFINITY);
        applyCapturePause("a", "resume", 5_000);
        expect(captureNotBefore("a", 100)).toBe(5_001);
        expect(captureNotBefore("a", 9_000)).toBe(9_000);
        expect(captureResumeBound("a")?.resumedAtMs).toBe(5_000);
        applyCapturePause("a", "pause");
        expect(captureNotBefore("a", 100)).toBe(5_001);
        expect(captureResumeBound("a")?.resumedAtMs).toBe(Number.POSITIVE_INFINITY);
        applyCapturePause("a", "resume", 7_000);
        expect(captureNotBefore("a", 100)).toBe(7_001);
        expect(captureResumeBound("a")?.resumedAtMs).toBe(7_000);
    });

    it("records a delivered user message only after the latest resume", () => {
        noteSubmittedUserMessage("a", "never-paused");
        expect(captureResumeBound("a")).toBeUndefined();
        applyCapturePause("a", "pause");
        noteSubmittedUserMessage("a", "while-paused");
        applyCapturePause("a", "resume", 5_000);
        noteSubmittedUserMessage("a", "after-resume");
        expect([...(captureResumeBound("a")?.submittedUserIds ?? [])]).toEqual(["after-resume"]);
        applyCapturePause("a", "pause");
        applyCapturePause("a", "resume", 7_000);
        expect([...(captureResumeBound("a")?.submittedUserIds ?? [])]).toEqual([]);
    });

    it("advances the generation on every pause and resume", () => {
        expect(captureGeneration("a")).toBe(0);
        applyCapturePause("a", "pause");
        const paused = captureGeneration("a");
        applyCapturePause("a", "pause");
        expect(captureGeneration("a")).toBe(paused);
        applyCapturePause("a", "resume");
        expect(captureGeneration("a")).toBe(paused + 1);
        applyCapturePause("a", "pause");
        applyCapturePause("a", "resume");
        expect(captureGeneration("a")).toBe(paused + 3);
    });

    it("forgets one session's pause and its resume bound, leaving its peer's", () => {
        applyCapturePause("a", "pause");
        applyCapturePause("a", "resume", 5_000);
        applyCapturePause("b", "pause");
        forgetCapturePause("a");
        expect(captureNotBefore("a", 100)).toBe(100);
        expect(transformCapturePaused("a")).toBe(false);
        expect(captureResumeBound("a")).toBeUndefined();
        expect(isCapturePaused("b")).toBe(true);
        expect(transformCapturePaused("b")).toBe(true);
    });

    it("shares one registry across module instances through globalThis", async () => {
        applyCapturePause("a", "pause");
        const copy = await import(`./capture-pause.ts?instance=${Date.now()}`);
        expect(copy.isCapturePaused).not.toBe(isCapturePaused);
        expect(copy.isCapturePaused("a")).toBe(true);
    });
});
