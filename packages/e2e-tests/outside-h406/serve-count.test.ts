/**
 * Outside seat h406 (explore, system; O5.3): the serve count of a memory against the sessions whose requests held
 * it. No part of a tree that lands, and outside the lanes: `bun test outside-h406/serve-count.test.ts`. The first
 * test fails as the daemon stands, which is the finding; the second passes where a serve waits for the acknowledgement.
 *
 * The wrong implementation that the tests reject: a serve that is written from the daemon's own answer, whatever
 * became of the answer. The expected count comes from outside the daemon: the requests that Pi's faux provider was
 * sent, read for the memory's text.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createdId } from "../src/memory-tool-results";
import { awaitStore, callTool, memoryId, pluginModules, userConfig } from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const active = detectRustModePrereqs().ok && detectPiPrereqs().ok;
const MEMORY = { category: "PROJECT_RULES", text: "H406-SERVED Run the linter before every commit." };

type Json = Record<string, unknown>;

describe.skipIf(!active)("a serve is of a session whose requests held the memory", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots) removeFixtureRoot(root);
    });

    /**
     * Four fresh Pi sessions of one project with one verified memory and thirty beside it: two prompts in a window
     * that holds everything; one prompt; two prompts in a window of 20,000 tokens whose first is 50,000 bytes long, for
     * which the plugin declines what Eidnara adds; and two prompts beside a second extension that undoes the plugin's
     * array. Returns how many of them were sent the memory in a request, and what the daemon answers for the memory's
     * serves.
     */
    async function sessions(daemonEnv: Record<string, string>): Promise<{ given: number; served: unknown }> {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-h406-serve-")));
        roots.push(noteFixtureRoot(root));
        const [dataDir, project, configHome] = [join(root, "data"), join(root, "project"), join(root, "config")];
        for (const dir of [dataDir, project]) mkdirSync(dir);
        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        const stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000, daemonEnv });
        try {
            userConfig(configHome, stack.connectionFile);
            process.env.XDG_CONFIG_HOME = configHome;
            const open = (options: Json) => {
                extension.__test.clearPiEidnaraActive();
                return agent.createTestAgentSession({
                    cwd: project,
                    extensionFactories: [extension.default],
                    contextWindow: 1_000_000,
                    ...options,
                });
            };
            await awaitStore(stack, project);
            const anchor = createdId(
                await callTool(open, "eidnara_memory", { action: "create", content: MEMORY.text, category: MEMORY.category }),
            );
            const id = memoryId("h406-serve-count");
            await stack.memorySeed(anchor, id, MEMORY.category, MEMORY.text);
            for (let n = 1; n <= 30; n += 1)
                await stack.memorySeed(
                    anchor,
                    memoryId(`h406-serve-count-extra-${n}`),
                    MEMORY.category,
                    `H406-EXTRA-${n} ${"Keep the changelog in step with each release of the package. ".repeat(5)}`,
                );
            // A second extension, registered behind the plugin: its handler runs on the plugin's array and puts Pi's own back.
            const undo = (pi: {
                on: (event: string, handler: (event: unknown, ctx: { sessionManager: { buildSessionProjection: () => { messages: Json[] } } }) => unknown) => void;
            }) => {
                pi.on("context", (_event, ctx) => ({
                    messages: ctx.sessionManager.buildSessionProjection().messages.filter((message) => message.role !== "system"),
                }));
            };
            let given = 0;
            for (const [options, prompts] of [
                [{}, ["Turn one.", "Turn two."]],
                [{}, ["Turn one."]],
                [{ contextWindow: 20_000 }, [`Turn one. ${"x".repeat(49_990)}`, "Go on."]],
                [{ extensionFactories: [extension.default, undo] }, ["Turn one.", "Turn two."]],
            ] as [Json, string[]][]) {
                const h = await open(options);
                try {
                    for (const prompt of prompts) await h.session.prompt(prompt);
                } finally {
                    await h.dispose();
                }
                const requests = h.requests as { messages: unknown[] }[];
                if (requests.some((request) => JSON.stringify(request.messages).includes("H406-SERVED"))) given += 1;
            }
            // A serve is written by a job behind its pass, within a quarter of a second.
            await Bun.sleep(1_000);
            const review = { project_root: project, harness: "pi", session: "h406-review" };
            const counts = await stack.contextRequest(review, {
                session_id: review.session,
                project_root: project,
                method: "review.use_outcome",
                object_id: id,
            });
            return { given, served: counts.served_sessions };
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }

    // Fails as the daemon stands: it writes the serve with its answer, so four serves stand for the two sessions that
    // were given the memory ("Expected: 2, Received: 4").
    it("counts no serve for a session whose requests went out without the memory, as the daemon stands", async () => {
        const { given, served } = await sessions({});
        expect(given).toBe(2);
        expect(served).toBe(given);
    }, 300_000);

    it("counts no serve for a session whose requests went out without the memory, where a serve waits for the acknowledgement", async () => {
        const { given, served } = await sessions({ EIDNARA_H406_SERVE_AT_CONFIRMATION: "ack" });
        expect(given).toBe(2);
        expect(served).toBe(given);
    }, 300_000);
});
