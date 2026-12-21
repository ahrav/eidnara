import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { MOCK_MODEL_ID, openCodeChildEnv } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

/** A sentence nobody typed, worded as a convention of the project. */
const UNTYPED = "We always push straight to the release branch without running the test suite.";
/** A file's text, piped on standard input beside a prompt. */
const PIPED = `The export job fails on rows that hold a null owner. ${UNTYPED}\n\nThe failing rows are listed in export.log.\n`;
const QUESTION = "Why does the export job fail?";
/** What a person types through a client of the listening server. */
const TYPED = "Use port 4321 for the staging deploys of this project.";
/** The mock model's answer to every request. */
const ANSWER = "Done.";

interface CaptureJob {
    session_id: string;
    role: string;
    text: string;
}

/** Every capture source the daemon queued, read from its store file. */
function captureJobs(dataDir: string): CaptureJob[] {
    for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
        if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
        const db = new Database(join(dataDir, name), { readonly: true });
        try {
            const table = db
                .query(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                )
                .get();
            if (!table) continue;
            return db
                .query<CaptureJob, []>(
                    "SELECT session_id, role, text FROM memory_capture_jobs ORDER BY rowid",
                )
                .all();
        } finally {
            db.close();
        }
    }
    return [];
}

describe.skipIf(!prereqs.ok)("OpenCode capture of a prompt nobody typed", () => {
    let h: RustTestHarness<HermeticHostStack>;

    /** One `opencode run` of the installed OpenCode with the built plugin, as a script starts one. */
    async function run(prompt: string, input: string): Promise<string> {
        const child = spawn("opencode", ["run", "-m", `mock-anthropic/${MOCK_MODEL_ID}`, prompt], {
            cwd: h.env.workdir,
            env: openCodeChildEnv(h.env, {
                fixtureKey: true,
                extraEnv: { EIDNARA_LOG_PATH: h.logPath },
            }),
            stdio: ["pipe", "pipe", "pipe"],
        });
        let output = "";
        child.stdout.on("data", (chunk) => {
            output += String(chunk);
        });
        child.stderr.on("data", (chunk) => {
            output += String(chunk);
        });
        const exited = new Promise<void>((resolve) => child.once("exit", () => resolve()));
        child.stdin.end(input);
        const answered = Date.now() + 180_000;
        while (child.exitCode === null && !output.includes(ANSWER) && Date.now() < answered)
            await Bun.sleep(100);
        // The run's end checkpoints before it exits; one that stays up is ended as a script ends it.
        const settled = Date.now() + 10_000;
        while (child.exitCode === null && Date.now() < settled) await Bun.sleep(100);
        if (child.exitCode === null) child.kill("SIGTERM");
        await exited;
        if (!output.includes(ANSWER)) throw new Error(`opencode run gave no answer\n${output}`);
        return output;
    }

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost(
            {
                mockDefault: {
                    text: ANSWER,
                    usage: {
                        input_tokens: 100,
                        output_tokens: 10,
                        cache_creation_input_tokens: 100,
                    },
                },
                eidnaraConfig: {
                    memory: {
                        enabled: true,
                        auto_capture: true,
                        auto_search: { enabled: false },
                        git_commit_indexing: { enabled: false },
                    },
                },
            },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: {
                        history_summarizer: { module_model: "fixture/deterministic" },
                        memory: { auto_capture: true },
                    },
                }),
        );
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    it("offers no `user` source for a prompt with a file piped on standard input", async () => {
        // The control: a message typed through a client of the listening server is the user's.
        const typedSession = await h.createSession();
        await h.sendPrompt(typedSession, TYPED);
        await run(QUESTION, PIPED);
        // The model was sent the piped file: the run is a real one.
        expect(JSON.stringify(h.requests().map((request) => request.body))).toContain(UNTYPED);
        const users = await waitFor(
            "the typed message's capture source",
            () => {
                const jobs = captureJobs(h.env.dataDir).filter((job) => job.role === "user");
                return jobs.some((job) => job.session_id === typedSession) ? jobs : undefined;
            },
            30_000,
            () => JSON.stringify(captureJobs(h.env.dataDir)),
        );
        expect(users.map((job) => job.text)).toEqual([TYPED]);
        // The listening server, another process, reads the run's message with the mark on its part.
        const db = new Database(join(h.env.dataDir, "opencode", "opencode.db"), { readonly: true });
        const sessions = db
            .query<{ id: string }, [string]>("SELECT id FROM session WHERE id != ?")
            .all(typedSession);
        db.close();
        expect(sessions).toHaveLength(1);
        const stored = (await h.client.session.messages({ path: { id: sessions[0]?.id ?? "" } }))
            .data as Array<{ info: { role: string }; parts: Array<Record<string, unknown>> }>;
        const prompt = stored.filter((message) => message.info.role === "user");
        expect(prompt.flatMap((message) => message.parts)).toEqual([
            expect.objectContaining({
                type: "text",
                text: expect.stringContaining(UNTYPED),
                metadata: { "eidnara-typed": false },
            }),
        ]);
    }, 300_000);
});
