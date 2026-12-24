import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { openCodeChildEnv, stopChild } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

/** Far more than a start of OpenCode and one answer of the daemon take. */
const ENDS_WITHIN_MS = 60_000;

describe.skipIf(!prereqs.ok)("a command of Eidnara in a script", () => {
    let h: RustTestHarness<HermeticHostStack>;

    /** One `opencode run --command` of the installed OpenCode with the built plugin; `ended` says that it exited by itself. */
    async function runCommand(command: string, ...options: string[]) {
        const child = spawn("opencode", ["run", "--command", command, ...options], {
            cwd: h.env.workdir,
            env: openCodeChildEnv(h.env, {
                fixtureKey: true,
                // OpenCode's `run` reads its project directory from `PWD` ahead of its own.
                extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: h.env.workdir },
            }),
            stdio: ["ignore", "pipe", "pipe"],
        });
        const output = { stdout: "", stderr: "" };
        for (const name of ["stdout", "stderr"] as const) {
            child[name].on("data", (chunk) => {
                output[name] += String(chunk);
            });
        }
        const exited = new Promise<boolean>((resolve) => {
            child.once("exit", () => resolve(true));
            child.once("error", (error) => {
                output.stderr += String(error);
                resolve(false);
            });
        });
        const ended = await Promise.race([exited, Bun.sleep(ENDS_WITHIN_MS).then(() => false)]);
        const status = child.exitCode;
        await stopChild(child);
        // The last of the output can come behind the exit.
        await Bun.sleep(100);
        child.stdout.destroy();
        child.stderr.destroy();
        const { stdout, stderr } = output;
        expect({ ended, status }, `${stdout}\n${stderr}`).toEqual({ ended: true, status: 1 });
        // The daemon answers each command, so the main model receives zero requests.
        expect(h.mainRequests()).toEqual([]);
        return { stdout, stderr: Bun.stripANSI(stderr) };
    }

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost(
            {
                mockDefault: { text: "Done." },
                // With a summarizer model the compaction is on, and `/eidnara-flush` asks the daemon.
                eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" } },
            },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                }),
        );
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    // `opencode run` waits for its session to become idle, and a session that sends nothing never does. The
    // text of a failed request ends the run, and OpenCode exits with 1 behind it, whatever the text says.
    it.each([
        ["eidnara-status", /^Error: Eidnara Status\n\n### Module Cache\n- Usage: /m],
        [
            "eidnara-flush",
            /^Error: Eidnara Flush: (?:Done\n\nFlushed: |Nothing Pending\n\nNo pending operations )/m,
        ],
        ["eidnara-memory-mark", /^Error: Eidnara Memory\n\n\S/m],
    ])(
        "%s prints its answer and ends",
        async (command, answer) => {
            const { stderr } = await runCommand(command);
            expect(stderr).toMatch(answer);
        },
        90_000,
    );

    it("a command prints its answer in the error field of a JSON line and ends", async () => {
        const { stdout } = await runCommand("eidnara-status", "--format", "json");
        const events = stdout
            .split("\n")
            .filter((line) => line.startsWith("{"))
            .map((line) => JSON.parse(line) as { type?: string; error?: unknown });
        const errors = events.filter(({ type }) => type === "error").map(({ error }) => error);
        expect(errors).toEqual([
            expect.stringMatching(/^Eidnara Status\n\n### Module Cache\n- Usage: /),
        ]);
    }, 90_000);
});
