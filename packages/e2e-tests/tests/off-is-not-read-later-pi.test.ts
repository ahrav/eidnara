// A Pi session that goes on in a new process behind a no in the person's own file, on a real daemon that reads that file.
// It rejects a plugin that gives its messages the time of the offer, or none. The prerequisites follow
// pi-capture-emptied-project-file.test.ts.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { userEidnaraConfigPath } from "../src/opencode-runner/spawn";
import {
    answerTo,
    FIRST,
    type Line,
    OWN_FILES,
    queueBehind,
    SECOND,
    sayYes,
    shareOwnFile,
    YES,
} from "../src/own-file-no";
import { PiRpcClient, type PiState, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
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

describe.skipIf(!active)("a Pi session and the person's own file", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    for (const { name, own, queued } of OWN_FILES) {
        it(`${name}: the queue holds ${queued.length} texts behind the second line`, async () => {
            const env = createPiIsolatedEnv();
            roots.push(noteFixtureRoot(env.baseDir));
            const mock = new MockProvider();
            const { baseURL } = await mock.start();
            // A later run ends a host that did not stop by what it finds under a root of this prefix.
            const hostRoot = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-pi-own-no-"))),
            );
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir);
            const stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin,
                startTimeoutMs: 120_000,
                daemonConfig: YES,
            });
            let rpc: PiRpcClient | undefined;
            /** Types `text` in a new Pi process, in the session of `file` where one is given, and leaves the process running. */
            const say = async (settings: object, text: Line, file?: string) => {
                answerTo(mock, text);
                const process = new PiRpcClient({
                    env,
                    mockProviderURL: baseURL,
                    eidnaraConfig: { ...settings, host: { connection_file: stack.connectionFile } },
                    sessionFile: file,
                });
                rpc = process;
                await process.start();
                const ended = process.waitForEvent(({ type }) => type === "agent_end", WAIT);
                // A prompt that fails is told by its own error alone.
                ended.catch(() => undefined);
                requireSuccessfulResponse(
                    await process.sendCommand("prompt", { message: text }, WAIT),
                );
                await ended;
                const state = await process.sendCommand<PiState>("get_state");
                return requireSuccessfulResponse(state).sessionFile;
            };
            try {
                await awaitStore(stack, hostRoot);
                shareOwnFile(env.configDir, dataDir);
                const session = await say(own, FIRST);
                const settings = await sayYes(userEidnaraConfigPath(env));
                await rpc?.shutdown(30_000);
                await say(settings, SECOND, session);
                // The new process goes on with the session that holds the first line.
                expect(JSON.stringify(mock.requests().at(-1)?.body.messages)).toContain(FIRST);
                const log = () => `${rpc?.getStderr()}\n${stack.hostLog()}`;
                expect(await queueBehind(SECOND, dataDir, log)).toEqual(queued);
            } finally {
                await rpc?.shutdown().catch(() => undefined);
                await mock.stop();
                await stack.stop();
                // The root holds what a later run needs to end a host that did not stop, so it goes behind the stop.
                roots.push(hostRoot);
            }
        }, 300_000);
    }
});

describe.skipIf(active || !PI_REQUIRED)("Pi behind a no in the own file: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
