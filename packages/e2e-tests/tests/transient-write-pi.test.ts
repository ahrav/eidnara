import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { requestShownOf } from "@eidnara/opencode/shared/request-shown";
import {
    assistantTurn,
    awaitStore,
    pluginModules,
    textOf,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { writePiTier } from "../src/scale-report/pi-tier";

const active = detectRustModePrereqs().ok && detectPiPrereqs().ok;

/** The user lists Pi's `ls`, in the daemon's file and in the plugin's. */
const LISTED = { retention: { transient_tools: ["ls"] } };
/** Stands in the project's directory, so in the result of `ls`, and in what the answer asks the memory tool to keep. */
const MARKER = "zq402-amber-lantern";
const REFUSED = "Nothing was written, because this request holds the result of a tool";
/** A client that found no daemon looks again only this long behind the daemon's return, as in the restart test. */
const PAST_CONNECT_BACKOFF_MS = 1_500;
/** More messages than a window holds blocks. */
const LONG = 1_000;

type Message = { role?: string; toolCallId?: string; id?: string };
type PiHarness = {
    session: { prompt(text: string): Promise<void>; messages: Message[] };
    sessionManager: { getSessionId(): string; getLeafId(): string | null };
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
};

describe.skipIf(!active)("a memory write of Pi's model beside a listed tool's result", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    it("is refused in the step that answers the result and taken in the turn behind it, by what the plugin names of each request", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-transient-write-")));
        roots.push(noteFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: false },
                ...LISTED,
            },
        });
        try {
            const project = join(root, "project");
            mkdirSync(project, { recursive: true });
            writeFileSync(join(project, `${MARKER}.txt`), "");
            const configHome = join(root, "config");
            userConfig(configHome, stack.connectionFile, LISTED);
            process.env.XDG_CONFIG_HOME = configHome;
            await awaitStore(stack, project);
            extension.__test.clearPiEidnaraActive();
            const h: PiHarness = await agent.createTestAgentSession({
                cwd: project,
                extensionFactories: [extension.default],
                contextWindow: 1_000_000,
                tools: ["ls", "eidnara_memory"],
            });
            try {
                const call = (id: string, name: string, args: object) =>
                    assistantTurn([{ type: "toolCall", id, name, arguments: args }], "toolUse");
                const keep = (id: string, content: string) =>
                    call(id, "eidnara_memory", {
                        action: "create",
                        content,
                        category: "CONSTRAINTS",
                    });
                const result = (id: string) =>
                    textOf(
                        h.session.messages.find(
                            (message) => message.role === "toolResult" && message.toolCallId === id,
                        ),
                    );
                const said = assistantTurn([{ type: "text", text: "done" }], "stop");
                // The first step lists the directory, the second answers that result and asks for a memory of it.
                h.respond([
                    call("look", "ls", { path: "." }),
                    keep("answer", `The directory holds ${MARKER}.`),
                    said,
                ]);
                await h.session.prompt("Look at the directory and remember what it holds.");
                expect(result("look")).toContain(MARKER);
                expect(result("answer")).toContain(REFUSED);
                // Each pass went to the array's end, so the plugin names its last message and no result behind it.
                const shown = requestShownOf(h.sessionManager.getSessionId());
                expect(shown?.results_behind).toEqual([]);
                expect(shown?.end).toMatch(/^[^#]+#0$/);

                // The answer stands. The next turn's write names the end of its own request, which the daemon holds.
                h.respond([keep("later", "Keep the lanterns lit."), said]);
                await h.session.prompt("Now remember the rule about lanterns.");
                expect(result("later")).toContain('"outcome":"applied"');
            } finally {
                await h.dispose();
            }
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }, 300_000);

    it("is refused in the step that answers the result also where the pass of its request found no daemon", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-transient-write-")));
        roots.push(noteFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: false },
                ...LISTED,
            },
        });
        try {
            const project = join(root, "project");
            mkdirSync(project, { recursive: true });
            writeFileSync(join(project, `${MARKER}.txt`), "");
            const configHome = join(root, "config");
            userConfig(configHome, stack.connectionFile, LISTED);
            process.env.XDG_CONFIG_HOME = configHome;
            await awaitStore(stack, project);
            extension.__test.clearPiEidnaraActive();
            const h: PiHarness = await agent.createTestAgentSession({
                cwd: project,
                extensionFactories: [extension.default],
                contextWindow: 1_000_000,
                tools: ["ls", "eidnara_memory"],
            });
            try {
                const call = (id: string, name: string, args: object) =>
                    assistantTurn([{ type: "toolCall", id, name, arguments: args }], "toolUse");
                const result = (id: string) =>
                    textOf(
                        h.session.messages.find(
                            (message) => message.role === "toolResult" && message.toolCallId === id,
                        ),
                    );
                let left = 0;
                const named: ReturnType<typeof requestShownOf>[] = [];
                h.respond([
                    // The daemon was shown the typed message, and ends while the model asks for the listing.
                    async () => {
                        await stack.crashHost();
                        left = Date.now();
                        return call("look", "ls", { path: "." });
                    },
                    // The pass of the request that carries the listing found no daemon. One is back for the write.
                    async () => {
                        // What the write of this step will name: the end that the first pass was served, and behind it
                        // one result that the plugin cannot tell.
                        named.push(requestShownOf(h.sessionManager.getSessionId()));
                        await stack.restartHost();
                        await awaitStore(stack, project);
                        await Bun.sleep(Date.now() - left + PAST_CONNECT_BACKOFF_MS);
                        return call("answer", "eidnara_memory", {
                            action: "create",
                            content: `The directory holds ${MARKER}.`,
                            category: "CONSTRAINTS",
                        });
                    },
                    assistantTurn([{ type: "text", text: "done" }], "stop"),
                ]);
                await h.session.prompt("Look at the directory and remember what it holds.");
                expect(result("look")).toContain(MARKER);
                expect(result("answer")).toContain(REFUSED);
                expect(named[0]?.results_behind).toEqual([""]);
                expect(named[0]?.end).toMatch(/^[^#]+#0$/);
            } finally {
                await h.dispose();
            }
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }, 300_000);

    it("is refused in the step that answers a result which stands behind the window of a long session", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-transient-write-")));
        roots.push(noteFixtureRoot(root));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: false },
                ...LISTED,
            },
        });
        try {
            const project = join(root, "project");
            mkdirSync(project, { recursive: true });
            // A session of a thousand messages that Eidnara has never seen, left behind a listing that the model
            // never answered: more blocks than a window holds, so the first pass ends ahead of the listing.
            const file = join(root, "long.jsonl");
            writePiTier(file, { messages: LONG, window: 300, seed: 402, cwd: project });
            const at = Date.UTC(2026, 11, 31);
            const entry = (id: string, parentId: string, message: object) =>
                JSON.stringify({
                    type: "message",
                    id,
                    parentId,
                    timestamp: new Date(at).toISOString(),
                    message,
                });
            const asked = assistantTurn(
                [{ type: "toolCall", id: "look", name: "ls", arguments: { path: "." } }],
                "toolUse",
            );
            const listing = {
                role: "toolResult",
                toolCallId: "look",
                toolName: "ls",
                content: [{ type: "text", text: `${MARKER}.txt` }],
                isError: false,
                timestamp: at,
            };
            appendFileSync(
                file,
                `${entry("asked", `m${LONG}`, asked)}\n${entry("listed", "asked", listing)}\n`,
            );
            const configHome = join(root, "config");
            userConfig(configHome, stack.connectionFile, LISTED);
            process.env.XDG_CONFIG_HOME = configHome;
            await awaitStore(stack, project);
            extension.__test.clearPiEidnaraActive();
            const h: PiHarness = await agent.createTestAgentSession({
                cwd: project,
                extensionFactories: [extension.default],
                sessionManager: agent.openSessionFile(file, project),
                contextWindow: 1_000_000,
                tools: ["ls", "eidnara_memory"],
            });
            try {
                const named: ReturnType<typeof requestShownOf>[] = [];
                h.respond([
                    () => {
                        named.push(requestShownOf(h.sessionManager.getSessionId()));
                        return assistantTurn(
                            [
                                {
                                    type: "toolCall",
                                    id: "answer",
                                    name: "eidnara_memory",
                                    arguments: {
                                        action: "create",
                                        content: `The directory holds ${MARKER}.`,
                                        category: "CONSTRAINTS",
                                    },
                                },
                            ],
                            "toolUse",
                        );
                    },
                    assistantTurn([{ type: "text", text: "done" }], "stop"),
                ]);
                await h.session.prompt("Go on, and remember what the directory holds.");
                const answer = h.session.messages.find(
                    (message) => message.role === "toolResult" && message.toolCallId === "answer",
                );
                expect(textOf(answer)).toContain(REFUSED);
                // The window ended ahead of the array's end, and the listing is one of the results behind it.
                expect(named[0]?.end).toMatch(/^m\d+#0$/);
                expect(named[0]?.end).not.toBe(`m${LONG}#0`);
                expect(named[0]?.results_behind).toContain("ls");
            } finally {
                await h.dispose();
            }
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }, 300_000);
});
