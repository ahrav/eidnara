/**
 * Outside seat h383 (use, usability): a named person's explicit memory across the two real harnesses, on one daemon
 * and one project. It stands on the seat's own branch and belongs to no pull request.
 *
 * The cells that held in the seat's walk, made by the harnesses themselves: the agent of a real OpenCode session under
 * `principal` alice writes a note for her alone and one for the project; a real Pi in the same directory lists both for
 * Alice (`yours`, `the project's`) and the project's alone for Bob; OpenCode's agent corrects her note, and Pi's list
 * has the correction; Alice marks it stale in Pi, and OpenCode's search says so. The memory tool's calls are the
 * scripted model's; the person's commands are typed into Pi's RPC mode.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { DEFAULT_MOCK_RESPONSE } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();
const piPrereqs = detectPiPrereqs();
const active = prereqs.ok && piPrereqs.ok;

const OWN = "Alice wants the bandicoot report on Fridays.";
const OWN_CORRECTED = "Alice wants the bandicoot report on Thursdays.";
const SHARED = "The bandicoot report goes to the whole team on Fridays.";
const HEADING = "## Eidnara Memory";

describe.skipIf(!active)(
    "a named person's explicit memory in OpenCode and in Pi, one project",
    () => {
        let h: RustTestHarness<HermeticHostStack>;
        let mock: MockProvider;
        let mockURL: string;
        let piEnv: PiIsolatedEnv;

        /** One call of a tool by the scripted model in an OpenCode session of its own; the tool's answer. */
        async function called(tool: string, input: Record<string, unknown>): Promise<string> {
            const { resultText } = await runScriptedToolCall(h, await h.createSession(), {
                tool,
                input,
                prompt: "Use the tool.",
            });
            h.resetMock();
            return resultText;
        }

        /** What a Pi that names `principal`, started in OpenCode's directory, shows for the command line `line`. */
        async function piShows(principal: string, line: string): Promise<string> {
            const rpc = new PiRpcClient({
                env: piEnv,
                mockProviderURL: mockURL,
                command: PI_CLI ?? undefined,
                extraEnv: { PWD: piEnv.workdir },
                eidnaraConfig: {
                    principal,
                    host: { connection_file: h.host.connectionFile },
                    memory: { enabled: true, auto_search: { enabled: false } },
                },
            });
            try {
                await rpc.start();
                const shown = rpc.waitForEvent(
                    (event) =>
                        (event.type === "extension_ui_request" &&
                            event.method === "notify" &&
                            String(event.message).startsWith(HEADING)) ||
                        (event.type !== "extension_ui_request" &&
                            JSON.stringify(event).includes(`${HEADING}: `)),
                    { label: line },
                );
                void rpc.sendCommand("prompt", { message: line }).catch(() => undefined);
                const event = await shown;
                return event.method === "notify" ? String(event.message) : JSON.stringify(event);
            } finally {
                await rpc.shutdown().catch(() => undefined);
            }
        }

        beforeAll(async () => {
            h = await RustTestHarness.createWithHost(
                {
                    mockDefault: { text: "Done." },
                    eidnaraConfig: {
                        principal: "alice",
                        history_summarizer: { model: "fixture/deterministic" },
                    },
                },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        startTimeoutMs: 120_000,
                    }),
            );
            mock = new MockProvider();
            mockURL = (await mock.start()).baseURL;
            mock.setDefault(DEFAULT_MOCK_RESPONSE);
            // Pi's own home and configuration, and OpenCode's directory as the directory it works in.
            const own = createPiIsolatedEnv();
            noteFixtureRoot(own.baseDir);
            piEnv = { ...own, workdir: h.env.workdir };
        }, 600_000);

        afterAll(async () => {
            await mock?.stop();
            await h?.dispose();
            if (piEnv) removeFixtureRoot(piEnv.baseDir);
        });

        it("a note written and corrected in OpenCode is listed in Pi for its person, and a mark typed in Pi shows in OpenCode", async () => {
            const create = { action: "create", category: "PROJECT_RULES" };
            const own = await called("eidnara_memory", { ...create, content: OWN });
            expect(own).toContain('"note":"Kept for alice alone');
            const shared = await called("eidnara_memory", {
                ...create,
                content: SHARED,
                forProject: true,
            });
            expect(shared).toContain('"note":"Kept for the project and stored for search');
            const idOf = (answer: string) =>
                /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1] ?? "";

            const hers = await piShows("alice", "/eidnara-memory-mark list");
            expect(hers).toContain(
                'This session reads as "alice": 1 of them are kept under that name, 1 for the project.',
            );
            expect(hers).toContain(`yours: ${OWN}`);
            expect(hers).toContain(`the project's: ${SHARED}`);
            const his = await piShows("bob", "/eidnara-memory-mark list");
            expect(his).toContain(
                'This session reads as "bob": 0 of them are kept under that name, 1 for the project.',
            );
            expect(his).toContain(`the project's: ${SHARED}`);
            expect(his).not.toContain(OWN);

            const corrected = await called("eidnara_memory", {
                action: "revise",
                objectId: idOf(own),
                content: OWN_CORRECTED,
                category: "PROJECT_RULES",
                reason: "the day moved",
            });
            expect(corrected).toContain('"note":"Kept for alice alone');
            const newest = idOf(corrected);
            expect(newest).not.toBe(idOf(own));
            const behind = await piShows("alice", "/eidnara-memory-mark list");
            expect(behind).toContain(`- ${newest}\n`);
            expect(behind).toContain(`yours: ${OWN_CORRECTED}`);
            expect(behind).not.toContain(OWN);

            const marked = await piShows(
                "alice",
                `/eidnara-memory-mark mark_stale ${newest} --yes`,
            );
            expect(marked).toContain(`${HEADING}: Applied`);
            const found = await called("eidnara_search", { query: "bandicoot report Thursdays" });
            const line = found.split("\n").find((text) => text.includes(`id=${newest}`));
            expect(line).toContain("trust=[stale] (marked stale: it no longer holds)");
        }, 300_000);
    },
);
