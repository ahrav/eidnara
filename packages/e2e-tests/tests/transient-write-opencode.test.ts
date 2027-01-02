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
/** A client that found no daemon looks again after as long as the daemon was away, and after this long at most. */
const LONGEST_CONNECT_BACKOFF_MS = 30_000;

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
            const use = (calls: [string, string, object][], until?: Promise<unknown>) => ({
                content: calls.map(([id, name, input]) => ({
                    type: "tool_use" as const,
                    id,
                    name,
                    input: { ...input },
                })),
                stop_reason: "tool_use" as const,
                usage,
                ...(until && { until }),
            });
            const keep = (id: string, content: string, until?: Promise<unknown>) => {
                const memory = { action: "create", content, category: "CONSTRAINTS" };
                const note = { action: "write", content };
                return use(
                    [
                        [id, "eidnara_memory", memory],
                        [`${id}_note`, "eidnara_note", note],
                    ],
                    until,
                );
            };
            // Each is taken once, also where OpenCode sends a request again.
            let gone: Promise<number> | undefined;
            let returned: Promise<void> | undefined;
            const leave = async () => {
                await h.host.crashHost();
                return performance.now();
            };
            const back = async () => {
                await h.host.restartHost();
                await awaitStore(h.host, h.env.workdir);
                const left = (await gone) ?? 0;
                const away = performance.now() - left;
                    await Bun.sleep(Math.min(away, LONGEST_CONNECT_BACKOFF_MS) + 1_500);
            };
            h.resetMock();
            h.mock.addMatcher((body) => {
                if (!publishedToolName(body, "eidnara_memory")) return null;
                const sent = JSON.stringify(body.messages ?? []);
                if (!sent.includes("toolu_look")) {
                    // The daemon was shown the typed message, and ends while the model asks for the file.
                    gone ??= leave();
                    return use([["toolu_look", "read", { filePath: file }]], gone);
                }
                if (!sent.includes("toolu_answer")) {
                    // The pass of the request that carries the file found no daemon. One is back for the writes.
                    returned ??= back();
                    return keep("toolu_answer", `The cellar holds ${MARKER}.`, returned);
                }
                // The pass of this step's request has shown the daemon that the answer stands.
                return sent.includes("toolu_later")
                    ? null
                    : keep("toolu_later", "Keep the lanterns lit.");
            });
            h.mock.setDefault({ text: "done", usage });
            await h.sendPrompt(session, "Read lamps.txt and remember what it holds.");
            // A daemon that did not end or come back is told as that.
            await Promise.all([gone, returned]);
            expect([gone, returned]).not.toContain(undefined);
            expect(findToolResultText(h, "toolu_look")).toContain(MARKER);
            expect(findToolResultText(h, "toolu_answer")).toContain(REFUSED);
            expect(findToolResultText(h, "toolu_answer_note")).toContain(REFUSED);
            expect(findToolResultText(h, "toolu_later")).toContain('"outcome":"applied"');
            expect(findToolResultText(h, "toolu_later_note")).toContain("Saved session note");
        }, 300_000);
    },
);

describe.skipIf(prereqs.ok || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "a memory and a note of OpenCode's model beside a listed tool's result: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            expect(prereqs.ok, prereqs.skipReason).toBe(true);
        });
    },
);
