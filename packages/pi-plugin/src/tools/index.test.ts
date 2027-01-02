import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage, fauxToolCall, getCurrentTools } from "@earendil-works/pi-ai";
import {
    createCodemodeExtension,
    type ExtensionAPI,
    type ExtensionFactory,
} from "@earendil-works/pi-coding-agent";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { KernelClient } from "@eidnara/opencode/shared/kernel-client";
import * as loggerModule from "@eidnara/opencode/shared/logger";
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
import { EVERY_TOOL_CALL, NAMED_MEMORIES } from "@eidnara/opencode/testing/every-tool-call";
import { EIDNARA_MEMORY_ACTIONS } from "@eidnara/opencode/tools/eidnara-memory/types";
import {
    createTestAgentSession,
    openSessionFile,
    type TestAgentSession,
} from "../__tests__/agent-session";
import { fakeKernelResolver } from "../__tests__/test-utils";
import { inactiveToolsLine } from "../dialogs/status-dialog";
import eidnara, { __test } from "../index";
import { createPiRustToolBackends } from "../rust-tool-backends";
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

    // Rejects a note tool that sends the agent to a tool which is not offered, and a cut in the user's own words.
    it("says in eidnara_note to use eidnara_memory where that one is registered alone", () => {
        const described = (options: Partial<Parameters<typeof registerEidnaraTools>[1]>) =>
            captureRegisteredTools({ ...baseOptions, ...options }).get("eidnara_note")
                ?.description ?? "";
        const WORDS = "that should outlive this session (use eidnara_memory). Read your notes";
        const [ahead, behind, ...more] = described({}).split(WORDS);
        expect(more).toEqual([]);
        expect(described({ memoryToolEnabled: false })).toBe(
            `${ahead}that should outlive this session. Read your notes${behind}`,
        );
        // A second word on the tool, wherever it comes to stand, is not cut.
        expect(described({ memoryToolEnabled: false })).not.toContain("eidnara_memory");
        const own = "Ours (use eidnara_memory).";
        const tool_descriptions = { eidnara_note: own };
        const promptSurface = { default: "full", tool_descriptions } as const;
        expect(described({ memoryToolEnabled: false, promptSurface })).toBe(own);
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
            expect(texts).toEqual([none, expect.stringContaining("  Gate\n  It opens."), none]);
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

    // The person's own command alone sends them (host wire protocol, section 7.25). Rejects a tool that takes the client
    // of that command, and a tool that is registered with no call in the table.
    it("registers no tool that sends the person's list or mark, with memory on or off", async () => {
        for (const enabled of [true, false]) {
            const { kernel, transport } = fakeKernelResolver();
            for (const object_id of NAMED_MEMORIES)
                kernel.seedDecision({ object_id, decision_kind: "PROJECT_RULES", summary: "a" });
            kernel.memoryOff = !enabled;
            const resolve = (scope: { sessionId: string; projectRoot: string }) =>
                new KernelClient({ transport, enabled, ...scope });
            // The backends of the other tools are the plugin's own, over a client that notes the method and action of each call.
            const facade = new Set<string>();
            type Facade = { method: string; body: { arguments?: { action?: string } } };
            const moduleClient = {
                call: async ({ method, body }: Facade) => {
                    facade.add([method, body.arguments?.action ?? []].flat().join(" "));
                    return { content: [{ type: "text", text: "[]" }] };
                },
            } as never;
            const registered = new Map<string, { execute: (...args: never[]) => unknown }>();
            const pi = {
                registerTool: (tool: { name: string; execute: (...args: never[]) => unknown }) =>
                    registered.set(tool.name, tool),
                registerCommand: () => undefined,
            } as never;
            registerEidnaraTools(pi, {
                ...baseOptions,
                kernelClient: resolve,
                memoryActions: EIDNARA_MEMORY_ACTIONS,
                rustToolBackends: createPiRustToolBackends(moduleClient),
            });
            expect([...registered.keys()].sort()).toEqual(Object.keys(EVERY_TOOL_CALL).sort());
            const ctx = { cwd: process.cwd(), sessionManager: { getSessionId: () => "ses-every" } };
            for (const [name, tool] of registered)
                for (const [at, args] of (EVERY_TOOL_CALL[name] as object[]).entries())
                    await tool.execute(
                        `${name}-${at}` as never,
                        args as never,
                        new AbortController().signal as never,
                        undefined as never,
                        ctx as never,
                    );
            const sent = new Set(transport.calls.splice(0).map(({ method }) => method));
            expect([...sent].sort()).toEqual(
                enabled
                    ? [
                          "kernel.chain",
                          "kernel.commit",
                          "kernel.read",
                          "retrieval.query",
                          "review.candidates",
                      ]
                    : [],
            );
            expect([...facade].sort()).toEqual([
                "agent_drops.append",
                "eidnara_note dismiss",
                "eidnara_note read",
                "eidnara_note update",
                "eidnara_note write",
                "eidnara_search",
            ]);

            // What a call of the command sends is seen here.
            const asked = resolve({ sessionId: "ses-every", projectRoot: process.cwd() });
            await asked.forUser().read({ surface: "explicit_search" });
            expect(transport.calls.map(({ method }) => method)).toEqual(["kernel.user.list"]);
        }
    });

    // Rejects a write that a script can make: it would follow the text of a tool that the script called with no answer of
    // the model between them, and the daemon refuses a write in such an answer alone. Rejects as well a tool that the
    // model is not shown, one of the two left to scripts, and a search that a script can no longer make.
    it("leaves eidnara_memory and eidnara_note to the model, and eidnara_search to a script too", async () => {
        const { kernel, transport, kernelClient } = fakeKernelResolver();
        kernel.seedDecision({ object_id: CUT_ID, decision_kind: "PROJECT_RULES", summary: "quay" });
        const notes: unknown[] = [];
        const note = async (request: unknown) => notes.push(request) && "Saved session note #1.";
        const cwd = mkdtempSync(join(tmpdir(), "eidnara-pi-script-"));
        const register: ExtensionFactory = (pi) =>
            registerEidnaraTools(pi, {
                ...baseOptions,
                kernelClient,
                rustToolBackends: { note },
                isLoading: true,
            });
        const written = ["eidnara_memory", "eidnara_note"];
        const harness = await createTestAgentSession({
            cwd,
            extensionFactories: [register, createCodemodeExtension()],
            tools: ["codemode", "eidnara_search", ...written],
        });
        const calls = [
            ["eidnara_search", { query: "quay" }],
            ["eidnara_memory", { action: "create", category: "PROJECT_RULES", content: "A pier." }],
            ["eidnara_note", { action: "write", content: "A pier." }],
        ] as const;
        const code = `for (const [name, args] of ${JSON.stringify(calls)}) {
            try { text(name + " answered " + (await tools[name](args))); }
            catch { text(name + " is no tool of a script"); }
        }`;
        const commits = () => transport.calls.filter(({ method }) => method === "kernel.commit");
        /** The tools that the model is shown, and the result of each call of one answer of its own that makes `made`. */
        const answered = async (made: ReturnType<typeof fauxToolCall>[]) => {
            let declared: string[] = [];
            harness.respond([
                (context) => {
                    declared = getCurrentTools(context.messages).map(({ name }) => name);
                    return fauxAssistantMessage(made, { stopReason: "toolUse" });
                },
            ]);
            await harness.session.prompt("Go on.");
            const results = harness.requests.at(-1)?.messages.slice(-made.length) ?? [];
            const texts = (results as { content: { text: string }[] }[]).map(({ content }) =>
                content.map(({ text }) => text).join(""),
            );
            return { declared, texts };
        };
        try {
            const script = await answered([fauxToolCall("codemode", { code })]);
            expect(script.declared).toEqual(expect.arrayContaining(written));
            expect(script.texts[0]).toContain("eidnara_search answered ");
            expect(script.texts[0]).toContain(`id=${CUT_ID}`);
            for (const name of written)
                expect(script.texts[0]).toContain(`${name} is no tool of a script`);
            expect([commits(), notes]).toEqual([[], []]);

            const [, ...writes] = calls;
            const own = await answered(writes.map(([name, args]) => fauxToolCall(name, args)));
            expect(own.texts).toEqual([
                expect.stringContaining('"outcome":"applied"'),
                "Saved session note #1.",
            ]);
            expect([commits().length, notes.length]).toEqual([1, 1]);
        } finally {
            await harness.dispose();
            rmSync(cwd, { recursive: true, force: true });
        }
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

describe("a session that was opened without Eidnara", () => {
    const PI = ["read", "bash", "edit", "write"];
    const FOUR = ["eidnara_search", "eidnara_memory", "eidnara_note", "eidnara_reduce"];
    const NINE = [...PI, ...FOUR, "todowrite"];
    const without = (...names: string[]) => NINE.filter((name) => !names.includes(name));
    const saved = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "EIDNARA_PI_SUBAGENT"].map(
        (key) => [key, process.env[key]] as const,
    );
    const shown = globalThis as Record<symbol, unknown>;
    const NOTICE_SHOWN = Symbol.for("eidnara.pi.tools-back-notice-shown");
    let root: string;
    const LEFT_OUT_NOTICE_SHOWN = Symbol.for("eidnara.pi.memory-tool-back-notice-shown");
    let logged: string[];
    /** What each load says of the tools that it registers, in its own words. */
    let registered: string[];
    let mocks: { mockRestore: () => void }[];

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-pi-tools-"));
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env.EIDNARA_PI_SUBAGENT;
        // A checkout of its own, so that no settings of a directory above it count.
        mkdirSync(join(root, ".git"));
        __test.clearPiEidnaraActive();
        delete shown[NOTICE_SHOWN];
        delete shown[LEFT_OUT_NOTICE_SHOWN];
        logged = [];
        registered = [];
        const { log } = loggerModule;
        const logs = spyOn(loggerModule, "log").mockImplementation((line) => {
            if (line.includes("gave back")) logged.push(line);
            if (/registered tools: |is not offered/.test(line)) registered.push(line);
        });
        mocks = [
            Object.assign(logs, log),
            spyOn(process, "cwd").mockReturnValue(root),
            spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockReturnValue(true),
            // A daemon that leaves each request as it is.
            spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
                const body = input.body as { base_revision?: string; native_messages?: unknown[] };
                if (input.method === "transform.boundary") return { anchors: [] };
                if (input.method !== "transform") return { state: "accepted" };
                const count = body.native_messages?.length;
                return {
                    status: "ok",
                    action: "SOFT",
                    boundary: null,
                    base_revision: body.base_revision,
                    output_revision: `out-${body.base_revision}`,
                    operations: [{ op: "keep", source: "input", start: 0, count }],
                };
            }),
        ];
    });

    afterEach(() => {
        for (const mock of mocks) mock.mockRestore();
        __test.clearPiEidnaraActive();
        delete shown[NOTICE_SHOWN];
        delete shown[LEFT_OUT_NOTICE_SHOWN];
        for (const [key, value] of saved) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(root, { recursive: true, force: true });
    });

    type Session = Awaited<ReturnType<typeof createTestAgentSession>>["session"];
    type Pi = Parameters<ExtensionFactory>[0];
    interface Opening {
        /** What the user's file holds beside a summarizer, or its whole text. */
        config?: Record<string, unknown> | string;
        tools?: string[];
        file?: string;
        notify?: (text: string) => void;
        reason?: "startup" | "resume";
        /** The entry of the file that the opening goes on from, in place of its last one. */
        from?: string;
        /** Closes the opening with no request; the answer is then the tools that are active. */
        isIdle?: boolean;
        /** What another extension does behind a first request, ahead of the one that is read. */
        behindFirst?: (pi: Pi, session: Session) => unknown;
    }

    const sessionAt = (file = "session.jsonl") => openSessionFile(join(root, file), root);

    /** Opens the session's file, sends a request and closes it. The answer is the tools that the last request lists. */
    async function open(factories: ExtensionFactory[], opening: Opening = {}): Promise<string[]> {
        const { config, tools = ["+read"], notify, reason = "startup", behindFirst } = opening;
        mkdirSync(join(root, "config", "eidnara"), { recursive: true });
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            typeof config === "string"
                ? config
                : JSON.stringify({
                      history_summarizer: { model: "fixture/deterministic" },
                      ...config,
                  }),
        );
        const sessionManager = sessionAt(opening.file);
        if (opening.from) sessionManager.branch(opening.from);
        let other: Pi | undefined;
        const harness = await createTestAgentSession({
            cwd: root,
            extensionFactories: [...factories, (pi) => void (other = pi)],
            sessionManager,
            tools,
            startEvent: { reason },
            ...(notify ? { ui: { notify } } : {}),
        });
        try {
            if (opening.isIdle) return harness.session.getActiveToolNames().sort();
            if (behindFirst && other) {
                await harness.session.prompt("First.");
                await behindFirst(other, harness.session);
            }
            let listed: string[] = [];
            harness.respond([
                (context) => {
                    listed = getCurrentTools(context.messages).map(({ name }) => name);
                    return fauxAssistantMessage("ok");
                },
            ]);
            await harness.session.prompt("Question.");
            return listed.sort();
        } finally {
            await harness.dispose();
        }
    }

    /** Opens with `flags` on the command line, of which Pi's own parser takes the tools for the session. */
    async function openWith(flags: string[], factories: ExtensionFactory[], opening?: Opening) {
        const { parseArgs } = await import("@earendil-works/pi-coding-agent");
        const argv = process.argv;
        process.argv = [...argv, ...flags];
        try {
            return await open(factories, { ...opening, tools: parseArgs(flags).tools });
        } finally {
            process.argv = argv;
        }
    }

    /** As over RPC, for the extensions behind it. */
    const overRpc: ExtensionFactory = (pi) => {
        const asRpc = (_: unknown, ctx: object) =>
            void Object.defineProperty(ctx, "mode", { value: "rpc" });
        pi.on("session_start", asRpc);
        pi.on("session_tree", asRpc);
    };

    const drop =
        (...names: string[]) =>
        (pi: Pi) =>
            pi.setActiveTools(pi.getActiveTools().filter((name) => !names.includes(name)));
    const bring =
        (name: string): ExtensionFactory =>
        (pi) =>
            pi.registerTool({
                name,
                label: name,
                description: "theirs",
                parameters: { type: "object", properties: {} } as never,
                execute: async () => ({ content: [], details: {} }),
            });
    /** Its tool registers behind the session's start, as that of an MCP server can. */
    const second: ExtensionFactory = (pi) => pi.on("session_start", () => bring("second_tool")(pi));
    const theirs = bring("todowrite");
    const codemode = createCodemodeExtension();
    /** What the notice of a return says ahead of the tools' names. */
    const ON_AGAIN = "Eidnara's tools were off in this session and are on again: ";

    // Rejects a notice alone, and a mark that another extension's tool or a changed declaration of Pi's own breaks.
    it.each([
        ["off in the user's file", [eidnara], [eidnara], { config: { enabled: false } }, NINE],
        ["not loaded, as another one", [eidnara, second], [], {}, [...NINE, "second_tool"]],
        ["not loaded, nor codemode", [eidnara, codemode], [], {}, NINE],
    ])("has its tools again: %s", async (_, on, off, closed, all) => {
        const hasCodemode = on.includes(codemode);
        const extra = hasCodemode ? ["codemode"] : [];
        const tools = ["+read", ...extra.map((name) => `+${name}`)];
        expect(await open(on, { tools })).toEqual([...all, ...extra].sort());
        expect(await open(off, closed)).toEqual(PI.toSorted());
        // Codemode changes the declarations of read and bash while it is on, so the message of the loss has them twice.
        const loss = sessionAt()
            .getBranch()
            .flatMap((entry) =>
                entry.type === "message" && entry.message.role === "system" ? [entry.message] : [],
            )
            .find(({ toolsRemoved = [] }) => toolsRemoved.length >= FOUR.length);
        const taken = loss?.toolsRemoved?.map(({ name }) => name) ?? [];
        const added = loss?.toolsAdded?.map(({ name }) => name) ?? [];
        expect(taken).toEqual(expect.arrayContaining(FOUR));
        expect(added).toEqual(hasCodemode ? ["read", "bash"] : []);
        expect(taken.filter((name) => PI.includes(name))).toEqual(added);
        const last = on.filter((factory) => factory !== codemode);
        expect(await open(last)).toEqual(all.toSorted());
        expect(await open(last)).toEqual(all.toSorted());
        expect(logged).toHaveLength(1);
    });

    // Rejects a mark read from the newest message that removed anything, and a return at the start of a process alone.
    it("has them again behind two openings without it, also where Pi resumes the session", async () => {
        await open([eidnara, second]);
        expect(await open([second])).toEqual([...PI, "second_tool"].sort());
        expect(await open([])).toEqual(PI.toSorted());
        const again = await open([eidnara], { reason: "resume" });
        expect(again).toEqual(NINE.toSorted());
    });

    // Rejects a return that reads the branch alone, and a registration of the four at the session's start. The second
    // opening with the switch is the notice's "each time".
    it.each([
        ["--tools", ["--tools", "+read,-eidnara_search"], ["eidnara_search"]],
        ["added, then removed", ["--tools", "+eidnara_note,-eidnara_note"], ["eidnara_note"]],
        ["-t, with a blank", ["-t", "+read, -eidnara_search"], ["eidnara_search"]],
        // Pi goes by the last list.
        ["no list that counts", ["--tools", "-eidnara_search", "-t", "+read"], []],
        [
            "behind a bare --",
            ["--tools", "-eidnara_search", "--", "-t", "+read"],
            ["eidnara_search"],
        ],
    ])("leaves off what this opening's switch removes: %s", async (_, flags, off) => {
        await open([eidnara]);
        await open([]);
        expect(await openWith(flags, [eidnara])).toEqual(without(...off).sort());
        expect(await openWith(flags, [eidnara])).toEqual(without(...off).sort());
    });

    // Rejects a switch read by its first word on a tool. Pi goes by the last, and by none behind a step in the tree.
    it.each([
        ["-eidnara_note,+eidnara_note", FOUR],
        ["+eidnara_note,-eidnara_note", FOUR.filter((name) => name !== "eidnara_note")],
    ])("goes by the switch %s behind a step in the tree", async (list, back) => {
        await open([eidnara]);
        const from = sessionAt().getLeafId() ?? "";
        await open([]);
        const lost = sessionAt().getLeafId() ?? "";
        const behindFirst = (_: Pi, session: Session) => session.navigateTree(lost);
        const listed = await openWith(["--tools", list], [eidnara], { from, behindFirst });
        expect(listed).toEqual([...PI, ...back].sort());
    });

    // Rejects a return of what Pi turned on by a switch and a handler ahead of Eidnara's turned off, and a tool that was
    // on already among the names.
    it("takes a tool that the switch adds for on, whatever the session lost", async () => {
        const three = expect.stringContaining(
            "tools: eidnara_search, eidnara_memory, eidnara_reduce (",
        );
        const flags = ["--tools", "+eidnara_note"];
        for (const file of ["a.jsonl", "b.jsonl"]) {
            await open([eidnara], { file });
            await open([], { file });
        }
        expect(await openWith(flags, [eidnara], { file: "a.jsonl" })).toEqual(NINE.toSorted());
        expect(logged).toEqual([three]);
        const atStart: ExtensionFactory = (pi) =>
            pi.on("session_start", () => drop("eidnara_note")(pi));
        const kept = await openWith(flags, [atStart, eidnara], { file: "b.jsonl" });
        expect(kept).toEqual(without("eidnara_note").sort());
        expect(logged).toEqual([three, three]);
    });

    // Rejects a return that is written into the session, or that an opening without a request uses up.
    it("leaves an opening without a request to the next one", async () => {
        await open([eidnara]);
        await open([]);
        const before = readFileSync(join(root, "session.jsonl"), "utf8");
        expect(await open([eidnara], { isIdle: true })).toEqual(NINE.toSorted());
        expect(readFileSync(join(root, "session.jsonl"), "utf8")).toBe(before);
        expect(await open([eidnara])).toEqual(NINE.toSorted());
        expect(logged).toHaveLength(2);
        expect(await open([eidnara])).toEqual(NINE.toSorted());
        expect(logged).toHaveLength(2);
    });

    // Rejects a removal of a tool that was off already as a choice or as a loss. Pi writes none; a file can hold one.
    it("reads nothing from the removal of a tool that was off", async () => {
        const remove = (file: string, ...names: string[]) =>
            sessionAt(file).appendMessage({
                role: "system",
                content: "",
                toolsRemoved: names.map((name) => ({ name })),
                timestamp: 1,
            });
        await open([eidnara], { file: "a.jsonl", behindFirst: drop("eidnara_note") });
        await open([], { file: "a.jsonl" });
        remove("a.jsonl", "eidnara_note");
        const chosen = await open([eidnara], { file: "a.jsonl" });
        expect(chosen).toEqual(without("eidnara_note").sort());
        await open([eidnara], { file: "b.jsonl" });
        await open([], { file: "b.jsonl" });
        remove("b.jsonl", "eidnara_search", "grep");
        expect(await open([eidnara], { file: "b.jsonl" })).toEqual(NINE.toSorted());
    });

    // Rejects a mark read from a branch whose beginning is not there.
    it("gives nothing back where the file lacks a line ahead of the removal", async () => {
        const file = join(root, "session.jsonl");
        const behindFirst = drop("eidnara_note");
        await open([eidnara], { behindFirst });
        await open([eidnara], { tools: ["+eidnara_note"] });
        await open([eidnara], { behindFirst });
        const lines = readFileSync(file, "utf8").split("\n");
        const answer = lines.findIndex((line) => line.includes('"role":"assistant"'));
        writeFileSync(file, lines.toSpliced(answer, 1).join("\n"));
        expect(sessionAt().getBranch()[0]?.parentId).toBeString();
        expect(await open([eidnara])).not.toContain("eidnara_note");
        expect(logged).toEqual([]);
    });

    // Rejects a return of a tool of that name that Eidnara did not register, and a status that calls it Eidnara's.
    it("leaves another extension's eidnara_reduce off with compaction off", async () => {
        await open([eidnara]);
        await open([]);
        const config = { compaction: { enabled: false } };
        const both = [eidnara, bring("eidnara_reduce")];
        const listed = await open(both, { config });
        expect(listed).toEqual(without("eidnara_reduce").sort());
        expect(logged).toEqual([
            expect.stringContaining("tools: eidnara_search, eidnara_memory, eidnara_note ("),
        ]);
        // One of Eidnara's own goes off too, so that the status has a tool to name.
        const behindFirst = async (pi: Pi, session: Session) => {
            drop("eidnara_note")(pi);
            await session.prompt("/eidnara-status");
        };
        await open(both, { config, behindFirst });
        const said = sessionAt()
            .getEntries()
            .flatMap((entry) => (entry.type === "custom" ? [entry.data as { text?: string }] : []))
            .flatMap(({ text = "" }) => text.split("\n"))
            .filter((line) => line.startsWith("Tools of "));
        expect(said).toEqual(["Tools of Eidnara's that are off in this session: eidnara_note."]);
    });

    // Rejects a return at the session's start alone. Pi restores the tools of the point that a step in the tree goes to,
    // and the todo list, which registers at a start, stays with that point. Rejects a notice that the step's redraw takes
    // away and that counts as shown.
    it("has the four still behind a step in the tree to where it had lost them", async () => {
        const start = await open([eidnara]);
        expect(start).toEqual(NINE.toSorted());
        const on = sessionAt().getLeafId() ?? "";
        await open([]);
        const lost = sessionAt().getLeafId() ?? "";
        const steps: boolean[] = [];
        const told: string[] = [];
        const notify = (text: string) => {
            if (text.startsWith(ON_AGAIN)) told.push(text);
        };
        const again = await open([eidnara], {
            from: on,
            notify,
            behindFirst: async (_, session) => {
                steps.push((await session.navigateTree(lost)).cancelled);
                steps.push(session.sessionManager.getLeafId() === lost);
            },
        });
        expect(steps).toEqual([false, true]);
        expect(again).toEqual([...PI, ...FOUR].sort());
        expect(logged).toHaveLength(1);
        expect(told).toEqual([]);
        await open([eidnara], { from: lost, notify });
        expect(told).toHaveLength(1);
        // Over RPC nothing is drawn anew.
        delete shown[NOTICE_SHOWN];
        const behindFirst = (_: Pi, session: Session) => session.navigateTree(lost);
        await open([overRpc, eidnara], { from: on, notify, behindFirst });
        expect(told).toHaveLength(2);
    });

    // Rejects a return of every inactive tool, and a mark that outlives the return of its tool.
    it("leaves off a tool that another extension removed while it was on", async () => {
        const kept = without("eidnara_note").sort();
        const dropNote = drop("eidnara_note");
        expect(await open([eidnara], { behindFirst: dropNote })).toEqual(kept);
        expect(await open([eidnara])).toEqual(kept);
        await open([]);
        expect(await open([eidnara])).toEqual(kept);
        // What the status names: one opening with the switch, and the tool stays on.
        const switched = await open([eidnara], { tools: ["+eidnara_note"] });
        expect(switched).toEqual(NINE.toSorted());
        expect(await open([eidnara])).toEqual(NINE.toSorted());
        // It is back since that loss, so what turns it off now is not that one.
        await open([]);
        expect(await open([eidnara])).toEqual(NINE.toSorted());
        const atStart: ExtensionFactory = (pi) => pi.on("session_start", () => dropNote(pi));
        expect(await open([atStart, eidnara])).toEqual(kept);
        // Nine openings in a row: Bun's five seconds for a test do not hold under load.
    }, 30_000);

    // Rejects a mark read from the whole file.
    it("goes by the session's branch where another one lost the tools", async () => {
        await open([eidnara]);
        const from = sessionAt().getLeafId() ?? undefined;
        await open([]);
        const kept = without("eidnara_note").sort();
        const behindFirst = drop("eidnara_note");
        expect(await open([eidnara], { from, behindFirst })).toEqual(kept);
        expect(await open([eidnara])).toEqual(kept);
    });

    // Rejects a mark that leaves todowrite out, and one that asks alone who has the name at this opening.
    it("leaves the four off that were removed while todowrite stayed on", async () => {
        const rest = [...PI, "todowrite"].sort();
        expect(await open([eidnara], { behindFirst: drop(...FOUR) })).toEqual(rest);
        expect(await open([eidnara])).toEqual(rest);
        expect(await open([bring("todowrite"), eidnara])).toEqual(rest);
        const config = { todowrite: { enabled: false } };
        expect(await open([eidnara], { config })).toEqual(PI.toSorted());
    });

    // Rejects a mark that counts another extension's todowrite as Eidnara's, also where that extension is gone since.
    it.each([
        ["through all three openings", [theirs, eidnara], [theirs, eidnara]],
        ["in place of Eidnara's", [eidnara], [theirs, eidnara]],
        ["in place of Eidnara's, and gone at the third", [eidnara], [eidnara]],
        ["at the first two, and gone at the third", [theirs, eidnara], [eidnara]],
    ])("has its tools again beside another extension's todowrite: %s", async (_, first, last) => {
        await open(first);
        expect(await open([theirs])).toEqual([...PI, "todowrite"].sort());
        expect(await open(last)).toEqual(NINE.toSorted());
        expect(logged).toHaveLength(1);
    });

    // Rejects the mark without its clause on Pi's own tools, and a list that lacks one of them.
    it.each([
        ["all but read", PI.filter((name) => name !== "read")],
        ...[...PI, "powershell", "grep", "find", "ls"].map((name): [string, string[]] => [
            name,
            [name],
        ]),
    ])("leaves the tools off that a plan mode took with Pi's own: %s", async (_, taken) => {
        const tools = taken.map((name) => `+${name}`);
        const behindFirst = drop(...taken, ...FOUR, "todowrite");
        const rest = PI.filter((name) => !taken.includes(name)).sort();
        expect(await open([eidnara], { tools, behindFirst })).toEqual(rest);
        const again = await open([eidnara], { tools: ["+todowrite"] });
        expect(again).toEqual([...rest, "todowrite"].sort());
        expect(logged).toEqual([]);
    });

    it("has eidnara_reduce again with compaction off where compaction.edits is true, and says where it is off", async () => {
        const config = { compaction: { enabled: false, edits: true } };
        expect(await open([eidnara], { config })).toEqual(NINE.toSorted());
        await open([]);
        const behindFirst = async (pi: Pi, session: Session) => {
            expect(session.getActiveToolNames()).toContain("eidnara_reduce");
            const reduce = pi.getAllTools().find(({ name }) => name === "eidnara_reduce");
            expect(reduce?.description).toContain("behind such a pause");
            expect(reduce?.description).not.toContain("under pressure");
            drop("eidnara_reduce")(pi);
            await session.prompt("/eidnara-status");
        };
        await open([eidnara], { config, behindFirst });
        const said = sessionAt()
            .getEntries()
            .flatMap((entry) => (entry.type === "custom" ? [entry.data as { text?: string }] : []))
            .flatMap(({ text = "" }) => text.split("\n"))
            .filter((line) => line.startsWith("Tools of "));
        expect(said).toEqual(["Tools of Eidnara's that are off in this session: eidnara_reduce."]);
    });

    // Rejects a mark that a tool which the session never had breaks.
    it("has its tools again where compaction was off at the first opening", async () => {
        const config = { compaction: { enabled: false } };
        expect(await open([eidnara], { config })).toEqual(without("eidnara_reduce").sort());
        await open([]);
        expect(await open([eidnara])).toEqual(NINE.toSorted());
    });

    // Rejects a list of names that Pi did not turn on.
    it("names the tools alone that Pi turned on", async () => {
        await open([eidnara]);
        await open([]);
        const partial: ExtensionFactory = (pi) =>
            eidnara({
                ...pi,
                setActiveTools: (names) =>
                    pi.setActiveTools(names.filter((name) => name !== "eidnara_note")),
            });
        expect(await open([partial])).toEqual(without("eidnara_note").sort());
        expect(logged).toEqual([
            expect.stringContaining("tools: eidnara_search, eidnara_memory, eidnara_reduce ("),
        ]);
    });

    // Rejects a mark that asks for all of the four in one message: the last one that goes takes with it all that was on.
    it("has the last of Eidnara's tools again that was switched off, and not those ahead of it", async () => {
        const config = { todowrite: { enabled: false } };
        const [last = "", ...others] = FOUR;
        await open([eidnara], { config, behindFirst: drop(...others) });
        expect(await open([eidnara], { config, behindFirst: drop(last) })).toEqual(PI.toSorted());
        expect(await open([eidnara], { config })).toEqual([...PI, last].sort());
    });

    // Rejects a mark that takes such a step for a choice: the record is the one that an opening without Eidnara leaves.
    it("has them again where all of Eidnara's that were on went off in one step with Eidnara loaded", async () => {
        const all = drop(...FOUR, "todowrite");
        expect(await open([eidnara], { behindFirst: all })).toEqual(PI.toSorted());
        const told: string[] = [];
        const again = await open([eidnara], { notify: (text) => void told.push(text) });
        expect(again).toEqual(NINE.toSorted());
        expect(told.filter((text) => text.startsWith(ON_AGAIN))).toHaveLength(1);
    });

    // Rejects a mark that looks for a loss of all of Pi's own tools.
    it("stays without them where one of Pi's own went off at the opening without Eidnara", async () => {
        await open([eidnara]);
        const rest = PI.filter((name) => name !== "bash");
        expect(await open([], { tools: ["-bash"] })).toEqual(rest.toSorted());
        expect(await open([eidnara])).toEqual([...rest, "todowrite"].sort());
    });

    // Rejects a notice at each opening, one that counts as shown where nobody could see it, a fixed list of names, and a
    // notice in the terminal alone.
    it("tells once in a process which tools came back, and logs it at each opening that gave some", async () => {
        for (const file of ["a.jsonl", "b.jsonl", "c.jsonl", "d.jsonl"]) {
            const behindFirst = file === "b.jsonl" ? drop("eidnara_note") : undefined;
            await open([eidnara], { file, behindFirst });
            await open([], { file });
        }
        const told: string[] = [];
        const notify = (text: string) => {
            if (text.startsWith(ON_AGAIN)) told.push(text);
        };
        // Nobody can be told in the first one, which has no interface, and the interface of the second one fails.
        await open([eidnara], { file: "a.jsonl" });
        const fails = (text: string) => {
            if (text.startsWith(ON_AGAIN)) throw new Error("replaced");
        };
        const modes: unknown[] = [];
        const looks: ExtensionFactory = (pi) =>
            pi.on("session_start", (_, ctx) => void modes.push(ctx.mode));
        const isOn = await open([overRpc, eidnara, looks], { file: "d.jsonl", notify: fails });
        expect(isOn).toEqual(NINE.toSorted());
        for (const file of ["a.jsonl", "b.jsonl", "b.jsonl", "c.jsonl"])
            await open([overRpc, eidnara, looks], { file, notify });
        expect(modes).toEqual(Array(5).fill("rpc"));
        expect(told).toEqual([
            `${ON_AGAIN}eidnara_search, eidnara_memory, eidnara_reduce. To keep one off, open the session with \`--tools -<name>\` each time.`,
        ]);
        const four = "eidnara_search, eidnara_memory, eidnara_note, eidnara_reduce";
        expect(logged).toEqual(
            [four, four, "eidnara_search, eidnara_memory, eidnara_reduce", four].map(
                (names) =>
                    `[eidnara][pi] gave back tools: ${names} (they were off in this session)`,
            ),
        );
        // Fourteen openings in a row: Bun's five seconds for a test do not hold under load.
    }, 30_000);

    describe("or with memory off in the user's file", () => {
        const OFF = { config: { memory: { enabled: false } } };
        const NO_FOLD = { compaction: { enabled: false } };
        const NO_CAPTURE = { memory: { auto_capture: false } };
        /** The file names no summarizer, so nothing folds. */
        const AS_SHIPPED = { history_summarizer: undefined };
        const LESS = without("eidnara_memory").sort();
        const ALL = NINE.toSorted();
        const BACK =
            "[eidnara][pi] gave back tools: eidnara_memory (left out at an opening with memory off)";
        const NOTICE =
            "This session was opened once with memory off in your own settings file and was not offered eidnara_memory. It is on again.";
        const LEFT_OUT =
            "[eidnara][pi] memory is off in your own file eidnara.jsonc: eidnara_memory is not offered";
        const marks = () =>
            sessionAt()
                .getEntries()
                .filter(
                    (entry) => entry.type === "custom" && entry.customType.includes("memory-tool"),
                );
        const projectSays = (memory: object) => {
            mkdirSync(join(root, ".eidnara"), { recursive: true });
            writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), JSON.stringify({ memory }));
        };

        // Rejects a tool taken away by any no, both memory tools taken, and a switch on capture.
        it.each([
            ["as shipped", AS_SHIPPED, undefined, ALL, false],
            [
                "as shipped, capture alone off",
                { ...AS_SHIPPED, ...NO_CAPTURE },
                undefined,
                ALL,
                false,
            ],
            ["with a summarizer", {}, undefined, ALL, false],
            ["with one, capture alone off", NO_CAPTURE, undefined, ALL, false],
            ["memory off in the user's file", OFF.config, undefined, LESS, true],
            ["and on in the project's", OFF.config, { enabled: true }, LESS, true],
            ["and compaction off", { ...OFF.config, ...NO_FOLD }, undefined, LESS, true],
            ["memory off in the project's file alone", {}, { enabled: false }, ALL, false],
            ["a user's file that does not read", '{ "memory": {', undefined, ALL, false],
        ] as const)("lists the tools by the user's own switch: %s", async (_, config, project, all, isLeftOut) => {
            if (project) projectSays(project);
            // Nothing folds without a summarizer, which a file that does not read cannot name.
            const isUnread = typeof config === "string";
            const folds = !isUnread && !("compaction" in config || "history_summarizer" in config);
            const kept = all.filter((name) => folds || name !== "eidnara_reduce");
            let answer: unknown;
            const listed = await open([eidnara], {
                config,
                behindFirst: async (_pi, { agent }) => {
                    const tool = agent.state.tools.find(({ name }) => name === "eidnara_memory");
                    answer = await tool?.execute("call-1", { action: "get", objectIds: ["mem_a"] });
                },
            });
            expect(listed).toEqual(kept);
            expect(registered.filter((line) => line.includes("not offered"))).toEqual(
                isLeftOut ? [LEFT_OUT] : [],
            );
            const [said] = registered.filter((line) => line.includes("registered tools: "));
            const memory = isLeftOut ? "" : " eidnara_memory,";
            expect(said).toBe(
                folds
                    ? `[eidnara][pi] registered tools: eidnara_search,${memory} eidnara_note, todowrite, eidnara_reduce; registered /todos`
                    : `[eidnara][pi] registered tools: eidnara_search,${memory} eidnara_note, todowrite; registered /todos (eidnara_reduce unavailable in compaction-off mode)`,
            );
            const refuses = isUnread || project?.enabled === false;
            if (isLeftOut) expect(answer).toBeUndefined();
            else if (refuses)
                expect(answer).toMatchObject({
                    isError: true,
                    content: [
                        {
                            text: expect.stringContaining(
                                isUnread
                                    ? `(Eidnara cannot read your own file ${join(root, "config/eidnara/eidnara.jsonc")}; `
                                    : `(memory.enabled = false in the project's file ${join(root, ".eidnara/eidnara.jsonc")})`,
                            ),
                        },
                    ],
                });
            else expect(JSON.stringify(answer)).not.toContain("Memory is disabled by");
        });

        // Rejects a tool that never comes back, and an entry that another extension's parts from the removal.
        it("has eidnara_memory again at each opening with memory on", async () => {
            const theirs: ExtensionFactory = (pi) =>
                pi.on("before_agent_start", () => pi.appendEntry("theirs", {}));
            expect(await open([eidnara])).toEqual(ALL);
            expect(await open([eidnara], OFF)).toEqual(LESS);
            expect(await open([eidnara])).toEqual(ALL);
            expect(await open([eidnara, theirs], OFF)).toEqual(LESS);
            const kinds = sessionAt()
                .getBranch()
                .map((entry) => (entry.type === "custom" ? entry.customType : entry.type));
            expect(kinds.slice(kinds.lastIndexOf("theirs") - 1).slice(0, 3)).toEqual([
                "eidnara-memory-tool-left-out",
                "theirs",
                "message",
            ]);
            expect(await open([eidnara], OFF)).toEqual(LESS);
            expect(await open([eidnara])).toEqual(ALL);
            expect(await open([eidnara])).toEqual(ALL);
            expect(logged).toEqual([BACK, BACK]);
            // A fixed word, and no text beside it.
            const fields = ["customType", "id", "parentId", "timestamp", "type"];
            expect(marks().map((entry) => Object.keys(entry).sort())).toEqual([fields, fields]);
            // Seven openings in a row, as above.
        }, 30_000);

        // Rejects a give-back of every lone removal, and an entry written at the start.
        it("keeps off what Pi's own switch removed, also behind an opening with memory off", async () => {
            await open([eidnara]);
            expect(await open([eidnara], { ...OFF, isIdle: true })).toEqual(LESS);
            expect(marks()).toEqual([]);
            expect(await open([eidnara], { tools: ["-eidnara_memory"] })).toEqual(LESS);
            expect(await open([eidnara])).toEqual(LESS);
            await open([eidnara], { ...OFF, isIdle: true });
            expect(await open([eidnara])).toEqual(LESS);
            // The branch no longer holds it.
            await open([eidnara], OFF);
            expect(await open([eidnara])).toEqual(LESS);
            expect([marks(), logged]).toEqual([[], []]);
            // Eight openings in a row, as above.
        }, 30_000);

        // Rejects an entry that holds for a later removal, and a return that asks nothing of this opening's switch.
        it("keeps off what Pi's own switch removed behind a return", async () => {
            await open([eidnara]);
            await open([eidnara], OFF);
            expect(await openWith(["--tools", "-eidnara_memory"], [eidnara])).toEqual(LESS);
            expect(logged).toEqual([]);
            expect(await open([eidnara])).toEqual(ALL);
            expect(await open([eidnara], { tools: ["-eidnara_memory"] })).toEqual(LESS);
            expect(await open([eidnara])).toEqual(LESS);
            expect(logged).toEqual([BACK]);
        });

        // Rejects an entry that holds until the tool's own removal: this one is of a prompt that never started.
        it("keeps it off where another system message stands between the entry and the removal", async () => {
            await open([eidnara]);
            sessionAt().appendCustomEntry("eidnara-memory-tool-left-out");
            expect(marks()).toHaveLength(1);
            await open([eidnara], { tools: ["-eidnara_note"] });
            const rest = LESS.filter((name) => name !== "eidnara_note");
            expect(await open([eidnara], { tools: ["-eidnara_memory"] })).toEqual(rest);
            expect(await open([eidnara])).toEqual(rest);
            expect(logged).toEqual([]);
        });

        // Rejects a return at the session's start alone, a notice that the terminal's redraw takes away, and none over RPC.
        it.each([
            ["in the terminal", [eidnara], []],
            ["over RPC", [overRpc, eidnara], [NOTICE]],
        ])("has it still behind a step in the tree to where memory was off: %s", async (_, factories, notices) => {
            await open([eidnara]);
            const on = sessionAt().getLeafId() ?? "";
            await open([eidnara], OFF);
            const off = sessionAt().getLeafId() ?? "";
            const behindFirst = (_: Pi, session: Session) => session.navigateTree(off);
            const told: string[] = [];
            const notify = (text: string) => void (text.includes("on again") && told.push(text));
            const listed = await open(factories, { from: on, behindFirst, notify });
            expect(listed).toContain("eidnara_memory");
            expect(logged).toEqual([BACK]);
            expect(told).toEqual(notices);
        });

        // Rejects an entry that is written with compaction on alone.
        it("has it again where compaction was off at the opening with memory off", async () => {
            await open([eidnara]);
            await open([eidnara], { config: { ...OFF.config, ...NO_FOLD } });
            // The other tool stays off, as by a switch of its own.
            expect(await open([eidnara])).toEqual(without("eidnara_reduce").sort());
            expect(logged).toEqual([BACK]);
        });

        // Rejects a removal that counts as one of an opening without Eidnara, since the tool was the last of its own.
        it("names memory as the cause where the tool was the only one of Eidnara's that was on", async () => {
            const config = { todowrite: { enabled: false } };
            const rest = drop("eidnara_search", "eidnara_note", "eidnara_reduce");
            await open([eidnara], { config, behindFirst: rest });
            await open([eidnara], { config: { ...config, ...OFF.config } });
            expect(registered.at(-1)).toBe(
                "[eidnara][pi] registered tools: eidnara_search, eidnara_note, eidnara_reduce (todowrite disabled)",
            );
            expect(await open([eidnara], { config })).toEqual([...PI, "eidnara_memory"].sort());
            expect(logged).toEqual([BACK]);
            await open([eidnara], {
                config: { ...config, ...NO_FOLD, ...OFF.config },
                isIdle: true,
            });
            expect(registered.at(-1)).toBe(
                "[eidnara][pi] registered tools: eidnara_search, eidnara_note (eidnara_reduce unavailable in compaction-off mode; todowrite disabled)",
            );
        });

        // Rejects an entry that waits for a removal behind the turn of its prompt.
        it("keeps off what Pi's own switch removed behind an entry whose prompt changed no tool", async () => {
            await open([eidnara]);
            sessionAt().appendCustomEntry("eidnara-memory-tool-left-out");
            expect(await open([eidnara])).toEqual(ALL);
            expect(marks()).toHaveLength(1);
            expect(await open([eidnara], { tools: ["-eidnara_memory"] })).toEqual(LESS);
            expect(await open([eidnara])).toEqual(LESS);
            expect(logged).toEqual([]);
        });

        // Rejects a return of all that was lost once a part of it is back.
        it("has it again where the session lost it without Eidnara and was opened with memory off since", async () => {
            const four = (names: string) =>
                `[eidnara][pi] gave back tools: ${names} (they were off in this session)`;
            await open([eidnara]);
            await open([]);
            expect(await open([eidnara], OFF)).toEqual(LESS);
            expect(await open([eidnara])).toEqual(ALL);
            expect(marks()).toEqual([]);
            expect(logged).toEqual([
                four("eidnara_search, eidnara_note, eidnara_reduce"),
                four("eidnara_memory"),
            ]);
        });

        // Rejects a return, an entry and a word of the status for a tool that Eidnara did not register.
        it("leaves another extension's eidnara_memory alone while memory is off", async () => {
            const theirs = bring("eidnara_memory");
            const behindFirst = async (_: Pi, session: Session) => {
                await session.prompt("Second.");
            };
            // It is on: Pi goes on offering it, and removes none.
            await open([eidnara]);
            expect(await open([eidnara, theirs], { ...OFF, behindFirst })).toEqual(ALL);
            expect(marks()).toEqual([]);
            // It is off, once by a loss and once by an entry.
            await open([]);
            expect(await open([eidnara, theirs], OFF)).toEqual(LESS);
            const file = "b.jsonl";
            await open([eidnara], { file, behindFirst: drop("eidnara_note") });
            await open([eidnara], { file, ...OFF });
            let said: string | undefined;
            const asked: ExtensionFactory = async (pi) => {
                await eidnara(pi);
                pi.on("before_agent_start", () => void (said = inactiveToolsLine(pi, false)));
            };
            const listed = await open([asked, theirs], { file, ...OFF });
            expect(listed).toEqual(without("eidnara_memory", "eidnara_note").sort());
            // The text of the status and its dialog both print this line.
            expect(said).toBe("Tools of Eidnara's that are off in this session: eidnara_note.");
            expect(logged.filter((line) => line.includes("eidnara_memory"))).toEqual([]);
            // Seven openings in a row, as above.
        }, 30_000);

        it("writes no entry where the session never had the tool, which Pi then adds itself", async () => {
            expect(await open([eidnara], OFF)).toEqual(LESS);
            expect(await open([eidnara])).toEqual(ALL);
            expect([marks(), logged]).toEqual([[], []]);
        });

        /** Opens twice and takes the first answer out of the file, so that the branch begins behind a gap. */
        const openBehindGap = async () => {
            await open([eidnara]);
            await open([eidnara]);
            const lines = readFileSync(join(root, "session.jsonl"), "utf8").split("\n");
            const answer = lines.findIndex((line) => line.includes('"role":"assistant"'));
            writeFileSync(join(root, "session.jsonl"), lines.toSpliced(answer, 1).join("\n"));
        };

        // Rejects an entry that takes a message on another tool for the removal, where a gap hides that the tool was on.
        it("keeps it off behind a gap where the message behind the entry removed another tool", async () => {
            await openBehindGap();
            const manager = sessionAt();
            manager.appendCustomEntry("eidnara-memory-tool-left-out");
            for (const name of ["eidnara_note", "eidnara_memory"])
                manager.appendMessage({
                    role: "system",
                    content: "",
                    toolsRemoved: [{ name }],
                    timestamp: Date.now(),
                });
            expect(sessionAt().getBranch()[0]?.parentId).toBeString();
            await open([eidnara], { isIdle: true });
            expect(logged).toEqual([]);
        });

        // Rejects the rule for a loss, whose cause a gap in the file hides: the entry says this one's.
        it("has it again where the file lacks a line ahead of the entry", async () => {
            await openBehindGap();
            await open([eidnara]);
            expect(sessionAt().getBranch()[0]?.parentId).toBeString();
            expect(await open([eidnara], OFF)).toEqual(LESS);
            expect(await open([eidnara])).toEqual(ALL);
            expect(logged).toEqual([BACK]);
        });

        // Rejects one entry for an opening: the step goes back to where the branch still holds the tool.
        it("writes the entry again behind a step to a point ahead of the first prompt", async () => {
            await open([eidnara]);
            const ahead = sessionAt().getLeafId() ?? "";
            const behindFirst = (_: Pi, session: Session) => session.navigateTree(ahead);
            expect(await open([eidnara], { ...OFF, behindFirst })).toEqual(LESS);
            expect(marks()).toHaveLength(2);
            expect(await open([eidnara])).toEqual(ALL);
        });

        // Rejects an entry that waits for a request: Pi writes the removal of a prompt that was stopped as well.
        it("writes the entry at a prompt that is stopped while it starts", async () => {
            await open([eidnara]);
            let requests = 0;
            const stops: ExtensionFactory = (pi) => {
                pi.on("before_agent_start", (_, ctx) => ctx.abort());
                pi.on("before_provider_request", () => void requests++);
            };
            expect(await open([eidnara, stops], OFF)).toEqual([]);
            expect(requests).toBe(0);
            expect(marks()).toHaveLength(1);
            expect(await open([eidnara])).toEqual(ALL);
            // Pi recorded the removal, or the tool would be there with no return.
            expect(logged).toEqual([BACK]);
        });

        // Rejects the words of the other return for a tool that memory took, and one notice for both.
        it("says once in a process that the tool is on again, in words of its own", async () => {
            const told: string[] = [];
            const notify = (text: string) => {
                if (/on again/.test(text)) told.push(text);
            };
            for (const file of ["a.jsonl", "b.jsonl"]) {
                await open([eidnara], { file });
                await open([eidnara], { file, ...OFF });
            }
            await open([], { file: "b.jsonl" });
            await open([eidnara], { file: "a.jsonl", notify });
            expect(told).toEqual([NOTICE]);
            expect(await open([eidnara], { file: "b.jsonl", notify })).toEqual(ALL);
            expect(told).toEqual([
                NOTICE,
                "Eidnara's tools were off in this session and are on again: eidnara_search, eidnara_note, eidnara_reduce. To keep one off, open the session with `--tools -<name>` each time.",
            ]);
            expect(logged).toEqual([
                BACK,
                "[eidnara][pi] gave back tools: eidnara_search, eidnara_note, eidnara_reduce (they were off in this session)",
                BACK,
            ]);
            // Seven openings in a row, as above.
        }, 30_000);
    });
});
