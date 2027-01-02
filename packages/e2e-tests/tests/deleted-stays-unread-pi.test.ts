// A Pi session whose file is gone, on a real daemon: what still waits of it is read by no model, on the roads on which
// nobody is told of it either, and what waits of another session is. `index-session-release.test.ts` of the plugin holds
// the notice and its answers.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, renameSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { firstLookIsOver, shareOwnFile } from "../src/own-file-no";
import { PiRpcClient, type PiState, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import {
    childEnv,
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const pi = detectPiPrereqs();
const rust = detectRustModePrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;
const WAIT = { timeoutMs: 120_000 };

const MODEL = "anthropic/claude-haiku-4-5";
const GONE = "Use port 4321 for the staging deploys of this project.";
const KEPT = "Release branches are cut on Tuesdays.";
const LATER = "Which branch is this?";
/** The answer outlasts the claim of its prompt, so a run that ends with it has had what waits read. It is no extraction,
 * so each source keeps its text. */
const ANSWER = { text: "Done.", delayMs: 3_000, usage: { input_tokens: 100, output_tokens: 10 } };

describe.skipIf(!active)("a Pi session whose file is gone", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    // Rejects the build of before, which hands a model the first sentence on both roads, and one that reads nothing.
    it.each([
        "in a Pi whose configuration names the daemon",
        "in `pi -p`",
    ])("has what waits of it read by no model %s, and what waits of another session", async (road) => {
        const env = createPiIsolatedEnv();
        roots.push(noteFixtureRoot(env.baseDir));
        const mock = new MockProvider({});
        const { baseURL: mockProviderURL } = await mock.start();
        mock.setDefault(ANSWER);
        const hostRoot = noteFixtureRoot(
            realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-pi-unread-"))),
        );
        const dataDir = join(hostRoot, "data");
        mkdirSync(dataDir);
        const memory = { enabled: true, auto_capture: true, auto_search: { enabled: false } };
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig: { memory },
        });
        /** How a Pi is started, and with a `model` it reads what waits. */
        const options = (model?: string) => {
            const summarizer = model ? { history_summarizer: { model } } : {};
            const host = { connection_file: stack.connectionFile };
            return { env, mockProviderURL, eidnaraConfig: { ...summarizer, host, memory } };
        };
        type Options = ReturnType<typeof options>;
        let rpc: PiRpcClient | undefined;
        /** Types `text` in a session of a new Pi, closes it, and answers with the session's file. */
        const say = async (given: Options, text: string) => {
            rpc = new PiRpcClient(given);
            await rpc.start();
            const ended = rpc.waitForEvent(({ type }) => type === "agent_end", WAIT);
            ended.catch(() => undefined);
            requireSuccessfulResponse(await rpc.sendCommand("prompt", { message: text }, WAIT));
            await ended;
            const state = await rpc.sendCommand<PiState>("get_state");
            const file = requireSuccessfulResponse(state).sessionFile;
            await rpc.shutdown(30_000);
            if (typeof file !== "string") throw new Error("Pi reported no session file");
            return file;
        };
        const print = async (given: Options, text: string) => {
            if (PI_CLI === null) throw new Error("Pi is not installed");
            writeConfigs(env, given);
            const flags = ["--no-skills", "--no-prompt-templates", "--no-themes"];
            const own = ["--no-extensions", "--extension", env.pluginDir, "--model", MODEL];
            const child = spawn("node", [PI_CLI, ...own, ...flags, "-p", text], {
                cwd: env.workdir,
                env: childEnv(env),
                stdio: "ignore",
            });
            const status = await new Promise((resolve) => child.once("close", resolve));
            expect(status).toBe(0);
        };
        const waiting = (text: string) => captureJobs(dataDir).some((job) => job.text === text);
        const sent = () => mock.requests().map(({ body }) => JSON.stringify(body));
        const isSent = (text: string) => sent().some((body) => body.includes(text));
        try {
            await firstLookIsOver(stack, hostRoot);
            shareOwnFile(env.configDir, dataDir);
            const file = await say(options(), GONE);
            await say(options(), KEPT);
            for (const text of [GONE, KEPT])
                await waitFor(
                    `"${text}" in the queue`,
                    () => waiting(text) || undefined,
                    60_000,
                    () => `${rpc?.getStderr()}`,
                );

            renameSync(file, `${file}.away`);
            mock.reset();
            mock.setDefault(ANSWER);
            await (road.includes("-p") ? print : say)(options(MODEL), LATER);
            expect([isSent(LATER), isSent(KEPT), isSent(GONE)]).toEqual([true, true, false]);
            expect(waiting(GONE)).toBe(true);

            // Once its file is back it is read, so nothing else had held it.
            renameSync(`${file}.away`, file);
            await say(options(MODEL), LATER);
            expect(isSent(GONE)).toBe(true);
        } finally {
            await rpc?.shutdown().catch(() => undefined);
            await mock.stop();
            await stack.stop();
            roots.push(hostRoot);
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("Pi behind a deleted session: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
