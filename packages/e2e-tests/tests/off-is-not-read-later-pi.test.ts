// A Pi session that goes on behind a no in the person's own file, in a new process or in the one that met the no, on a real
// daemon that reads that file. It rejects a plugin that gives its messages the time of the offer, or none, and a plugin or a
// daemon that holds an open session to a no that the file says no longer. The prerequisites follow
// pi-capture-emptied-project-file.test.ts.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { userEidnaraConfigPath } from "../src/opencode-runner/spawn";
import {
    answerTo,
    FIRST,
    firstLookIsOver,
    type Line,
    OPEN_ROADS,
    OWN_FILES,
    queueBehind,
    restartUnderANo,
    SECOND,
    sayYes,
    shareOwnFile,
    THIRD,
    typedLines,
    YES,
} from "../src/own-file-no";
import { PiRpcClient, type PiState, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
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

/** What a walk over the person's own file has at hand. */
interface Walk {
    env: PiIsolatedEnv;
    mock: MockProvider;
    dataDir: string;
    /** Starts the daemon anew while the person's own `file` says no. */
    restart(file: string): Promise<void>;
    /** Starts a new Pi process behind the one that runs, in the session of `file` where one is given. */
    open(settings: object, file?: string): Promise<void>;
    /** Types `line` in the process that runs and answers the file of its session. */
    say(line: Line): Promise<string | undefined>;
    type(text: string): Promise<string | undefined>;
    /** Waits until Pi has shown a text that holds `text`. */
    shown(text: string): Promise<true>;
    /** The texts in the queue once `line` and its answer stand there. */
    queue(line: Line): Promise<string[]>;
}

describe.skipIf(!active)("a Pi session and the person's own file", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    /** Runs `walk` with a daemon whose first look at the person's own file found a yes, and the Pi processes that it starts. */
    const walked = async (walk: (on: Walk) => Promise<void>): Promise<void> => {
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
        const daemonConfig = structuredClone(YES);
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig,
        });
        let rpc: PiRpcClient | undefined;
        const events: string[] = [];
        const type = async (text: string): Promise<string | undefined> => {
            const process = rpc;
            if (!process) throw new Error("no Pi process runs");
            const ended = process.waitForEvent(({ type }) => type === "agent_end", WAIT);
            // A prompt that fails is told by its own error alone.
            ended.catch(() => undefined);
            requireSuccessfulResponse(await process.sendCommand("prompt", { message: text }, WAIT));
            await ended;
            const state = await process.sendCommand<PiState>("get_state");
            return requireSuccessfulResponse(state).sessionFile;
        };
        const open = async (settings: object, file?: string): Promise<void> => {
            await rpc?.shutdown(30_000);
            rpc = new PiRpcClient({
                env,
                mockProviderURL: baseURL,
                eidnaraConfig: { ...settings, host: { connection_file: stack.connectionFile } },
                sessionFile: file,
            });
            rpc.onEvent((event) => events.push(JSON.stringify(event)));
            await rpc.start();
        };
        const shown = (text: string) => {
            const isShown = () => (events.some((event) => event.includes(text)) ? true : undefined);
            return waitFor(text, isShown, 30_000, () => events.slice(-20).join("\n"));
        };
        try {
            await firstLookIsOver(stack, hostRoot);
            shareOwnFile(env.configDir, dataDir);
            const say = async (line: Line) => {
                answerTo(mock, line);
                return type(line);
            };
            const queue = (line: Line) =>
                queueBehind(line, dataDir, () => `${rpc?.getStderr()}\n${stack.hostLog()}`);
            const restart = (file: string) =>
                restartUnderANo(stack, daemonConfig, file, env.workdir);
            await walk({ env, mock, dataDir, restart, open, say, type, shown, queue });
        } finally {
            await rpc?.shutdown().catch(() => undefined);
            await mock.stop();
            await stack.stop();
            // The root holds what a later run needs to end a host that did not stop, so it goes behind the stop.
            roots.push(hostRoot);
        }
    };

    for (const { name, opensOff, lines } of OPEN_ROADS) {
        it(
            `${name}: an open session is read from the yes on, in the order typed`,
            () =>
                walked(async ({ env, dataDir, restart, open, say, type, shown, queue }) => {
                    const file = userEidnaraConfigPath(env);
                    const no = { ...YES, memory: { ...YES.memory, auto_capture: false } };
                    await open(opensOff ? no : YES);
                    const session = await say(FIRST);
                    if (!opensOff) {
                        await queue(FIRST);
                        await restart(file);
                        // The process binds its route anew under the no.
                        await type("Thanks.");
                    }
                    const settings = await sayYes(file);
                    await say(SECOND);
                    await queue(SECOND);
                    await shown("Eidnara takes what you say into memory again.");
                    await open(settings, session);
                    await say(THIRD);
                    await queue(THIRD);
                    expect(typedLines(dataDir)).toEqual(lines);
                }),
            300_000,
        );
    }

    for (const { name, own, queued } of OWN_FILES) {
        it(
            `${name}: the queue holds ${queued.length} texts behind the second line`,
            () =>
                walked(async ({ env, mock, open, say, queue }) => {
                    await open(own);
                    const session = await say(FIRST);
                    await open(await sayYes(userEidnaraConfigPath(env)), session);
                    await say(SECOND);
                    // The new process goes on with the session that holds the first line.
                    expect(JSON.stringify(mock.requests().at(-1)?.body.messages)).toContain(FIRST);
                    expect(await queue(SECOND)).toEqual(queued);
                }),
            300_000,
        );
    }
});

describe.skipIf(active || !PI_REQUIRED)("Pi behind a no in the own file: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
