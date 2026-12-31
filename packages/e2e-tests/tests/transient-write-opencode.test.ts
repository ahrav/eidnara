import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";

import { awaitStore } from "../src/pi-runner/rust-fixture";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    findToolResultText,
    publishedToolName,
    DEFAULT_SCRIPTED_TOOL_USAGE as usage,
} from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

/** The user lists OpenCode's `read`, in the daemon's file and in the plugin's. */
const LISTED = { retention: { transient_tools: ["read"] } };
/** Stands in a file of the project, so in the result of `read`, and in what the answer asks the two tools to keep. */
const MARKER = "zq402-amber-lantern";
const REFUSED = "Nothing was written, because this request holds the result of a tool";
/** The model's first answer waits this long, in which the daemon has ended; its second this long, in which a daemon is back and a client that found none looks again. */
const GONE_WITHIN_MS = 2_000;
const BACK_WITHIN_MS = 15_000;

describe.skipIf(!prereqs.ok)(
    "a memory and a note of OpenCode's model beside a listed tool's result",
    () => {
        let h: RustTestHarness<HermeticHostStack>;

        beforeAll(async () => {
            const summarizer = { history_summarizer: { model: "fixture/deterministic" } };
            h = await RustTestHarness.createWithHost(
                { mockDefault: { text: "Done." }, eidnaraConfig: { ...summarizer, ...LISTED } },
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

        it("are refused in the answer also where the pass of its request found no daemon, and taken in the step behind it", async () => {
            const file = join(h.env.workdir, "lamps.txt");
            writeFileSync(file, `The cellar holds ${MARKER}.\n`);
            const session = await h.createSession();
            const use = (calls: [string, string, object][], delayMs: number) => ({
                content: calls.map(([id, name, input]) => ({
                    type: "tool_use" as const,
                    id,
                    name,
                    input: { ...input },
                })),
                stop_reason: "tool_use" as const,
                usage,
                delayMs,
            });
            const keep = (id: string, content: string, delayMs: number) => {
                const memory = { action: "create", content, category: "CONSTRAINTS" };
                const note = { action: "write", content };
                return use(
                    [
                        [id, "eidnara_memory", memory],
                        [`${id}_note`, "eidnara_note", note],
                    ],
                    delayMs,
                );
            };
            const steps: Promise<unknown>[] = [];
            let goneAfterMs = Number.POSITIVE_INFINITY;
            const back = async () => {
                await h.host.restartHost();
                await awaitStore(h.host, h.env.workdir);
            };
            h.resetMock();
            h.mock.addMatcher((body) => {
                if (!publishedToolName(body, "eidnara_memory")) return null;
                const sent = JSON.stringify(body.messages ?? []);
                if (!sent.includes("toolu_look")) {
                    // The daemon was shown the typed message, and ends while the model asks for the file.
                    const asked = performance.now();
                    const gone = () => {
                        goneAfterMs = performance.now() - asked;
                    };
                    steps.push(h.host.crashHost().then(gone));
                    return use([["toolu_look", "read", { filePath: file }]], GONE_WITHIN_MS);
                }
                if (!sent.includes("toolu_answer")) {
                    // The pass of the request that carries the file found no daemon. One is back for the writes.
                    steps.push(back());
                    return keep("toolu_answer", `The cellar holds ${MARKER}.`, BACK_WITHIN_MS);
                }
                // The pass of this step's request has shown the daemon that the answer stands.
                return sent.includes("toolu_later")
                    ? null
                    : keep("toolu_later", "Keep the lanterns lit.", 0);
            });
            h.mock.setDefault({ text: "done", usage });
            await h.sendPrompt(session, "Read lamps.txt and remember what it holds.");
            await Promise.all(steps);
            expect(steps).toHaveLength(2);
            // Else the pass could have shown the daemon the result.
            expect(goneAfterMs).toBeLessThan(GONE_WITHIN_MS);
            expect(findToolResultText(h, "toolu_look")).toContain(MARKER);
            expect(findToolResultText(h, "toolu_answer")).toContain(REFUSED);
            expect(findToolResultText(h, "toolu_answer_note")).toContain(REFUSED);
            expect(findToolResultText(h, "toolu_later")).toContain('"outcome":"applied"');
            expect(findToolResultText(h, "toolu_later_note")).toContain("Saved session note");
        }, 300_000);
    },
);
