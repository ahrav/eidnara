// An OpenCode session that goes on in a new server behind a no in the person's own file, on a real daemon that reads that
// file. It rejects a plugin that gives its messages the time of the offer, or none.
import { beforeAll, describe, expect, it } from "bun:test";
import { userEidnaraConfigPath } from "../src/opencode-runner/spawn";
import {
    answerTo,
    FIRST,
    OWN_FILES,
    queueBehind,
    SECOND,
    sayYes,
    shareOwnFile,
    YES,
} from "../src/own-file-no";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

describe.skipIf(!prereqs.ok)("an OpenCode session and the person's own file", () => {
    let fixtureBin: string;

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    for (const { name, own, queued } of OWN_FILES) {
        it(`${name}: the queue holds ${queued.length} texts behind the second line`, async () => {
            const h = await RustTestHarness.createWithHost({ eidnaraConfig: own }, async (env) => {
                shareOwnFile(env.configDir, env.dataDir);
                const stack = await HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin,
                    startTimeoutMs: 120_000,
                    daemonConfig: YES,
                });
                // Its stores are open ahead of the harness's start, and the first look at the file has begun.
                await awaitStore(stack, env.workdir).catch(async (error) => {
                    await stack.stop().catch(() => undefined);
                    throw error;
                });
                return stack;
            });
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
