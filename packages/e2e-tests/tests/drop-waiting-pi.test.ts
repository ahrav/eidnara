import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    childEnv,
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const piPrereqs = detectPiPrereqs();
const rustPrereqs = detectRustModePrereqs();
const prereqs = piPrereqs.ok ? rustPrereqs : piPrereqs;

/** Under `EIDNARA_E2E_REQUIRE_PI=1`, unmet prerequisites fail the run instead of skipping it. */
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";

const FIRST = "Use port 4321 for the staging deploys of this project.";
const BEHIND_THE_QUESTION = "Release branches are cut on Tuesdays.";
/** The mock provider refuses each request where its answer states no usage. */
const ANSWER = { text: "Done.", usage: { input_tokens: 100, output_tokens: 10 } };

describe.skipIf(!prereqs.ok)("the messages that wait for memory in Pi", () => {
    let h: PiTestHarness;
    let env: PiIsolatedEnv;
    let stack: HermeticHostStack | undefined;
    let hostRoot: string | undefined;
    let dataDir: string;

    /** What the queue still holds: a row that was dropped keeps no text. */
    const waiting = () => captureJobs(dataDir).filter((job) => job.text !== "");
    const typed = () =>
        waiting()
            .filter((job) => job.role === "user")
            .map((job) => job.text);

    /** One `pi -p` of a command in the project, which ends by itself. */
    async function printed(command: string): Promise<string> {
        if (PI_CLI === null) throw new Error("Pi is not installed");
        const requests = h.mock.requests().length;
        const child = spawn(
            "node",
            [
                PI_CLI,
                "--no-extensions",
                "--extension",
                env.pluginDir,
                "--no-skills",
                "--no-prompt-templates",
                "--no-themes",
                "--model",
                "anthropic/claude-haiku-4-5",
                "--api-key",
                "test-key-not-real",
                "-p",
                command,
            ],
            { cwd: env.workdir, env: childEnv(env), stdio: ["ignore", "pipe", "pipe"] },
        );
        const output = { stdout: "", stderr: "" };
        for (const name of ["stdout", "stderr"] as const) {
            child[name].on("data", (chunk) => {
                output[name] += String(chunk);
            });
        }
        const closed = new Promise<void>((resolve) => child.once("close", () => resolve()));
        const ended = await Promise.race([
            closed.then(() => true),
            Bun.sleep(60_000).then(() => false),
        ]);
        if (!ended) child.kill("SIGKILL");
        await closed;
        const { stdout, stderr } = output;
        expect({ ended, status: child.exitCode, stdout }, stderr).toEqual({
            ended: true,
            status: 0,
            stdout: "",
        });
        // The command is the daemon's alone.
        expect(h.mock.requests()).toHaveLength(requests);
        return stderr;
    }

    beforeAll(async () => {
        hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-drop-host-")));
        dataDir = join(hostRoot, "data");
        mkdirSync(dataDir, { recursive: true });
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            // No summarizer model is named, so every message waits and no model reads one.
            daemonConfig: { memory: { auto_capture: true } },
        });
        env = createPiIsolatedEnv();
        await awaitStore(stack, env.workdir);
        h = await PiTestHarness.create({
            env,
            mockDefault: ANSWER,
            eidnaraConfig: {
                host: { connection_file: stack.connectionFile },
                memory: {
                    enabled: true,
                    auto_capture: true,
                    auto_search: { enabled: false },
                    git_commit_indexing: { enabled: false },
                },
            },
        });
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        if (hostRoot) rmSync(hostRoot, { recursive: true, force: true });
    });

    it("are asked about and dropped by `pi -p` on standard error, and what comes behind the question stays", async () => {
        /** Sends `text` in the open session and waits until it and its answer stand in the queue. */
        const say = async (text: string, answers: number): Promise<void> => {
            const turn = await h.sendPrompt(text, { timeoutMs: 120_000 });
            // A turn that fails leaves no answer to wait for.
            expect(turn.assistantText, turn.stderr).toBe(ANSWER.text);
            await waitFor(
                `"${text}" and its answer in the queue`,
                () => {
                    const said = waiting().filter((job) => job.role === "assistant").length;
                    return typed().includes(text) && said >= answers ? true : undefined;
                },
                60_000,
                () => JSON.stringify(captureJobs(dataDir)),
            );
        };
        await say(FIRST, 1);
        // Each `pi -p` is a session that has sent no request yet.
        expect(await printed("/eidnara-memory-mark")).toContain(
            " has no memory to list yet: 2 messages wait to be read for memory, the oldest since ",
        );
        const asked = await printed("/eidnara-memory-mark drop-waiting");
        expect(asked).toContain("Confirmation Needed\n\nDrop 2 messages of this project in Pi (");
        const [, yes = ""] =
            /^(\/eidnara-memory-mark drop-waiting up-to-\d+-[0-9a-f]{16} --yes)$/m.exec(asked) ??
            [];
        expect(yes, asked).not.toBe("");
        expect(typed()).toEqual([FIRST]);

        await say(BEHIND_THE_QUESTION, 2);
        const dropped = await printed(yes);
        expect(dropped).toContain("Dropped\n\n2 messages of this project in Pi (");
        expect(dropped).toContain("2 messages came since the question and wait.");
        expect(typed()).toEqual([BEHIND_THE_QUESTION]);

        // A yes to a question that was answered already drops nothing more.
        expect(await printed(yes)).toContain(
            "None of the messages that the question counted waits",
        );
        expect(await printed("/eidnara-memory-mark drop-waiting --yes")).toContain(
            "2 messages of this project in Pi (",
        );
        expect(waiting()).toEqual([]);
        expect(await printed("/eidnara-memory-mark")).toContain(" has no memory to list. ");
    }, 480_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi drop-waiting prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
