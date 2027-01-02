// An OpenCode session that goes on behind a no in the person's own file, in a new server or in the one that met the no, on a
// real daemon that reads that file. It rejects a plugin that gives its messages the time of the offer, or none, and a plugin
// or a daemon that holds an open session to a no that the file says no longer.
import { beforeAll, describe, expect, it } from "bun:test";
import { waitFor } from "../src/harness-primitives";
import { userEidnaraConfigPath } from "../src/opencode-runner/spawn";
import {
    answerTo,
    FIRST,
    firstLookIsOver,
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
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

describe.skipIf(!prereqs.ok)("an OpenCode session and the person's own file", () => {
    let fixtureBin: string;

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    /** A server whose own file is `own`, and the daemon beside it, whose first look at that file found a yes. */
    const started = async (own: Record<string, unknown>) => {
        let daemon: HermeticHostStack | undefined;
        const daemonConfig = structuredClone(YES);
        const h = await RustTestHarness.createWithHost({ eidnaraConfig: own }, async (env) => {
            shareOwnFile(env.configDir, env.dataDir);
            const stack = await HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin,
                startTimeoutMs: 120_000,
                daemonConfig,
            });
            await firstLookIsOver(stack, env.workdir).catch(async (error) => {
                await stack.stop().catch(() => undefined);
                throw error;
            });
            daemon = stack;
            return stack;
        });
        if (!daemon) throw new Error("no daemon was started");
        return { h, daemon, daemonConfig };
    };

    for (const { name, opensOff, lines } of OPEN_ROADS) {
        it(`${name}: an open session is read from the yes on, in the order typed`, async () => {
            const no = { ...YES, memory: { ...YES.memory, auto_capture: false } };
            const { h, daemon, daemonConfig } = await started(opensOff ? no : YES);
            try {
                const file = userEidnaraConfigPath(h.env);
                const log = () => h.diagnosticLog().slice(-4_000);
                const session = await h.createSession();
                const say = async (line: typeof FIRST | typeof SECOND | typeof THIRD) => {
                    answerTo(h.mock, line);
                    await h.sendPrompt(session, line);
                };
                await say(FIRST);
                if (!opensOff) {
                    await queueBehind(FIRST, h.env.dataDir, log);
                    await restartUnderANo(daemon, daemonConfig, file, h.env.workdir);
                    // The server binds its route anew under the no.
                    answerTo(h.mock, FIRST);
                    await h.sendPrompt(session, "Thanks.");
                }
                const settings = await sayYes(file);
                await say(SECOND);
                await queueBehind(SECOND, h.env.dataDir, log);
                // The line can come behind the queue's rows, and the tail of the log can be past it by then.
                const notice = "Eidnara takes what you say into memory again.";
                const isTold = () => (h.diagnosticLog().includes(notice) ? true : undefined);
                await waitFor(notice, isTold, 30_000, log);
                await h.restart({ eidnaraConfig: settings });
                await say(THIRD);
                await queueBehind(THIRD, h.env.dataDir, log);
                expect(typedLines(h.env.dataDir)).toEqual(lines);
            } finally {
                await h.dispose();
            }
        }, 300_000);
    }

    for (const { name, own, queued } of OWN_FILES) {
        it(`${name}: the queue holds ${queued.length} texts behind the second line`, async () => {
            const { h } = await started(own);
            try {
                const session = await h.createSession();
                answerTo(h.mock, FIRST);
                await h.sendPrompt(session, FIRST);
                await h.restart({ eidnaraConfig: await sayYes(userEidnaraConfigPath(h.env)) });
                answerTo(h.mock, SECOND);
                await h.sendPrompt(session, SECOND);
                // The new server goes on with the session that holds the first line.
                expect(JSON.stringify(h.requests().at(-1)?.body.messages)).toContain(FIRST);
                const log = () => h.diagnosticLog().slice(-4_000);
                expect(await queueBehind(SECOND, h.env.dataDir, log)).toEqual(queued);
            } finally {
                await h.dispose();
            }
        }, 300_000);
    }
});
