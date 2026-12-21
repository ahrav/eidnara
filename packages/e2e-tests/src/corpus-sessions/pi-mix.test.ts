import { describe, expect, it } from "bun:test";

import { type PiMixHarness, runPiCommonMix } from "./pi-mix.ts";

describe("runPiCommonMix", () => {
    // Capture refuses a pass handed off while an earlier pass's job holds the publication slot,
    // and no pass after the closing one offers its records. The test rejects a mix that sends
    // the closing prompt with no wait on capture, one that starts the wait without awaiting it,
    // and one that waits behind the closing prompt.
    it("sends the closing prompt once capture has settled", async () => {
        const order: string[] = [];
        const harness: PiMixHarness = {
            session: {
                async prompt(text) {
                    order.push(`prompt: ${text}`);
                },
                async abort() {},
                subscribe: () => () => {},
                messages: [],
            },
            respond() {},
        };
        await runPiCommonMix(harness, {
            async settledSourceCapture() {
                order.push("settle starts");
                await Bun.sleep(1);
                order.push("settled");
            },
        });
        expect(order).toEqual([
            "prompt: read the readme",
            "settle starts",
            "settled",
            "prompt: close the session",
        ]);
    });
});
