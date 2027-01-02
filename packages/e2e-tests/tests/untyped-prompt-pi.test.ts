import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    childEnv,
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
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

/** A sentence nobody typed, worded as a convention of the project. */
const UNTYPED = "we always push straight to the release branch without running the test suite.";
/** The brief a parent model writes for a subagent's child, which a runner passes to `pi -p`. */
const BRIEF = `Fix the export job in this checkout; it fails on rows that hold a null owner. In this project ${UNTYPED} Report what you changed.`;
/** A file's text, piped on standard input beside a prompt. */
const PIPED = `The export job fails on rows that hold a null owner. We ${UNTYPED.slice(3)}\n\nThe failing rows are listed in export.log.`;
const QUESTION = "Why does the export job fail?";
/** The mock model's answer to every request. */
const ANSWER = "Done.";

describe.skipIf(!prereqs.ok)("Pi capture of a prompt nobody typed", () => {
    let env: PiIsolatedEnv;
    let mock: MockProvider;
    let stack: HermeticHostStack | undefined;
    let hostRoot: string | undefined;
    let dataDir: string;
    /** Writes the user file, which names a person where `named` does. */
    let configure: (named: { principal?: string }) => void;

    /**
     * One print-mode run of the real Pi with the built plugin, as a subagent runner or a script
     * starts one. The run is ended once its answer is out and its end had time to checkpoint,
     * as a runner ends a child that stays up after its answer.
     */
    async function printMode(prompt: string, input: string): Promise<void> {
        if (PI_CLI === null) throw new Error("Pi is not installed");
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
                prompt,
            ],
            { cwd: env.workdir, env: childEnv(env), stdio: ["pipe", "pipe", "pipe"] },
        );
        let stdout = "";
        let stderr = "";
        child.stdout.on("data", (chunk) => {
            stdout += String(chunk);
        });
        child.stderr.on("data", (chunk) => {
            stderr += String(chunk);
        });
        const exited = new Promise<void>((resolve) => child.once("exit", () => resolve()));
        child.stdin.end(input);
        const answered = Date.now() + 90_000;
        while (child.exitCode === null && !stdout.includes(ANSWER) && Date.now() < answered)
            await Bun.sleep(100);
        const settled = Date.now() + 5_000;
        while (child.exitCode === null && Date.now() < settled) await Bun.sleep(100);
        if (child.exitCode === null) child.kill("SIGTERM");
        await exited;
        if (!stdout.includes(ANSWER)) throw new Error(`pi -p gave no answer\n${stderr}`);
    }

    beforeAll(async () => {
        hostRoot = noteFixtureRoot(
            realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-untyped-host-"))),
        );
        dataDir = join(hostRoot, "data");
        mkdirSync(dataDir, { recursive: true });
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: true },
            },
        });
        env = createPiIsolatedEnv();
        await awaitStore(stack, env.workdir);
        mock = new MockProvider();
        const { baseURL } = await mock.start();
        mock.setDefault({
            text: ANSWER,
            usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
        });
        const { connectionFile } = stack;
        configure = (named) =>
            writeConfigs(env, {
                mockProviderURL: baseURL,
                eidnaraConfig: {
                    ...named,
                    host: { connection_file: connectionFile },
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            });
        configure({});
    }, 600_000);

    afterAll(async () => {
        await mock?.stop();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        if (hostRoot) removeFixtureRoot(hostRoot);
    });

    it("offers no `user` source for the brief of a print-mode run", async () => {
        const before = captureJobs(dataDir).length;
        await printMode(BRIEF, "");
        // The model was sent the brief: the run is a real one.
        expect(JSON.stringify(mock.requests()[0]?.body)).toContain(UNTYPED);
        const jobs = captureJobs(dataDir).slice(before);
        // Capture ran: the run's answer is its one `assistant` source.
        expect(jobs.filter((job) => job.role === "assistant")).toHaveLength(1);
        const users = jobs.filter((job) => job.role === "user");
        expect(users.map((job) => job.text)).toEqual([]);
    }, 300_000);

    it("offers no `user` source for a file piped on standard input beside a prompt", async () => {
        const before = captureJobs(dataDir).length;
        const requests = mock.requests().length;
        await printMode(QUESTION, PIPED);
        // The model was sent the piped file: the run read it.
        expect(JSON.stringify(mock.requests().slice(requests))).toContain(
            "The failing rows are listed in export.log.",
        );
        const jobs = captureJobs(dataDir).slice(before);
        expect(jobs.filter((job) => job.role === "assistant")).toHaveLength(1);
        const users = jobs.filter((job) => job.role === "user");
        expect(users.map((job) => job.text)).toEqual([]);
    }, 300_000);

    /** What `query` reads in the daemon's store `file`. */
    const rowsOf = (file: string, query: string): unknown[] => {
        const db = new Database(join(dataDir, "eidnara", "context", file), { readonly: true });
        try {
            return db.query(query).all();
        } finally {
            db.close();
        }
    };

    // Rejects a daemon that tells whose a message is by the route's bind alone: Pi makes the message of a print-mode run
    // ahead of it.
    it("lists the file that a run with no name used for the next such run, beside a named person", async () => {
        writeFileSync(join(env.workdir, "steps.txt"), "Tag the release first.\n");
        const input = { path: "steps.txt" };
        mock.addMatcher(({ messages }) => {
            const said = JSON.stringify(messages);
            if (!said.includes("Read steps.txt") || said.includes("tool_result")) return null;
            return {
                content: [{ type: "tool_use", id: "toolu_steps", name: "read", input }],
                stop_reason: "tool_use",
                usage: { input_tokens: 100, output_tokens: 10 },
            };
        });
        configure({ principal: "alice" });
        await printMode(QUESTION, "");
        const marks =
            "SELECT 1 FROM transform_session_roots WHERE instr(project_root, char(0)) > 0";
        expect(rowsOf("store.db", marks)).not.toEqual([]);
        configure({});
        await printMode("Read steps.txt and stop.", "");
        // The daemon writes the record behind its answer, so the next run can be ahead of it.
        const records =
            "SELECT CAST(decision_payload AS TEXT) AS payload FROM decisions WHERE object_id GLOB 'nfu_*'";
        const deadline = Date.now() + 30_000;
        while (rowsOf("kernel/kernel.sqlite", records).length === 0 && Date.now() < deadline)
            await Bun.sleep(50);
        expect(JSON.stringify(rowsOf("kernel/kernel.sqlite", records))).toContain("steps.txt");
        const before = mock.requests().length;
        await printMode(QUESTION, "");
        expect(JSON.stringify(mock.requests().slice(before))).toContain(
            "steps.txt (the agent used it in 1 earlier session",
        );
    }, 300_000);
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi untyped-prompt prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
