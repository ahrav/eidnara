/**
 * Whose name a session of Pi goes by once the user file names another person: the name of the last load of the
 * extension, which is at Pi's start, at a new session and at a reload. The status says it, and the daemon keeps what is
 * typed under it.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { REQUIRED } from "../src/bedrock-peer/scenario";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { RULE, shownAs, state, storedStatements } from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && sources.ok;

/** Pi's RPC has no reload of its own, and a command of an extension can ask for one. */
const RELOADER = `export default (pi) =>
    pi.registerCommand("test-reload", { description: "Reloads", handler: (_args, ctx) => ctx.reload() });
`;

describe.skipIf(!active)("the name of a Pi session behind a change of the user file", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let dataDir: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;

    beforeAll(async () => {
        product = await startBedrockProduct();
        dataDir = mkdtempSync(join(tmpdir(), "eidnara-named-pi-"));
        env = createPiIsolatedEnv();
        writeFileSync(join(env.agentDir, "extensions", "reloader.ts"), RELOADER);
        host = await product.startHost(dataDir, await buildDirectHostFixture());
        talk = piTalk(product.peers, env, host, {
            ...(PI_CLI === null ? {} : { command: PI_CLI }),
            principal: "alice",
        });
    }, 600_000);

    afterAll(async () => {
        await talk?.close().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await product?.stop();
        for (const dir of [dataDir, env?.baseDir])
            if (dir) rmSync(dir, { recursive: true, force: true });
    });

    it("is kept while the session is open, for what it captures too, and read anew at a new session and at a reload", async () => {
        if (!talk || !env || !host) throw new Error("nothing was started");
        const client = () => (talk as ReturnType<typeof piTalk>).client();
        const file = join(env.configDir, "eidnara", "eidnara.jsonc");
        const names = (principal: string) =>
            writeFileSync(
                file,
                JSON.stringify({ ...JSON.parse(readFileSync(file, "utf8")), principal }),
            );
        const named = async (): Promise<string | undefined> => {
            const shown = client().waitForEvent(
                ({ type, method }) => type === "extension_ui_request" && method === "notify",
                { label: "the status" },
            );
            await client().sendCommand("prompt", { message: "/eidnara-status" });
            return /^Name: (\S+)/m.exec(String((await shown).message))?.[1];
        };
        const sessionId = async () =>
            (await client().sendCommand<{ sessionId?: string }>("get_state")).data?.sessionId;

        const open = await talk.open();
        expect(await named()).toBe("alice");
        names("bob");
        expect(await named()).toBe("alice");

        // The open session is the one that states the rule.
        const hers = await state({ ...talk, open: async () => open }, [RULE]);
        expect(hers.has(shownAs(RULE))).toBe(true);
        const his = { ...talk.identity("ses-bob"), principal: "bob" };
        expect((await storedStatements(host, his)).has(shownAs(RULE))).toBe(false);
        expect(await named()).toBe("alice");

        await client().sendCommand("new_session");
        const next = await sessionId();
        expect(next).not.toBe(open);
        expect(await named()).toBe("bob");

        names("carol");
        expect(await named()).toBe("bob");
        await client().sendCommand("prompt", { message: "/test-reload" });
        expect(await named()).toBe("carol");
        expect(await sessionId()).toBe(next);
    }, 300_000);
});

describe.skipIf(active || !REQUIRED)("a named session in Pi: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(
            active,
            `${rustPrereqs.skipReason ?? ""} ${piPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`,
        ).toBe(true);
    });
});
