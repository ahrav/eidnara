/**
 * Outside seat h359 (use, usability; statement O2.5): a failing test of the seat, on the seat's own branch. It fails at
 * the default branch's `efdde66b3` and shows the finding `OUTSIDE-use-name-reload-told-as-folder`.
 *
 * A person takes her name out of the user file, as the README's first way to share a rule asks, and reloads inside the
 * session that is open, where Pi reads the name again. The session was captured under her name, so the daemon refuses
 * its messages under none. The folder is the same; what Pi tells her is the notice of a session of another folder, and
 * the status goes on saying that capture is on.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { waitFor } from "../src/bedrock-peer/scenario";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { RULE, shownAs, state } from "../src/standing-rules";

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && detectPiPrereqs().ok && sources.ok;

/** Pi's RPC has no reload of its own, and a command of an extension can ask for one. */
const RELOADER = `export default (pi) =>
    pi.registerCommand("test-reload", { description: "Reloads", handler: (_args, ctx) => ctx.reload() });
`;
const LATER = "Tag every draft document with the word yulp73.";

describe.skipIf(!active)("a name taken out under an open Pi session, behind a reload", () => {
    let product: BedrockProduct | undefined;
    let env: PiIsolatedEnv | undefined;
    let hostRoot: string | undefined;
    let host: HermeticHostStack | undefined;
    let talk: ReturnType<typeof piTalk> | undefined;

    beforeAll(async () => {
        product = await startBedrockProduct();
        hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h359-reload-"))));
        const dataDir = join(hostRoot, "data");
        mkdirSync(dataDir);
        env = createPiIsolatedEnv();
        noteFixtureRoot(env.baseDir);
        writeFileSync(join(env.agentDir, "extensions", "reloader.ts"), RELOADER);
        host = await product.startHost(dataDir, await buildDirectHostFixture());
    }, 600_000);

    afterAll(async () => {
        try {
            await talk?.close();
        } finally {
            try {
                await host?.stop();
            } finally {
                await product?.stop();
            }
        }
        if (env) removeFixtureRoot(env.baseDir);
        if (hostRoot) removeFixtureRoot(hostRoot);
    });

    it("is told as a change of the name, and the status does not say that capture is on", async () => {
        if (!product || !env || !host) throw new Error("nothing was started");
        talk = piTalk(product.peers, env, host, {
            ...(PI_CLI === null ? {} : { command: PI_CLI }),
            principal: "alice",
        });
        const on = talk;
        const status = async (): Promise<string> => {
            const shown = on
                .client()
                .waitForEvent(
                    (event) =>
                        event.type === "extension_ui_request" &&
                        event.method === "notify" &&
                        String(event.message).startsWith("## Eidnara Status"),
                    { label: "/eidnara-status" },
                );
            void on
                .client()
                .sendCommand("prompt", { message: "/eidnara-status" })
                .catch(() => undefined);
            return String((await shown).message);
        };

        // The open session is the one that states the rule, under her name.
        const open = await on.open();
        const hers = await state({ ...on, open: async () => open }, [RULE]);
        expect(hers.has(shownAs(RULE))).toBe(true);

        // The name out of the file, and a reload inside the session: the README's two sentences, taken together.
        const file = join(env.configDir, "eidnara", "eidnara.jsonc");
        const { principal: _taken, ...unnamed } = JSON.parse(readFileSync(file, "utf8"));
        writeFileSync(file, JSON.stringify(unnamed));
        await on.client().sendCommand("prompt", { message: "/test-reload" });
        expect(await status()).toContain("\nName: none\n");

        const before = on.notices.length;
        await on.prompt(LATER);
        const refusal = await waitFor(
            "the notice of the refused session",
            async () =>
                on.notices
                    .slice(before)
                    .find((notice) => notice.includes("not queued for new memory")),
            30_000,
            on.diagnostics,
        );

        // The folder is the one the session began in: what changed is the name. And nothing that is typed in this
        // session is taken in from here on.
        const dialog = await status();
        expect({
            noticeNamesAnotherFolder: refusal.includes("another folder"),
            statusSaysCaptureIsOn: dialog.includes(
                "Capture is on: Eidnara takes in what you say in this session for memory.",
            ),
        }).toEqual({ noticeNamesAnotherFolder: false, statusSaysCaptureIsOn: false });
    }, 300_000);
});
