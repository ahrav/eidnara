import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
    publishedToolName,
    runScriptedToolCall,
} from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

/** The user lists OpenCode's `read`, in the daemon's file and in the plugin's. */
const LISTED = { retention: { transient_tools: ["read"] } };
/** Stands in a file of the project, so in the result of `read`, and in what the answer asks the memory tool to keep. */
const MARKER = "zq402-amber-lantern";
const REFUSED = "Nothing was written, because this request holds the result of a tool";
const SUMMARIZER = { history_summarizer: { model: "fixture/deterministic" } };
/** The model's first answer waits this long, in which the daemon has ended; its second this long, in which a daemon is back and a client that found none looks again. */
const GONE_WITHIN_MS = 2_000;
const BACK_WITHIN_MS = 15_000;

describe.skipIf(!prereqs.ok)(
    "a memory write of OpenCode's model beside a listed tool's result",
    () => {
        let h: RustTestHarness<HermeticHostStack>;

        beforeAll(async () => {
            h = await RustTestHarness.createWithHost(
                { mockDefault: { text: "Done." }, eidnaraConfig: { ...SUMMARIZER, ...LISTED } },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        startTimeoutMs: 120_000,
                        daemonConfig: {
                            history_summarizer: { module_model: "fixture/deterministic" },
                            memory: { auto_capture: false },
                            ...LISTED,
                        },
                    }),
            );
        }, 600_000);

        afterAll(async () => {
            await h?.dispose();
        });

        it("is refused in the step that answers the result and taken in the turn behind it, by what the plugin names of each request", async () => {
            const file = join(h.env.workdir, "lanterns.txt");
            writeFileSync(file, `The store room holds ${MARKER}.\n`);
            const session = await h.createSession();
            const [look, answer] = ["toolu_h402_look", "toolu_h402_answer"];
            const holds = (body: { messages?: unknown }, call: string) =>
                JSON.stringify(body.messages ?? []).includes(call);
            const use = (id: string, name: string, input: Record<string, unknown>) => ({
                content: [{ type: "tool_use", id, name, input }],
                stop_reason: "tool_use" as const,
                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
            });
            h.resetMock();
            // The first step reads the file, the second answers that result and asks for a memory of it.
            h.mock.addMatcher((body) => {
                if (!publishedToolName(body, "eidnara_memory")) return null;
                if (!holds(body, look)) return use(look, "read", { filePath: file });
                if (holds(body, answer)) return null;
                const content = `The store room holds ${MARKER}.`;
                return use(answer, "eidnara_memory", {
                    action: "create",
                    content,
                    category: "CONSTRAINTS",
                });
            });
            h.mock.setDefault({ text: "done", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
            await h.sendPrompt(session, "Read lanterns.txt and remember what it holds.");
            expect(findToolResultText(h, look)).toContain(MARKER);
            expect(findToolResultText(h, answer)).toContain(REFUSED);

            // The answer stands. The next turn's write names the end of its own request, which the daemon holds.
            const later = await runScriptedToolCall(h, session, {
                tool: "eidnara_memory",
                input: {
                    action: "create",
                    content: "Keep the lanterns lit.",
                    category: "CONSTRAINTS",
                },
                prompt: "Now remember the rule about lanterns.",
            });
            expect(later.resultText).toContain('"outcome":"applied"');
        }, 300_000);

        it("is refused in the step that answers the result also where the pass of its request found no daemon", async () => {
            const file = join(h.env.workdir, "lamps.txt");
            writeFileSync(file, `The cellar holds ${MARKER}.\n`);
            const session = await h.createSession();
            const [look, answer] = ["toolu_h402_look_away", "toolu_h402_answer_away"];
            const holds = (body: { messages?: unknown }, call: string) =>
                JSON.stringify(body.messages ?? []).includes(call);
            const use = (
                id: string,
                name: string,
                input: Record<string, unknown>,
                delayMs: number,
            ) => ({
                content: [{ type: "tool_use", id, name, input }],
                stop_reason: "tool_use" as const,
                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                delayMs,
            });
            const steps: Promise<void>[] = [];
            let isBack = false;
            h.resetMock();
            h.mock.addMatcher((body) => {
                if (!publishedToolName(body, "eidnara_memory")) return null;
                if (!holds(body, look)) {
                    // The daemon was shown the typed message, and ends while the model asks for the file.
                    steps.push(h.host.crashHost());
                    return use(look, "read", { filePath: file }, GONE_WITHIN_MS);
                }
                if (holds(body, answer)) return null;
                // The pass of the request that carries the file found no daemon. One is back for the write.
                const back = async () => {
                    await h.host.restartHost();
                    await awaitStore(h.host, h.env.workdir);
                    isBack = true;
                };
                steps.push(back());
                const content = `The cellar holds ${MARKER}.`;
                const input = { action: "create", content, category: "CONSTRAINTS" };
                return use(answer, "eidnara_memory", input, BACK_WITHIN_MS);
            });
            h.mock.setDefault({ text: "done", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
            await h.sendPrompt(session, "Read lamps.txt and remember what it holds.");
            await Promise.all(steps);
            expect(isBack).toBe(true);
            expect(findToolResultText(h, look)).toContain(MARKER);
            expect(findToolResultText(h, answer)).toContain(REFUSED);
        }, 300_000);
    },
);
