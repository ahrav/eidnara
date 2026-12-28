import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { type RustPassLine, RustTestHarness } from "../src/rust-harness";
import { whyNotApplied } from "../src/rust-pass-reason";
import { rustPrereqs } from "../src/rust-scenario-support";

/** About 640 KB of prose: the store keeps no text of more than 512 KiB, so the message has a row without its text. */
const TAIL_TOKENS = 160_000;
const TAIL_BYTES_FLOOR = 512 * 1024;
/** Below half the daemon's window cap, where a pass with no coverage sends the whole array. */
const HISTORY_MESSAGES = 350;
const HISTORY_TEXT_BYTES = 3_072;
/** The prompts and replies a window holds beside its synthetic history, at most. */
const NON_HISTORY_MESSAGES = 20;
/** How the log names a pass that met the end of its time, in the walk to its boundary or in the request. */
const OUT_OF_TIME = /deadline expired|\(time budget\)/;

describe.skipIf(!rustPrereqs.ok)("rust transport: whole-array sends with a large tail", () => {
    let h: RustTestHarness;

    beforeAll(async () => {
        h = await RustTestHarness.create({
            modelContextLimit: 50_000_000,
            eidnaraConfig: {
                execute_threshold_percentage: 95,
                protected_tags: 1,
            },
        });
    });

    afterAll(async () => {
        await h?.dispose();
    });

    // The tail is over the memory store's 512 KiB MAX_DURABLE_TEXT_BYTES, which refuses no pass: not the one that
    // meets it, and none behind it. With no coverage every pass sends the whole array, and a body under
    // the daemon's 32 MiB transform limit travels as one unpaged request. The history stays under
    // half the window cap, so no pass is a cold import, fires the summarizer, or archives the head.
    it("sends the whole array unpaged while preserving a large provider-visible tail", async () => {
        const sessionId = await h.createSession();
        await h.sendPrompt(sessionId, "establish the initial module snapshot");
        await h.waitForRustPasses(1);

        h.appendSyntheticHistory(sessionId, {
            count: HISTORY_MESSAGES,
            textBytes: HISTORY_TEXT_BYTES,
        });
        await h.restart({
            eidnaraConfig: {
                execute_threshold_percentage: 95,
                protected_tags: 1,
            },
        });
        const why = (pass: RustPassLine) => whyNotApplied(h.diagnosticLog(), pass);
        const beforePrimed = h.readRustPasses().length;
        await h.sendPrompt(sessionId, "prime the synthetic big-session snapshot", {
            timeoutMs: 300_000,
        });
        let settled = (await h.waitForRustPasses(beforePrimed + 1, 30_000)).at(-1)!;
        // The first pass of a process finds the daemon and connects to it in the time that each pass has. On a loaded
        // machine that time can run out: the request then goes out as it is, and the next pass has its own time.
        for (let probe = 0; !settled.applied && probe < 3; probe += 1) {
            expect(why(settled)).toMatch(OUT_OF_TIME);
            const before = h.readRustPasses().length;
            await h.sendPrompt(sessionId, `settle the synthetic big-session snapshot ${probe}`);
            settled = (await h.waitForRustPasses(before + 1)).at(-1)!;
        }
        expect(settled.applied, why(settled)).toBe(true);
        expect(settled.servedFrom).toBe("transform");
        expect(settled.inputCount).toBeGreaterThan(HISTORY_MESSAGES);
        expect(settled.transportPages).toBe(1);

        const smallSends: RustPassLine[] = [];
        for (let probe = 0; probe < 5; probe += 1) {
            const before = h.readRustPasses().length;
            await h.sendPrompt(sessionId, `small steady-state send ${probe}`);
            smallSends.push((await h.waitForRustPasses(before + 1)).at(-1)!);
        }

        const providerBytesBeforeLargeTail = h.lastMainWireBytes();
        const before = h.readRustPasses().length;
        await h.sendPrompt(sessionId, `large tail send: ${h.ballast(TAIL_TOKENS)}`, {
            timeoutMs: 300_000,
        });
        const largeTail = (await h.waitForRustPasses(before + 1)).at(-1)!;
        const providerBytesAfterLargeTail = h.lastMainWireBytes();

        // Every pass carries its whole native window on the wire, not a tail delta of a few
        // messages: the window's synthetic history bytes, its non-history turns aside.
        const windowHistoryBytes = (pass: RustPassLine) =>
            Math.max(0, pass.inputCount - NON_HISTORY_MESSAGES) * HISTORY_TEXT_BYTES;
        // A fold keeps a suffix of the history, never a tail delta of a few messages.
        expect(smallSends.every((pass) => pass.inputCount > HISTORY_MESSAGES / 2)).toBe(true);
        expect(smallSends.filter((pass) => !pass.applied).map(why)).toEqual([]);
        expect(smallSends.every((pass) => pass.transportBytes > windowHistoryBytes(pass))).toBe(
            true,
        );
        expect(smallSends.every((pass) => pass.transportPages === 1)).toBe(true);

        expect(largeTail.inputCount).toBeGreaterThan(HISTORY_MESSAGES / 2);
        expect(largeTail.applied, why(largeTail)).toBe(true);
        expect(largeTail.transportBytes).toBeGreaterThan(
            windowHistoryBytes(largeTail) + TAIL_BYTES_FLOOR,
        );
        expect(largeTail.transportPages).toBe(1);
        expect(providerBytesAfterLargeTail).toBeGreaterThan(
            providerBytesBeforeLargeTail + TAIL_BYTES_FLOOR,
        );
        expect(h.lastMainWireSerialized()).toContain("large tail send");

        const beforeNext = h.readRustPasses().length;
        await h.sendPrompt(sessionId, "small send behind the large tail");
        const next = (await h.waitForRustPasses(beforeNext + 1)).at(-1)!;
        expect(next.applied, why(next)).toBe(true);
        expect(h.lastMainWireSerialized()).toContain("large tail send");
    }, 600_000);
});
