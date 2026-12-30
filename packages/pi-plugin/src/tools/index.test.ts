import { describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai/compat";
import type { ExtensionAPI, ExtensionFactory } from "@earendil-works/pi-coding-agent";
import {
    A1_HASH_BASELINE_HEADING,
    A1_TOOL_SECTION_HEADING,
    a1GoldenSectionOffset,
    readA1GoldenDocument,
} from "@eidnara/opencode/shared/prompt-surface-a1-golden";
import {
    createPromptSurfaceRuntime,
    LIGHT_TOOL_DESCRIPTIONS,
} from "@eidnara/opencode/shared/prompt-surface-runtime";
import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import { fakeKernelResolver } from "../__tests__/test-utils";
import { hostKeepsTool, isTodowriteTaken, keepsOwnTodowrite, registerEidnaraTools } from "./index";

const kernelClient = fakeKernelResolver().kernelClient;
const baseOptions = { kernelClient, rustToolBackends: {} };

describe("registerEidnaraTools", () => {
    it("registers exactly the tool and command set each registration option selects", () => {
        const cases: Array<{
            options: Partial<Parameters<typeof registerEidnaraTools>[1]>;
            tools: string[];
            commands: string[];
        }> = [
            {
                options: {},
                tools: [
                    "eidnara_search",
                    "eidnara_memory",
                    "eidnara_note",
                    "todowrite",
                    "eidnara_reduce",
                ],
                commands: ["todos"],
            },
            {
                options: { compactionOff: true },
                tools: ["eidnara_search", "eidnara_memory", "eidnara_note", "todowrite"],
                commands: ["todos"],
            },
            {
                options: { todowriteEnabled: false },
                tools: ["eidnara_search", "eidnara_memory", "eidnara_note", "eidnara_reduce"],
                commands: [],
            },
            // Lean subagent entries keep the tool but not the slash command.
            {
                options: { todowriteCommandEnabled: false },
                tools: [
                    "eidnara_search",
                    "eidnara_memory",
                    "eidnara_note",
                    "todowrite",
                    "eidnara_reduce",
                ],
                commands: [],
            },
            // Retrieval-only context_researcher subagents drop memory and session-scoped tools.
            {
                options: {
                    memoryToolEnabled: false,
                    sessionScopedToolsDisabled: true,
                    todowriteCommandEnabled: false,
                },
                tools: ["eidnara_search", "todowrite"],
                commands: [],
            },
        ];
        for (const { options, tools, commands: expectedCommands } of cases) {
            const registered: string[] = [];
            const commands: string[] = [];
            const pi = {
                registerTool: (tool: { name: string }) => registered.push(tool.name),
                registerCommand: (name: string) => commands.push(name),
            } as never;

            registerEidnaraTools(pi, { ...baseOptions, ...options });

            expect(registered).toEqual(tools);
            expect(commands).toEqual(expectedCommands);
        }
    });

    const BOTH = ["eidnara_search", "eidnara_memory"];
    const CUT_ID = `mem_${"a".repeat(32)}`;
    const NAMED = `… [truncated] (eidnara_memory get ${CUT_ID} reads more of it)`;
    const ALONE = "import stag… [truncated]";

    async function searchesInPi(
        tools: string[],
        memoryToolEnabled: boolean,
        seenBy: (pi: ExtensionAPI) => ExtensionAPI,
        run: (search: () => Promise<string>, session: TestAgentSession["session"]) => Promise<void>,
    ): Promise<void> {
        const { kernel, kernelClient } = fakeKernelResolver();
        kernel.seedDecision({
            object_id: CUT_ID,
            decision_kind: "PROJECT_RULES",
            summary: "staging import ".repeat(200),
        });
        const cwd = mkdtempSync(join(tmpdir(), "eidnara-pi-cut-"));
        const register: ExtensionFactory = (pi) =>
            registerEidnaraTools(seenBy(pi), {
                ...baseOptions,
                kernelClient,
                memoryToolEnabled,
                isLoading: true,
            });
        const harness = await createTestAgentSession({
            cwd,
            extensionFactories: [register],
            tools,
        });
        const search = async () => {
            const call = fauxToolCall("eidnara_search", { query: "staging" });
            harness.respond([fauxAssistantMessage([call], { stopReason: "toolUse" })]);
            await harness.session.prompt("Search.");
            const answer = harness.requests.at(-1)?.messages.at(-1);
            return (answer as { content: { text: string }[] }).content[0]?.text ?? "";
        };
        try {
            await run(search, harness.session);
        } finally {
            await harness.dispose();
            rmSync(cwd, { recursive: true, force: true });
        }
    }

    it("names the read of a cut text only where Pi keeps the memory tool beside the search", async () => {
        for (const [memoryToolEnabled, tools, end] of [
            [true, BOTH, NAMED],
            [true, ["eidnara_search"], ALONE],
            [false, BOTH, ALONE],
        ] as const) {
            await searchesInPi(
                [...tools],
                memoryToolEnabled,
                (pi) => pi,
                async (search) => {
                    expect(await search()).toEndWith(end);
                },
            );
        }
    });

    // Rejects an answer kept from the first search, and one that goes by the active tools.
    it("asks Pi's registry at each search, and not the active tools", async () => {
        let listed = ["eidnara_search"];
        const seenBy = (pi: ExtensionAPI) =>
            new Proxy(pi, {
                get: (target, key) =>
                    key === "getAllTools"
                        ? () => target.getAllTools().filter(({ name }) => listed.includes(name))
                        : Reflect.get(target, key),
            });
        await searchesInPi(BOTH, true, seenBy, async (search, session) => {
            session.setActiveToolsByName(["eidnara_search"]);
            expect(await search()).toEndWith(ALONE);
            listed = BOTH;
            expect(await search()).toEndWith(NAMED);
            expect(session.getActiveToolNames()).toEqual(["eidnara_search"]);
        });
    });

    it("searches the summaries of a session where Eidnara folds its project, and none elsewhere", async () => {
        // One registration, whatever the project of the start says, and a session that goes from one project to another.
        for (const compactionOff of [false, true]) {
            const asked: { projectRoot: string }[] = [];
            let isGone = false;
            const summaries = async (request: { projectRoot: string }) => {
                if (isGone) throw new Error("canary");
                asked.push(request);
                const hit = { source: "history_segment_body", title: "Gate", snippet: "It opens." };
                return { content: [{ type: "text", text: JSON.stringify([hit]) }] };
            };
            const search: { execute?: (...args: unknown[]) => Promise<unknown> } = {};
            const pi = {
                registerTool: (tool: { name: string }) => {
                    if (tool.name === "eidnara_search") Object.assign(search, tool);
                },
                registerCommand: () => undefined,
            } as never;
            registerEidnaraTools(pi, {
                ...baseOptions,
                resolveProjectIdentity: () => "git:project",
                rustToolBackends: { summaries },
                compactionOff,
                foldsIn: (projectRoot) => projectRoot.endsWith("/folds"),
            });
            const texts: string[] = [];
            for (const cwd of ["/plain", "/folds", "/plain"]) {
                const ctx = { cwd, sessionManager: { getSessionId: () => "ses" } };
                const args = { query: "gate", sources: ["session"] };
                const reply = await search.execute?.("call", args, undefined, undefined, ctx);
                texts.push((reply as { content: { text: string }[] }).content[0]?.text ?? "");
            }
            expect(asked as object[]).toEqual([
                { sessionId: "ses", projectRoot: "/folds", query: "gate", limit: 3 },
            ]);
            const none = 'No results found for "gate" in the summaries of this session.';
            expect(texts).toEqual([none, expect.stringContaining("Gate\nIt opens."), none]);
            isGone = true;
            const ctx = { cwd: "/folds", sessionManager: { getSessionId: () => "ses" } };
            const args = { query: "gate", sources: ["session"] };
            const text = "Error: The summaries of this session could not be searched.";
            expect(await search.execute?.("call", args, undefined, undefined, ctx)).toEqual({
                content: [{ type: "text", text }],
                details: undefined,
                isError: true,
            });
        }
    });

    it("advertises only real ctx_* fields and allows additional properties", () => {
        const registered = new Map<
            string,
            {
                name: string;
                parameters: {
                    properties?: Record<string, unknown>;
                    additionalProperties?: unknown;
                };
            }
        >();
        const pi = {
            registerTool: (tool: {
                name: string;
                parameters: {
                    properties?: Record<string, unknown>;
                    additionalProperties?: unknown;
                };
            }) => registered.set(tool.name, tool),
            registerCommand: () => undefined,
        } as never;

        registerEidnaraTools(pi, baseOptions);

        const expectedFields: Record<string, string[]> = {
            eidnara_search: ["query", "limit", "sources"],
            eidnara_memory: [
                "action",
                "content",
                "category",
                "antiMemory",
                "objectId",
                "objectIds",
                "reason",
                "evidence",
            ],
            eidnara_note: [
                "action",
                "content",
                "surface_condition",
                "note_id",
                "filter",
                "limit",
                "offset",
            ],
            eidnara_reduce: ["drop"],
        };
        for (const [name, fields] of Object.entries(expectedFields)) {
            const definition = registered.get(name);
            expect(definition).toBeDefined();
            expect(Object.keys(definition?.parameters.properties ?? {}).sort()).toEqual(
                [...fields].sort(),
            );
            expect(definition?.parameters.properties).not.toHaveProperty("reduced");
            expect(definition?.parameters.properties).not.toHaveProperty("summary");
            expect(definition?.parameters.additionalProperties).toBe(true);
        }
    });

    it("registered eidnara_note resolves the project identity from the invocation cwd", async () => {
        const registered = new Map<string, { execute: (...args: never[]) => unknown }>();
        const pi = {
            registerTool: (tool: { name: string; execute: (...args: never[]) => unknown }) => {
                registered.set(tool.name, tool);
            },
            registerCommand: () => undefined,
        } as never;
        const requests: Array<{ memoryProject: string; projectRoot: string }> = [];

        registerEidnaraTools(pi, {
            kernelClient,
            rustToolBackends: {
                note: async (request) => {
                    requests.push(request);
                    return "Saved session note #1.";
                },
            },
            resolveProjectIdentity: (ctx) =>
                ctx.cwd === "/tmp/project-b" ? "git:project-b" : undefined,
        });

        const noteTool = registered.get("eidnara_note");
        expect(noteTool).toBeDefined();
        const result = await noteTool?.execute(
            "call-1" as never,
            { action: "write", content: "Project B note" } as never,
            new AbortController().signal as never,
            undefined as never,
            {
                cwd: "/tmp/project-b",
                sessionManager: { getSessionId: () => "ses-tool-cd" },
            } as never,
        );

        expect((result as { isError?: boolean } | undefined)?.isError).toBeUndefined();
        expect(requests).toEqual([
            expect.objectContaining({
                memoryProject: "git:project-b",
                projectRoot: "/tmp/project-b",
            }),
        ]);
    });
});

describe("todowrite beside another extension's tool of that name", () => {
    let asked = (): boolean[] => [];
    const ours =
        (todowriteEnabled: boolean): ExtensionFactory =>
        (pi) => {
            registerEidnaraTools(pi, { ...baseOptions, isLoading: true, todowriteEnabled });
            asked = () => [keepsOwnTodowrite(pi), isTodowriteTaken(pi)];
        };
    const theirs: ExtensionFactory = (pi) =>
        pi.registerTool({
            name: "todowrite",
            label: "todo",
            description: "theirs",
            parameters: { type: "object", properties: {} } as never,
            execute: async () => ({ content: [], details: {} }),
        });

    // Pi 1.8.0 and 1.10.0 end with exit code 1 where the loader names an error.
    it.each([
        ["alone", [ours(true)], ["Manage"]],
        ["behind theirs", [theirs, ours(true)], ["theirs"]],
        ["ahead of theirs", [ours(true), theirs], ["theirs"]],
        ["turned off", [ours(false)], []],
        ["turned off, behind theirs", [theirs, ours(false)], ["theirs"]],
    ])("gives Pi's loader no error, and the agent one tool at most: %s", async (_, factories, says) => {
        const cwd = mkdtempSync(join(tmpdir(), "eidnara-pi-todowrite-"));
        const harness = await createTestAgentSession({
            cwd,
            extensionFactories: factories,
            tools: ["eidnara_search", "todowrite"],
        });
        try {
            const { session } = harness;
            expect(session.resourceLoader.getExtensions().errors).toEqual([]);
            const named = () =>
                session
                    .getAllTools()
                    .filter(({ name }) => name === "todowrite")
                    .map(({ description }) => description);
            const expected = says.map((words) => expect.stringContaining(words));
            expect(named()).toEqual(expected);
            const active = ["eidnara_search", ...says.map(() => "todowrite")];
            expect(session.getActiveToolNames().sort()).toEqual(active);
            expect(asked()).toEqual([says[0] === "Manage", says[0] === "theirs"]);
            // Pi can tell an extension of a start once more; the tool stays the one that it is.
            await session.extensionRunner?.emit({ type: "session_start", reason: "startup" });
            expect(named()).toEqual(expected);
            expect(asked()).toEqual([says[0] === "Manage", says[0] === "theirs"]);
        } finally {
            await harness.dispose();
            rmSync(cwd, { recursive: true, force: true });
        }
    });
});

type RegisteredPromptTool = {
    name: string;
    description: string;
    parameters: { properties?: Record<string, unknown> };
};

function readA1GoldenTools(): Record<
    string,
    { description: string; parameters: Record<string, unknown> }
> {
    const document = readA1GoldenDocument();
    const toolSection = document.slice(
        a1GoldenSectionOffset(document, A1_TOOL_SECTION_HEADING),
        a1GoldenSectionOffset(document, A1_HASH_BASELINE_HEADING),
    );
    const headings = [...toolSection.matchAll(/^### (eidnara_[a-z_]+) —.*$/gm)];
    return Object.fromEntries(
        headings.map((heading, index) => {
            const start = (heading.index ?? 0) + heading[0].length;
            const end = headings[index + 1]?.index ?? toolSection.length;
            const body = toolSection.slice(start, end);
            const description = body.match(/\*\*Description:\*\*\s+```\n([\s\S]*?)\n```/)?.[1];
            const parameters = body.match(
                /\*\*Parameters \(JSON Schema per parameter, as serialized to the provider\):\*\*\s+```json\n([\s\S]*?)\n```/,
            )?.[1];
            if (description === undefined || parameters === undefined) {
                throw new Error(`Malformed A1 golden tool section: ${heading[1]}`);
            }
            return [
                heading[1],
                {
                    description,
                    parameters: JSON.parse(parameters) as Record<string, unknown>,
                },
            ] as const;
        }),
    );
}

function captureRegisteredTools(
    options: Parameters<typeof registerEidnaraTools>[1],
): Map<string, RegisteredPromptTool> {
    const registered = new Map<string, RegisteredPromptTool>();
    const pi = {
        registerTool: (tool: RegisteredPromptTool) => registered.set(tool.name, tool),
        registerCommand: () => undefined,
    } as never;
    registerEidnaraTools(pi, options);
    return registered;
}

describe("registerEidnaraTools — prompt-surface registration", () => {
    it("matches the A1 golden for no config and explicit full", () => {
        const golden = readA1GoldenTools();
        const implicit = captureRegisteredTools(baseOptions);
        const explicit = captureRegisteredTools({
            ...baseOptions,
            promptSurface: { default: "full" },
        });
        const implicitIds = [...implicit.keys()].filter((id) => id.startsWith("eidnara_"));
        const explicitIds = [...explicit.keys()].filter((id) => id.startsWith("eidnara_"));

        expect(implicitIds.sort()).toEqual(Object.keys(golden).sort());
        expect(explicitIds.sort()).toEqual(Object.keys(golden).sort());
        for (const [toolId, expected] of Object.entries(golden)) {
            expect(implicit.get(toolId)?.description).toBe(expected.description);
            expect(explicit.get(toolId)?.description).toBe(expected.description);
            expect(explicit.get(toolId)?.parameters).toEqual(implicit.get(toolId)?.parameters);
            expect(Object.keys(implicit.get(toolId)?.parameters.properties ?? {}).sort()).toEqual(
                Object.keys(expected.parameters).sort(),
            );
        }
    });

    it("registers built-in light descriptions without changing parameter schemas", () => {
        const full = captureRegisteredTools(baseOptions);
        const light = captureRegisteredTools({
            ...baseOptions,
            promptSurface: { default: "light" },
        });
        const registeredIds = [...full.keys()].filter((id) => id.startsWith("eidnara_"));
        expect(registeredIds.sort()).toEqual([
            "eidnara_memory",
            "eidnara_note",
            "eidnara_reduce",
            "eidnara_search",
        ]);
        for (const toolId of registeredIds) {
            expect(light.get(toolId)?.description).toBe(
                LIGHT_TOOL_DESCRIPTIONS[toolId as keyof typeof LIGHT_TOOL_DESCRIPTIONS],
            );
            expect(light.get(toolId)?.parameters).toEqual(full.get(toolId)?.parameters);
        }
    });

    it("applies top-level overrides once without changing parameter schemas", () => {
        const warnings: string[] = [];
        const baseline = captureRegisteredTools(baseOptions);
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: process.cwd(),
            warn: (warning) => warnings.push(warning),
        });
        const overridden = captureRegisteredTools({
            ...baseOptions,
            promptSurface: {
                default: "full",
                models: { "provider/model": "light" },
                tool_descriptions: { eidnara_search: "Pi custom search surface" },
            },
            promptSurfaceRuntime: runtime,
        });

        expect(overridden.get("eidnara_search")?.description).toBe("Pi custom search surface");
        expect(overridden.get("eidnara_reduce")?.description).toBe(
            baseline.get("eidnara_reduce")?.description,
        );
        for (const toolId of [...baseline.keys()].filter((id) => id.startsWith("eidnara_"))) {
            expect(overridden.get(toolId)?.parameters).toEqual(baseline.get(toolId)?.parameters);
        }
        expect(warnings).toEqual([]);
    });
});

describe("hostKeepsTool", () => {
    it.each([
        ["a registry that holds it", [{ name: "read" }, { name: "eidnara_reduce" }], true],
        ["a registry without it", [{ name: "read" }, { name: "eidnara_search" }], false],
        ["a list of names that holds it", ["read", "eidnara_reduce"], true],
        ["a list of names without it", ["read"], false],
        ["an empty registry", [], true],
        ["no registry", undefined, true],
    ])("reads %s", (_, listed, kept) => {
        const pi = { getAllTools: listed && (() => listed) } as never;
        expect(hostKeepsTool(pi, "eidnara_reduce")).toBe(kept);
    });
});
