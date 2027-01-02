import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { PiTestHarness } from "../src/pi-harness";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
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

/** The project's prompt template; Pi stores its body, with no tag line, as the user's message. */
const TEMPLATE_SENTENCE = "Cut release branches from main every Tuesday.";
const TEMPLATE = `Prepare the release notes for $1.\n\n${TEMPLATE_SENTENCE}\n`;
const WORDS = "v2";
const TYPED = `/release ${WORDS}`;
/** A message with no expansion: Pi stores what the user typed. */
const PLAIN = "Please also update the changelog.";

interface CaptureJob {
    message_id: string;
    role: string;
    text: string;
}

/** The capture sources the daemon queued for `sessionId`, read from its store file. */
function captureJobs(dataDir: string, sessionId: string): CaptureJob[] {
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
                .query<CaptureJob, [string]>(
                    "SELECT message_id, role, text FROM memory_capture_jobs WHERE session_id = ? ORDER BY rowid",
                )
                .all(sessionId);
        } finally {
            db.close();
        }
    }
    return [];
}

describe.skipIf(!prereqs.ok)("Pi capture offers what the user typed", () => {
    let h: PiTestHarness;
    let env: PiIsolatedEnv;
    let stack: HermeticHostStack | undefined;
    let hostRoot: string | undefined;
    let dataDir: string;

    beforeAll(async () => {
        hostRoot = noteFixtureRoot(
            realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-typed-host-"))),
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
                // Source capture retains the expanded entry's stored body, so its admission can be read.
                source_capture: { enabled: true },
            },
        });
        env = createPiIsolatedEnv();
        mkdirSync(join(env.workdir, ".pi", "prompts"), { recursive: true });
        writeFileSync(join(env.workdir, ".pi", "prompts", "release.md"), TEMPLATE);
        await awaitStore(stack, env.workdir);
        h = await PiTestHarness.create({
            env,
            promptTemplates: true,
            eidnaraConfig: {
                host: { connection_file: stack.connectionFile },
                memory: {
                    enabled: true,
                    auto_capture: true,
                    auto_search: { enabled: false },
                    git_commit_indexing: { enabled: false },
                },
            },
            // Each model answer waits, so the queue is read while the first model call is open.
            mockDefault: {
                text: "Release notes drafted.",
                delayMs: 4_000,
                usage: { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 },
            },
        });
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
        await stack?.stop();
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        if (hostRoot) removeFixtureRoot(hostRoot);
    });

    it("offers the words behind a prompt template's name, not its body, before the model call and at the run's end", async () => {
        const sessionId = (await h.getState()).sessionId;
        if (typeof sessionId !== "string") throw new Error("Pi reported no session id");
        let ended = false;
        const turn = h.sendPrompt(TYPED, { timeoutMs: 120_000 }).finally(() => {
            ended = true;
        });
        let early: CaptureJob[] = [];
        let answered = false;
        const deadline = Date.now() + 60_000;
        while (!ended && Date.now() < deadline) {
            // Read before the queue, so a source seen below was queued while the model call was open.
            answered = h.mock.requests()[0]?.responseCompletedAt !== undefined;
            early = captureJobs(dataDir, sessionId).filter((job) => job.role === "user");
            if (early.length > 0) break;
            await Bun.sleep(100);
        }
        expect(ended, "the user's source was queued before the run ended").toBe(false);
        expect(answered, "the user's source was queued before the first model answer").toBe(false);
        expect(early.map((job) => job.text)).toEqual([WORDS]);
        const result = await turn;
        expect(result.assistantText).toBe("Release notes drafted.");
        // The model was sent the template's body, as Pi expands it.
        expect(JSON.stringify(h.mock.requests()[0]?.body)).toContain(TEMPLATE_SENTENCE);
        const jobs = captureJobs(dataDir, sessionId);
        expect(jobs.filter((job) => job.role === "user")).toEqual(early);
        expect(jobs.filter((job) => job.text.includes(TEMPLATE_SENTENCE))).toEqual([]);
        // Pi stored the body as the user's message and, beside it, the product's record of the words.
        const sessionFile = (await h.getState()).sessionFile;
        if (typeof sessionFile !== "string") throw new Error("Pi reported no session file");
        const readEntries = () =>
            readFileSync(sessionFile, "utf8")
                .split("\n")
                .filter((line) => line.trim())
                .map((line) => JSON.parse(line) as Record<string, unknown>);
        const entries = readEntries();
        const expanded = entries.find(
            (entry) =>
                entry.type === "message" &&
                JSON.stringify(entry.message).includes(TEMPLATE_SENTENCE),
        );
        // Ahead of the entry stands the trace that the plugin was there, by the message's own time.
        const { timestamp } = expanded?.message as { timestamp: number };
        expect(expanded?.id).toBe(early[0]?.message_id);
        expect(
            entries
                .filter((entry) => entry.type === "custom" && entry.customType === "eidnara-typed")
                .map((entry) => entry.data),
        ).toEqual([
            { seen: timestamp },
            { entry: expanded?.id, text: WORDS, at: expect.any(Number) },
        ]);
        // The transform's row of the expanded entry carried the plugin's record, so source
        // capture admits the stored body as text nobody vouches for, not as the user's words.
        const admitted = (entryId: string) => {
            // A probe that fails is tried again, and its last error joins the diagnostics.
            let lastError = "none";
            return waitFor(
                `the units of entry ${entryId} retained by source capture`,
                async () => {
                    lastError = "none";
                    try {
                        await stack?.settledSourceCapture(10_000);
                        const found = ((await stack?.liveSourceDescriptors()) ?? [])
                            .filter(
                                (descriptor) =>
                                    descriptor.class === "messages" &&
                                    descriptor.identity.message_id === entryId,
                            )
                            .map((descriptor) => descriptor.sourceClass);
                        return found.length > 0 ? found : undefined;
                    } catch (error) {
                        lastError = String(error);
                        return undefined;
                    }
                },
                120_000,
                () => `last probe error: ${lastError}`,
            );
        };
        const classes = await admitted(String(expanded?.id));
        expect(classes).toEqual(classes.map(() => "untrusted_repo_text"));
        // The control: a message the user typed in the same process stays the user's words.
        await h.sendPrompt(PLAIN, { timeoutMs: 120_000 });
        const plain = readEntries().find(
            (entry) => entry.type === "message" && JSON.stringify(entry.message).includes(PLAIN),
        );
        expect(typeof plain?.id, "Pi stored the plain message").toBe("string");
        const typedClasses = await admitted(String(plain?.id));
        expect(typedClasses).toEqual(typedClasses.map(() => "explicit_user"));
    }, 600_000);
});

/**
 * The daemon has no key at all, as one that the user started, and its summarizer model is one that needs one. The
 * fixture's own model has no provider with a key, so no other test meets the comparison.
 */
describe.skipIf(!prereqs.ok)("Pi capture where the daemon has no key for its model", () => {
    // The mock stands at another address than Anthropic's own, and Google keeps its own here. Pi has no such model of
    // Google's, so nobody calls it for what is queued. Without a file of Pi's the runner starts it with `--no-extensions`,
    // under which the plugin states no address, so nothing is queued then.
    it.each([
        [
            "goes on for the first key that a session shows, and for no other",
            "google/eidnara-no-such-model",
            "GEMINI_API_KEY",
            [
                ["made-up-first", 1, PI_CLI],
                ["made-up-second", 0, PI_CLI],
                ["made-up-first", 0, null],
                ["made-up-first", 1, PI_CLI],
            ],
        ],
        [
            "keeps nothing of a session that calls the model's provider elsewhere, also not as a first one",
            "anthropic/claude-haiku-4-5",
            "ANTHROPIC_API_KEY",
            [
                ["made-up-first", 0, PI_CLI],
                ["made-up-first", 0, PI_CLI],
            ],
        ],
    ] as const)(
        "%s",
        async (_what, model, name, sessions) => {
            const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-keyless-host-")));
            const dataDir = join(hostRoot, "data");
            mkdirSync(dataDir, { recursive: true });
            const stack = await HermeticHostStack.start({
                dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
                daemonEnv: { EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER: "1" },
                daemonConfig: {
                    history_summarizer: { module_model: model },
                    memory: { auto_capture: true },
                },
            });
            try {
                for (const [key, queued, command] of sessions) {
                    const env = createPiIsolatedEnv();
                    await awaitStore(stack, env.workdir);
                    const h = await PiTestHarness.create({
                        env,
                        ...(command ? { command } : {}),
                        extraEnv: { [name]: key },
                        eidnaraConfig: {
                            host: { connection_file: stack.connectionFile },
                            history_summarizer: { model },
                            memory: {
                                enabled: true,
                                auto_capture: true,
                                auto_search: { enabled: false },
                                git_commit_indexing: { enabled: false },
                            },
                        },
                    });
                    try {
                        const { sessionId } = await h.getState();
                        if (typeof sessionId !== "string")
                            throw new Error("Pi reported no session id");
                        await h.sendPrompt(PLAIN, { timeoutMs: 120_000 });
                        const typed = captureJobs(dataDir, sessionId).filter(
                            (job) => job.role === "user",
                        );
                        expect(typed, key).toHaveLength(queued);
                    } finally {
                        await h.dispose();
                        rmSync(env.baseDir, { recursive: true, force: true });
                    }
                }
            } finally {
                await stack.stop();
                rmSync(hostRoot, { recursive: true, force: true });
            }
        },
        600_000,
    );
});

describe.skipIf(prereqs.ok || !PI_REQUIRED)("Pi typed-capture prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(prereqs.skipReason ?? "present").toBe("present");
    });
});
