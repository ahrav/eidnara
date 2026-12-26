// A Pi session beside the project's own configuration file, whose every whole version sets memory.enabled to false:
// left at 0 bytes by a refused write, which the extension takes for no file and reads as memory on while the daemon
// reads it as off, and held aside by a save while the first prompt runs, where the two read it the other way round.
// The setup follows pi-rust-delivery.test.ts.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
    assistantTurn,
    awaitStore,
    memoryId,
    occurrences,
    pluginModules,
    textOf,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;
const COMPACTION_OFF = { compaction: { enabled: false } };
const PROJECT_MEMORY = "<project-memory>";
const RULE = { category: "PROJECT_RULES", text: "Serve every Pi message after m0 and m1." };
const OFF = '{"memory":{"enabled":false}}';

type PiHarness = {
    session: { prompt(text: string): Promise<void>; messages: { role?: string }[] };
    requests: { messages: unknown[]; systemPrompt: string | undefined }[];
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
};
type Open = (options: Record<string, unknown>) => Promise<PiHarness>;

/** The assistant turns of one call of the tool `name` with `args`, and the turn that ends behind it. */
function toolCallTurns(name: string, args: Record<string, unknown>) {
    const call = { type: "toolCall", id: "call-tool", name, arguments: args };
    return [
        assistantTurn([call], "toolUse"),
        assistantTurn([{ type: "text", text: "done" }], "stop"),
    ];
}

/** One call of the tool `name` in a session of its own; the text of the tool's result. */
async function callTool(open: Open, name: string, args: Record<string, unknown>): Promise<string> {
    const setup = await open({ tools: [name] });
    try {
        setup.respond(toolCallTurns(name, args));
        await setup.session.prompt("Use the tool.");
        return textOf(setup.session.messages.find((message) => message.role === "toolResult"));
    } finally {
        await setup.dispose();
    }
}

/**
 * The project's own file when the session starts, whether a save holds it aside while the first prompt runs, and
 * whether the session's request is to carry project memory.
 */
const STATES = [
    { name: "no file of its own", bytes: null, aside: false, served: true },
    {
        name: "a whole file that sets memory.enabled to false",
        bytes: OFF,
        aside: false,
        served: false,
    },
    {
        name: "the file left at 0 bytes by a refused write of that document",
        bytes: "",
        aside: false,
        served: false,
    },
    {
        name: "that whole file, held aside by a save while the first prompt runs",
        bytes: OFF,
        aside: true,
        served: false,
    },
] as const;

describe.skipIf(!active)("a Pi session beside the project's own configuration file", () => {
    let fixtureBin: string;
    const roots: string[] = [];

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
    });

    for (const state of STATES) {
        it(`${state.name}: project memory in the request is ${state.served}`, async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-emptied-")));
            roots.push(root);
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
                    ...COMPACTION_OFF,
                    memory: { auto_capture: false },
                },
            });
            try {
                const project = join(root, "project");
                mkdirSync(join(project, ".eidnara"), { recursive: true });
                const configHome = join(root, "config");
                userConfig(configHome, stack.connectionFile, COMPACTION_OFF);
                process.env.XDG_CONFIG_HOME = configHome;
                const open: Open = (options) => {
                    extension.__test.clearPiEidnaraActive();
                    return agent.createTestAgentSession({
                        cwd: project,
                        extensionFactories: [extension.default],
                        contextWindow: 1_000_000,
                        ...options,
                    });
                };
                await awaitStore(stack, project);
                // With no file of its own the project's memory is on: one memory is written and verified.
                const created = await callTool(open, "eidnara_memory", {
                    action: "create",
                    content: RULE.text,
                    category: RULE.category,
                });
                const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created)?.[1];
                if (!anchor)
                    throw new Error(`eidnara_memory create returned no object id: ${created}`);
                const id = memoryId("pi-emptied-project-file");
                const admitted = await stack.memorySeed(anchor, id, RULE.category, RULE.text);
                expect([admitted.effectiveMaturity, admitted.visibility]).toEqual([
                    "verified",
                    "automatic",
                ]);

                const file = join(project, ".eidnara/eidnara.jsonc");
                if (state.bytes !== null) writeFileSync(file, state.bytes);
                const h = await open({
                    tools: ["eidnara_memory"],
                    settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
                });
                try {
                    if (state.aside) renameSync(file, `${file}~`);
                    await h.session.prompt("turn one");
                    if (state.aside) {
                        // The daemon reads memory as on while the save lasts: a route opened now is served the row.
                        const session = "beside-the-save";
                        const page = await stack.contextRequest(
                            { project_root: project, harness: "pi", session },
                            {
                                method: "kernel.read",
                                session_id: session,
                                project_root: project,
                                surface: "explicit_search",
                            },
                        );
                        expect(JSON.stringify(page)).toContain(RULE.text);
                        renameSync(`${file}~`, file);
                    }
                    const request = JSON.stringify(h.requests.at(-1));
                    expect(request).toContain("turn one");
                    // The daemon served the pass: the request opens with the block it composes.
                    expect(request).toContain("<session-history>");
                    const before = h.requests.length;
                    if (state.aside) {
                        // The extension read the whole file when it loaded: its own memory tool refuses, in this
                        // session, so a block in the request is none of its doing.
                        const probe = {
                            action: "create",
                            content: "a probe",
                            category: RULE.category,
                        };
                        h.respond(toolCallTurns("eidnara_memory", probe));
                        await h.session.prompt("Use the memory tool.");
                        const results = h.session.messages.filter(
                            (message) => message.role === "toolResult",
                        );
                        expect(textOf(results.at(-1))).toContain(
                            "Memory is disabled by configuration",
                        );
                    }
                    expect(
                        [occurrences(request, PROJECT_MEMORY), occurrences(request, RULE.text)],
                        request.slice(0, 900),
                    ).toEqual(state.served ? [1, 1] : [0, 0]);
                    if (state.aside) {
                        // The save has ended, and neither request of the session's next prompt carries a block:
                        // the prompt's own and the one behind the tool's result. The daemon served both.
                        const sent = h.requests.slice(before).map((made) => JSON.stringify(made));
                        expect(sent).toHaveLength(2);
                        for (const behind of sent) {
                            expect(behind).toContain("Use the memory tool.");
                            expect(behind).toContain("<session-history>");
                            expect(
                                [
                                    occurrences(behind, PROJECT_MEMORY),
                                    occurrences(behind, RULE.text),
                                ],
                                behind.slice(0, 900),
                            ).toEqual([0, 0]);
                        }
                    }
                } finally {
                    await h.dispose();
                }
                if (state.bytes !== "") return;
                // The extension's own switch reads on here, so its calls reach the daemon, which refuses the write and
                // serves no row.
                const refused = await callTool(open, "eidnara_memory", {
                    action: "create",
                    content: "Serve no Pi message at all.",
                    category: RULE.category,
                });
                expect(refused).toContain(
                    "nothing was written: either the policy refuses this content, or the daemon reads memory as off for this session",
                );
                const search = () => callTool(open, "eidnara_search", { query: "Pi message" });
                const found = await search();
                expect(found.split("\n\n")).toEqual([
                    expect.stringContaining("(disabled)"),
                    'No results found for "Pi message" in project memories.',
                ]);
                // Without the file the project's memory is on again, and it holds what it held before.
                rmSync(file);
                expect(await search()).toContain(RULE.text);
                const session = "behind-the-repair";
                const page = (await stack.contextRequest(
                    { project_root: project, harness: "pi", session },
                    {
                        method: "kernel.read",
                        session_id: session,
                        project_root: project,
                        surface: "explicit_search",
                    },
                    30_000,
                )) as { rows: { object: { object_id: string } }[] };
                const held = page.rows.map((row) => row.object.object_id);
                expect(held.sort()).toEqual([anchor, id].sort());
            } finally {
                if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
                else process.env.XDG_CONFIG_HOME = saved;
                await stack.stop();
            }
        }, 300_000);
    }
});

describe.skipIf(active || !PI_REQUIRED)("emptied project file prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
