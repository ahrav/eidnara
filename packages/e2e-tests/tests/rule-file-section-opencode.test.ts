/**
 * Outside seat h395 (use, usability): the README's section "A rule file beside memory", walked in a real OpenCode. It
 * stands on the seat's own branch and belongs to no pull request.
 *
 * The section says: "After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those
 * words, and `/eidnara-memory-mark mark_stale <object_id>` takes one out of the block." Here the agent of a real
 * OpenCode session writes the notes with `eidnara_memory`, and `opencode run --command eidnara-memory-mark` types the
 * person's commands. Four expectations of a person who follows the section:
 *
 * - a list by words names a way to every memory that holds the word, not to three of them;
 * - a number typed alone is looked for, or the answer says that it was read as a page;
 * - a mark that is sent a second time, from another run, writes nothing more;
 * - a note that the person marked stale reads as stale to the agent, also behind the agent's own revise.
 *
 * `rule-file-list-by-words-pi.test.ts` and `stale-mark-and-the-agents-revise-pi.test.ts` hold the same in Pi.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { openCodeChildEnv, stopChild } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

/** Far more than a start of OpenCode and one answer of the daemon take. */
const ENDS_WITHIN_MS = 60_000;
const WITH_TESTS = [
    "Run the unit tests before each commit.",
    "The integration tests need a running Postgres.",
    "Slow tests are tagged @slow and skipped in CI.",
    "Snapshot tests live beside the component they cover.",
    "Flaky tests go to the quarantine list in ci/flaky.txt.",
];
const PORT = "The service listens on port 8080.";
const LINTER = "Use the linter of the workspace before pushing.";
const REVISED = "Use the linter and the formatter of the workspace before pushing.";

describe.skipIf(!prereqs.ok)("the rule-file section's two commands, in OpenCode", () => {
    let h: RustTestHarness<HermeticHostStack>;
    let session = "";
    /** The id of each note, by its text. */
    const ids = new Map<string, string>();

    /**
     * One `opencode run --command eidnara-memory-mark <words>` of the installed OpenCode; what it printed. No `--` stands
     * ahead of the words: the README asks for it where a flag is among them, and OpenCode 1.19.6 ends with "Unexpected
     * error" where a number stands behind it (the seat's record `explore-opencode-run-number.txt`).
     */
    async function typed(...words: string[]): Promise<string> {
        const child = spawn("opencode", ["run", "--command", "eidnara-memory-mark", ...words], {
            cwd: h.env.workdir,
            env: openCodeChildEnv(h.env, {
                fixtureKey: true,
                extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: h.env.workdir },
            }),
            stdio: ["ignore", "pipe", "pipe"],
        });
        let stderr = "";
        child.stderr.on("data", (chunk) => {
            stderr += String(chunk);
        });
        child.stdout.resume();
        const exited = new Promise<boolean>((resolve) => {
            child.once("exit", () => resolve(true));
            child.once("error", () => resolve(false));
        });
        const ended = await Promise.race([exited, Bun.sleep(ENDS_WITHIN_MS).then(() => false)]);
        await stopChild(child);
        await Bun.sleep(100);
        child.stdout.destroy();
        child.stderr.destroy();
        expect(ended, stderr).toBe(true);
        return Bun.stripANSI(stderr);
    }

    /** One call of `eidnara_memory` by the agent of the OpenCode session; the tool's result as the model is given it. */
    async function agent(input: Record<string, unknown>): Promise<string> {
        const { resultText } = await runScriptedToolCall(h, session, {
            tool: "eidnara_memory",
            input,
            prompt: "Use the memory tool.",
        });
        h.resetMock();
        return resultText;
    }

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost(
            {
                mockDefault: { text: "Done." },
                eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" } },
            },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: await buildDirectHostFixture(),
                    startTimeoutMs: 120_000,
                }),
        );
        session = await h.createSession();
        for (const content of [...WITH_TESTS, PORT, LINTER]) {
            const written = await agent({ action: "create", content, category: "PROJECT_RULES" });
            const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(written)?.[1];
            if (!id) throw new Error(`the agent's create wrote nothing: ${written}`);
            ids.set(content, id);
        }
    }, 900_000);

    afterAll(async () => {
        await h?.dispose();
    });

    it("names a way to every memory that holds the word", async () => {
        const answer = await typed("list", "tests");
        expect(answer).toContain(`5 of ${ids.size} memories`);
        const shown = WITH_TESTS.filter((note) => answer.includes(String(ids.get(note))));
        // Three are listed. The plain list prints the command for its next page; a list by words prints none.
        expect(shown.length === 5 || answer.includes("Next page:"), answer).toBe(true);
    }, 300_000);

    it("looks for a number typed alone, or says that it read a page", async () => {
        const answer = await typed("list", "8080");
        const saysPage = /8080[^\n]*page|page[^\n]*8080/.test(answer);
        expect(answer.includes(PORT) || saysPage, answer).toBe(true);
    }, 300_000);

    it("records a mark once where the person sends it again in another run", async () => {
        // Each `opencode run` is a session of its own, as a second window or the other harness is.
        const id = String(ids.get(PORT));
        const first = await typed("mark_stale", id);
        expect(first).toContain("Applied");
        expect(first).toContain(`Disposition active -> stale, by mark_stale on ${id}`);
        const again = await typed("mark_stale", id);
        expect(again, again).toContain("Unchanged");
        expect(again).toContain(
            `${id} is stale already, so mark_stale changes nothing. Nothing was written.`,
        );
        expect(again).not.toMatch(/Receipt #\d+/);
    }, 300_000);

    it("tells the agent that reads a note by its id that the person marked it stale", async () => {
        const id = String(ids.get(LINTER));
        const marked = await typed("mark_stale", id);
        expect(marked).toContain("Applied");
        expect(await typed("list", "linter")).toContain(`- ${id}\n  stale, `);
        const got = await agent({ action: "get", objectIds: [id] });
        expect(got).toContain(LINTER);
        expect(got, got).toMatch(/stale/i);
    }, 300_000);

    it("keeps the person's mark behind the agent's revise of the note", async () => {
        const revised = await agent({
            action: "revise",
            objectId: String(ids.get(LINTER)),
            content: REVISED,
        });
        const listed = await typed("list", "linter");
        const rows = listed.split("\n- ").slice(1);
        expect(rows, listed).toHaveLength(1);
        // The one memory with the word is listed as stale, whichever version of it stands.
        expect(rows[0], `the revise answered: ${revised}\n\n${listed}`).toContain("\n  stale, ");
    }, 300_000);
});
