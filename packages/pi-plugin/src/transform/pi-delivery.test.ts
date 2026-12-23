import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fauxAssistantMessage } from "@earendil-works/pi-ai/compat";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { defaultTransformCaptureAdmission } from "@eidnara/opencode/hooks/context/transform-capture";
import { HALF_CAP_BLOCKS } from "@eidnara/opencode/hooks/context/window-cap";
import { KERNEL_UNSUPPORTED_NOTICE } from "@eidnara/opencode/shared/host-lifecycle/start-notice";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import { createCountingPi, textOf, userMessage } from "../__tests__/test-utils";
import eidnaraPiExtension, { __test, showPendingStartNotices } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";

type Json = Record<string, unknown>;
type Row = { id: string; message: Json };

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;

const CHAIN = { history_summarizer: { model: "fixture/deterministic" } };
const COMPACTION_OFF_MODES: [string, Json][] = [
    ["an empty summarizer chain", {}],
    ["compaction.enabled false", { ...CHAIN, compaction: { enabled: false } }],
];
const M0 =
    "<session-history></session-history>\n\n<project-memory>\nmem-1: Deliver it.\n</project-memory>";
const M1 = "(no new content since last materialization)";
const PI_SETTINGS = { compaction: { enabled: false, keepRecentTokens: 1 } };

function writeUserConfig(config: Json): void {
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(config));
}

function unresolvedProject(): string {
    const project = join(root, "unresolved");
    mkdirSync(join(project, ".eidnara"), { recursive: true });
    writeFileSync(join(project, ".eidnara", "eidnara.jsonc"), "{ not json");
    return project;
}

beforeEach(() => {
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-delivery-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
    __setProjectIdentityTestHooks({});
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    rmSync(root, { recursive: true, force: true });
});

function rowsOf(body: Json): Row[] {
    return body.native_messages as Row[];
}

function additive(body: Json, boundary: Json | null = null, m0 = M0): Json {
    const synthetic = (id: string, text: string) => ({
        id: `eidnara:synthetic:${id}`,
        message: { role: "user", content: [{ type: "text", text }], timestamp: 0 },
    });
    return {
        status: "ok",
        action: "HARD",
        boundary,
        base_revision: body.base_revision,
        output_revision: `out-${String(body.base_revision)}`,
        operations: [
            { op: "insert", values: [synthetic("m0", m0), synthetic("m1", M1)] },
            { op: "keep", source: "input", start: 0, count: rowsOf(body).length },
        ],
    };
}

function keepWindow(body: Json): Json {
    return {
        status: "ok",
        action: "SOFT",
        boundary: null,
        base_revision: body.base_revision,
        output_revision: `out-${String(body.base_revision)}`,
        operations: [{ op: "keep", source: "input", start: 0, count: rowsOf(body).length }],
    };
}

function daemon(transform: (body: Json) => unknown) {
    const transforms: Json[] = [];
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        const body = input.body as Json;
        if (input.method === "transform.boundary") return { anchors: [] };
        if (input.method === "transform") {
            transforms.push(body);
            return transform(body);
        }
        return { state: "accepted" };
    });
    return { call, transforms };
}

async function disposeHarness(): Promise<void> {
    await harness?.dispose();
    harness = undefined;
    __test.clearPiEidnaraActive();
}

function served(request: { messages: unknown[] } | undefined): string[] {
    return (request?.messages ?? []).map((message) => textOf(message as never));
}

function messageEntryIds(h: TestAgentSession): string[] {
    return h.sessionManager
        .getEntries()
        .filter((entry) => entry.type === "message" && entry.message.role !== "system")
        .map((entry) => entry.id);
}

function compactions(h: TestAgentSession) {
    return h.sessionManager.getEntries().filter((entry) => entry.type === "compaction");
}

function noSyntheticRow(body: Json): boolean {
    return rowsOf(body).every((row) => !row.id.startsWith("eidnara:synthetic:"));
}

function daemonError(code: string): () => never {
    return () => {
        throw Object.assign(new Error(`transform refused: ${code}`), { code });
    };
}

function preloaded(cwd: string, rows: number, compacted = false): SessionManager {
    const manager = SessionManager.inMemory(cwd);
    const ids: string[] = [];
    for (let n = 0; n < rows; n += 1)
        ids.push(manager.appendMessage(userMessage(`row ${n}`, 1_000 + n)));
    if (compacted && ids[0]) manager.appendCompaction("pi summary", ids[0], 100);
    return manager;
}

const TAGGED = "\u00a73\u00a7 tagged answer";

async function taggedTurns(config: Json) {
    writeUserConfig(config);
    const { call, transforms } = daemon((body) =>
        additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 }),
    );
    harness = await createTestAgentSession({
        cwd: root,
        extensionFactories: [eidnaraPiExtension],
        settings: PI_SETTINGS,
    });
    for (const turn of [1, 2, 3]) {
        harness.respond([fauxAssistantMessage(TAGGED)]);
        await harness.session.prompt(`turn ${turn} ${"x".repeat(400)}`);
        await Bun.sleep(20);
    }
    return { h: harness, call, transforms };
}

/** Four-character faux deltas, behind 0 to 3 spaces, cut every tag at every offset across the four turns. */
async function streamedTurns(
    config: Json,
    answer = STREAMED,
    pads = [0, 1, 2, 3],
    serve: (body: Json) => Json = (body) =>
        additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 }),
    cwd = root,
    tokensPerSecond?: number,
) {
    writeUserConfig(config);
    const { call } = daemon(serve);
    harness = await createTestAgentSession({
        cwd,
        extensionFactories: [
            eidnaraPiExtension,
            (pi: Parameters<typeof eidnaraPiExtension>[0]) =>
                pi.on("message_update", async () => {
                    await Promise.resolve();
                    await Promise.resolve();
                }),
        ],
        settings: PI_SETTINGS,
        tokenSize: { min: 1, max: 1 },
        ...(tokensPerSecond ? { tokensPerSecond } : {}),
    });
    const updates: string[] = [];
    const unsubscribe = harness.session.subscribe((event) => {
        if (event.type === "message_update") updates.push(JSON.stringify(event));
    });
    try {
        for (const pad of pads) {
            harness.respond([fauxAssistantMessage(`${" ".repeat(pad)}${answer}`)]);
            await harness.session.prompt(`turn ${pad} ${"x".repeat(400)}`);
            await Bun.sleep(20);
        }
    } finally {
        unsubscribe();
        call.mockRestore();
    }
    return { h: harness, updates };
}

const STREAMED =
    "\u00a73\u00a7 The fix \u00a712\u00a7 is in \u00a74567\u00a7 parser.rs, see \u00a7 4.";
const SHOWN = "The fix  is in  parser.rs, see \u00a7 4.";

function assistantTexts(h: TestAgentSession): string[] {
    return h.sessionManager
        .getEntries()
        .filter((entry) => entry.type === "message" && entry.message.role === "assistant")
        .map((entry) => textOf((entry as { message: never }).message));
}

describe("Pi context handler in compaction-off mode", () => {
    it.each(
        COMPACTION_OFF_MODES,
    )("serves m0, m1, then every Pi message on each context event under %s", async (_, config) => {
        writeUserConfig(config);
        const { call, transforms } = daemon((body) => additive(body));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            for (const turn of ["first", "second", "third"]) await harness.session.prompt(turn);

            expect(transforms).toHaveLength(3);
            expect(harness.requests).toHaveLength(3);
            transforms.forEach((sent, turn) => {
                expect(sent.serializer_profile).toBe("pi");
                expect(sent.tool_present).toBe(false);
                expect(sent.todo_tool_present).toBe(true);
                expect(noSyntheticRow(sent)).toBe(true);
                const request = harness?.requests[turn];
                expect(served(request).slice(0, 2)).toEqual([M0, M1]);
                expect(request?.messages.slice(2)).toEqual(rowsOf(sent).map((row) => row.message));
            });
            expect(rowsOf(transforms[2] ?? {}).map((row) => row.id)).toEqual(
                messageEntryIds(harness).slice(0, 5),
            );
        } finally {
            call.mockRestore();
        }
    });

    it.each(
        COMPACTION_OFF_MODES,
    )("submits no pass for a home-directory session without allow_home_project under %s", async (_, config) => {
        writeUserConfig(config);
        __setProjectIdentityTestHooks({ homeDirectory: () => root });
        const { call, transforms } = daemon((body) => additive(body));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            for (const turn of ["first", "second"]) await harness.session.prompt(turn);

            expect(transforms).toHaveLength(0);
            expect(served(harness.requests[0])).toEqual(["first"]);
            expect(served(harness.requests[1])).toEqual(["first", "ok", "second"]);
        } finally {
            call.mockRestore();
        }
    });

    it("sends the working directory only for a session with a project identity", async () => {
        const firstPass = async (): Promise<Json> => {
            const { call, transforms } = daemon(keepWindow);
            try {
                harness = await createTestAgentSession({
                    cwd: root,
                    extensionFactories: [eidnaraPiExtension],
                });
                await harness.session.prompt("question");
                return transforms[0] ?? {};
            } finally {
                call.mockRestore();
                await disposeHarness();
            }
        };
        // A folding configuration submits its passes for a home-directory session too.
        writeUserConfig(CHAIN);
        expect((await firstPass()).working_directory).toBe("");
        __setProjectIdentityTestHooks({ homeDirectory: () => root });
        const home = await firstPass();
        expect(home.serializer_profile).toBe("pi");
        expect("working_directory" in home).toBe(false);
    });

    it("carries the same pass fields for sessions the daemon binds differently", async () => {
        const firstPass = async (cwd: string): Promise<Json> => {
            const { call, transforms } = daemon(keepWindow);
            try {
                harness = await createTestAgentSession({
                    cwd,
                    extensionFactories: [eidnaraPiExtension],
                });
                await harness.session.prompt("question");
                return transforms[0] ?? {};
            } finally {
                call.mockRestore();
                await disposeHarness();
            }
        };
        const unresolved = unresolvedProject();

        writeUserConfig(CHAIN);
        const foldingProject = await firstPass(root);
        const withdrawnProject = await firstPass(unresolved);
        writeUserConfig({});
        const compactionOff = await firstPass(root);

        const perSession = new Set([
            "session_id",
            "base_revision",
            "native_messages",
            "request_observed_at_ms",
            "system_prompt_hash",
            "render_config",
            "tool_present",
        ]);
        const shared = (sent: Json) =>
            Object.fromEntries(Object.entries(sent).filter(([key]) => !perSession.has(key)));
        expect(Object.keys(withdrawnProject).sort()).toEqual(Object.keys(foldingProject).sort());
        expect(Object.keys(compactionOff).sort()).toEqual(Object.keys(foldingProject).sort());
        expect(shared(withdrawnProject)).toEqual(shared(foldingProject));
        expect(shared(compactionOff)).toEqual(shared(foldingProject));
        const capabilities = (sent: Json) => [sent.tool_present, sent.todo_tool_present];
        expect(capabilities(foldingProject)).toEqual([true, true]);
        expect(capabilities(withdrawnProject)).toEqual([true, true]);
        expect(capabilities(compactionOff)).toEqual([false, true]);
    });

    it.each([
        ["runs ahead of Pi's handlers", undefined],
        ["keeps pace with Pi's handlers", 2_000],
    ])("streams a compaction-on answer without its tags wherever a delta cuts one when the provider %s", async (_pace, tokensPerSecond) => {
        const { h, updates } = await streamedTurns(
            CHAIN,
            STREAMED,
            [0, 1, 2, 3],
            undefined,
            root,
            tokensPerSecond,
        );
        expect(updates.length).toBeGreaterThan(STREAMED.length);
        for (const update of updates) expect(update).not.toMatch(/\u00a7\d/u);
        for (const update of updates) {
            const { message } = JSON.parse(update) as {
                message: { content: { type: string; text?: string }[] };
            };
            for (const part of message.content) {
                if (part.type === "text") expect(SHOWN.startsWith(part.text ?? "")).toBe(true);
            }
        }
        if (tokensPerSecond !== undefined) {
            let joined = "";
            for (const update of updates) {
                const { message, assistantMessageEvent: event } = JSON.parse(update) as {
                    message: { content: { text?: string }[] };
                    assistantMessageEvent: { type: string; contentIndex: number; delta?: string };
                };
                if (event.type === "text_start") joined = "";
                if (event.type !== "text_delta") continue;
                joined += event.delta ?? "";
                expect(message.content[event.contentIndex]?.text).toBe(joined);
            }
        }
        const ends = updates
            .map(
                (update) =>
                    JSON.parse(update) as {
                        assistantMessageEvent: { type: string; content?: string };
                    },
            )
            .filter((update) => update.assistantMessageEvent.type === "text_end")
            .map((update) => update.assistantMessageEvent.content);
        expect(ends).toEqual([SHOWN, SHOWN, SHOWN, SHOWN]);
        const deltas = updates
            .map(
                (update) =>
                    JSON.parse(update) as {
                        assistantMessageEvent: { type: string; delta?: string };
                    },
            )
            .filter((update) => update.assistantMessageEvent.type === "text_delta")
            .map((update) => update.assistantMessageEvent.delta)
            .join("");
        expect(deltas).toBe(SHOWN.repeat(4));
        expect(assistantTexts(h)).toEqual([SHOWN, SHOWN, SHOWN, SHOWN]);
    });

    it("streams a mid-answer tag to no listener while a later handler awaits", async () => {
        const answer =
            "Hello there my friend, the answer is \u00a712\u00a7 right here, see \u00a7 4.";
        const { updates } = await streamedTurns(CHAIN, answer, [0]);
        expect(updates.length).toBeGreaterThan(answer.length / 4);
        for (const update of updates) expect(update).not.toMatch(/\u00a7\d/u);
    });

    it("holds a whole assistant message's trailing tag prefix from message_start to message_end", async () => {
        await streamedTurns(CHAIN, "warm-up answer", [0]);
        const message = {
            role: "assistant",
            content: [
                {
                    type: "text",
                    text: "\u00a71\u00a7 hi, see \u00a7 4 and \u00a7\u00a71\u00a72\u00a7 \u00a742",
                },
            ],
        };
        await harness?.session.extensionRunner?.emit({ type: "message_start", message } as never);
        const shown = "hi, see \u00a7 4 and \u00a72\u00a7 ";
        expect(message.content[0]?.text).toBe(shown);
        await harness?.session.extensionRunner?.emit({ type: "message_end", message } as never);
        expect(message.content[0]?.text).toBe(`${shown}\u00a742`);
    });

    it("streams and saves an answer as written once the daemon serves under native authority", async () => {
        let passes = 0;
        const serve = (body: Json) => {
            passes += 1;
            const served = additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 });
            return passes === 1
                ? { ...served, history_summarizer: { fired: false } }
                : { ...served, history_summarizer: { no_fire: "native_authority" } };
        };
        const { h, updates } = await streamedTurns(CHAIN, STREAMED, [0, 1], serve);
        expect(passes).toBe(2);
        expect(assistantTexts(h)).toEqual([SHOWN, ` ${STREAMED}`]);
        expect(updates.some((update) => update.includes("\u00a712\u00a7"))).toBe(true);
    });

    it("strips a tagged answer in a project whose configuration the daemon does not admit", async () => {
        const serve = (body: Json) => ({
            ...additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 }),
            history_summarizer: { fired: false },
        });
        const { updates } = await streamedTurns(CHAIN, STREAMED, [0], serve, unresolvedProject());
        for (const update of updates) expect(update).not.toMatch(/\u00a7\d/u);
    });

    it("streams a compaction-off answer as the provider sent it", async () => {
        const { updates } = await streamedTurns({});
        expect(updates.some((update) => update.includes("\u00a712\u00a7"))).toBe(true);
    });

    it("evicts and strips assistant tags in a compaction-on process", async () => {
        const { h, call } = await taggedTurns(CHAIN);
        try {
            expect(compactions(h).length).toBeGreaterThan(0);
            expect(assistantTexts(h)).toEqual(["tagged answer", "tagged answer", "tagged answer"]);
        } finally {
            call.mockRestore();
        }
    });

    it("leaves compaction, eviction, and assistant tags to Pi after additive passes", async () => {
        const { h, call, transforms } = await taggedTurns({});
        try {
            expect(compactions(h)).toHaveLength(0);
            expect(assistantTexts(h)).toEqual([TAGGED, TAGGED, TAGGED]);
            expect(h.session.getAllTools().map((tool) => tool.name)).not.toContain(
                "eidnara_reduce",
            );

            const outcome = await h.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("compacted");
            const [native] = compactions(h);
            expect(native).toMatchObject({ fromHook: false });
            await h.session.prompt("after compaction");

            const rows = rowsOf(transforms.at(-1) ?? {});
            expect(rows[0]?.id).toBe(`eidnara:compactionSummary:${native?.id}`);
            expect(rows.slice(1).map((row) => row.message)).toEqual(
                h.session.messages.filter((message) => message.role !== "system").slice(1, -1),
            );
            const request = h.requests.at(-1);
            expect(served(request).slice(0, 2)).toEqual([M0, M1]);
            expect(served(request)[2]).toContain(
                (native as { summary: string } | undefined)?.summary ?? "",
            );
            expect(transforms.every(noSyntheticRow)).toBe(true);
        } finally {
            call.mockRestore();
        }
    });

    it("schedules no eviction in a compaction-off process whose session runs in a folding project", async () => {
        const bootDir = process.cwd();
        process.chdir(unresolvedProject());
        try {
            const { h, call, transforms } = await taggedTurns(CHAIN);
            try {
                expect(transforms.every((sent) => sent.tool_present === false)).toBe(true);
                expect(compactions(h)).toHaveLength(0);
                expect(assistantTexts(h)).toEqual([TAGGED, TAGGED, TAGGED]);
            } finally {
                call.mockRestore();
            }
        } finally {
            process.chdir(bootDir);
        }
    });

    it.each([
        ["", false],
        [" behind Pi's compaction summary", true],
    ])("submits the whole array past half the cap%s while the project withdraws fold authority", async (_, compacted) => {
        const unresolved = unresolvedProject();
        const preloadedRows = HALF_CAP_BLOCKS;
        const lead = compacted ? 1 : 0;
        const passes = async (config: Json, cwd: string): Promise<Row[][]> => {
            writeUserConfig(config);
            const { call, transforms } = daemon(keepWindow);
            try {
                harness = await createTestAgentSession({
                    cwd,
                    extensionFactories: [eidnaraPiExtension],
                    sessionManager: preloaded(cwd, preloadedRows, compacted),
                });
                await harness.session.prompt("now");
                await harness.session.prompt("again");
                return transforms.map(rowsOf);
            } finally {
                call.mockRestore();
                await disposeHarness();
            }
        };
        const leadsWithSummary = (rows: Row[] | undefined) =>
            rows?.[0]?.id.startsWith("eidnara:compactionSummary:") === true;

        const wholeArrays = [lead + preloadedRows + 1, lead + preloadedRows + 3];
        for (const [arm, config, cwd] of [
            ["compaction-off", {}, root],
            ["an unresolved project in a compaction-on process", CHAIN, unresolved],
        ] as const) {
            const sent = await passes(config, cwd);
            expect(
                sent.map((rows) => rows.length),
                arm,
            ).toEqual(wholeArrays);
            expect(sent.every(leadsWithSummary), arm).toBe(compacted);
            expect(sent[0]?.[lead]?.message.content, arm).toBe("row 0");
        }

        const folding = await passes(CHAIN, root);
        expect(folding[0]).toHaveLength(HALF_CAP_BLOCKS);
        expect(folding.every(leadsWithSummary)).toBe(compacted);
        expect(folding[0]?.[lead]?.message.content).toBe(`row ${1 + lead}`);
        expect(folding[1]?.[lead]?.id).toBe(folding[0]?.[lead]?.id ?? "");
        expect(folding[1]).toHaveLength(HALF_CAP_BLOCKS + 2);
    });

    it("submits the whole array after the daemon serves a cold suffix under native authority", async () => {
        writeUserConfig(CHAIN);
        const preloadedRows = HALF_CAP_BLOCKS;
        const { call, transforms } = daemon((body) => ({
            ...keepWindow(body),
            history_summarizer: {
                fired: false,
                state: "disabled",
                reason: "native_authority; fold authority pending eidnara: another binding is open on this session",
                no_fire: "native_authority",
            },
        }));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                sessionManager: preloaded(root, preloadedRows),
            });
            await harness.session.prompt("now");
            await harness.session.prompt("again");

            const sent = transforms.map(rowsOf);
            expect(sent.map((rows) => rows.length)).toEqual([HALF_CAP_BLOCKS, preloadedRows + 3]);
            expect(sent[1]?.[0]?.message.content).toBe("row 0");
            const first = harness.requests[0];
            expect(first?.messages).toHaveLength(preloadedRows + 1);
            expect(textOf(first?.messages[0] as never)).toBe("row 0");
        } finally {
            call.mockRestore();
        }
    });

    it("queues one notice once a pass is served without memory for a refused Kernel store", async () => {
        writeUserConfig(CHAIN);
        let state = "unavailable:store_starting";
        let recipe: Json = {};
        const { call } = daemon((body) => ({
            ...keepWindow(body),
            project_memory: { kind: "withheld", state },
            ...recipe,
        }));
        const shown = (): string[] => {
            const notices: string[] = [];
            const ui = { notify: (notice: string) => notices.push(notice) };
            showPendingStartNotices({ hasUI: true, ui } as never);
            return notices.filter((notice) => notice === KERNEL_UNSUPPORTED_NOTICE);
        };
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("the store is still opening");
            expect(shown()).toEqual([]);

            state = "unavailable:store_unsupported";
            recipe = { base_revision: "another-array" };
            await harness.session.prompt("an answer that is not applied");
            expect(shown()).toEqual([]);

            recipe = {};
            await harness.session.prompt("the store is refused");
            await harness.session.prompt("and stays so");
            const replaced = {
                notify: () => {
                    throw new Error("this context was replaced");
                },
            };
            // A screen that fails keeps the notice for the next one and stops no hook.
            showPendingStartNotices({ hasUI: true, ui: replaced } as never);
            expect(shown()).toEqual([KERNEL_UNSUPPORTED_NOTICE]);
            expect(shown()).toEqual([]);
        } finally {
            call.mockRestore();
        }
    });

    it("submits passes when the boot project's configuration is unresolved", async () => {
        writeUserConfig(CHAIN);
        const unresolved = unresolvedProject();
        const bootDir = process.cwd();
        const { call, transforms } = daemon(keepWindow);
        try {
            process.chdir(unresolved);
            harness = await createTestAgentSession({
                cwd: unresolved,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
            });
            for (const turn of [1, 2, 3])
                await harness.session.prompt(`turn ${turn} ${"x".repeat(400)}`);
            expect(transforms).toHaveLength(3);
            expect(transforms.every((sent) => sent.tool_present === false)).toBe(true);
            const outcome = await harness.session.compact().then(
                () => "compacted",
                (error: Error) => error.message,
            );
            expect(outcome).toBe("compacted");
        } finally {
            process.chdir(bootDir);
            call.mockRestore();
        }
    });

    it.each([
        ["invalid_params", daemonError("invalid_params"), 200_000],
        ["queue_full", daemonError("queue_full"), 200_000],
        [
            "an invocation budget refusal",
            (body: Json) => additive(body, null, "m".repeat(400_000)),
            16_000,
        ],
    ] as const)("leaves Pi's array unchanged when %s declines the pass", async (_, decline, contextWindow) => {
        writeUserConfig({});
        let failing = true;
        const { call, transforms } = daemon((body) => (failing ? decline(body) : additive(body)));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow,
            });
            await harness.session.prompt("first");
            failing = false;
            await harness.session.prompt("second");
            failing = true;
            await harness.session.prompt("third");

            expect(transforms).toHaveLength(3);
            expect(served(harness.requests[0])).toEqual(["first"]);
            expect(served(harness.requests[1])).toEqual([M0, M1, "first", "ok", "second"]);
            expect(served(harness.requests[2])).toEqual(["first", "ok", "second", "ok", "third"]);
        } finally {
            call.mockRestore();
        }
    });

    it("leaves Pi's array unchanged when the capture admission refuses a pass", async () => {
        writeUserConfig({});
        const { call, transforms } = daemon((body) => additive(body));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            const h = harness;
            const refused = async (prompt: string) => {
                const held = defaultTransformCaptureAdmission.admit(
                    h.sessionManager.getSessionId(),
                );
                if (!("lease" in held)) throw new Error("the session's pass lease is free");
                try {
                    await h.session.prompt(prompt);
                } finally {
                    held.lease.release();
                }
            };
            await refused("first");
            await h.session.prompt("second");
            await refused("third");

            expect(transforms).toHaveLength(1);
            expect(served(h.requests[0])).toEqual(["first"]);
            expect(served(h.requests[1])).toEqual([M0, M1, "first", "ok", "second"]);
            expect(served(h.requests[2])).toEqual(["first", "ok", "second", "ok", "third"]);
        } finally {
            call.mockRestore();
        }
    });
});

describe("Pi tag strips at the edges of a message", () => {
    it("hands message_start listeners no part of a tag the provider has begun", async () => {
        writeUserConfig(CHAIN);
        const { call } = daemon((body) =>
            additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 }),
        );
        // pi-ai's Anthropic adapter pushes `start` with its live output message and appends each
        // block and delta to that message, so a handler that awaits sees text at message_start.
        const sse = (events: Json[]) =>
            events
                .map((event) => `event: ${String(event.type)}\ndata: ${JSON.stringify(event)}\n\n`)
                .join("");
        const textDelta = (text: string) => ({
            type: "content_block_delta",
            index: 0,
            delta: { type: "text_delta", text },
        });
        const head = sse([
            {
                type: "message_start",
                message: {
                    id: "msg_1",
                    type: "message",
                    role: "assistant",
                    content: [],
                    model: "claude-test",
                    usage: { input_tokens: 1, output_tokens: 0 },
                },
            },
            { type: "content_block_start", index: 0, content_block: { type: "text", text: "" } },
            textDelta("\u00a723"),
        ]);
        const tail = sse([
            textDelta("0\u00a7 I reran the suite, see \u00a7 4."),
            { type: "content_block_stop", index: 0 },
            {
                type: "message_delta",
                delta: { stop_reason: "end_turn" },
                usage: { output_tokens: 5 },
            },
            { type: "message_stop" },
        ]);
        const started = Promise.withResolvers<void>();
        const server = Bun.serve({
            port: 0,
            hostname: "127.0.0.1",
            fetch: () =>
                new Response(
                    new ReadableStream({
                        async start(controller) {
                            const encoder = new TextEncoder();
                            controller.enqueue(encoder.encode(head));
                            await started.promise;
                            controller.enqueue(encoder.encode(tail));
                            controller.close();
                        },
                    }),
                    { headers: { "content-type": "text/event-stream" } },
                ),
        });
        const live: string[] = [];
        const events: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [
                    (pi: Parameters<typeof eidnaraPiExtension>[0]) =>
                        pi.on("message_start", async (event) => {
                            if (event.message.role !== "assistant") return;
                            const content = event.message.content as { text?: string }[];
                            for (let wait = 0; wait < 2_000 && !content[0]?.text; wait += 1)
                                await Bun.sleep(1);
                            live.push(content[0]?.text ?? "");
                        }),
                    eidnaraPiExtension,
                ],
                settings: PI_SETTINGS,
            });
            await harness.modelRuntime.setRuntimeApiKey("anthropic", "test-key");
            await harness.session.setModel({
                id: "claude-test",
                name: "claude-test",
                api: "anthropic-messages",
                provider: "anthropic",
                baseUrl: `http://127.0.0.1:${server.port}`,
                reasoning: false,
                input: ["text"],
                cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
                contextWindow: 200_000,
                maxTokens: 8_192,
            } as never);
            const unsubscribe = harness.session.subscribe((event) => {
                if (event.type !== "message_start" && event.type !== "message_update") return;
                if (event.message.role !== "assistant") return;
                events.push(JSON.stringify(event));
                if (event.type === "message_start") started.resolve();
            });
            await harness.session.prompt(`turn ${"x".repeat(400)}`);
            unsubscribe();
        } finally {
            started.resolve();
            call.mockRestore();
            await server.stop(true);
        }
        const shown = "I reran the suite, see \u00a7 4.";
        expect(live).toEqual(["\u00a723"]);
        for (const event of events) expect(event).not.toMatch(/\u00a7\d/u);
        const seen = events.map(
            (event) =>
                JSON.parse(event) as {
                    type: string;
                    message: { content: { text?: string }[] };
                    assistantMessageEvent?: { type: string; delta?: string; content?: string };
                },
        );
        expect(seen[0]?.type).toBe("message_start");
        expect(seen[0]?.message.content.map((part) => part.text)).toEqual([""]);
        const updates = seen.flatMap((event) => event.assistantMessageEvent ?? []);
        expect(updates.map((update) => update.delta ?? "").join("")).toBe(shown);
        expect(updates.at(-1)).toMatchObject({ type: "text_end", content: shown });
        expect(assistantTexts(harness)).toEqual([shown]);
    });

    it("saves the text the stream showed at its end, trailing whitespace included", async () => {
        const { h, updates } = await streamedTurns(CHAIN, "  Tail tag \u00a799\u00a7 ", [0]);
        const end = updates
            .map((update) => JSON.parse(update) as { assistantMessageEvent: Json })
            .find((update) => update.assistantMessageEvent.type === "text_end");
        expect(end?.assistantMessageEvent.content).toBe("  Tail tag  ");
        expect(assistantTexts(h)).toEqual(["  Tail tag  "]);
    });

    it("leaves an answer as written for a context that names no session or fails to", async () => {
        writeUserConfig(CHAIN);
        const registrations = createCountingPi();
        await eidnaraPiExtension(registrations.pi);
        const stale = {
            get sessionManager(): never {
                throw new Error("stale context");
            },
        };
        for (const ctx of [{ sessionManager: { getSessionId: () => "" } }, {}, stale]) {
            for (const type of ["message_start", "message_update", "message_end"]) {
                const message = { role: "assistant", content: [{ type: "text", text: TAGGED }] };
                const update = { type: "text_delta", contentIndex: 0, delta: TAGGED };
                const handler = registrations.handlers.get(type) as unknown as (
                    event: unknown,
                    ctx: unknown,
                ) => unknown;
                await handler(
                    type === "message_update"
                        ? { type, message, assistantMessageEvent: update }
                        : { type, message },
                    ctx,
                );
                expect(message.content[0]?.text).toBe(TAGGED);
                expect(update.delta).toBe(TAGGED);
            }
        }
    });
});

describe("Pi's tool list and the pass", () => {
    it.each([
        ["both", ["read", "eidnara_reduce", "todowrite"], [true, true]],
        ["neither", ["read", "eidnara_search"], [false, false]],
        ["the task list alone", ["read", "todowrite"], [false, true]],
    ])("reports the tools a tool list of Pi's keeps: %s", async (_, tools, kept) => {
        writeUserConfig(CHAIN);
        const { call, transforms } = daemon(keepWindow);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                tools,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("question");
            // A plan mode leaves the reading tools active for a while; the pass goes on as before.
            harness.session.setActiveToolsByName(["read"]);
            await harness.session.prompt("plan");
            const sent = transforms.map((body) => [body.tool_present, body.todo_tool_present]);
            expect(sent).toEqual([kept, kept]);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["without its marks beside eidnara_reduce", ["read", "eidnara_reduce"], SHOWN],
        ["as written where the list leaves eidnara_reduce out", ["read"], STREAMED],
    ])("streams and saves a folding session's answer %s", async (_, tools, shown) => {
        writeUserConfig(CHAIN);
        const { call } = daemon((body) =>
            additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 }),
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                tools,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
            });
            let streamed = "";
            harness.session.subscribe((event) => {
                if (event.type !== "message_update") return;
                const update = event.assistantMessageEvent;
                if (update.type === "text_delta") streamed += update.delta;
            });
            harness.respond([fauxAssistantMessage(STREAMED)]);
            await harness.session.prompt(`turn ${"x".repeat(400)}`);
            expect(streamed).toBe(shown);
            expect(assistantTexts(harness)).toEqual([shown]);
        } finally {
            call.mockRestore();
        }
    });

    it("asks the registry for each attempt of a pass and goes by the last one sent", async () => {
        writeUserConfig(CHAIN);
        let connect = () => {};
        // Under a list of MCP tools alone the registry is empty until their server connects.
        const server = (pi: { registerTool: (tool: unknown) => void }) => {
            connect = () =>
                pi.registerTool({
                    name: "mcp__docs__search",
                    label: "search",
                    description: "search",
                    parameters: { type: "object", properties: {} },
                    execute: async () => ({ content: [], details: {} }),
                });
        };
        let attempts = 0;
        const { call, transforms } = daemon((body) => {
            attempts += 1;
            if (attempts > 1) return additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 });
            connect();
            return { status: "boundary_unknown" };
        });
        try {
            harness = await createTestAgentSession({
                cwd: root,
                tools: ["mcp__docs__search"],
                extensionFactories: [eidnaraPiExtension, server as never],
                settings: PI_SETTINGS,
            });
            let streamed = "";
            harness.session.subscribe((event) => {
                if (event.type !== "message_update") return;
                const update = event.assistantMessageEvent;
                if (update.type === "text_delta") streamed += update.delta;
            });
            harness.respond([fauxAssistantMessage(STREAMED)]);
            await harness.session.prompt(`turn ${"x".repeat(400)}`);
            expect(transforms.map((body) => body.tool_present)).toEqual([true, false]);
            expect(served(harness.requests[0]).slice(0, 2)).toEqual([M0, M1]);
            expect(streamed).toBe(STREAMED);
            expect(assistantTexts(harness)).toEqual([STREAMED]);
        } finally {
            call.mockRestore();
        }
    });
});
