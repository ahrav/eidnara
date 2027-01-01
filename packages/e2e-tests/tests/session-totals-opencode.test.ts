/**
 * OpenCode's own total of a session holds what Eidnara's readings of its messages for memory took (#1324): the plugin
 * writes each figure as a part onto the session's newest answer once the turn is over.
 */

import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { DEFAULT_SCRIPTED_TOOL_USAGE as USAGE } from "../src/scripted-tool-call";
import { captureConfig, ScriptedModel } from "../src/statement-roads";

const CONFIG = captureConfig(`mock-anthropic/${MOCK_MODEL_ID}`);

describe.skipIf(!rustPrereqs.ok)("OpenCode's own total of a session", () => {
    let h: RustTestHarness<HermeticHostStack>;

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost(
            { eidnaraConfig: CONFIG.plugin },
            async ({ dataDir }) =>
                HermeticHostStack.start({
                    dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: CONFIG.daemon,
                }),
        );
        // Each request of a turn and of a reading is answered with the same counts, and a reading keeps nothing.
        new ScriptedModel([]).install(h.mock);
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    /** The readings that the provider has answered; `undefined` while one is open or another came a moment ago. */
    const readingsAtRest = async (): Promise<number | undefined> => {
        const readings = () =>
            h.mock
                .requests()
                .filter(({ body }) =>
                    JSON.stringify(body.system ?? "").includes("Extract durable"),
                );
        const before = readings();
        await Bun.sleep(1_500);
        const isAtRest = before.length > 0 && readings().length === before.length;
        return isAtRest && before.every((one) => one.responseCompletedAt)
            ? before.length
            : undefined;
    };

    // Rejects a plugin that queues the figures and never writes them, one that writes them onto another message, and one
    // that takes the figures of the turns' own requests for a reading's.
    it("holds what the readings of a turn took, as one part on the newest answer once the next turn is over", async () => {
        const session = await h.createSession();
        await h.sendPrompt(session, "Use port 4321 for the staging deploys of this project.");
        const read = await waitFor("the readings of the first turn", readingsAtRest, 60_000, () =>
            h.diagnosticLog(),
        );
        await h.sendPrompt(session, "Go on.");
        const db = new Database(join(h.env.dataDir, "opencode", "opencode.db"), { readonly: true });
        try {
            const figures = await waitFor(
                "the part of the readings",
                () => {
                    const parts = db
                        .query("SELECT message_id AS message, data FROM part WHERE session_id = ?")
                        .all(session) as { message: string; data: string }[];
                    const held = parts.filter(
                        ({ data }) => JSON.parse(data).reason === "eidnara_extraction",
                    );
                    return held.length > 0 ? held : undefined;
                },
                30_000,
                () => h.diagnosticLog(),
            );
            const newest = (await h.listMessages(session)).at(-1)?.info;
            expect(figures.map(({ message }) => message)).toEqual([newest?.id ?? ""]);
            expect(newest?.role).toBe("assistant");
            const cache = { read: read * (USAGE.cache_read_input_tokens ?? 0), write: 0 };
            const took = { input: read * USAGE.input_tokens, output: read * USAGE.output_tokens };
            expect(JSON.parse(figures[0]?.data ?? "{}").tokens).toEqual({
                ...took,
                reasoning: 0,
                cache,
            });
            // The session's own row: its two turns and the readings.
            const total = db
                .query(
                    "SELECT tokens_input AS input, tokens_output AS output FROM session WHERE id = ?",
                )
                .get(session);
            const turns = { input: 2 * USAGE.input_tokens, output: 2 * USAGE.output_tokens };
            expect(total).toEqual({
                input: turns.input + took.input,
                output: turns.output + took.output,
            });
        } finally {
            db.close();
        }
    }, 300_000);
});

describe.skipIf(rustPrereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "OpenCode's own total of a session: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rustPrereqs.ok, rustPrereqs.skipReason).toBe(true);
        });
    },
);
