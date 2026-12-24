// A Pi session beside a project file that a refused write left at 0 bytes, where every whole version of the file
// sets memory.enabled to false. The setup follows pi-rust-delivery.test.ts.
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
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
const COMPACTION_OFF = { compaction: { enabled: false } };
const PROJECT_MEMORY = "<project-memory>";
const RULE = { category: "PROJECT_RULES", text: "Serve every Pi message after m0 and m1." };
const OFF = '{"memory":{"enabled":false}}';

function assistantTurn(content: unknown[], stopReason: "stop" | "toolUse") {
    const usage = {
        input: 0,
        output: 0,
        cacheRead: 0,
        cacheWrite: 0,
        totalTokens: 0,
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
    };
    return {
        role: "assistant",
        content,
        api: "faux",
        provider: "faux",
        model: "faux-model",
        usage,
        stopReason,
        timestamp: Date.now(),
    };
}

type PiHarness = {
    session: { prompt(text: string): Promise<void>; messages: { role?: string }[] };
    requests: { messages: unknown[]; systemPrompt: string | undefined }[];
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
};
type Open = (options: Record<string, unknown>) => Promise<PiHarness>;

/** One call of the memory tool in a session of its own; the text of the tool's result. */
async function memoryTool(open: Open, args: Record<string, unknown>): Promise<string> {
    const setup = await open({ tools: ["eidnara_memory"] });
    try {
        const call = {
            type: "toolCall",
            id: "call-memory",
            name: "eidnara_memory",
            arguments: args,
        };
        setup.respond([
            assistantTurn([call], "toolUse"),
            assistantTurn([{ type: "text", text: "done" }], "stop"),
        ]);
        await setup.session.prompt("Use the memory tool.");
        return textOf(setup.session.messages.find((message) => message.role === "toolResult"));
    } finally {
        await setup.dispose();
    }
}

/** The project's own file when the session starts, and whether the session's request is to carry project memory. */
const STATES = [
    { name: "no file of its own", bytes: null, served: true },
    { name: "a whole file that sets memory.enabled to false", bytes: OFF, served: false },
    {
        name: "the file left at 0 bytes by a refused write of that document",
        bytes: "",
        served: false,
    },
] as const;

describe.skipIf(!(rust.ok && pi.ok))(
    "a Pi session beside the project's own configuration file",
    () => {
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
                    const created = await memoryTool(open, {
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

                    if (state.bytes !== null) {
                        writeFileSync(join(project, ".eidnara/eidnara.jsonc"), state.bytes);
                    }
                    const h = await open({
                        settings: { compaction: { enabled: false, keepRecentTokens: 1 } },
                    });
                    try {
                        await h.session.prompt("turn one");
                        const request = JSON.stringify(h.requests.at(-1));
                        expect(request).toContain("turn one");
                        expect(
                            [occurrences(request, PROJECT_MEMORY), occurrences(request, RULE.text)],
                            request.slice(0, 900),
                        ).toEqual(state.served ? [1, 1] : [0, 0]);
                    } finally {
                        await h.dispose();
                    }
                } finally {
                    if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
                    else process.env.XDG_CONFIG_HOME = saved;
                    await stack.stop();
                }
            }, 300_000);
        }
    },
);
