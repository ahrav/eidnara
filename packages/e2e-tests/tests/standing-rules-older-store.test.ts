/**
 * A store that an earlier release filled, opened by this build. The user stated a rule in a session of the release and
 * then updated. Each other test begins with an empty store, so none would see that rule go.
 *
 * It wants the release built beside this tree: `EIDNARA_E2E_RELEASE_FIXTURE` names its `direct_host_fixture`, and
 * `EIDNARA_E2E_RELEASE_PI_PLUGIN` its `packages/pi-plugin` with `dist` in it. Without them nothing is read. Build the
 * whole of the release with `bun run build` at its root, since its plugin loads a package that has no entry before that,
 * and its fixture with a target directory of its own: two trees that share one mix their crates.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { cpSync, existsSync, lstatSync, mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import {
    ASKED,
    memoryBlock,
    RULE,
    requestsFor,
    shownAs,
    standingRules,
    state,
    storedStatements,
    type Talk,
} from "../src/standing-rules";

const releaseFixture = process.env.EIDNARA_E2E_RELEASE_FIXTURE ?? "";
const releasePlugin = process.env.EIDNARA_E2E_RELEASE_PI_PLUGIN ?? "";
const isReleaseHere =
    existsSync(releaseFixture) && existsSync(join(releasePlugin, "dist", "index.js"));
const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = isReleaseHere && rustPrereqs.ok && piPrereqs.ok && sources.ok;
const reason = isReleaseHere
    ? `${rustPrereqs.skipReason ?? ""} ${piPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`
    : "EIDNARA_E2E_RELEASE_FIXTURE and EIDNARA_E2E_RELEASE_PI_PLUGIN name no built release";
if (!active) console.log(`[standing-rules-older-store] NOT READ: ${reason}`);

async function firstRequest(talk: Talk, text: string): Promise<CapturedBedrockRequest> {
    await talk.open();
    await talk.prompt(text);
    const request = requestsFor(talk.peer, text).at(-1);
    if (!request) throw new Error(`the provider got no request\n${talk.diagnostics()}`);
    return request;
}

describe.skipIf(!active)("a rule in a store that an earlier release filled", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    const dirs: string[] = [];
    let release: HermeticHostStack | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;
    let ofRelease: { stored: Map<string, unknown>; request: CapturedBedrockRequest };
    let ofThisBuild: { stored: Map<string, unknown>; request: CapturedBedrockRequest };

    // What fails here was not read, and says nothing of the rule.
    beforeAll(async () => {
        product = await startBedrockProduct();
        env = createPiIsolatedEnv();
        const newDir = (name: string): string => {
            const dir = mkdtempSync(join(tmpdir(), `eidnara-standing-${name}-`));
            dirs.push(dir);
            return dir;
        };
        const releaseDir = newDir("release");
        // The plugin and the daemon are of one release each time, as an install has them.
        symlinkSync(releasePlugin, env.pluginDir, "dir");
        release = await product.startHost(releaseDir, releaseFixture);
        await awaitStore(release, env.workdir);
        talk = piTalk(product.peers, env, release);
        const stored = await state(talk, [RULE, ASKED]);
        ofRelease = { stored, request: await firstRequest(talk, "What did the release keep?") };
        if (!standingRules(ofRelease.request).includes(shownAs(RULE)))
            throw new Error(
                `NOT READ: the release itself does not show the rule\n${talk.diagnostics()}`,
            );
        await talk.close();
        await release.terminateHost();

        const updatedDir = join(newDir("updated"), "data");
        cpSync(releaseDir, updatedDir, {
            recursive: true,
            filter: (from) => !lstatSync(from).isSocket(),
        });
        rmSync(env.pluginDir);
        host = await product.startHost(updatedDir, await buildDirectHostFixture());
        await awaitStore(host, env.workdir);
        talk = piTalk(product.peers, env, host);
        const request = await firstRequest(talk, "What did the update keep?");
        const identity = talk.identity(await talk.open());
        ofThisBuild = { stored: await storedStatements(host, identity), request };
    }, 1_500_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await release?.stop().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [...dirs, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("was the user's own statement to the release, and the sentence behind a question was not", () => {
        expect(ofRelease.stored.get(shownAs(RULE))).toBe("visible");
        expect(ofRelease.stored.get(shownAs(ASKED))).toBe("labeled");
    });

    it("stands in the first request behind the update, and nobody said it again", () => {
        expect(ofThisBuild.stored.get(shownAs(RULE))).toBe("visible");
        expect(standingRules(ofThisBuild.request)).toContain(shownAs(RULE));
    });

    it("leaves for the search what was for the search alone", () => {
        expect(ofThisBuild.stored.get(shownAs(ASKED))).toBe("labeled");
        expect(memoryBlock(ofThisBuild.request)).not.toContain(ASKED.quote);
    });
});

describe.skipIf(active || process.env.EIDNARA_E2E_REQUIRE_RELEASE !== "1")(
    "a store that an earlier release filled: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_RELEASE=1", () => {
            expect(active, reason).toBe(true);
        });
    },
);
