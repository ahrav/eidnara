import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai/compat";
import {
    type ExtensionCommandContext,
    type ExtensionFactory,
    type ExtensionUIContext,
    SessionManager,
    type SessionStartEvent,
} from "@earendil-works/pi-coding-agent";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import { isolateEnv } from "@eidnara/opencode/testing/plugin-server";
import {
    createTestAgentSession,
    openSessionFile,
    type TestAgentSession,
} from "../__tests__/agent-session";
import eidnaraPiExtension, { __test, capturePiTodowriteArgsIfCompatible } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";
import {
    __resetTodoSnapshotsForTests,
    getTodoSnapshot,
    registerTodoOverlay,
    registerTodosCommand,
    rememberTodowriteToolCallTodos,
    renderTodowriteResult,
    setTodoSnapshot,
    TodoOverlay,
} from "./todo-view-pi";
import { createTodowriteTool } from "./todowrite";

const identityTheme = {
    fg: (_color: string, text: string) => text,
    bg: (_color: string, text: string) => text,
    bold: (text: string) => text,
    italic: (text: string) => text,
    underline: (text: string) => text,
    inverse: (text: string) => text,
    strikethrough: (text: string) => text,
} as never;
function makeUi() {
    const setWidgetCalls: unknown[][] = [];
    const notifyCalls: unknown[][] = [];
    const ui = {
        setWidget: (...args: unknown[]) => setWidgetCalls.push(args),
        notify: (...args: unknown[]) => notifyCalls.push(args),
    } as unknown as ExtensionUIContext;
    return { ui, setWidgetCalls, notifyCalls };
}
function commandCtx(sessionId = "ses-test", ui = makeUi().ui): ExtensionCommandContext {
    return {
        hasUI: true,
        ui,
        sessionManager: { getSessionId: () => sessionId },
    } as never;
}
function widgetFactory(call: unknown[]) {
    return call[1] as (
        tui: { requestRender: () => void },
        theme: typeof identityTheme,
    ) => { render: (width: number) => string[]; invalidate: () => void };
}
beforeEach(() => {
    __resetTodoSnapshotsForTests();
});
describe("todowrite tool rendering", () => {
    it("renders glyph lines while preserving the exact JSON text result", async () => {
        const tool = createTodowriteTool();
        const todos = [
            { id: "a", content: "Plan", status: "pending", priority: "high" },
            { id: "b", content: "Build", status: "in_progress", priority: "medium" },
            { id: "c", content: "Done", status: "completed", priority: "low" },
            { id: "d", content: "Drop", status: "cancelled", priority: "low" },
        ];
        const result = await tool.execute(
            "call-1",
            { todos } as never,
            undefined,
            undefined,
            {} as never,
        );
        expect(result.content).toEqual([{ type: "text", text: JSON.stringify(todos, null, 2) }]);
        const renderResult = tool.renderResult;
        const renderCall = tool.renderCall;
        if (!renderResult || !renderCall) throw new Error("todowrite render hooks missing");
        const rendered = renderResult(
            result,
            { expanded: false, isPartial: false },
            identityTheme,
            {} as never,
        )
            .render(120)
            .join("\n");
        expect(rendered).toContain("○ #a Plan");
        expect(rendered).toContain("◐ #b Build");
        expect(rendered).toContain("✓ #c Done");
        expect(rendered).toContain("✗ #d Drop");
        expect(renderCall({ todos } as never, identityTheme, {} as never).render(80)[0]).toContain(
            "Todos — 3 active",
        );
    });
    it("rejects a list in which two todos share an id", async () => {
        const tool = createTodowriteTool();
        const todos = [
            { id: "x", content: "First", status: "completed" },
            { id: "y", content: "Other", status: "pending" },
            { id: "x", content: "Second", status: "pending" },
        ];
        await expect(
            tool.execute("call-dup", { todos } as never, undefined, undefined, {} as never),
        ).rejects.toThrow(/id "x" is used by more than one todo/);
        const unique = [
            { id: "x", content: "First", status: "completed" },
            { content: "No id", status: "pending" },
            { content: "Also no id", status: "pending" },
        ];
        const result = await tool.execute(
            "call-unique",
            { todos: unique } as never,
            undefined,
            undefined,
            {} as never,
        );
        expect(result.content).toEqual([{ type: "text", text: JSON.stringify(unique, null, 2) }]);
    });
    it("uses cached todos when the transcript component was created with empty args", () => {
        const tool = createTodowriteTool();
        const renderCall = tool.renderCall;
        if (!renderCall) throw new Error("todowrite renderCall missing");
        const todos = [
            { id: "1", content: "Work", status: "in_progress" as const },
            ...Array.from({ length: 9 }, (_, index) => ({
                id: String(index + 2),
                content: `Done ${index + 2}`,
                status: "completed" as const,
            })),
        ];
        rememberTodowriteToolCallTodos("call-stale", todos);
        expect(
            renderCall({}, identityTheme, {
                toolCallId: "call-stale",
            } as never).render(80)[0],
        ).toContain("Todos — 1 active");
    });
    it("falls back to args when no cached tool-call todos exist", () => {
        const tool = createTodowriteTool();
        const renderCall = tool.renderCall;
        if (!renderCall) throw new Error("todowrite renderCall missing");
        const todos = [
            { id: "1", content: "Plan", status: "pending" as const },
            { id: "2", content: "Build", status: "in_progress" as const },
            { id: "3", content: "Done", status: "completed" as const },
        ];
        expect(
            renderCall({ todos } as never, identityTheme, {
                toolCallId: "call-miss",
            } as never).render(80)[0],
        ).toContain("Todos — 2 active");
    });
    it("renders identically when cache and args already agree", () => {
        const tool = createTodowriteTool();
        const renderCall = tool.renderCall;
        if (!renderCall) throw new Error("todowrite renderCall missing");
        const todos = [
            { id: "1", content: "Plan", status: "pending" as const },
            { id: "2", content: "Done", status: "completed" as const },
        ];
        rememberTodowriteToolCallTodos("call-equal", todos);
        expect(
            renderCall({ todos } as never, identityTheme, {
                toolCallId: "call-equal",
            } as never).render(80),
        ).toEqual(
            renderCall({ todos } as never, identityTheme, {
                toolCallId: "call-equal-miss",
            } as never).render(80),
        );
    });
    it("uses cached todos for stale-empty results", () => {
        const tool = createTodowriteTool();
        const renderResult = tool.renderResult;
        if (!renderResult) throw new Error("todowrite renderResult missing");
        const todos = [
            { id: "1", content: "Work", status: "in_progress" as const },
            { id: "2", content: "Done", status: "completed" as const },
        ];
        rememberTodowriteToolCallTodos("call-stale-result", todos);
        const rendered = renderResult(
            {
                details: { todos: [] },
                content: [{ type: "text", text: "[]" }],
            },
            { expanded: false, isPartial: false },
            identityTheme,
            { toolCallId: "call-stale-result" } as never,
        )
            .render(120)
            .join("\n");
        expect(rendered).toContain("◐ #1 Work");
        expect(rendered).toContain("✓ #2 Done");
    });
    it("prefers parsed tool results over cached todos when both are present", () => {
        const tool = createTodowriteTool();
        const renderResult = tool.renderResult;
        if (!renderResult) throw new Error("todowrite renderResult missing");
        rememberTodowriteToolCallTodos("call-real-result", [
            { id: "stale", content: "Stale", status: "pending" },
        ]);
        const rendered = renderResult(
            {
                details: {
                    todos: [{ id: "fresh", content: "Fresh", status: "pending" }],
                },
                content: [{ type: "text", text: "[]" }],
            },
            { expanded: false, isPartial: false },
            identityTheme,
            { toolCallId: "call-real-result" } as never,
        )
            .render(120)
            .join("\n");
        expect(rendered).toContain("○ #fresh Fresh");
        expect(rendered).not.toContain("Stale");
    });
    // Rejects a copy of another extension's list, which nothing reads or clears where Eidnara's own list is off.
    it("caches another extension's list only where Eidnara's own list is on", () => {
        const { renderCall } = createTodowriteTool();
        if (!renderCall) throw new Error("todowrite renderCall missing");
        const todos = [{ id: "1", content: "Plan", status: "pending" }];
        const shown = [false, true].map((todowriteEnabled) => {
            const toolCallId = `call-theirs-${todowriteEnabled}`;
            const call = { sessionId: "ses-theirs", todos, todowriteEnabled, toolCallId };
            expect(capturePiTodowriteArgsIfCompatible(call)).toBe(true);
            return renderCall({}, identityTheme, { toolCallId } as never)
                .render(80)[0]
                ?.trim();
        });
        expect(shown).toEqual(["Todos — 0 active", "Todos — 1 active"]);
    });
    it("evicts the oldest cached tool-call todos after the cap", () => {
        const tool = createTodowriteTool();
        const renderCall = tool.renderCall;
        if (!renderCall) throw new Error("todowrite renderCall missing");
        for (let index = 1; index <= 51; index++) {
            rememberTodowriteToolCallTodos(`call-${index}`, [
                {
                    id: String(index),
                    content: `Task ${index}`,
                    status: "pending",
                },
            ]);
        }
        expect(
            renderCall({}, identityTheme, { toolCallId: "call-1" } as never).render(80)[0],
        ).toContain("Todos — 0 active");
        expect(
            renderCall({}, identityTheme, { toolCallId: "call-51" } as never).render(80)[0],
        ).toContain("Todos — 1 active");
    });
    it("renders a todo whose content carries line breaks as one row", () => {
        const tool = createTodowriteTool();
        const renderResult = tool.renderResult;
        if (!renderResult) throw new Error("todowrite renderResult missing");
        const lines = renderResult(
            {
                details: {
                    todos: [
                        { id: "m", content: "Line one\nLine two\r\n\tthree", status: "pending" },
                    ],
                },
            },
            { expanded: false, isPartial: false },
            identityTheme,
            {} as never,
        ).render(120);
        expect(lines).toEqual(["○ #m Line one Line two three"]);
    });
    it("caps result rows at 12 with a +N more tail", async () => {
        const tool = createTodowriteTool();
        const todos = Array.from({ length: 14 }, (_, index) => ({
            id: String(index + 1),
            content: `Task ${index + 1}`,
            status: "pending",
            priority: "medium",
        }));
        const result = await tool.execute(
            "call-2",
            { todos } as never,
            undefined,
            undefined,
            {} as never,
        );
        const renderResult = tool.renderResult;
        if (!renderResult) throw new Error("todowrite renderResult missing");
        const lines = renderResult(
            result,
            { expanded: false, isPartial: false },
            identityTheme,
            {} as never,
        ).render(120);
        expect(lines).toHaveLength(12);
        expect(lines[lines.length - 1]).toContain("+3 more");
        expect(lines.join("\n")).not.toContain("Task 12");
    });
});
describe("/todos command", () => {
    it("prints grouped todos from the shared in-memory snapshot", async () => {
        const commands = new Map<
            string,
            { handler: (args: string, ctx: ExtensionCommandContext) => Promise<void> }
        >();
        registerTodosCommand({
            registerCommand: (name, command) => commands.set(name, command),
        } as never);
        setTodoSnapshot("ses-command", [
            { id: "p", content: "Plan", status: "pending" },
            { id: "w", content: "Work", status: "in_progress" },
            { id: "d", content: "Done", status: "completed" },
        ]);
        const { ui, notifyCalls } = makeUi();
        await commands.get("todos")?.handler("", commandCtx("ses-command", ui));
        expect(notifyCalls).toHaveLength(1);
        const [text, level] = notifyCalls[0] as [string, string];
        expect(level).toBe("info");
        expect(text).toContain("1/3 completed · 1 in progress · 1 pending");
        expect(text).toContain("── Pending ──");
        expect(text).toContain("○ #p Plan");
        expect(text).toContain("── In Progress ──");
        expect(text).toContain("◐ #w Work");
        expect(text).toContain("── Completed ──");
        expect(text).toContain("✓ #d Done");
    });
    it("caps each /todos section with a +N more tail", async () => {
        const commands = new Map<
            string,
            { handler: (args: string, ctx: ExtensionCommandContext) => Promise<void> }
        >();
        registerTodosCommand({
            registerCommand: (name, command) => commands.set(name, command),
        } as never);
        setTodoSnapshot("ses-command-capped", [
            ...Array.from({ length: 14 }, (_, index) => ({
                id: `p${index + 1}`,
                content: `Pending ${index + 1}`,
                status: "pending" as const,
            })),
            { id: "d", content: "Done", status: "completed" },
        ]);
        const { ui, notifyCalls } = makeUi();
        await commands.get("todos")?.handler("", commandCtx("ses-command-capped", ui));
        expect(notifyCalls).toHaveLength(1);
        const [text, level] = notifyCalls[0] as [string, string];
        expect(level).toBe("info");
        expect(text).toContain("── Pending ──");
        expect(text).toContain("○ #p11 Pending 11");
        expect(text).toContain("  +3 more");
        expect(text).not.toContain("Pending 12");
        expect(text).toContain("── Completed ──");
        expect(text).toContain("✓ #d Done");
    });
    it("notifies when the session has no todos", async () => {
        const commands = new Map<
            string,
            { handler: (args: string, ctx: ExtensionCommandContext) => Promise<void> }
        >();
        registerTodosCommand({
            registerCommand: (name, command) => commands.set(name, command),
        } as never);
        const { ui, notifyCalls } = makeUi();
        await commands.get("todos")?.handler("", commandCtx("empty-session", ui));
        expect(notifyCalls).toEqual([["No todos yet.", "info"]]);
    });
});
describe("TodoOverlay lifecycle", () => {
    it("registers once and refreshes with requestRender", () => {
        setTodoSnapshot("ses-overlay", [{ id: "1", content: "Plan", status: "pending" }]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        expect(setWidgetCalls).toHaveLength(1);
        expect(setWidgetCalls[0][0]).toBe("eidnara-todos");
        expect(typeof setWidgetCalls[0][1]).toBe("function");
        expect(setWidgetCalls[0][2]).toEqual({ placement: "aboveEditor" });
        const tui = { requestRender: () => requestRenderCount++ };
        let requestRenderCount = 0;
        widgetFactory(setWidgetCalls[0])(tui, identityTheme);
        overlay.update("ses-overlay");
        expect(setWidgetCalls).toHaveLength(1);
        expect(requestRenderCount).toBe(1);
    });
    it("auto-hides on empty snapshots", () => {
        setTodoSnapshot("ses-overlay", [{ id: "1", content: "Plan", status: "pending" }]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        setTodoSnapshot("ses-overlay", []);
        overlay.update("ses-overlay");
        expect(setWidgetCalls).toHaveLength(2);
        expect(setWidgetCalls[1]).toEqual(["eidnara-todos", undefined]);
    });
    it("re-registers after widget invalidation", () => {
        setTodoSnapshot("ses-overlay", [{ id: "1", content: "Plan", status: "pending" }]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        const widget = widgetFactory(setWidgetCalls[0])(
            { requestRender: () => undefined },
            identityTheme,
        );
        widget.invalidate();
        overlay.update("ses-overlay");
        expect(setWidgetCalls).toHaveLength(2);
        expect(typeof setWidgetCalls[1][1]).toBe("function");
    });
    it("hides completed tasks from previous turns after showing them once", () => {
        setTodoSnapshot("ses-overlay", [{ id: "1", content: "Done", status: "completed" }]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        const widget = widgetFactory(setWidgetCalls[0])(
            { requestRender: () => undefined },
            identityTheme,
        );
        expect(widget.render(120).join("\n")).toContain("Done");
        overlay.hideCompletedTasksFromPreviousTurn();
        expect(setWidgetCalls[setWidgetCalls.length - 1]).toEqual(["eidnara-todos", undefined]);
        expect(widget.render(120)).toEqual([]);
    });
    it("renders the in-memory snapshot on session_start and clears on session switch", async () => {
        const tool = createTodowriteTool();
        const renderCall = tool.renderCall;
        if (!renderCall) throw new Error("todowrite renderCall missing");
        const handlers = new Map<string, (event: unknown, ctx: unknown) => Promise<void> | void>();
        rememberTodowriteToolCallTodos("call-session-switch", [
            { id: "cached", content: "Cached", status: "pending" },
        ]);
        registerTodoOverlay({
            on: (event, handler) => handlers.set(event, handler as never),
        } as never);
        setTodoSnapshot("ses-seeded", [
            { content: "Seeded", status: "pending", priority: "medium" },
        ]);
        const { ui, setWidgetCalls } = makeUi();
        const ctx = {
            hasUI: true,
            ui,
            sessionManager: { getSessionId: () => "ses-seeded" },
        };
        await handlers.get("session_start")?.({ type: "session_start" }, ctx);
        expect(getTodoSnapshot("ses-seeded").todos).toEqual([
            { content: "Seeded", status: "pending", priority: "medium" },
        ]);
        expect(setWidgetCalls).toHaveLength(1);
        await handlers.get("session_before_switch")?.({ type: "session_before_switch" }, ctx);
        expect(getTodoSnapshot("ses-seeded").todos).toEqual([]);
        expect(setWidgetCalls[setWidgetCalls.length - 1]).toEqual(["eidnara-todos", undefined]);
        expect(
            renderCall({}, identityTheme, {
                toolCallId: "call-session-switch",
            } as never).render(80)[0],
        ).toContain("Todos — 0 active");
    });
    it("hides completed tasks the row cap kept off screen along with the visible ones", () => {
        setTodoSnapshot("ses-overlay", [
            ...Array.from({ length: 13 }, (_, index) => ({
                id: `c${index + 1}`,
                content: `Done ${index + 1}`,
                status: "completed" as const,
            })),
            { id: "p", content: "Pending", status: "pending" },
        ]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        const widget = widgetFactory(setWidgetCalls[0])(
            { requestRender: () => undefined },
            identityTheme,
        );
        const firstTurn = widget.render(120);
        expect(firstTurn).toHaveLength(13); // header + 11 completed + tail
        expect(firstTurn[firstTurn.length - 1]).toContain("+3 more");
        expect(firstTurn.join("\n")).not.toContain("Done 12");
        overlay.hideCompletedTasksFromPreviousTurn();
        const nextTurn = widget.render(120);
        expect(nextTurn).toHaveLength(2); // header + the pending task
        expect(nextTurn.join("\n")).not.toContain("Done");
        expect(nextTurn[1]).toContain("○ #p Pending");
    });
    it("still shows a later completion when two tasks share an id", () => {
        setTodoSnapshot("ses-overlay", [
            { id: "x", content: "First", status: "completed" },
            { id: "x", content: "Second", status: "pending" },
        ]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        const widget = widgetFactory(setWidgetCalls[0])(
            { requestRender: () => undefined },
            identityTheme,
        );
        expect(widget.render(120).join("\n")).toContain("✓ #x First");
        overlay.hideCompletedTasksFromPreviousTurn();
        const afterHide = widget.render(120).join("\n");
        expect(afterHide).not.toContain("First");
        expect(afterHide).toContain("○ #x Second");
        setTodoSnapshot("ses-overlay", [
            { id: "x", content: "First", status: "completed" },
            { id: "x", content: "Second", status: "completed" },
        ]);
        overlay.update("ses-overlay");
        const afterSecondCompletes = widget.render(120).join("\n");
        expect(afterSecondCompletes).not.toContain("First");
        expect(afterSecondCompletes).toContain("✓ #x Second");
    });
    it("keeps a hidden completion hidden when a later task reuses its id", () => {
        setTodoSnapshot("ses-overlay", [
            { id: "x", content: "First", status: "completed" },
            { id: "y", content: "Other", status: "pending" },
        ]);
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        const widget = widgetFactory(setWidgetCalls[0])(
            { requestRender: () => undefined },
            identityTheme,
        );
        widget.render(120);
        overlay.hideCompletedTasksFromPreviousTurn();
        expect(widget.render(120).join("\n")).not.toContain("First");
        setTodoSnapshot("ses-overlay", [
            { id: "x", content: "First", status: "completed" },
            { id: "y", content: "Other", status: "pending" },
            { id: "x", content: "New duplicate", status: "pending" },
        ]);
        overlay.update("ses-overlay");
        const lines = widget.render(120);
        expect(lines.join("\n")).not.toContain("First");
        expect(lines.join("\n")).toContain("○ #y Other");
        expect(lines.join("\n")).toContain("○ #x New duplicate");
    });
    it("caps content rows with a +N more tail", () => {
        setTodoSnapshot(
            "ses-overlay",
            Array.from({ length: 14 }, (_, index) => ({
                id: String(index + 1),
                content: `Task ${index + 1}`,
                status: "pending",
            })),
        );
        const overlay = new TodoOverlay();
        const { ui, setWidgetCalls } = makeUi();
        overlay.setUICtx("ses-overlay", ui);
        overlay.update("ses-overlay");
        const widget = widgetFactory(setWidgetCalls[0])(
            { requestRender: () => undefined },
            identityTheme,
        );
        const lines = widget.render(120);
        expect(lines).toHaveLength(13); // header + 11 tasks + tail
        expect(lines[lines.length - 1]).toContain("+3 more");
    });
});
describe("the list of the branch the person stands on", () => {
    const NONE = "No todos yet.";
    const SEVEN_OF_TWELVE = [
        "7/12 completed · 5 pending",
        "── Pending ──",
        "  ○ Step 8",
        "  ○ Step 9",
        "  ○ Step 10",
        "  ○ Step 11",
        "  ○ Step 12",
        "── Completed ──",
        "  ✓ Step 1",
        "  ✓ Step 2",
        "  ✓ Step 3",
        "  ✓ Step 4",
        "  ✓ Step 5",
        "  ✓ Step 6",
        "  ✓ Step 7",
    ].join("\n");
    const WIDGET_OF_SEVEN = [
        "○ Todos — 7/12 completed · 5 pending",
        "├─ ✓ Step 1",
        "├─ ✓ Step 2",
        "├─ ✓ Step 3",
        "├─ ✓ Step 4",
        "├─ ✓ Step 5",
        "├─ ✓ Step 6",
        "├─ ✓ Step 7",
        "├─ ○ Step 8",
        "├─ ○ Step 9",
        "├─ ○ Step 10",
        "├─ ○ Step 11",
        "└─ ○ Step 12",
    ];
    let root: string;
    let harness: TestAgentSession | undefined;
    let restoreEnv: () => void;
    let cwd: ReturnType<typeof spyOn>;
    let daemon: ReturnType<typeof spyOn>;
    let shown: string[];
    /** The rows of the widget as Pi last drew it: when it is set, and when a new drawing is asked for. */
    let widget: string[];

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-pi-todos-"));
        restoreEnv = isolateEnv(["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV]);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        // The plugin reads the project's settings where Pi starts, which is not to be this checkout.
        mkdirSync(join(root, ".git"));
        cwd = spyOn(process, "cwd").mockReturnValue(root);
        daemon = spyOn(HostModuleTransport.prototype, "call").mockResolvedValue({
            state: "accepted",
        });
    });
    afterEach(async () => {
        await quit();
        daemon.mockRestore();
        cwd.mockRestore();
        restoreEnv();
        rmSync(root, { recursive: true, force: true });
    });

    const plan = (done: number, total: number) =>
        Array.from({ length: total }, (_, index) => ({
            content: `Step ${index + 1}`,
            status: index < done ? "completed" : "pending",
        }));
    const answerWith = (...lists: unknown[]) =>
        fauxAssistantMessage(
            lists.map((todos) => fauxToolCall("todowrite", { todos })),
            { stopReason: "toolUse" },
        );
    const done = fauxAssistantMessage("Done.");

    /** A session's file with a prompt ahead of each of `answers`. */
    function sessionOf(...answers: unknown[]): SessionManager {
        const manager = SessionManager.create(root, join(root, "sessions"));
        for (const answer of answers) {
            manager.appendMessage({ role: "user", content: "Go on.", timestamp: 1 });
            manager.appendMessage(answer as typeof done);
        }
        return manager;
    }
    const promptsOf = (manager: SessionManager) =>
        manager
            .getEntries()
            .filter((entry) => entry.type === "message" && entry.message.role === "user")
            .map((entry) => entry.id);

    async function quit(): Promise<void> {
        await harness?.dispose();
        harness = undefined;
        __test.clearPiEidnaraActive();
    }

    /**
     * Opens the file of `stored` with the plugin, as a new process of Pi does, and leaves the session before it. `left`
     * is the file of the session that Pi names as the one it came from.
     */
    async function start(
        stored: SessionManager,
        options: {
            reason?: SessionStartEvent["reason"];
            left?: string;
            overlay?: boolean;
            /** What the settings say of the list, in place of one that is on with `overlay`; `null` for nothing. */
            todowrite?: object | null;
            hasUi?: boolean;
            others?: ExtensionFactory[];
            /** With the plugin's own compaction, which stands only where the settings name a model for its summaries. */
            compaction?: boolean;
        } = {},
    ): Promise<TestAgentSession> {
        const { reason = "startup", left, overlay = true, hasUi = true, others = [] } = options;
        const { todowrite = { enabled: true, overlay } } = options;
        await quit();
        mkdirSync(join(root, "config", "eidnara"), { recursive: true });
        writeFileSync(
            join(root, "config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                ...(options.compaction
                    ? { history_summarizer: { model: "faux/auto" } }
                    : { compaction: { enabled: false } }),
                ...(todowrite && { todowrite }),
            }),
        );
        shown = [];
        widget = [];
        const ui = {
            notify: (message: string) => void shown.push(message),
            setWidget: (...call: unknown[]) => {
                widget = [];
                if (!call[1]) return;
                const draw = () => {
                    widget = component.render(80);
                };
                const component = widgetFactory(call)({ requestRender: draw }, identityTheme);
                draw();
            },
        };
        harness = await createTestAgentSession({
            cwd: root,
            extensionFactories: [...others, eidnaraPiExtension],
            tools: ["todowrite"],
            sessionManager: openSessionFile(stored.getSessionFile() as string, root),
            startEvent: { reason, ...(left ? { previousSessionFile: left } : {}) },
            ...(hasUi ? { ui } : {}),
        });
        return harness;
    }

    async function todos(): Promise<string | undefined> {
        await harness?.session.prompt("/todos");
        return shown.at(-1);
    }

    it("shows the newest list of a session that is started anew, with the overlay and the compaction on and off", async () => {
        const stored = sessionOf(answerWith(plan(1, 4)), answerWith(plan(7, 12)), done);
        const entries = stored.getEntries().map(({ type }) => type);
        const { sessionManager } = await start(stored);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        expect(widget).toEqual(WIDGET_OF_SEVEN);
        // Pi writes the thinking level of a session that it opens, and the fill writes nothing.
        expect(sessionManager.getEntries().map(({ type }) => type)).toEqual([
            ...entries,
            "thinking_level_change",
        ]);
        await start(stored, { overlay: false });
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        expect(widget).toEqual([]);
        const folding = await start(stored, { compaction: true });
        // The plugin has its tool for a reduction only where its compaction is on.
        expect(folding.session.extensionRunner.getToolDefinition("eidnara_reduce")).toBeDefined();
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        expect(widget).toEqual(WIDGET_OF_SEVEN);
    });

    // Rejects a list that is on by default, an overlay without the list, a list that comes without its overlay, and an
    // opening without the list that loses what the session's file holds.
    it("has no list where the settings do not turn it on, and the stored one with its overlay once they do", async () => {
        const stored = sessionOf(answerWith(plan(7, 12)), done);
        for (const todowrite of [null, {}, { overlay: true }]) {
            const { session } = await start(stored, { todowrite });
            const { extensionRunner } = session;
            expect(extensionRunner.getToolDefinition("todowrite")).toBeUndefined();
            expect(extensionRunner.getCommand("todos")).toBeUndefined();
            expect(widget).toEqual([]);
        }
        for (const [todowrite, drawn] of [
            [{ enabled: true }, WIDGET_OF_SEVEN],
            [{ enabled: true, overlay: false }, []],
        ] as const) {
            await start(stored, { todowrite });
            expect(await todos()).toBe(SEVEN_OF_TWELVE);
            expect(widget).toEqual([...drawn]);
        }
    });

    it("shows the newest list of the branch at a start for each other reason", async () => {
        const stored = sessionOf(done, answerWith(plan(1, 4)), answerWith(plan(7, 12)));
        const heard: SessionStartEvent[] = [];
        const listener: ExtensionFactory = (pi) => {
            pi.on("session_start", (event) => void heard.push(event));
        };
        const startedFor = async (reason: SessionStartEvent["reason"], left?: string) => {
            await start(stored, { reason, others: [listener], ...(left ? { left } : {}) });
            expect(heard.splice(0)).toEqual([
                { type: "session_start", reason, previousSessionFile: left },
            ]);
        };
        // At a start for `new`, `resume` and `fork` Pi names the session that it came from, where that one has a
        // file. Here it holds another list.
        const other = sessionOf(answerWith(plan(1, 4))).getSessionFile() as string;
        for (const [reason, left] of [
            ["new", undefined],
            ["new", other],
            ["resume", undefined],
            ["resume", other],
            ["reload", undefined],
        ] as const) {
            await startedFor(reason, left);
            expect(await todos()).toBe(SEVEN_OF_TWELVE);
            expect(widget).toEqual(WIDGET_OF_SEVEN);
        }
        const [, first] = promptsOf(stored);
        stored.createBranchedSession(stored.getLeafId() as string);
        await startedFor("fork");
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        expect(widget).toEqual(WIDGET_OF_SEVEN);
        const parent = stored.getSessionFile() as string;
        stored.createBranchedSession(first as string);
        for (const left of [undefined, parent]) {
            await startedFor("fork", left);
            expect(await todos()).toBe(NONE);
            expect(widget).toEqual([]);
        }
    });

    it.each([
        ["on", true],
        ["off", false],
    ])("follows a step back in the tree, with the overlay %s", async (_state, overlay) => {
        const { session, sessionManager, respond } = await start(sessionOf(done), { overlay });
        respond([answerWith(plan(7, 12)), done, answerWith(plan(8, 12)), done]);
        await session.prompt("Do the first seven.");
        await session.prompt("Do the eighth.");
        expect(await todos()).toStartWith("8/12 completed · 4 pending\n");
        const [, first, second] = promptsOf(sessionManager);
        const entries = sessionManager.getEntries();
        const calls = daemon.mock.calls.length;
        await session.navigateTree(second as string);
        expect(sessionManager.getEntries()).toEqual(entries);
        expect(daemon).toHaveBeenCalledTimes(calls);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        // The start of the second turn hid what the first one completed, on the branch that was left.
        expect(widget).toEqual(overlay ? WIDGET_OF_SEVEN : []);
        await session.navigateTree(first as string);
        expect(await todos()).toBe(NONE);
        expect(widget).toEqual([]);
    });

    it("shows the call that the live session ended on", async () => {
        // The tool refuses a list in which two tasks share an id.
        const sharedId = [
            { id: "a", content: "Plan", status: "in_progress" },
            { id: "a", content: "Build", status: "pending" },
        ];
        const sharedIdShown = [
            "0/2 completed · 1 in progress · 1 pending",
            "── Pending ──",
            "  ○ #a Build",
            "── In Progress ──",
            "  ◐ #a Plan",
        ].join("\n");
        for (const [lists, expected, isRefused] of [
            [[plan(1, 4), plan(7, 12)], SEVEN_OF_TWELVE, false],
            [[sharedId], sharedIdShown, true],
        ] as const) {
            const { session, sessionManager, respond } = await start(sessionOf(done));
            respond([answerWith(...lists)]);
            await session.prompt("Plan it.");
            const results = sessionManager
                .getBranch()
                .flatMap((entry) => (entry.type === "message" ? [entry.message] : []))
                .filter((message) => message.role === "toolResult");
            expect(results.map(({ isError }) => isError)).toEqual(lists.map(() => isRefused));
            expect(await todos()).toBe(expected);
            await start(sessionManager);
            expect(await todos()).toBe(expected);
        }
    });

    it("shows the last call of an answer that was stopped, of which the live session kept the first", async () => {
        const { session, sessionManager, respond } = await start(sessionOf(done));
        respond([{ ...answerWith(plan(1, 4), plan(7, 12)), stopReason: "aborted" }, done]);
        await session.prompt("Plan it.");
        // Pi starts no call of such an answer, so the live session has what the end of the answer took.
        expect(await todos()).toStartWith("1/4 completed · 3 pending\n");
        await session.prompt("Go on.");
        expect(await todos()).toStartWith("1/4 completed · 3 pending\n");
        await start(sessionManager);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
    });

    it("shows at a start the list of the branch that the file ends on, where one that was left holds a newer", async () => {
        const stored = sessionOf(answerWith(plan(7, 12)), answerWith(plan(8, 12)));
        // The person stepped back to the second prompt and went on from there.
        stored.branch(stored.getEntries()[1]?.id as string);
        stored.appendMessage({ role: "user", content: "Another way.", timestamp: 1 });
        stored.appendMessage(done);
        await start(stored);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
    });

    const foreign = [
        { content: "Another extension's task", status: "pending", priority: "urgent" },
    ];
    const seven = answerWith(plan(7, 12));
    it.each([
        ["no call", [done]],
        ["a call with an unknown priority", [answerWith(foreign)]],
        ["a call with a list of another shape", [answerWith(["a task"])]],
        ["a call that empties the list", [seven, answerWith([])]],
    ])("shows no list behind %s", async (_case, answers) => {
        await start(sessionOf(...answers));
        expect(await todos()).toBe(NONE);
        expect(widget).toEqual([]);
    });

    it.each([
        ["a later call that the capture does not take", [seven, answerWith(foreign)]],
        ["such a call in the same answer", [answerWith(plan(7, 12), foreign)]],
        [
            "a later call of another tool",
            [seven, fauxAssistantMessage([fauxToolCall("task_list", { todos: plan(1, 4) })])],
        ],
        ["an answer that an older file holds without content", [seven, { ...done, content: null }]],
        ["forty later answers without a call", [seven, ...Array.from({ length: 40 }, () => done)]],
        ["a failure of the answer that holds its call", [{ ...seven, stopReason: "error" }]],
    ])("shows the list behind %s", async (_case, answers) => {
        await start(sessionOf(...answers));
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        expect(widget).toEqual(WIDGET_OF_SEVEN);
    });

    // A later answer of each case is all that the compaction keeps, since Pi reads the blocks of the context itself.
    it.each([
        ["a list whose call it took out", [seven, done]],
        [
            "a list ahead of an answer with an empty block and a call without arguments",
            [
                seven,
                { ...done, content: [null, { type: "toolCall", id: "x", name: "todowrite" }] },
                done,
            ],
        ],
        [
            "a list ahead of an answer whose content is no list of blocks",
            [seven, { ...done, content: fauxToolCall("todowrite", { todos: plan(1, 4) }) }, done],
        ],
    ])("shows behind a compaction %s", async (_case, answers) => {
        const stored = sessionOf(...answers);
        stored.appendCompaction("Earlier work.", promptsOf(stored).at(-1) as string, 1);
        await start(stored);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
    });

    it("shows the list where another extension has the tool", async () => {
        const theirs: ExtensionFactory = (pi) =>
            pi.registerTool({
                name: "todowrite",
                label: "todo",
                description: "theirs",
                parameters: { type: "object", properties: {} } as never,
                execute: async () => ({ content: [], details: {} }),
            });
        const { session } = await start(sessionOf(seven), { others: [theirs] });
        const named = session.getAllTools().filter(({ name }) => name === "todowrite");
        expect(named.map(({ description }) => description)).toEqual(["theirs"]);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        expect(widget).toEqual(WIDGET_OF_SEVEN);
    });

    it("fills the view and draws no widget in a session without an interface", async () => {
        const { session, sessionManager } = await start(sessionOf(done), { hasUi: false });
        const { hasUI, ui } = session.extensionRunner.createContext();
        expect(hasUI).toBe(false);
        const setWidget = spyOn(ui, "setWidget");
        try {
            sessionManager.appendMessage(answerWith(plan(1, 4)));
            await session.extensionRunner.emit({ type: "session_start", reason: "reload" });
            expect(getTodoSnapshot(sessionManager.getSessionId()).todos).toEqual([
                { content: "Step 1", status: "completed" },
                { content: "Step 2", status: "pending" },
                { content: "Step 3", status: "pending" },
                { content: "Step 4", status: "pending" },
            ]);
            expect(setWidget).not.toHaveBeenCalled();
        } finally {
            setWidget.mockRestore();
        }
    });

    it("empties the view at a shutdown and ahead of a switch, with the overlay off", async () => {
        const stored = sessionOf(seven);
        const { sessionManager } = await start(stored, { overlay: false });
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        await quit();
        expect(getTodoSnapshot(sessionManager.getSessionId()).todos).toEqual([]);
        const { session } = await start(stored, { overlay: false });
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        await session.extensionRunner.emit({ type: "session_before_switch", reason: "new" });
        expect(await todos()).toBe(NONE);
    });

    it("shows a control character or a line break of a task as text, in each place", async () => {
        const task = {
            id: "a\u0007b\nc",
            content: "Draw\u001b[2J it\u0007 \u007f\u009b\nagain ❤️ 👩‍💻",
            status: "pending",
        };
        const shownTask = "○ #a\\u0007b c Draw\\u001b[2J it\\u0007 \\u007f\\u009b again ❤️ 👩‍💻";
        const { session, respond } = await start(sessionOf(answerWith([task])));
        const command = ["0/1 completed · 1 pending", "── Pending ──", `  ${shownTask}`].join("\n");
        const rows = ["○ Todos — 0/1 completed · 1 pending", `└─ ${shownTask}`];
        expect(await todos()).toBe(command);
        expect(widget).toEqual(rows);
        respond([answerWith([]), answerWith([task])]);
        await session.prompt("Write it anew.");
        expect(await todos()).toBe(command);
        expect(widget).toEqual(rows);
        // The theme's own codes stay as they are.
        const dim = {
            ...identityTheme,
            fg: (_: string, text: string) => `\u001b[2m${text}\u001b[22m`,
        };
        const transcript = renderTodowriteResult({ details: { todos: [task] } }, dim as never);
        const [row] = transcript.render(200);
        expect(row).toStartWith("\u001b[2m○\u001b[22m \u001b[2m#a");
        expect(row?.replaceAll("\u001b[2m", "").replaceAll("\u001b[22m", "")).toBe(shownTask);
    });

    it("logs a branch that cannot be read and keeps the list", async () => {
        const { session, sessionManager } = await start(sessionOf(seven, answerWith(plan(8, 12))));
        await session.navigateTree(promptsOf(sessionManager)[1] as string);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
        const failed = new Error("unreadable branch");
        const thrown: unknown[] = [];
        session.extensionRunner.onError((error) => thrown.push(error));
        const read = spyOn(sessionManager, "getBranch").mockImplementationOnce(() => {
            throw failed;
        });
        const logged = spyOn(sessionLog, "warn");
        try {
            await session.extensionRunner.emit({
                type: "session_tree",
                newLeafId: null,
                oldLeafId: null,
            });
            expect(logged.mock.calls.filter((call) => call.includes(failed))).toHaveLength(1);
        } finally {
            read.mockRestore();
            logged.mockRestore();
        }
        expect(thrown).toEqual([]);
        expect(await todos()).toBe(SEVEN_OF_TWELVE);
    });
});
