import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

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
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

/** What Pi puts ahead of its own summary. */
const PI_COMPACTED = "The conversation history before this point was compacted";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? detectRustModePrereqs() : piPrereqs;
/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

describe.skipIf(!prereqs.ok)("history edits in a Pi session without a summary", () => {
    const cleanups: (() => unknown)[] = [];

    afterEach(async () => {
        const failed: unknown[] = [];
        for (const cleanup of cleanups.splice(0).reverse()) {
            try {
                await cleanup();
            } catch (error) {
                failed.push(error);
            }
        }
        if (failed.length > 0) throw new AggregateError(failed, "a cleanup failed");
    });

    /** Both the extension and the daemon go by `config`, as in an install, where they read one file. */
    async function open(config: Record<string, unknown>) {
        const eidnaraConfig = { protected_tags: 1, ...config };
        const root = noteFixtureRoot(
            realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-edits-"))),
        );
        cleanups.push(() => removeFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir);
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: { ...eidnaraConfig, memory: { auto_capture: false } },
        });
        cleanups.push(() => stack.stop());
        const env = createPiIsolatedEnv();
        noteFixtureRoot(env.baseDir);
        cleanups.push(() => removeFixtureRoot(env.baseDir));
        await awaitStore(stack, env.workdir);
        const h = await PiTestHarness.create({
            env,
            modelContextLimit: 30_000,
            // Pi compacts from 29,000 tokens on.
            piSettingsExtra: {
                compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 1_000 },
            },
            eidnaraConfig: { ...eidnaraConfig, host: { connection_file: stack.connectionFile } },
        });
        cleanups.push(() => h.dispose());
        const session: EditedSession = {
            mock: h.mock,
            workdir: env.workdir,
            prompt: (text) => h.sendPrompt(text, { timeoutMs: 120_000 }),
        };
        return { session, stack };
    }

    it.each(WITHOUT_AN_EDIT)(
        "offers no tool, shows no tag and sends no message of its own that holds nothing where %s",
        async (_, config) => {
            const { session, stack } = await open(config);
            await readFile(session, SPENT, "path");
            await readFile(session, KEPT, "path");
            const requests = session.mock.requests();
            expect(requests.length).toBeGreaterThanOrEqual(4);
            await servedByTheDaemon(() => stack.hostLog(), requests.length);
            expect(requests.map(holdsAnEdit)).toEqual(
                requests.map(() => ({ tool: false, tag: false })),
            );
            expect(requests.flatMap(emptyOnesIn)).toEqual([]);
            expect(outputOf(requests.at(-1), SPENT)).toBeDefined();
        },
        600_000,
    );

    it.each(WITHOUT_A_SUMMARY)(
        "with compaction.edits, takes out what the agent marked and leaves the summary to Pi where %s",
        async (_, config) => {
            const { session, stack } = await open(config);
            expect(await markSpentOutput(session, "path")).toEqual({
                ahead: [SPENT, KEPT],
                behind: [KEPT],
                full: [KEPT, LATE],
            });
            await readFile(session, "past-the-limit", "path", 29_500);
            session.mock.setDefault({
                text: "ok",
                usage: { input_tokens: 2_000, output_tokens: 20 },
            });
            await session.prompt("Go on behind the summary.");
            const last = session.mock.requests().at(-1);
            expect(JSON.stringify(last?.body.messages)).toContain(PI_COMPACTED);
            expect(last && holdsAnEdit(last)).toEqual({ tool: true, tag: true });
            // The provider's cache rests on the two where the history is edited.
            expect(emptyOnesIn(last)).toEqual(EMPTY_ONES);
            expect(await stack.backendRequestCount()).toBe(0);
        },
        600_000,
    );

    it("with compaction.edits, keeps what the agent marked while no pause brings a rewrite", async () => {
        const { session } = await open({ compaction: { edits: true }, cache_ttl: "1h" });
        const { behind, full } = await markSpentOutput(session, "path");
        expect(behind).toEqual([SPENT, KEPT]);
        expect(full).toEqual([SPENT, KEPT, LATE]);
    }, 600_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi history-edits prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
