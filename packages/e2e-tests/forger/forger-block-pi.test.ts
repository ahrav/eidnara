/**
 * The forger (outside seat h305), end to end in Pi on the typed road: each forgery of the block's grammar is typed
 * as a message of a real Pi session, the product's capture reads it with the scripted extractor (which quotes the
 * message whole as the user's words), and the `<project-memory>` block is read from the first request of a later
 * session as the recording peer holds it.
 *
 * Run: `FORGER_OUT=<dir> bun test forger/forger-block-pi.test.ts` in `packages/e2e-tests`, behind the daemon's
 * `forger_block`, which writes `<dir>/block.jsonl`. The texts are that file's; `FORGER_E2E_SEPS` names the ways to a
 * boundary to take, all of them where it is unset.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { forgeOverBlock, forgeOverConversation } from "../src/forger";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const OUT = process.env.FORGER_OUT;
const sources = detectHarnessRuntimeSources();
const active = OUT !== undefined && rustPrereqs.ok && detectPiPrereqs().ok && sources.ok;

describe.skipIf(!active)("the forger, end to end in Pi on the typed road", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;

    beforeAll(async () => {
        product = await startBedrockProduct();
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-forger-pi-"));
        env = createPiIsolatedEnv();
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        talk = piTalk(product.peers, env, host);
    }, 600_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("types each forgery and reads the block of a later session at the provider", async () => {
        const line = await forgeOverBlock(OUT as string, "pi", talk as ReturnType<typeof piTalk>);
        console.log(line);
        expect(line).toContain("forgeries=");
    }, 3_600_000);

    it("types each forgery of the live conversation's grammar and reads the conversation's request at the provider", async () => {
        const line = await forgeOverConversation(
            OUT as string,
            "pi",
            talk as ReturnType<typeof piTalk>,
        );
        console.log(line);
        expect(line).toContain("forgeries=");
    }, 3_600_000);
});
