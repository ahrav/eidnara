/**
 * OpenCode's own accounting holds what Eidnara's readings of messages for memory took, apart from the session's own
 * total (#1324): the plugin keeps the figure as a part in a child session of the session, which no model is asked for.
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
const TOTALS = "tokens_input AS input, tokens_output AS output";

describe.skipIf(!rustPrereqs.ok)("OpenCode's own accounting of a session's readings", () => {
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

    /** The requests of readings that the provider has answered, once the daemon holds no message of `session` that waits for one. */
    const readingsAtRest = async (session: string) => {
        const identity = { project_root: h.env.workdir, harness: "opencode", session };
        const asked = { method: "memory.capture.status", session_id: session };
        const { pending } = await h.host.contextRequest(identity, asked);
        const readings = h.mock
            .requests()
            .filter(({ body }) => JSON.stringify(body.system ?? "").includes("Extract durable"));
        const isAtRest = pending === 0 && readings.every((one) => one.responseCompletedAt);
        return isAtRest && readings.length > 0 ? readings : undefined;
    };

    // Rejects a plugin that never writes the figures, one that writes them into the session's own total, one that
    // makes a child for each reading or each turn, and a child whose message is sent to a model, read for memory or
    // counted by the daemon.
    it("holds what the readings behind two turns took in one child of the session, whose own total stays at its turns", async () => {
        const session = await h.createSession();
        const db = new Database(join(h.env.dataDir, "opencode", "opencode.db"), { readonly: true });
        const children = () =>
            db.query("SELECT id, title FROM session WHERE parent_id = ?").all(session) as {
                id: string;
                title: string;
            }[];
        const row = (id: string) => db.query(`SELECT ${TOTALS} FROM session WHERE id = ?`).get(id);
        const times = (count: number) => ({
            input: count * USAGE.input_tokens,
            output: count * USAGE.output_tokens,
        });
        try {
            for (const [turn, prompt] of [
                "Use port 4321 for the staging deploys.",
                "Go on.",
            ].entries()) {
                await h.sendPrompt(session, prompt);
                const read = await waitFor(
                    "the readings behind the turn",
                    async () => {
                        const readings = await readingsAtRest(session);
                        const [child] = children();
                        const isKept =
                            JSON.stringify(row(child?.id ?? "")) ===
                            JSON.stringify(times(readings?.length ?? 0));
                        return isKept ? readings : undefined;
                    },
                    90_000,
                    () => h.diagnosticLog(),
                );
                expect(children().map(({ title }) => title.slice(0, 14))).toEqual([
                    "eidnara-usage:",
                ]);
                expect(row(session)).toEqual(times(turn + 1));
                expect(read.length).toBeGreaterThan(turn);
            }
            const [child] = children();
            const parts = db
                .query("SELECT data FROM part WHERE session_id = ?")
                .all(child?.id ?? "") as { data: string }[];
            const kept = parts
                .map(({ data }) => JSON.parse(data))
                .filter(({ type }) => type === "step-finish");
            expect(kept.map(({ reason }) => reason)).toEqual(["eidnara_extraction"]);
            // No model was asked for the child's message, and no reading was made of it.
            const sent = h.mock.requests().map(({ body }) => JSON.stringify(body));
            expect(sent.filter((body) => body.includes("stands under"))).toEqual([]);
        } finally {
            db.close();
        }
    }, 300_000);
});

describe.skipIf(rustPrereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "OpenCode's own accounting of a session's readings: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rustPrereqs.ok, rustPrereqs.skipReason).toBe(true);
        });
    },
);
