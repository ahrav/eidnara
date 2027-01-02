// A Pi session beside the project's own configuration file, whose every whole version sets memory.enabled to false:
// left at 0 bytes by a refused write, which the extension and the daemon both read as memory off, and held aside by a
// save while the first prompt runs, where the extension goes by the whole file that it loaded and the daemon reads
// memory as on while the save lasts.
// The setup follows pi-rust-delivery.test.ts.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { createdId } from "../src/memory-tool-results";
import {
    awaitStore,
    callTool,
    memoryId,
    occurrences,
    pluginModules,
    type ScriptedPiSession,
    toolResult,
    userConfig,
} from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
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
/** What a search that found nothing says where the user's file leaves source capture as it is, which is off. */
const NOT_SEARCHED =
    "What tools printed in this project's sessions was not searched: `source_capture.enabled` is not on in the user's file. A tool that only reads can be run again.";

type PiHarness = ScriptedPiSession & {
    requests: { messages: unknown[]; systemPrompt: string | undefined }[];
};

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
        for (const root of roots.splice(0)) removeFixtureRoot(root);
    });

    for (const state of STATES) {
        it(`${state.name}: project memory in the request is ${state.served}`, async () => {
            const root = noteFixtureRoot(
                realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-pi-emptied-"))),
            );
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
                const open = (options: Record<string, unknown>): Promise<PiHarness> => {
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
                const anchor = createdId(created);
                const id = memoryId("pi-emptied-project-file");
                const admitted = await stack.memorySeed(anchor, id, RULE.category, RULE.text);
                expect([admitted.effectiveMaturity, admitted.visibility]).toEqual([
                    "verified",
                    "automatic",
                ]);

                const file = join(project, ".eidnara/eidnara.jsonc");
                if (state.bytes !== null) writeFileSync(file, state.bytes);
                const h = await open({
                    tools: ["eidnara_memory", "eidnara_search"],
                    settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
                });
                const query = { query: "Pi message" };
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
                        expect(await toolResult(h, "eidnara_memory", probe)).toContain(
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
                            expect(behind).toContain("Use the tool.");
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
                    // The rule is in no other request of the session either.
                    const all = JSON.stringify(h.requests);
                    expect(occurrences(all, RULE.text)).toBe(state.served ? 1 : 0);
                    if (state.bytes !== "") return;
                    // The extension reads memory as off beside the emptied file, as the daemon does, so its own tools
                    // refuse in this session and neither call reaches the daemon. Nobody wrote a `false`, so they say that
                    // the file cannot be read. A long path stands in the text by its end.
                    const refusal =
                        /^Error: Memory is disabled by configuration \(Eidnara cannot read the project's file \S+\/project\/\.eidnara\/eidnara\.jsonc; `eidnara doctor` says why\)\. The plugin read this when it was loaded\./;
                    const refused = await toolResult(h, "eidnara_memory", {
                        action: "create",
                        content: "Serve no Pi message at all.",
                        category: RULE.category,
                    });
                    expect(refused).toMatch(refusal);
                    expect(await toolResult(h, "eidnara_search", query)).toMatch(refusal);
                } finally {
                    await h.dispose();
                }
                // Without the file the project's memory is on again, and it holds what it held before.
                rmSync(file);
                expect(await callTool(open, "eidnara_search", query)).toContain(RULE.text);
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
                // Memory is kept by the path: a checkout made where this project stood has its statements, and one
                // beside it has none.
                rmSync(project, { recursive: true });
                const beside = join(root, "beside");
                for (const made of [project, beside]) {
                    expect(spawnSync("git", ["init", "-q", made]).status).toBe(0);
                }
                expect(await callTool(open, "eidnara_search", query)).toContain(RULE.text);
                const openBeside = (options: Record<string, unknown>) =>
                    open({ ...options, cwd: beside });
                expect(await callTool(openBeside, "eidnara_search", query)).toEndWith(
                    `No results found for "Pi message" in the memories of ${beside}.\n${NOT_SEARCHED}`,
                );
            } finally {
                if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
                else process.env.XDG_CONFIG_HOME = saved;
                await stack.stop();
                // The root holds what a later run needs to end a host that did not stop, so it goes behind the stop.
                roots.push(root);
            }
        }, 300_000);
    }
});

describe.skipIf(active || !PI_REQUIRED)("emptied project file prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect(rust.skipReason ?? pi.skipReason ?? "present").toBe("present");
    });
});
