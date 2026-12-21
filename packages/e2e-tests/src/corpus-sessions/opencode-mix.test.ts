import { describe, expect, it } from "bun:test";

import type { RustTestHarness } from "../rust-harness.ts";
import { closeSession } from "./opencode-mix.ts";

describe("closeSession", () => {
    // The OpenCode twin of the order `pi-mix.test.ts` holds, on the helper both OpenCode mixes
    // end with: it rejects a closing turn sent with no wait on capture, one whose wait is not
    // awaited, one that waits behind its prompt, and one that resolves before its prompt has.
    it("sends the closing prompt once capture has settled", async () => {
        const order: string[] = [];
        const waiting = Promise.withResolvers<void>();
        const idle = Promise.withResolvers<void>();
        // SAFETY: `closeSession` reads these four members of the harness and no other.
        const harness = {
            host: {
                async settledSourceCapture() {
                    order.push("wait starts");
                    waiting.resolve();
                    await idle.promise;
                    order.push("capture idle");
                },
            },
            resetMock() {},
            mock: { setDefault() {} },
            async sendPrompt(sessionId: string, text: string) {
                order.push(`sent to ${sessionId}: ${text}`);
                await Bun.sleep(1);
                order.push(`resolved: ${text}`);
            },
        } as unknown as RustTestHarness;
        const closing = closeSession(harness, "ses_corpus").then(() => order.push("closed"));

        // A closing turn that never waits ends here instead, and the order below names it.
        await Promise.race([waiting.promise, closing]);
        // While capture is busy nothing is sent, however long it stays busy.
        await Bun.sleep(5);
        expect(order).toEqual(["wait starts"]);

        idle.resolve();
        await closing;
        expect(order.slice(1)).toEqual([
            "capture idle",
            "sent to ses_corpus: close the session",
            "resolved: close the session",
            "closed",
        ]);
    });
});
