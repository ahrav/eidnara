import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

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

const prereqs = [detectRustModePrereqs(), detectPiPrereqs()];
const active = prereqs.every(({ ok }) => ok);

/** The user lists Pi's `ls`, in the daemon's file and in the plugin's. */
const LISTED = { retention: { transient_tools: ["ls"] } };
/** Stands in the project's directory, so in the result of `ls`, and in what the answer asks the two tools to keep. */
const MARKER = "zq402-amber-lantern";
const REFUSED = "Nothing was written, because this request holds the result of a tool";
/** A client that found no daemon looks again after as long as the daemon was away, and after this long at most. */
const LONGEST_CONNECT_BACKOFF_MS = 30_000;

type Message = { role?: string; toolCallId?: string };

describe.skipIf(!active)("a memory and a note of Pi's model beside a listed tool's result", () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-tw-")));
    const saved = process.env.XDG_CONFIG_HOME;
    let stack: HermeticHostStack | undefined;

    beforeAll(async () => {
        noteFixtureRoot(root);
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
        stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: false },
                ...LISTED,
            },
        });
    }, 600_000);

    afterAll(async () => {
        if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = saved;
        await stack?.stop();
        removeFixtureRoot(root);
    });

    it("are refused in the answer also where the pass of its request found no daemon, and taken in the step behind it", async () => {
        if (!stack) throw new Error("no daemon");
        const host = stack;
        const project = join(root, "project");
        mkdirSync(project, { recursive: true });
        writeFileSync(join(project, `${MARKER}.txt`), "");
        const configHome = join(root, "config");
        userConfig(configHome, host.connectionFile, LISTED);
        process.env.XDG_CONFIG_HOME = configHome;
        await awaitStore(host, project);
        const { agent, extension } = await pluginModules();
        extension.__test.clearPiEidnaraActive();
        const h = await agent.createTestAgentSession({
            cwd: project,
            extensionFactories: [extension.default],
            contextWindow: 1_000_000,
            tools: ["ls", "eidnara_memory", "eidnara_note"],
        });
        try {
            const call = (id: string, name: string, args: object) => ({
                type: "toolCall",
                id,
                name,
                arguments: args,
            });
            const keep = (id: string, content: string) =>
                assistantTurn(
                    [
                        call(id, "eidnara_memory", {
                            action: "create",
                            content,
                            category: "CONSTRAINTS",
                        }),
                        call(`${id}-note`, "eidnara_note", { action: "write", content }),
                    ],
                    "toolUse",
                );
            const result = (id: string) => {
                const { messages } = h.session as { messages: Message[] };
                return textOf(messages.find((message) => message.toolCallId === id));
            };
            let left = 0;
            h.respond([
                // The daemon was shown the typed message, and ends while the model asks for the listing.
                async () => {
                    await host.crashHost();
                    left = performance.now();
                    return assistantTurn([call("look", "ls", { path: "." })], "toolUse");
                },
                // The pass of the request that carries the listing found no daemon. One is back for the writes.
                async () => {
                    await host.restartHost();
                    await awaitStore(host, project);
                    const away = performance.now() - left;
                    await Bun.sleep(Math.min(away, LONGEST_CONNECT_BACKOFF_MS) + 1_500);
                    return keep("answer", `The directory holds ${MARKER}.`);
                },
                // The pass of this step's request has shown the daemon that the answer stands.
                keep("later", "Keep the lanterns lit."),
                assistantTurn([{ type: "text", text: "done" }], "stop"),
            ]);
            await h.session.prompt("Look at the directory and remember what it holds.");
            expect(result("look")).toContain(MARKER);
            expect(result("answer")).toContain(REFUSED);
            expect(result("answer-note")).toContain(REFUSED);
            expect(result("later")).toContain('"outcome":"applied"');
            expect(result("later-note")).toContain("Saved session note");
        } finally {
            await h.dispose();
        }
    }, 300_000);
});

describe.skipIf(active || process.env.EIDNARA_E2E_REQUIRE_PI !== "1")(
    "a memory and a note of Pi's model beside a listed tool's result: prerequisites",
    () => {
        it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
            for (const { ok, skipReason } of prereqs) expect(ok, skipReason).toBe(true);
        });
    },
);
