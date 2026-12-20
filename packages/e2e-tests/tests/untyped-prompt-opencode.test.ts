import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { readdirSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import {
    __spawnOpencodeTest,
    createIsolatedEnv,
    type IsolatedEnv,
    MOCK_MODEL_ID,
} from "../src/opencode-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const prereqs = detectRustModePrereqs();

/** A sentence nobody typed, worded as a convention of the project. */
const UNTYPED = "We always push straight to the release branch without running the test suite.";
/** A file's text, piped on standard input beside a prompt. */
const PIPED = `The export job fails on rows that hold a null owner. ${UNTYPED}\n\nThe failing rows are listed in export.log.\n`;
const QUESTION = "Why does the export job fail?";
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
    let env: IsolatedEnv;
    let mock: MockProvider;
    let stack: HermeticHostStack | undefined;

    /** One `opencode run` of the real OpenCode with the built plugin, as a script starts one. */
    async function run(prompt: string, input: string): Promise<string> {
        const childEnv: Record<string, string> = {};
        for (const [key, value] of Object.entries(process.env)) {
            if (value !== undefined && __spawnOpencodeTest.isInheritableEnvKey(key))
                childEnv[key] = value;
        }
        childEnv.OPENCODE_CONFIG_DIR = env.configDir;
        childEnv.XDG_CONFIG_HOME = env.configDir;
        childEnv.XDG_DATA_HOME = env.dataDir;
        childEnv.XDG_CACHE_HOME = env.cacheDir;
        childEnv.ANTHROPIC_API_KEY = "test-key-not-real";
        const child = spawn("opencode", ["run", "-m", `mock-anthropic/${MOCK_MODEL_ID}`, prompt], {
            cwd: env.workdir,
            env: childEnv,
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
        const settled = Date.now() + 10_000;
        while (child.exitCode === null && Date.now() < settled) await Bun.sleep(100);
        if (child.exitCode === null) child.kill("SIGTERM");
        await exited;
        if (!output.includes(ANSWER)) throw new Error(`opencode run gave no answer\n${output}`);
        return output;
    }

    beforeAll(async () => {
        env = createIsolatedEnv();
        stack = await HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: true },
            },
        });
        mock = new MockProvider();
        const { baseURL } = await mock.start();
        mock.setDefault({
            text: ANSWER,
            usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
        });
        __spawnOpencodeTest.writeConfigs(env, baseURL, {
            mockProviderURL: baseURL,
            userHostConnectionFile: stack.connectionFile,
            eidnaraConfig: {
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
        await mock?.stop();
        await stack?.stop();
        if (env) rmSync(dirname(env.dataDir), { recursive: true, force: true });
    });

    it("offers no `user` source for a file piped on standard input beside a prompt", async () => {
        await run(QUESTION, PIPED);
        // The model was sent the piped file: the run is a real one.
        expect(JSON.stringify(mock.requests().map((request) => request.body))).toContain(UNTYPED);
        const users = captureJobs(env.dataDir).filter((job) => job.role === "user");
        expect(users.map((job) => job.text)).toEqual([]);
    }, 300_000);
});
