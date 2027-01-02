import { afterEach, describe, expect, it } from "bun:test";

import {
    type EditedSession,
    EMPTY_ONES,
    emptyOnesIn,
    holdsAnEdit,
    KEPT,
    LATE,
    markSpentOutput,
    outputOf,
    readFile,
    SPENT,
    servedByTheDaemon,
    WITHOUT_A_SUMMARY,
    WITHOUT_AN_EDIT,
} from "../src/history-edits";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const OWN_SUMMARY = "OpenCode's own summary of the start.";

describe.skipIf(!rustPrereqs.ok)("history edits in an OpenCode session without a summary", () => {
    let h: RustTestHarness | undefined;

    afterEach(async () => {
        await h?.dispose();
        h = undefined;
    });

    /** Both the plugin and the daemon go by `config`, as in an install, where they read one file. */
    async function open(config: Record<string, unknown>) {
        const eidnaraConfig = { protected_tags: 1, ...config };
        const harness = await RustTestHarness.createWithHost(
            { modelContextLimit: 30_000, eidnaraConfig },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    daemonConfig: { ...eidnaraConfig, memory: { auto_capture: false } },
                }),
        );
        h = harness;
        const sessionId = await harness.createSession();
        const session: EditedSession = {
            mock: harness.mock,
            workdir: harness.env.workdir,
            prompt: (text) => harness.sendPrompt(sessionId, text),
        };
        return { session, sessionId, harness };
    }

    it.each(WITHOUT_AN_EDIT)(
        "offers no tool, shows no tag and sends no message of its own that holds nothing where %s",
        async (_, config) => {
            const { session, harness } = await open(config);
            await readFile(session, SPENT, "filePath");
            await readFile(session, KEPT, "filePath");
            const requests = session.mock.requests();
            expect(requests.length).toBeGreaterThanOrEqual(4);
            // OpenCode asks for a title beside the four, and the daemon serves no such request.
            await servedByTheDaemon(() => harness.host.logFile(), 4);
            expect(requests.map(holdsAnEdit)).toEqual(
                requests.map(() => ({ tool: false, tag: false })),
            );
            expect(requests.flatMap(emptyOnesIn)).toEqual([]);
            expect(outputOf(requests.at(-1), SPENT)).toBeDefined();
        },
        600_000,
    );

    it.each(WITHOUT_A_SUMMARY)(
        "with compaction.edits, takes out what the agent marked and leaves the summary to OpenCode where %s",
        async (_, config) => {
            const { session, sessionId, harness } = await open(config);
            expect(await markSpentOutput(session, "filePath")).toEqual({
                ahead: [SPENT, KEPT],
                behind: [KEPT],
                full: [KEPT, LATE],
            });
            harness.mock.setDefault({
                text: OWN_SUMMARY,
                usage: { input_tokens: 2_000, output_tokens: 20 },
            });
            const summarized = await fetch(
                `${harness.opencode.url}/session/${sessionId}/summarize`,
                {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
                },
            );
            expect(summarized.status).toBe(200);
            await session.prompt("Go on behind the summary.");
            const requests = harness.mainRequests();
            expect(JSON.stringify(requests.at(-1)?.body.messages)).toContain(OWN_SUMMARY);
            // The provider's cache rests on the two where the history is edited.
            expect(emptyOnesIn(requests.at(-1))).toEqual(EMPTY_ONES);
            // OpenCode's call for its summary offers no tool.
            for (const request of [...requests.slice(0, -2), ...requests.slice(-1)])
                expect(holdsAnEdit(request)).toEqual({ tool: true, tag: true });
            expect(await harness.host.backendRequestCount()).toBe(0);
        },
        600_000,
    );

    it("with compaction.edits, keeps what the agent marked while no pause brings a rewrite", async () => {
        const { session } = await open({ compaction: { edits: true }, cache_ttl: "1h" });
        const { behind, full } = await markSpentOutput(session, "filePath");
        expect(behind).toEqual([SPENT, KEPT]);
        expect(full).toEqual([SPENT, KEPT, LATE]);
    }, 600_000);
});
