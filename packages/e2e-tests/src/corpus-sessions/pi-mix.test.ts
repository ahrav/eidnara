import { describe, expect, it } from "bun:test";

import { type PiMixHarness, runPiCommonMix } from "./pi-mix.ts";

describe("runPiCommonMix", () => {
    // Capture refuses a pass handed off while an earlier pass's job holds the publication slot,
    // and no pass after the closing one offers its records. The test rejects a mix that sends
    // the closing prompt with no wait on capture, one that starts the wait without awaiting it,
    // one that waits behind the closing prompt, one that starts the wait before the turn ahead of
    // it has resolved, and one that resolves before its closing prompt has.
    it("sends the closing prompt once the turn before it and capture have settled", async () => {
        const order: string[] = [];
        const harness: PiMixHarness = {
            session: {
                async prompt(text) {
                    order.push(`sent: ${text}`);
                    await Bun.sleep(1);
                    order.push(`resolved: ${text}`);
                },
                async abort() {},
                subscribe: () => () => {},
                messages: [],
            },
            respond() {},
        };
        const waiting = Promise.withResolvers<void>();
        const idle = Promise.withResolvers<void>();
        const mix = runPiCommonMix(harness, {
            async settledSourceCapture() {
                order.push("wait starts");
                waiting.resolve();
                await idle.promise;
                order.push("capture idle");
            },
        }).then(() => order.push("mix resolved"));

        // A mix that never waits ends here instead, and the order below names it.
        await Promise.race([waiting.promise, mix]);
        // While capture is busy nothing more is sent, however long it stays busy.
        await Bun.sleep(5);
        expect(order).toEqual([
            "sent: read the readme",
            "resolved: read the readme",
            "wait starts",
        ]);

        idle.resolve();
        await mix;
        expect(order.slice(3)).toEqual([
            "capture idle",
            "sent: close the session",
            "resolved: close the session",
            "mix resolved",
        ]);
    });
});
