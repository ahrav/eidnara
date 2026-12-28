import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { waitFor } from "../src/harness-primitives";
import { MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { type CaptureJob, captureJobs } from "../src/rust-runner/capture-jobs";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

/** No summarizer model is named, so every message waits and no model reads one. */
const DAEMON_CONFIG = { memory: { auto_capture: true } };
const PLUGIN_CONFIG = {
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
};
/** With a model of its own the review of sessions needs no summarizer. */
const REVIEWS = { memory_reviewer: { enabled: true, model: "fixture/deterministic" } };
const REVIEW_READS_ON =
    "The review of sessions can still send them to its model and change a memory by them.";
const FIRST = "Use port 4321 for the staging deploys of this project.";
const SECOND = "Keep the export job's retries at three.";
const BEHIND_THE_QUESTION = "Release branches are cut on Tuesdays.";
const BEHIND_THE_DROP = "The changelog is written in English.";
/** The mock provider refuses each request where its answer states no usage. */
const ANSWER = { text: "Done.", usage: { input_tokens: 100, output_tokens: 10 } };

/** The SDK's call of a command. It stands here and not in the shared harness, whose bytes the incident replays are bound to. */
interface CommandCall {
    command: (opts: {
        path: { id: string };
        body: { command: string; arguments: string; model: string };
    }) => Promise<{ error?: unknown; response?: { status?: number } }>;
}

describe.skipIf(!prereqs.ok)("the messages that wait for memory in OpenCode", () => {
    let h: RustTestHarness<HermeticHostStack>;
    let sessionId: string;

    /** What the queue still holds: a row that was dropped keeps no text. */
    const waiting = (): CaptureJob[] => captureJobs(h.env.dataDir).filter((job) => job.text !== "");

    /** Sends `text`, which the model answers: a turn that fails leaves no answer to wait for. */
    async function say(text: string): Promise<void> {
        const turn = await h.sendPrompt(sessionId, text);
        const { data } = turn as { data?: { parts?: Array<{ type: string; text?: string }> } };
        const answer = data?.parts?.filter((part) => part.type === "text").map((part) => part.text);
        expect(answer, JSON.stringify(data)).toEqual([ANSWER.text]);
    }

    /** Waits until the prompts of `typed` and as many answers of the model stand in the queue, and nothing else. */
    async function settled(typed: string[]): Promise<void> {
        const read = () => ({
            users: waiting()
                .filter((job) => job.role === "user")
                .map((job) => job.text),
            answers: waiting().filter((job) => job.role === "assistant").length,
        });
        await waitFor(
            `${typed.length} messages and their answers in the queue`,
            () => {
                const { users, answers } = read();
                return users.length >= typed.length && answers >= typed.length ? true : undefined;
            },
            60_000,
            () =>
                `${JSON.stringify(captureJobs(h.env.dataDir))}\n${h.diagnosticLog().slice(-4_000)}`,
        );
        expect(read()).toEqual({ users: typed, answers: typed.length });
    }

    /** The answer of a command, which ends its request: no terminal of Eidnara shows the session. */
    async function answered(command: string, args = ""): Promise<string> {
        const requests = h.requests().length;
        const session = h.client.session as typeof h.client.session & CommandCall;
        const { error, response } = await session.command({
            path: { id: sessionId },
            body: { command, arguments: args, model: `mock-anthropic/${MOCK_MODEL_ID}` },
        });
        expect(response?.status, `/${command} ${args}: ${JSON.stringify(error)}`).toBe(400);
        // The command is the daemon's alone.
        expect(h.requests()).toHaveLength(requests);
        return String(error);
    }

    /**
     * The daemon reads its user's file anew at each question. What a user types up to 20 ms behind a change of that file
     * counts as typed ahead of it, and a script types that soon.
     */
    const configure = async (config: Record<string, unknown>): Promise<void> => {
        writeFileSync(
            join(h.env.dataDir, "fixture-config", "eidnara", "eidnara.jsonc"),
            JSON.stringify(config),
        );
        await Bun.sleep(50);
    };

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost(
            {
                mockDefault: ANSWER,
                eidnaraConfig: PLUGIN_CONFIG,
            },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                    daemonConfig: DAEMON_CONFIG,
                }),
        );
        sessionId = await h.createSession();
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    it("are counted, asked about and dropped, and what comes behind the question stays", async () => {
        await say(FIRST);
        await say(SECOND);
        await settled([FIRST, SECOND]);
        expect(await answered("eidnara-status")).toMatch(
            /4 messages wait to be read for memory, the oldest since /,
        );
        // The list says it as well, in a session that has sent no request yet.
        const talk = sessionId;
        sessionId = await h.createSession();
        expect(await answered("eidnara-memory-mark")).toContain(
            " has no memory to list yet: 4 messages wait to be read for memory, the oldest since ",
        );
        sessionId = talk;

        await configure({ ...DAEMON_CONFIG, ...REVIEWS });
        expect(await answered("eidnara-memory-mark", "drop-waiting")).toContain(REVIEW_READS_ON);
        await configure(DAEMON_CONFIG);
        const asked = await answered("eidnara-memory-mark", "drop-waiting");
        expect(asked).toStartWith(
            "Eidnara Memory: Confirmation Needed\n\nDrop 4 messages of this project in OpenCode (",
        );
        expect(asked).not.toContain("review");
        const [, yes = ""] =
            /^\/eidnara-memory-mark (drop-waiting up-to-\d+-[0-9a-f]{16} --yes)$/m.exec(asked) ??
            [];
        expect(yes, asked).not.toBe("");
        expect(waiting()).toHaveLength(4);

        await say(BEHIND_THE_QUESTION);
        await settled([FIRST, SECOND, BEHIND_THE_QUESTION]);
        const dropped = await answered("eidnara-memory-mark", yes);
        expect(dropped).toStartWith(
            "Eidnara Memory: Dropped\n\n4 messages of this project in OpenCode (",
        );
        expect(dropped).toContain("2 messages came since the question and wait.");
        await settled([BEHIND_THE_QUESTION]);
        expect(await answered("eidnara-status")).toContain("2 messages wait to be read for memory");

        expect(await answered("eidnara-memory-mark", "drop-waiting --yes")).toContain(
            "2 messages of this project in OpenCode (",
        );
        expect(waiting()).toEqual([]);
        expect(await answered("eidnara-memory-mark", "drop-waiting")).toStartWith(
            "Eidnara Memory: Nothing Waits",
        );
        const status = await answered("eidnara-status");
        expect(status).toStartWith("Eidnara Status\n");
        expect(status).not.toContain("to be read for memory");
        expect(await answered("eidnara-memory-mark")).toContain(" has no memory to list. ");

        // A process of OpenCode offers a message once. A new one knows of no earlier offer, so the end of its first turn in
        // the session offers all of its messages again, and the dropped ones stay out.
        await h.restart({ eidnaraConfig: PLUGIN_CONFIG });
        await say(BEHIND_THE_DROP);
        await settled([BEHIND_THE_DROP]);
    }, 300_000);
});
