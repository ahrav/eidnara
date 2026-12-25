/**
 * A message OpenCode writes with synthetic parts alone, inside a session Eidnara folds.
 *
 * OpenCode 1.19.6 writes a user message of one synthetic text part in several places
 * (`session/prompt.ts`, `session/compaction.ts`, `tool/plan.ts`, `tool/task.ts`). The one a user
 * reaches with a keystroke is the shell command, `!` in the interface and
 * `POST /session/:id/shell`: a user message "The following tool was executed by the user", then an
 * assistant message with the command's tool call and output.
 *
 * The daemon's OpenCode codec marks a message whose parts are all synthetic as synthetic
 * (`crates/daemon/src/codec/opencode.rs`, `is_synthetic_message`), and a daemon that folds leaves a
 * synthetic message out of the window it serves, as it leaves out its own m0 and m1
 * (`crates/daemon/src/wire.rs`, `live_messages`). The first test runs an ordinary install: a
 * summarizer named at the daemon and the plugin alike, OpenCode's own compaction off.
 */

import { afterEach, describe, expect, it } from "bun:test";

import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const BY_THE_USER = "The following tool was executed by the user";
const OUTPUT = "shell-output-zq17";

type Request = { body: Record<string, unknown> };

describe.skipIf(!rustPrereqs.ok)("a message OpenCode writes with synthetic parts alone", () => {
    let h: RustTestHarness | undefined;

    afterEach(async () => {
        await h?.dispose();
        h = undefined;
    });

    /**
     * One turn, a shell command of the user's, and one more turn. Returns whether OpenCode's
     * session holds its message that the user ran the command, and whether the request of the
     * second turn holds that message and the command's output.
     */
    async function behindShellCommand(
        eidnaraConfig: Record<string, unknown>,
        daemonConfig: Record<string, unknown>,
    ) {
        h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, eidnaraConfig },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    daemonConfig,
                }),
        );
        const sessionId = await h.createSession();
        h.mock.setDefault({
            text: "ok",
            usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 },
        });
        await h.sendPrompt(sessionId, "first turn");
        const shell = await fetch(`${h.opencode.url}/session/${sessionId}/shell`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ agent: "build", command: `echo ${OUTPUT}` }),
        });
        expect(shell.status).toBe(200);
        await h.sendPrompt(sessionId, "second turn, behind the shell command");

        const listed = await fetch(`${h.opencode.url}/session/${sessionId}/message`);
        const stored = (await listed.json()) as {
            parts: { type: string; text?: string; synthetic?: boolean }[];
        }[];
        const wire = JSON.stringify((h.mock.requests().at(-1) as Request).body.messages ?? []);
        return {
            stored: stored.some(
                (message) =>
                    message.parts.length === 1 &&
                    message.parts[0]?.synthetic === true &&
                    message.parts[0]?.text === BY_THE_USER,
            ),
            served: wire.includes(BY_THE_USER),
            output: wire.includes(OUTPUT),
        };
    }

    it("with Eidnara folding, the request behind a shell command holds OpenCode's message that the user ran it", async () => {
        expect(
            await behindShellCommand(
                { history_summarizer: { model: "fixture/deterministic" } },
                {
                    history_summarizer: { module_model: "fixture/deterministic" },
                    memory: { auto_capture: false },
                },
            ),
        ).toEqual({ stored: true, served: true, output: true });
    }, 600_000);

    it("with compaction off at the daemon and the plugin alike, the request behind a shell command holds OpenCode's message that the user ran it", async () => {
        expect(
            await behindShellCommand(
                { compaction: { enabled: false } },
                { compaction: { enabled: false }, memory: { auto_capture: false } },
            ),
        ).toEqual({ stored: true, served: true, output: true });
    }, 600_000);

    it("with Eidnara disabled, the request behind a shell command holds OpenCode's message that the user ran it", async () => {
        expect(
            await behindShellCommand({ enabled: false }, { memory: { auto_capture: false } }),
        ).toEqual({ stored: true, served: true, output: true });
    }, 600_000);
});
