import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { PiScreen } from "../src/pi-runner/screen";
import {
    childEnv,
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

/**
 * A Pi session with a summarizer named, beside a daemon that can make no summary. It has no copy of Pi to run, as for a
 * user of Pi 1.8.0 to 1.9.1, or of a Node.js other than the pinned one, until setup has fetched both. Or the provider
 * refuses it the model at each try. Nobody but Pi can make room there.
 */

/** What the test daemon is told, by which it can make no summary. */
const NO_COPY = "EIDNARA_FIXTURE_NO_PI_COPY";
const REFUSED = "EIDNARA_FIXTURE_SUMMARIES_REFUSED";

const piPrereqs = detectPiPrereqs();
const prereqs = piPrereqs.ok ? detectRustModePrereqs() : piPrereqs;
/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

/** The model's window, and what Pi leaves free of it: it compacts from 22,000 tokens on. */
const WINDOW = 30_000;
const RESERVED = 8_000;
const BYTES_A_TOKEN = 4;
const PI_ASKS_FOR_A_SUMMARY = "context summarization assistant";
const TURNS = 8;

describe.skipIf(!prereqs.ok)("a Pi session beside a daemon that can make no summary", () => {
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

    /** The daemon, a provider that refuses what is longer than its model's window, and the files of an install. */
    async function install(why: typeof NO_COPY | typeof REFUSED) {
        const summarizer = { history_summarizer: { model: "fixture/deterministic" } };
        const root = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "eidnara-no-copy-"))));
        cleanups.push(() => removeFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir);
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: { ...summarizer, memory: { auto_capture: false } },
            daemonEnv: { [why]: "1" },
        });
        cleanups.push(() => stack.stop());
        const env = createPiIsolatedEnv();
        noteFixtureRoot(env.baseDir);
        cleanups.push(() => removeFixtureRoot(env.baseDir));
        await awaitStore(stack, env.workdir);

        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        cleanups.push(() => mock.stop());
        const seen = { refused: 0, summaries: 0 };
        mock.addMatcher((body) => {
            const sent = JSON.stringify(body);
            const tokens = Math.ceil(sent.length / BYTES_A_TOKEN);
            if (tokens > WINDOW) {
                seen.refused += 1;
                const message = `prompt is too long: ${tokens} tokens > ${WINDOW} maximum`;
                return { error: { status: 400, type: "invalid_request_error", message } };
            }
            const isSummary = sent.includes(PI_ASKS_FOR_A_SUMMARY);
            if (isSummary) seen.summaries += 1;
            return {
                text: isSummary ? "what Pi says of the turns" : "a long answer. ".repeat(1_000),
                usage: { input_tokens: tokens, output_tokens: 100 },
            };
        });
        const options = {
            env,
            mockProviderURL: baseURL,
            modelContextLimit: WINDOW,
            piSettingsExtra: {
                compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: RESERVED },
            },
            eidnaraConfig: { ...summarizer, host: { connection_file: stack.connectionFile } },
        };
        return { options, seen, stack };
    }

    // Rejects a plugin that cancels what Pi begins at its threshold: three turns on, the provider refuses a request.
    it.each([
        NO_COPY,
        REFUSED,
    ] as const)("has Pi compact at its threshold, and no request is refused for its length, under %s", async (why) => {
        const { options, seen, stack } = await install(why);
        const pi = new PiRpcClient(options);
        await pi.start();
        cleanups.push(() => pi.shutdown());
        const ends: Record<string, unknown>[] = [];
        pi.onEvent((event) => {
            if (event.type === "compaction_end") ends.push(event);
        });
        for (let turn = 1; turn <= TURNS; turn += 1) {
            const settled = pi.waitForEvent((event) => event.type === "agent_settled", {
                timeoutMs: 60_000,
            });
            requireSuccessfulResponse(await pi.sendCommand("prompt", { message: `turn ${turn}` }));
            await settled;
        }
        expect(ends.map(({ reason, aborted }) => ({ reason, aborted }))).toEqual(
            ends.map(() => ({ reason: "threshold", aborted: false })),
        );
        expect(ends.length).toBeGreaterThan(0);
        expect(seen.summaries).toBeGreaterThan(0);
        expect(seen.refused).toBe(0);
        // Without a copy the daemon asks no model. A refused one is asked, and gives no summary that Pi goes on from.
        const { started, completed } = await stack.backendCounters();
        expect({ isAsked: started > 0, completed }).toEqual({
            isAsked: why === REFUSED,
            completed: 0,
        });
    }, 600_000);

    it("shows at Pi's terminal that Pi has compacted, and nothing of a cancelled compaction", async () => {
        const { options, seen } = await install(NO_COPY);
        writeConfigs(options.env, options);
        const screen = new PiScreen(PI_CLI as string, options.env.workdir, childEnv(options.env));
        cleanups.push(() => screen.close());
        await screen.until("claude-haiku-4-5");
        let drawn = "";
        for (let turn = 1; turn <= TURNS; turn += 1) {
            await screen.say(`turn ${turn}`);
            await screen.until("a long answer.");
            await Bun.sleep(1_500);
            drawn += screen.text();
        }
        expect(drawn).toContain("Compacted from");
        expect(drawn).not.toContain("Auto-compaction cancelled");
        expect(seen.refused).toBe(0);
    }, 600_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("the prerequisites of Pi without a copy", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
