import { afterEach, describe, expect, it, mock } from "bun:test";
import { isCapturePaused, resetCapturePausesForTest } from "@eidnara/opencode/shared/capture-pause";
import { createFakePi, fakeContext } from "../__tests__/test-utils";
import { registerCapturePauseCommand } from "./eidnara-capture";

afterEach(() => resetCapturePausesForTest());

function harness() {
    const fake = createFakePi();
    registerCapturePauseCommand(fake.pi as never);
    const notify = mock((_text: string, _level?: string) => undefined);
    const run = async (args: string, sessionId = "ses-capture") => {
        const command = fake.commands.get("eidnara-capture") as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        const base = fakeContext(sessionId, "/srv/x");
        await command.handler(args, { ...base, ui: { notify } });
    };
    return { run, notify };
}

describe("Pi /eidnara-capture", () => {
    it("pauses and resumes the session with one notice per command", async () => {
        const { run, notify } = harness();
        await run("pause");
        expect(isCapturePaused("ses-capture")).toBe(true);
        expect(notify).toHaveBeenCalledTimes(1);
        expect(notify.mock.calls[0]?.[0]).toContain("paused for this session");
        expect(notify.mock.calls[0]?.[1]).toBe("warning");
        await run("resume");
        expect(isCapturePaused("ses-capture")).toBe(false);
        expect(notify).toHaveBeenCalledTimes(2);
        expect(notify.mock.calls[1]?.[0]).toContain("pause lifted");
    });

    it("answers an unknown argument and a missing session without pausing", async () => {
        const { run, notify } = harness();
        await run("stop");
        expect(notify.mock.calls[0]?.[0]).toContain("Usage:");
        await run("pause", "");
        expect(notify.mock.calls[1]?.[0]).toContain("No active Pi session");
        expect(isCapturePaused("ses-capture")).toBe(false);
    });
});
