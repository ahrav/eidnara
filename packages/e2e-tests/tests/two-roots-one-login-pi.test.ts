/**
 * One login, two data roots. A Pi session that goes on under the daemon of a second data root offers that daemon
 * nothing that was typed while the first daemon served it.
 *
 * Outside seat h417 of campaign eid-1 (use, usability; the source's statement O2.7, identical project paths and
 * session identifiers across organizations). The test stands on the seat's own branch and fails on the default
 * branch at 0674f79024: it holds what the README's paragraph for two organizations reads as ("What keeps two
 * organizations apart is a data root each"), where the two share one login, and so one directory of Pi's sessions.
 *
 * Two fixture daemons stand for the two organizations' data roots. The first Pi process is served by the first and
 * types a rule. The second Pi process has the same home and the same working directory, is served by the second
 * daemon, and goes on with the first one's session file, as `pi --continue` does in that folder. The daemon is named
 * by `host.connection_file` here, as the other tests of this directory name theirs; to the extension a launch under
 * another `XDG_DATA_HOME` is the same thing, a daemon that has taken none of the session's entries.
 *
 * A wrong implementation that this test rejects: an extension that offers a daemon every typed entry of the last 48
 * hours that this daemon has not taken, whichever store the entry was typed under (`offerTyped` in
 * `packages/pi-plugin/src/index.ts` today). The control test holds that the first daemon does queue the rule, so
 * that an extension which offers nothing at all passes neither.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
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

/** What the first organization's person types, and what the second's types behind it. */
const FIRST_RULE = "We always sign the falcon release with the red key.";
const SECOND_LINE = "What is next?";
const TURN = { timeoutMs: 180_000 };
const MEMORY = {
    enabled: true,
    auto_capture: true,
    auto_search: { enabled: false },
    git_commit_indexing: { enabled: false },
};
const DAEMON = {
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { auto_capture: true },
};

describe.skipIf(!active)("a Pi session that goes on under the daemon of another data root", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    it("offers the second daemon nothing that was typed under the first", async () => {
        const site = async (name: string) => {
            const hostRoot = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), `e2e-two-roots-${name}-`))),
            );
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            const stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin,
                startTimeoutMs: 120_000,
                daemonConfig: DAEMON,
            });
            await awaitStore(stack, hostRoot);
            return { hostRoot, dataDir, stack };
        };
        const first = await site("first");
        const second = await site("second");
        // One login: one home, one directory of Pi's sessions, one working directory.
        const env = createPiIsolatedEnv();
        roots.push(noteFixtureRoot(env.baseDir));
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        mock.setDefault({
            text: "Noted.",
            usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
        });
        const open = async (connectionFile: string, sessionFile?: string) => {
            const rpc = new PiRpcClient({
                env,
                mockProviderURL: baseURL,
                eidnaraConfig: { host: { connection_file: connectionFile }, memory: MEMORY },
                ...(sessionFile === undefined ? {} : { sessionFile }),
            });
            await rpc.start();
            return rpc;
        };
        const type = async (rpc: PiRpcClient, message: string) => {
            const end = rpc.waitForEvent(({ type }) => type === "agent_end", {
                ...TURN,
                label: message,
            });
            end.catch(() => undefined);
            requireSuccessfulResponse(await rpc.sendCommand("prompt", { message }, TURN));
            await end;
        };
        const queued = (dataDir: string) => captureJobs(dataDir).map((job) => job.text);
        let rpc: PiRpcClient | undefined;
        try {
            rpc = await open(first.stack.connectionFile);
            await type(rpc, FIRST_RULE);
            const { data } = await rpc.sendCommand<{ sessionFile?: string }>("get_state");
            const sessionFile = data?.sessionFile;
            if (typeof sessionFile !== "string") throw new Error("Pi reported no session file");
            await Bun.sleep(2_000);
            // The control: the daemon that served the typing queues it.
            expect(queued(first.dataDir)).toContain(FIRST_RULE);
            await rpc.shutdown();

            rpc = await open(second.stack.connectionFile, sessionFile);
            await type(rpc, SECOND_LINE);
            await Bun.sleep(2_000);
            const underSecond = queued(second.dataDir);
            // What the second organization's person typed is the second daemon's to read.
            expect(underSecond).toContain(SECOND_LINE);
            // What the first organization's person typed is not.
            expect(underSecond).not.toContain(FIRST_RULE);
        } finally {
            try {
                await rpc?.shutdown();
            } finally {
                await mock.stop();
                await first.stack.stop();
                await second.stack.stop();
                roots.push(first.hostRoot, second.hostRoot);
            }
        }
    }, 600_000);
});

describe.skipIf(active || !PI_REQUIRED)(
    "a Pi session under the daemon of another data root: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
        });
    },
);
