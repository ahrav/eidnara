/**
 * An outside seat's failing test (h468, use, usability), on a branch of its own that no ticket lands.
 *
 * A Pi session states a rule and is not folded. The user corrects the rule in another session and goes on in the first
 * one, as `pi -c` does. The next request of that session holds the correction in its block and, behind the block, the
 * user's own message with the old rule. `standing-rules-pi.test.ts` holds that a session whose message a fold took is
 * told of the correction; this file asks the same of a session whose message still stands.
 *
 * The second case fails at the default branch's `77cc66a206`: the block has no line of the change.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    CORRECTED,
    CORRECTION,
    changedRules,
    goneOnWith,
    shownAs,
    standingRules,
} from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok;

describe.skipIf(!active)("a Pi session that stated a rule, goes on, and was not folded", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    let request: CapturedBedrockRequest;

    beforeAll(async () => {
        product = await startBedrockProduct();
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-goes-on-pi-"));
        env = createPiIsolatedEnv();
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        talk = piTalk(product.peers, env, host);
        request = await goneOnWith(talk);
    }, 600_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("holds the correction in its block, and the user's message with the old rule behind the block", () => {
        expect(standingRules(request)).toContain(shownAs(CORRECTION));
        expect(standingRules(request)).not.toContain(shownAs(CORRECTED));
        const messages = request.request?.messages ?? "";
        const block = messages.lastIndexOf("</project-memory>");
        expect(block).toBeGreaterThan(-1);
        expect(messages.indexOf(CORRECTED.typed, block)).toBeGreaterThan(block);
    });

    it("is told of the correction that was made in another session", () => {
        expect(changedRules(request)).not.toEqual([]);
    });
});
