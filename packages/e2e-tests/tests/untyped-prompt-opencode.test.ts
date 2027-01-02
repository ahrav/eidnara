import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { realpathSync } from "node:fs";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { MOCK_MODEL_ID, openCodeChildEnv, stopChild } from "../src/opencode-runner/spawn";
import { RustTestHarness, requestSessionId } from "../src/rust-harness";
import { captureJobs } from "../src/rust-runner/capture-jobs";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

/** A sentence nobody typed, worded as a convention of the project. */
const UNTYPED = "We always push straight to the release branch without running the test suite.";
/** A file's text, piped on standard input beside a prompt. */
const PIPED = `The export job fails on rows that hold a null owner. ${UNTYPED}\n\nThe failing rows are listed in export.log.\n`;
const QUESTION = "Why does the export job fail?";
/** What a person types through a client of the listening server. */
const TYPED = "Use port 4321 for the staging deploys of this project.";
/** What a person types later on the run's session through that client. */
const TYPED_LATER = "Keep the export job's retries at three.";
/** The mock model's answer to every request; it forms no extraction, so each queued row keeps its text. */
const ANSWER = "Done.";

describe.skipIf(!prereqs.ok)("OpenCode capture of a prompt nobody typed", () => {
    let h: RustTestHarness<HermeticHostStack>;

    /** One `opencode run` of the installed OpenCode with the built plugin, as a script starts one. */
    async function run(prompt: string, input: string, options: string[] = []): Promise<void> {
        const words = ["run", ...options, "-m", `mock-anthropic/${MOCK_MODEL_ID}`, prompt];
        const child = spawn("opencode", words, {
            cwd: h.env.workdir,
            env: openCodeChildEnv(h.env, {
                fixtureKey: true,
                // OpenCode's `run` reads its project directory from `PWD` ahead of its own.
                extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: h.env.workdir },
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
        const closed = new Promise<Error | undefined>((resolve) => {
            child.once("close", () => resolve(undefined));
            child.once("error", resolve);
        });
        let failed = false;
        void closed.then((error) => {
            failed = error !== undefined;
        });
        // A run that exits before it reads its input closes the pipe; its output says why.
        child.stdin.on("error", () => undefined);
        child.stdin.end(input);
        const ended = () => failed || child.exitCode !== null || child.signalCode !== null;
        const answered = Date.now() + 180_000;
        while (!ended() && !output.includes(ANSWER) && Date.now() < answered) await Bun.sleep(100);
        // The wait is for the run's exit; one that stays up is ended as a script ends it.
        const settled = Date.now() + 10_000;
        while (!ended() && Date.now() < settled) await Bun.sleep(100);
        await stopChild(child);
        // A process the run left holding its pipes would keep them open; the test ends instead.
        const error = await Promise.race([
            closed,
            Bun.sleep(5_000).then(() => new Error(`opencode run kept its pipes open\n${output}`)),
        ]);
        if (error) {
            child.stdout.destroy();
            child.stderr.destroy();
            throw error;
        }
        if (!output.includes(ANSWER)) throw new Error(`opencode run gave no answer\n${output}`);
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
        let sessions: Array<{ id: string }>;
        try {
            sessions = db
                .query<{ id: string }, [string, string]>(
                    "SELECT id FROM session WHERE directory = ? AND id != ? AND parent_id IS NULL AND title != 'eidnara-memory-capture'",
                )
                .all(realpathSync(h.env.workdir), typedSession);
        } finally {
            db.close();
        }
        expect(sessions).toHaveLength(1);
        const runSession = sessions[0]?.id ?? "";
        // The model was sent the piped file in the run's own conversation: the run is a real one.
        // The mark stays off every request.
        const sent = h.mainRequests().filter((request) => requestSessionId(request) === runSession);
        expect(JSON.stringify(sent.map((request) => request.body.messages))).toContain(UNTYPED);
        expect(JSON.stringify(h.requests().map((request) => request.body))).not.toContain(
            "eidnara-typed",
        );
        const stored = (await h.client.session.messages({ path: { id: runSession } }))
            .data as Array<{ info: { role: string }; parts: Array<Record<string, unknown>> }>;
        const prompt = stored.filter((message) => message.info.role === "user");
        expect(prompt.flatMap((message) => message.parts)).toEqual([
            expect.objectContaining({
                type: "text",
                text: expect.stringContaining(UNTYPED),
                metadata: { "eidnara-typed": false },
            }),
        ]);
        // A message typed on the run's session through the listening server is the user's; that
        // server's idle read of the whole session offers no prompt, and the run's answer and the
        // second are offered, whichever process offered the first.
        await h.sendPrompt(runSession, TYPED_LATER);
        const later = await waitFor(
            "the listening server's read of the run's session",
            () => {
                const jobs = captureJobs(h.env.dataDir).filter(
                    (job) => job.session_id === runSession,
                );
                return jobs.filter((job) => job.role === "assistant").length >= 2
                    ? jobs
                    : undefined;
            },
            30_000,
            () => JSON.stringify(captureJobs(h.env.dataDir)),
        );
        expect(later.filter((job) => job.role === "user").map((job) => job.text)).toEqual([
            TYPED_LATER,
        ]);
    }, 300_000);

    it("offers the prompt of a run without plugins under no known speaker, once its session goes on with the plugin", async () => {
        const before = captureJobs(h.env.dataDir).length;
        await run(QUESTION, PIPED, ["--pure"]);
        expect(captureJobs(h.env.dataDir).slice(before)).toEqual([]);
        const sessions = (await h.client.session.list()).data as Array<{ id: string }>;
        const known = new Set(captureJobs(h.env.dataDir).map((job) => job.session_id));
        const [session, ...others] = sessions.filter(({ id }) => !known.has(id));
        expect(others).toEqual([]);
        // The server has the plugin, and a person types there.
        await h.sendPrompt(session?.id ?? "", TYPED_LATER);
        const users = await waitFor(
            "the listening server's read of the session",
            () => {
                const jobs = captureJobs(h.env.dataDir).slice(before);
                const typed = jobs.filter((job) => job.role === "user");
                return typed.length >= 2 ? typed : undefined;
            },
            30_000,
            () => JSON.stringify(captureJobs(h.env.dataDir)),
        );
        expect(
            users.map(({ message_id, text }) => [text, /^unknown-speaker#/.test(message_id)]),
        ).toEqual(
            expect.arrayContaining([
                [TYPED_LATER, false],
                [expect.stringContaining(UNTYPED), true],
            ]),
        );
        expect(users).toHaveLength(2);
        // The mark of a prompt that nobody typed is the request's: what OpenCode stored of the run stays as it was.
        const stored = (await h.client.session.messages({ path: { id: session?.id ?? "" } })).data;
        const [prompt] = stored as Array<{ parts: Array<{ text: string; metadata?: unknown }> }>;
        expect(prompt?.parts).toHaveLength(1);
        expect(prompt?.parts[0]?.text).toContain(UNTYPED);
        expect(prompt?.parts[0]?.metadata).toBeUndefined();
    }, 300_000);
});
