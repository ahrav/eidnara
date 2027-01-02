import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crc32, deflateSync } from "node:zlib";
import { type FauxResponseStep, getCurrentTools } from "@earendil-works/pi-ai";
import { fauxAssistantMessage, fauxToolCall } from "@earendil-works/pi-ai/compat";
import { type ExtensionFactory, SessionManager } from "@earendil-works/pi-coding-agent";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { SUMMARY_WAIT_NOTICES } from "@eidnara/opencode/hooks/context/request-ahead";
import { defaultTransformCaptureAdmission } from "@eidnara/opencode/hooks/context/transform-capture";
import {
    BARE_NOTICE,
    refusedNotice,
} from "@eidnara/opencode/hooks/context/transform-session-client";
import { HALF_CAP_BLOCKS } from "@eidnara/opencode/hooks/context/window-cap";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import {
    KERNEL_UNAVAILABLE_NOTICE,
    KERNEL_UNSUPPORTED_NOTICE,
    SESSION_STATE_UNSUPPORTED_NOTICE,
    SESSION_UNRESOLVED_NOTICE,
} from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { KEEPS_FAILING_NOTICE } from "@eidnara/opencode/shared/summarizer-failure";

import { createTestAgentSession, type TestAgentSession } from "../__tests__/agent-session";
import { createCountingPi, textOf, userMessage } from "../__tests__/test-utils";
import eidnaraPiExtension, { __test, showPendingStartNotices } from "../index";
import { EIDNARA_PI_SUBAGENT_ENV } from "../subagent-runner";
import { NOTE_LEFT_OUT } from "./pi-changed-context";
import { missingTurnsNotice } from "./pi-transform";

type Json = Record<string, unknown>;
type Row = { id: string; message: Json };

const refusedFor = (cause: "form" | "changed" | "half") =>
    refusedNotice(
        { kind: "declined", servedLastApplied: false, refusedFor: cause },
        "pi",
    ) as string;
const FORM_NOTICE = refusedFor("form");
const isAnswer = (message: Json) => message.role !== "user";

const saved = {
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
let root: string;
let harness: TestAgentSession | undefined;
let serves: ReturnType<typeof spyOn>;

const CHAIN = { history_summarizer: { model: "fixture/deterministic" } };
const EDITS = { compaction: { edits: true } };
const CAP_BLOCKS = 2 * HALF_CAP_BLOCKS;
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
    // A checkout of its own, so that no entry above the scratch directory makes another one the project.
    mkdirSync(join(project, ".git"), { recursive: true });
    mkdirSync(join(project, ".eidnara"), { recursive: true });
    writeFileSync(join(project, ".eidnara", "eidnara.jsonc"), "{ not json");
    return project;
}

beforeEach(() => {
    serves = spyOn(HostModuleTransport.prototype, "hasSessionRoute").mockReturnValue(true);
    root = mkdtempSync(join(tmpdir(), "eidnara-pi-delivery-"));
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
});

afterEach(async () => {
    await harness?.dispose();
    harness = undefined;
    serves.mockRestore();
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

/** An RGB PNG whose pixels are stored uncompressed: Pi decodes a prompt image and leaves out one it cannot read. */
function png(width: number, height: number): string {
    const chunk = (type: string, data: Buffer) => {
        const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
        const out = Buffer.alloc(body.length + 8);
        out.writeUInt32BE(data.length, 0);
        body.copy(out, 4);
        out.writeUInt32BE(crc32(body), body.length + 4);
        return out;
    };
    const head = Buffer.alloc(13);
    head.writeUInt32BE(width, 0);
    head.writeUInt32BE(height, 4);
    head.set([8, 2, 0, 0, 0], 8);
    const pixels = deflateSync(Buffer.alloc((1 + 3 * width) * height), { level: 0 });
    return Buffer.concat([
        Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
        chunk("IHDR", head),
        chunk("IDAT", pixels),
        chunk("IEND", Buffer.alloc(0)),
    ]).toString("base64");
}

const isOverLimit = (notice: string) => notice.includes("do not fit this model");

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
        // So does one that has the tool without summaries.
        writeUserConfig(EDITS);
        const edits = await firstPass();
        expect(edits.tool_present).toBe(true);
        expect("working_directory" in edits).toBe(false);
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
        mkdirSync(join(root, ".git"));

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
        // That project's file gives no object, which turns memory and the search hint off besides.
        expect(shared(withdrawnProject)).toEqual({
            ...shared(foldingProject),
            auto_search_enabled: false,
            memory_enabled: false,
        });
        expect(shared(foldingProject)).toMatchObject({
            auto_search_enabled: true,
            memory_enabled: true,
        });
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
    ])("submits the whole array past the cap%s while the project withdraws fold authority", async (_, compacted) => {
        const unresolved = unresolvedProject();
        const preloadedRows = CAP_BLOCKS;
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
        expect(folding.map((rows) => rows.length)).toEqual([CAP_BLOCKS, CAP_BLOCKS]);
        expect(folding.every(leadsWithSummary)).toBe(compacted);
        for (const rows of folding) expect(rows[lead]?.message.content).toBe("row 0");
    });

    it("submits the whole array after the daemon serves a window at the cap under native authority", async () => {
        writeUserConfig(CHAIN);
        const preloadedRows = CAP_BLOCKS;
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
            expect(sent.map((rows) => rows.length)).toEqual([CAP_BLOCKS, preloadedRows + 3]);
            expect(sent[1]?.[0]?.message.content).toBe("row 0");
            const first = harness.requests[0];
            expect(first?.messages).toHaveLength(preloadedRows + 1);
            expect(textOf(first?.messages[0] as never)).toBe("row 0");
        } finally {
            call.mockRestore();
        }
    });

    it("queues one notice for each reason once a pass is served without memory for a Kernel store that is not served", async () => {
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
            return notices.filter((notice) => notice.includes("kernel_unavailable: "));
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

            state = "unavailable:store_unavailable";
            await harness.session.prompt("the store could not be read");
            await harness.session.prompt("and still cannot");
            expect(shown()).toEqual([KERNEL_UNAVAILABLE_NOTICE]);
        } finally {
            call.mockRestore();
        }
    });

    it("shows one notice in each session whose stored state the daemon does not know or that it refuses on this root, and none for another failure", async () => {
        writeUserConfig(CHAIN);
        let code = "transform_failed";
        const { call } = daemon(() => {
            throw new HostCallError("terminal", "refused", code);
        });
        const elsewhere: string[] = [];
        const other = { hasUI: true, ui: { notify: (notice: string) => elsewhere.push(notice) } };
        const unresolved = `${SESSION_UNRESOLVED_NOTICE} refused`;
        const rows = [
            [1, "transform_failed", []],
            [3, "session_state_unsupported", [SESSION_STATE_UNSUPPORTED_NOTICE]],
            [2, "session_state_unsupported", [SESSION_STATE_UNSUPPORTED_NOTICE]],
            [3, "session_unresolved", [unresolved]],
            [2, "session_unresolved", [unresolved]],
        ] as const;
        const told = (notices: string[]): string[] =>
            notices.filter((notice) => rows.some(([, named]) => notice.includes(named)));
        try {
            for (const [passes, pass, expected] of rows) {
                code = pass;
                const notices: string[] = [];
                harness = await createTestAgentSession({
                    cwd: root,
                    extensionFactories: [eidnaraPiExtension],
                    ui: { notify: (message) => void notices.push(message) },
                });
                for (let go = 0; go < passes; go += 1) await harness.session.prompt("go on");
                expect(told(notices)).toEqual([...expected]);
                await disposeHarness();
            }
            showPendingStartNotices(other as never);
            expect(told(elsewhere)).toEqual([]);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a notice that an answer of the daemon makes due again, and one that stays with a session that was let go.
    it("tells a session that it is refused on this root once, also behind a pass that is applied, and once more behind a switch that was called off", async () => {
        writeUserConfig(CHAIN);
        let code: string | undefined;
        const { call } = daemon((body) => {
            if (!code) return additive(body);
            throw new HostCallError("terminal", "start anew.", code);
        });
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            const notice = `${SESSION_UNRESOLVED_NOTICE} start anew.`;
            for (const [before, expected] of [
                ["applied", []],
                ["refused", [notice]],
                ["applied", [notice]],
                ["refused", [notice]],
                ["let go", [notice, notice]],
            ] as const) {
                code = before === "applied" ? undefined : "session_unresolved";
                if (before === "let go")
                    await harness.session.extensionRunner?.emit({
                        type: "session_before_switch",
                        reason: "new",
                    });
                await harness.session.prompt("go on");
                expect(notices.filter((said) => said.includes("session_unresolved"))).toEqual([
                    ...expected,
                ]);
                // The daemon's block is in the request of an applied pass alone.
                const sent = served(harness.requests.at(-1)).join();
                expect(sent.includes(M0)).toBe(before === "applied");
            }
            // The notice for another refusal of the same session is due all the same.
            code = "session_state_unsupported";
            await harness.session.prompt("go on");
            expect(
                notices.filter((said) => said === SESSION_STATE_UNSUPPORTED_NOTICE),
            ).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a refusal that ends at the discovery as a pass without an answer does, of which Pi says nothing.
    it("tells a session whose discovery the daemon refuses that it is not open on this route, and sends no pass", async () => {
        writeUserConfig(CHAIN);
        const { call, transforms } = daemon(additive);
        const answers = call.getMockImplementation() as (input: Json) => Promise<unknown>;
        call.mockImplementation((async (input: Json) => {
            if (input.method !== "transform.boundary") return answers(input);
            throw new HostCallError("terminal", "start anew.", "session_unresolved");
        }) as never);
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            for (const prompt of ["first", "second"]) await harness.session.prompt(prompt);
            const said = notices.filter((notice) => notice.includes("session_unresolved"));
            expect(said).toEqual([`${SESSION_UNRESOLVED_NOTICE} start anew.`]);
            expect(transforms).toEqual([]);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a refused person who is told of the request alone, and words that leave out what she typed or the way on.
    it("tells a person whose request and message are both refused, in the one turn, that what she typed is not kept", async () => {
        writeUserConfig({ ...CHAIN, memory: { auto_capture: true } });
        const { call } = daemon(additive);
        const answers = call.getMockImplementation() as (input: Json) => Promise<unknown>;
        const handed: unknown[] = [];
        call.mockImplementation((async (input: Json) => {
            const method = String(input.method);
            if (method.startsWith("transform"))
                throw new HostCallError("terminal", "start anew.", "session_unresolved");
            if (method !== "memory.capture") return answers(input);
            handed.push(...((input.body as Json).messages as unknown[]));
            return { state: "project_mismatch", accepted: [] };
        }) as never);
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            await harness.session.prompt("Run the linter before each commit.");
            const typed = { role: "user", text: "Run the linter before each commit." };
            expect(handed).toContainEqual(expect.objectContaining(typed));
            const told = notices.join("\n");
            expect(told).toContain(`${SESSION_UNRESOLVED_NOTICE} start anew.`);
            expect(told).toContain(
                "So what you type in it, your last message included, is not kept for new memory here.",
            );
            expect(told).toContain("fork this session and type it again there.");
        } finally {
            call.mockRestore();
        }
    });

    it("says in a session whose requests are refused for what stands in it, and in its status until one is answered", async () => {
        writeUserConfig(CHAIN);
        let failure: string | undefined;
        const { call } = daemon((body) => {
            if (!failure) return keepWindow(body);
            throw new HostCallError("terminal", "refused", failure);
        });
        const answers = call.getMockImplementation() as (input: Json) => Promise<unknown>;
        // Without an answer of the daemon the status is a text and no dialog.
        call.mockImplementation(async (input) => {
            if (input.method === "session.status") throw new Error("no answer");
            return answers(input as unknown as Json);
        });
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            const { session, sessionManager } = harness;
            const status = async () => {
                await session.prompt("/eidnara-status");
                const entry = sessionManager.getEntries().at(-1) as unknown as { data?: Json };
                return String(entry.data?.text);
            };
            const form = "unrecognized_request_shape";
            for (const [prompt, code, times, isSaid] of [
                ["first", form, 0, false],
                ["second", form, 1, true],
                ["third", form, 1, true],
                ["fourth", "transform_failed", 1, false],
                ["fifth", form, 1, false],
                ["sixth", form, 1, true],
                ["seventh", undefined, 1, false],
            ] as const) {
                failure = code;
                await session.prompt(prompt);
                expect(notices.filter((notice) => notice === FORM_NOTICE)).toHaveLength(times);
                expect((await status()).includes(FORM_NOTICE)).toBe(isSaid);
            }
        } finally {
            call.mockRestore();
        }
    });

    it("says behind a failed pass that the store could not be written by the engine's words alone, and sends no rule", async () => {
        writeUserConfig(CHAIN);
        const UNWRITTEN =
            "Eidnara could not write its store, so the last three requests of this session went out without the project's memory. The disk of its data root may be full or read-only. Eidnara's log has the reason.";
        const FAILED =
            "Eidnara could not prepare the last three requests of this session, so they went out without its new summaries and memory. The conversation itself stays as it was. Where a message in it is the cause, a new session has both again. Eidnara's log has the reason.";
        const engine = "store: store: storage backend:";
        const LOST = "store: cas conflict: expected Some(3), found 4";
        let failure: string | undefined;
        const { call, transforms } = daemon((body) => {
            if (failure === undefined) return additive(body);
            throw new HostCallError("terminal", failure, "transform_failed");
        });
        const answers = call.getMockImplementation() as (input: Json) => Promise<unknown>;
        // Without an answer of the daemon the status is a text and no dialog.
        call.mockImplementation(async (input) => {
            if (input.method === "session.status") throw new Error("no answer");
            return answers(input as unknown as Json);
        });
        try {
            for (const [words, notice] of [
                [`${engine} database or disk is full`, UNWRITTEN],
                [`${engine} disk I/O error`, UNWRITTEN],
                [`${engine} attempt to write a readonly database`, UNWRITTEN],
                [LOST, FAILED],
                [`${engine} database disk image is malformed`, FAILED],
                [`${engine} file is not a database`, FAILED],
                ["duplicate flattened block id: disk I/O error", FAILED],
            ] as const) {
                const notices: string[] = [];
                harness = await createTestAgentSession({
                    cwd: root,
                    extensionFactories: [eidnaraPiExtension],
                    ui: { notify: (message) => void notices.push(message) },
                });
                const { session, sessionManager, requests } = harness;
                /** The one request that `prompt` sends, whole, behind one pass. */
                const sentBy = async (prompt: string) => {
                    const before = [requests.length, transforms.length];
                    await session.prompt(prompt);
                    expect([requests.length, transforms.length]).toEqual(before.map((n) => n + 1));
                    const sent = JSON.stringify(requests.at(-1));
                    expect(sent).toContain(prompt);
                    return sent;
                };
                failure = undefined;
                const before = await sentBy("before it");
                expect(before).toContain("<project-memory>");
                expect(before).toContain("Deliver it.");
                failure = words;
                for (const [at, told] of [[], [], [notice], [notice]].entries()) {
                    const sent = await sentBy(`behind it ${at}`);
                    expect(notices.filter((said) => said.includes("the last three"))).toEqual(told);
                    expect(sent).not.toContain("<project-memory>");
                    expect(sent).not.toContain("Deliver it.");
                }
                await session.prompt("/eidnara-status");
                const entry = sessionManager.getEntries().at(-1) as unknown as { data?: Json };
                expect(String(entry.data?.text)).toContain(notice);
                // Behind a notice of another cause the store is told of too, and each of them once.
                failure = notice === UNWRITTEN ? LOST : `${engine} disk I/O error`;
                const both = [notice, notice === UNWRITTEN ? FAILED : UNWRITTEN];
                for (const told of [[notice], [notice], both, both]) {
                    await session.prompt("with another cause");
                    expect(notices.filter((said) => said.includes("the last three"))).toEqual(told);
                }
                await disposeHarness();
            }
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a way out that the notice names and that does not lead out.
    it("goes on with memory and summaries once /tree has left a message with half of a character behind", async () => {
        writeUserConfig(CHAIN);
        const { call, transforms } = daemon((body) => {
            // The daemon's JSON has no half of a character, so it refuses each request that holds one.
            if (/\\ud83d/.test(JSON.stringify(body)))
                throw new HostCallError("terminal", "refused", "bad_request");
            return keepWindow(body);
        });
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            const { session, sessionManager, requests } = harness;
            await session.prompt("before it");
            const before = sessionManager.getLeafId() as string;
            await session.prompt("cut in two: \ud83d");
            await session.prompt("behind it");
            expect(notices.filter((notice) => notice === refusedFor("half"))).toHaveLength(1);
            await session.navigateTree(before, { summarize: false });
            const passes = transforms.length;
            await session.prompt("on the other branch");
            expect(transforms).toHaveLength(passes + 1);
            expect(rowsOf(transforms.at(-1) as Json).map(({ message }) => message.role)).toEqual([
                "user",
                "assistant",
                "user",
            ]);
            expect(served(requests.at(-1)).join()).not.toContain("cut in two");
        } finally {
            call.mockRestore();
        }
    });

    it("keeps memory and summaries behind plan mode, as Pi's own example takes its lines out of ten requests", async () => {
        writeUserConfig(CHAIN);
        const example = import.meta
            .resolve("@earendil-works/pi-coding-agent")
            .replace(/\/dist\/.*$/, "/examples/extensions/plan-mode/index.ts");
        const { default: planMode } = (await import(example)) as {
            default: ExtensionFactory;
        };
        const { call, transforms } = daemon(keepWindow);
        const theme = { fg: (_color: string, text: string) => text };
        const ui = {
            notify() {},
            setStatus() {},
            setWidget() {},
            select: async () => undefined,
            theme,
        };
        try {
            harness = await createTestAgentSession({
                cwd: root,
                // A file in Pi's own directory loads ahead of a package.
                extensionFactories: [planMode, eidnaraPiExtension],
                ui: ui as never,
            });
            const { session, requests } = harness;
            await session.prompt("/plan");
            await session.prompt("prompt 0");
            expect(served(requests.at(-1)).join()).toContain("[PLAN MODE ACTIVE]");
            await session.prompt("/plan");
            for (let at = 1; at <= 10; at += 1) {
                await session.prompt(`prompt ${at}`);
                const texts = served(requests.at(-1));
                expect(texts.join()).not.toContain("[PLAN MODE ACTIVE]");
                expect(texts.filter((text) => text.startsWith("prompt "))).toEqual(
                    Array.from({ length: at + 1 }, (_, before) => `prompt ${before}`),
                );
                const rows = rowsOf(transforms.at(-1) as Json);
                expect(transforms).toHaveLength(at + 1);
                expect(JSON.stringify(rows)).not.toContain("[PLAN MODE ACTIVE]");
                expect(JSON.stringify(rows).split(JSON.stringify(NOTE_LEFT_OUT))).toHaveLength(2);
            }
        } finally {
            call.mockRestore();
        }
    });

    // Rejects silence where the daemon is asked for nothing any more, and a word that outlasts the extension's change.
    it.each([
        ["takes the user's lines out", (messages: Json[]) => messages.filter(isAnswer)],
        ["sends the first line twice", (messages: Json[]) => [...messages, { ...messages[0] }]],
        ["takes the oldest line out", (messages: Json[]) => messages.slice(1)],
    ])("says in a session that another extension changes it, where one %s", async (_, change) => {
        writeUserConfig(CHAIN);
        let isChanged = true;
        const other: ExtensionFactory = (pi) => {
            pi.on("context", ({ messages }) =>
                isChanged
                    ? { messages: change(messages as unknown as Json[]) as never }
                    : undefined,
            );
        };
        const { call } = daemon(keepWindow);
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                // A file in Pi's own directory loads ahead of a package.
                extensionFactories: [other, eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            const told = () => notices.filter((notice) => notice === refusedFor("changed")).length;
            const times: number[] = [];
            for (const prompt of ["first", "second", "third", "fourth"]) {
                await harness.session.prompt(prompt);
                times.push(told());
            }
            // Of the first request nothing is left but the prompt itself, where the user's lines are gone.
            expect(times.at(-1)).toBe(1);
            expect(times.indexOf(1)).toBeGreaterThan(0);
            expect(notices).not.toContain(FORM_NOTICE);
            isChanged = false;
            await harness.session.prompt("fifth");
            expect(told()).toBe(1);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects silence of a session that gets no summary any more, a word at each request, and a compaction handed to Pi.
    it("tells a session once that its summaries keep failing, and goes on to fold it", async () => {
        writeUserConfig(CHAIN);
        let rests = false;
        const { call } = daemon((body) => ({
            ...keepWindow(body),
            history_summarizer: { fired: false, keeps_failing: rests },
        }));
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
                settings: { compaction: { enabled: true, keepRecentTokens: 1 } },
            });
            const told: number[] = [];
            for (const isTold of [false, true, true, false, true]) {
                rests = isTold;
                await harness.session.prompt("go on");
                told.push(notices.filter((notice) => notice === KEEPS_FAILING_NOTICE).length);
                // Another extension can cancel the switch behind this one, and the session goes on.
                await harness.session.extensionRunner?.emit({
                    type: "session_before_switch",
                    reason: "new",
                });
            }
            expect(told).toEqual([0, 1, 1, 1, 1]);
            await expect(harness.session.compact()).rejects.toThrow("Compaction cancelled");
        } finally {
            call.mockRestore();
        }
    });

    it("tells a session once of each configured model that Pi does not have", async () => {
        writeUserConfig(CHAIN);
        const gpt = { named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" };
        const opus = { named: "anthropic/claude-opus", taken: "anthropic/claude-opus-5-6" };
        let models: Json[] = [];
        const { call } = daemon((body) => ({
            ...keepWindow(body),
            history_summarizer: {
                fired: false,
                refused_models: { models, summarizer_stopped: true },
            },
        }));
        const shown: string[] = [];
        let fails = false;
        const ui = {
            notify: (message: string) => {
                if (!message.startsWith("Pi has no model")) return;
                if (fails) throw new Error("this context was replaced");
                shown.push(message.split("`")[1] ?? "");
            },
        };
        const open = () =>
            createTestAgentSession({ cwd: root, extensionFactories: [eidnaraPiExtension], ui });
        try {
            harness = await open();
            await harness.session.prompt("nothing was refused");
            expect(shown).toEqual([]);

            models = [gpt];
            fails = true;
            await harness.session.prompt("the screen fails");
            fails = false;
            await harness.session.prompt("the next pass shows it");
            await harness.session.prompt("and this one is silent");
            expect(shown).toEqual(["openai/gpt-6"]);

            models = [gpt, opus];
            await harness.session.prompt("a second name");
            expect(shown).toEqual(["openai/gpt-6", "anthropic/claude-opus"]);
            expect(harness.requests).toHaveLength(5);

            await harness.dispose();
            harness = await open();
            await harness.session.prompt("another session hears of both");
            expect(shown.slice(2)).toEqual(["openai/gpt-6", "anthropic/claude-opus"]);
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
            // As each answer of the daemon in this mode, it names the authority: no request is counted then.
            (body: Json) => ({
                ...additive(body, null, "m".repeat(400_000)),
                history_summarizer: { no_fire: "native_authority" },
            }),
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

    const blockServed = (request: { messages: unknown[] }): boolean => {
        const [m0, m1] = served(request);
        return m0 === M0 && m1 === M1;
    };

    /** 65,001 bytes, which the estimate takes for less than the 20,000 tokens a turn may bring. */
    const PART = `${"word ".repeat(13_000)}.`;
    /**
     * 780,012 bytes: over the window by the estimate, and by the count too, which is 195,000 tokens in the end, where
     * the model can use 191,808. Pi's own threshold is beyond that where `reserveTokens` is 1.
     */
    const LONG_SESSION = Array.from({ length: 12 }, () => PART);

    it("serves the memory block in every request of a session past what the model can use", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
                contextWindow: 200_000,
            });
            const turns = [...LONG_SESSION, "last"];
            for (const turn of turns) await harness.session.prompt(turn);

            expect(compactions(harness)).toHaveLength(0);
            expect(harness.requests.map(blockServed)).toEqual(turns.map(() => true));
        } finally {
            call.mockRestore();
        }
    });

    /** Made anew each time: Pi passes over an answer older than the latest compaction. */
    const tooLong = () =>
        fauxAssistantMessage("", {
            stopReason: "error",
            errorMessage: "prompt is too long: 200100 tokens > 200000 maximum",
        });
    /**
     * A provider that refuses a request over `limit` characters with `refusal`. Asked for a summary
     * of a conversation that holds `third`, it gives one that says so.
     */
    function limitedProvider(h: TestAgentSession, refusal = tooLong) {
        const provider = { refused: 0, largest: 0, limit: Number.POSITIVE_INFINITY };
        h.respond(
            Array.from(
                { length: 16 },
                (): FauxResponseStep => (context) => {
                    const sent = JSON.stringify(context.messages);
                    if (sent.length > provider.limit) {
                        provider.refused += 1;
                        return refusal();
                    }
                    provider.largest = Math.max(provider.largest, sent.length);
                    // Pi asks for the history's summary and for that of a split turn in two forms.
                    const summary = /<conversation>|# Conversation/.test(sent);
                    const third = summary && sent.includes("third");
                    return fauxAssistantMessage(third ? "a summary of the third" : "ok");
                },
            ),
        );
        return provider;
    }

    it("loses one request and has the block back when a late block makes a long session too long", async () => {
        writeUserConfig({});
        const block = `${M0}${"m".repeat(40_000)}`;
        const long = `${"word ".repeat(150_000)}end`;
        let failing = true;
        const { call } = daemon((body) =>
            failing ? daemonError("queue_full")() : additive(body, null, block),
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 1 } },
                contextWindow: 200_000,
            });
            const provider = limitedProvider(harness);
            for (const turn of ["first", long]) await harness.session.prompt(turn);
            expect(harness.requests.map((request) => served(request)[0])).not.toContain(block);
            provider.limit = provider.largest + 20_000;
            failing = false;
            await harness.session.prompt("third");

            expect([provider.refused, compactions(harness).length]).toEqual([1, 1]);
            const retried = served(harness.requests.at(-1));
            expect(retried[0]).toBe(block);
            expect(retried).not.toContain(long);
            // Pi keeps one token out of its compaction here, so it answers on a summary of the
            // message just sent. At its default a message of up to 20,000 tokens stays whole.
            expect(retried).not.toContain("third");
            expect(retried.join("\n")).toContain("a summary of the third");

            // The retry fitted, which ended the hold: over the estimate the block goes out again.
            provider.limit = Number.POSITIVE_INFINITY;
            for (const turn of [...LONG_SESSION.slice(1), "word ".repeat(3_000)])
                await harness.session.prompt(turn);
            expect(compactions(harness)).toHaveLength(1);
            expect(served(harness.requests.at(-1))[0]).toBe(block);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["where Pi has nothing to compact", tooLong],
        [
            "in words that name no length, so that Pi does not compact",
            () =>
                fauxAssistantMessage("", {
                    stopReason: "error",
                    errorMessage: "this account is locked",
                }),
        ],
    ])("answers the next message without the block after one refusal %s", async (_, refusal) => {
        writeUserConfig({});
        const block = `${M0}${"m".repeat(40_000)}`;
        const long = `${"word ".repeat(150_000)}end`;
        let failing = true;
        const { call } = daemon((body) =>
            failing ? daemonError("queue_full")() : additive(body, null, block),
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                // The whole session is within what Pi keeps out of a compaction.
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 200_000, reserveTokens: 1 },
                },
                contextWindow: 200_000,
            });
            const provider = limitedProvider(harness, refusal);
            for (const turn of ["first", long]) await harness.session.prompt(turn);
            provider.limit = provider.largest + 20_000;
            failing = false;
            await harness.session.prompt("read it, please");
            expect([provider.refused, compactions(harness).length]).toEqual([1, 0]);

            await harness.session.prompt("once more");
            const again = served(harness.requests.at(-1));
            expect([again[0], again.at(-1)]).toEqual(["first", "once more"]);

            // The same message one word shorter, in place of the refused one.
            await harness.session.navigateTree(messageEntryIds(harness)[4] as string);
            await harness.session.prompt("read it");
            expect(served(harness.requests.at(-1))).toEqual(["first", "ok", long, "ok", "read it"]);
            expect(provider.refused).toBe(1);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a hold that only a small addition over the limit begins. The block is charged 50,000 tokens, over the share
    // for a small growth, and by the count the message of 137,500 tokens and the block fit.
    it.each([
        ["where Pi has nothing to compact", { enabled: true, keepRecentTokens: 150_000 }],
        ["where Pi's compaction is off", { enabled: false }],
    ])("holds the block back behind a refused request that only the provider's count let in, %s", async (_, compaction) => {
        writeUserConfig({});
        const block = `${M0}${"m".repeat(140_000)}`;
        const long = `${"word ".repeat(110_000)}end`;
        let failing = true;
        const { call } = daemon((body) =>
            failing ? daemonError("queue_full")() : additive(body, null, block),
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction },
                contextWindow: 200_000,
            });
            const provider = limitedProvider(harness);
            for (const turn of ["first", long]) await harness.session.prompt(turn);
            provider.limit = provider.largest + 20_000;
            failing = false;
            const { length } = harness.requests;
            for (const turn of ["third", "fourth", "fifth"]) await harness.session.prompt(turn);
            const sent = harness.requests.slice(length).map((request) => served(request)[0]);
            expect(sent).toEqual([block, "first", "first"]);
            expect([provider.refused, compactions(harness).length]).toEqual([1, 0]);
        } finally {
            call.mockRestore();
        }
    });

    // Rejects a count that does not come from Pi's own rows. Below 48,000 tokens no small addition goes out over the limit.
    it("serves the block by the provider's count in a small window, where the bytes would keep it out", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow: 32_000,
            });
            for (const turn of ["word ".repeat(16_000), "next", "word ".repeat(4_000)])
                await harness.session.prompt(turn);
            expect(harness.requests.map(blockServed)).toEqual([false, true, false]);
        } finally {
            call.mockRestore();
        }
    });

    it("sends a very large message as Pi has it, and the block again with the next one", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        const paste = `${"word ".repeat(154_000)}end`;
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
                contextWindow: 200_000,
            });
            for (const turn of ["first", paste, "third"]) await harness.session.prompt(turn);

            expect(harness.requests.map(blockServed)).toEqual([true, false, true]);
            expect(served(harness.requests[1])).toEqual(["first", "ok", paste]);
        } finally {
            call.mockRestore();
        }
    });

    it.each([
        ["an error", tooLong],
        ["an answer cut off short", () => fauxAssistantMessage("", { stopReason: "length" })],
    ])("holds the block back after one refusal by %s where Pi's compaction leaves the long part in place", async (_, refusal) => {
        writeUserConfig({});
        const block = `${M0}${"m".repeat(40_000)}`;
        const long = `${"word ".repeat(150_000)}end`;
        let failing = true;
        const { call } = daemon((body) =>
            failing ? daemonError("queue_full")() : additive(body, null, block),
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: { compaction: { enabled: true, reserveTokens: 1 } },
                contextWindow: 200_000,
            });
            const provider = limitedProvider(harness, refusal);
            for (const turn of ["first", long]) await harness.session.prompt(turn);
            provider.limit = provider.largest + 20_000;
            failing = false;
            await harness.session.prompt("third");

            // Pi keeps its latest 20,000 tokens, so the long message stays and "first" goes.
            expect([provider.refused, compactions(harness).length]).toEqual([1, 1]);
            const answered = served(harness.requests.at(-1));
            expect(answered).not.toContain(block);
            expect(answered.slice(-3)).toEqual([long, "ok", "third"]);
        } finally {
            call.mockRestore();
        }
    });

    /** A session over the limit whose latest request, block and all, ended in `answer`. */
    async function refusedSession(
        args: Partial<Parameters<typeof createTestAgentSession>[0]> = {},
        answer = tooLong(),
    ): Promise<TestAgentSession> {
        const h = await createTestAgentSession({
            cwd: root,
            extensionFactories: [eidnaraPiExtension],
            // Pi keeps the whole session out of a compaction, so none follows the refusal.
            settings: {
                compaction: { enabled: true, keepRecentTokens: 400_000, reserveTokens: 1 },
            },
            contextWindow: 200_000,
            ...args,
        });
        harness = h;
        for (const turn of LONG_SESSION) await h.session.prompt(turn);
        h.respond([answer]);
        await h.session.prompt("refused");
        expect(served(h.requests.at(-1))[0]).toBe(M0);
        return h;
    }

    it("keeps the block past the estimate after a request that the user stopped", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            const stopped = fauxAssistantMessage("", { stopReason: "aborted" });
            const h = await refusedSession({}, stopped);
            await h.session.prompt("next");
            expect(served(h.requests.at(-1))[0]).toBe(M0);
        } finally {
            call.mockRestore();
        }
    });

    it("keeps the block past the estimate in the request behind a tool call", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
                contextWindow: 200_000,
                tools: ["bash"],
            });
            harness = h;
            for (const turn of LONG_SESSION) await h.session.prompt(turn);
            const before = h.requests.length;
            h.respond([
                fauxAssistantMessage(fauxToolCall("bash", { command: "true" }, { id: "call-1" }), {
                    stopReason: "toolUse",
                }),
            ]);
            await h.session.prompt("run it");
            const run = h.requests.slice(before);
            expect(run.map((request) => served(request)[0])).toEqual([M0, M0]);
            expect(JSON.stringify(run[1]?.messages)).toContain("call-1");
        } finally {
            call.mockRestore();
        }
    });

    it("sends a session past the estimate as Pi has it where a virtual model routes the request", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
                contextWindow: 200_000,
                virtualWindow: 200_000,
            });
            harness = h;
            await h.session.prompt("first");
            expect(served(h.requests.at(-1))[0]).toBe(M0);
            for (const turn of LONG_SESSION) await h.session.prompt(turn);
            expect(served(h.requests.at(-1))[0]).toBe("first");
        } finally {
            call.mockRestore();
        }
    });

    /**
     * An extension that commits a compaction at the end of the next run once `next` is set, which Pi
     * announces to nobody. It keeps the entries from `keeps` on, or the latest one alone.
     */
    function drafting() {
        const draft: { next: boolean; keeps?: string } = { next: false };
        const drafter: ExtensionFactory = (pi) => {
            pi.on("agent_before_settle", (_event, ctx) => {
                if (!draft.next) return undefined;
                draft.next = false;
                const firstKeptEntryId = draft.keeps ?? ctx.sessionManager.getLeafId();
                return { entries: [{ type: "compaction", summary: "drafted", firstKeptEntryId }] };
            });
        };
        return { draft, extensionFactories: [eidnaraPiExtension, drafter] };
    }

    it("has the block back after a compaction that another extension wrote and Pi announced to nobody", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        const { draft, extensionFactories } = drafting();
        try {
            const h = await refusedSession({ extensionFactories });
            expect(compactions(h)).toHaveLength(0);
            draft.next = true;
            await h.session.prompt("drafts");
            expect(served(h.requests.at(-1))[0]).toBe(PART);
            expect(compactions(h)).toHaveLength(1);

            // The first request behind the compaction fits. The last one is past the estimate.
            for (const turn of ["short", ...LONG_SESSION]) await h.session.prompt(turn);
            expect(served(h.requests.at(-1))[0]).toBe(M0);
        } finally {
            call.mockRestore();
        }
    });

    it("takes no compaction of another branch for room on the one a request fits on", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        const { draft, extensionFactories } = drafting();
        try {
            const h = await refusedSession({ extensionFactories });
            await h.session.prompt(PART);
            // The compaction leaves all but the first turn in place, which is over the estimate.
            Object.assign(draft, { next: true, keeps: messageEntryIds(h)[2] });
            await h.session.prompt("drafts");
            expect(compactions(h)).toHaveLength(1);
            await h.session.prompt("behind it");
            expect(served(h.requests.at(-1))[0]).not.toBe(M0);
            const long = h.sessionManager.getLeafId() as string;

            await h.session.navigateTree(messageEntryIds(h)[1] as string);
            await h.session.prompt("short");
            expect(served(h.requests.at(-1))[0]).toBe(M0);
            await h.session.navigateTree(long);
            await h.session.prompt("back");
            expect(served(h.requests.at(-1))[0]).not.toBe(M0);
        } finally {
            call.mockRestore();
        }
    });

    it("counts the messages that Pi delivers together as one", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
                contextWindow: 200_000,
            });
            harness = h;
            h.session.setSteeringMode("all");
            for (const turn of LONG_SESSION) await h.session.prompt(turn);
            // Neither message holds 20,000 tokens of text. Both come before the next request.
            const steered = ["word ".repeat(8_000), "word ".repeat(7_000)].map(
                (part) => `${part}.`,
            );
            h.respond([
                async () => {
                    for (const message of steered) await h.session.steer(message);
                    return fauxAssistantMessage("ok");
                },
            ]);
            await h.session.prompt("go");
            expect(served(h.requests.at(-2))[0]).toBe(M0);
            const together = served(h.requests.at(-1));
            expect(together.slice(-2)).toEqual(steered);
            expect(together[0]).toBe(PART);

            await h.session.prompt("short");
            expect(served(h.requests.at(-1))[0]).toBe(M0);
        } finally {
            call.mockRestore();
        }
    });

    it("keeps the block out where the only compaction on the branch is older than the refusal", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        try {
            const h = await refusedSession({ sessionManager: preloaded(root, 1, true) });
            // Back to the older compaction, from where a request fits.
            await h.session.navigateTree(messageEntryIds(h)[1] as string);
            await h.session.prompt("short");
            expect(served(h.requests.at(-1))[0]).toBe(M0);
            for (const turn of LONG_SESSION) await h.session.prompt(turn);
            expect(served(h.requests.at(-1))[0]).not.toBe(M0);
            expect(compactions(h)).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it("lays no refusal to a request that Pi sent without a pass", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        const home = join(root, "home");
        mkdirSync(home);
        try {
            const h = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: PI_SETTINGS,
                contextWindow: 200_000,
            });
            harness = h;
            for (const turn of LONG_SESSION) await h.session.prompt(turn);
            expect(served(h.requests.at(-1))[0]).toBe(M0);

            // With folding off, a request out of the home directory has no pass.
            __setProjectIdentityTestHooks({ homeDirectory: () => home });
            const runner = h.session.extensionRunner as unknown as { cwd: string };
            runner.cwd = home;
            h.respond([tooLong()]);
            await h.session.prompt("raw");
            expect(served(h.requests.at(-1))[0]).toBe(PART);

            runner.cwd = root;
            await h.session.prompt("last");
            expect(served(h.requests.at(-1))[0]).toBe(M0);
        } finally {
            call.mockRestore();
        }
    });

    it("lets Pi compact at its threshold where Eidnara folds and has folded nothing past the limit", async () => {
        writeUserConfig({ history_summarizer: { model: "fixture/deterministic" } });
        const { call } = daemon((body) => additive(body));
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                settings: {
                    compaction: { enabled: true, keepRecentTokens: 1, reserveTokens: 60_000 },
                },
                contextWindow: 200_000,
            });
            await harness.session.prompt("first");
            // Pi compacts over 140,000 tokens, which the ninth turn passes. The count alone lets that one in.
            for (const turn of LONG_SESSION.slice(3)) await harness.session.prompt(turn);

            expect(harness.requests.slice(0, 10).map(blockServed)).not.toContain(false);
            expect(compactions(harness)).toHaveLength(1);
        } finally {
            call.mockRestore();
        }
    });

    it("serves the memory block beside an image of 450 KB, from its first request on", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body));
        const data = png(500, 300);
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            await harness.session.prompt("make the page look like this", {
                images: [{ type: "image", data, mimeType: "image/png" }],
            });
            await harness.session.prompt("now the footer");
            const sent = harness.requests.map((request) => [
                blockServed(request),
                JSON.stringify(request.messages).includes(data),
            ]);
            expect(sent).toEqual([
                [true, true],
                [true, true],
            ]);
        } finally {
            call.mockRestore();
        }
    });

    it("says once in a session that a summary of another branch hides turns, also where Pi opens it anew", async () => {
        writeUserConfig({ history_summarizer: { model: "fixture/deterministic" } });
        const manager = preloaded(root, 4);
        const [, parting, , tip] = manager.getEntries().map((entry) => entry.id) as string[];
        manager.branch(parting as string);
        const left = manager.appendMessage(userMessage("another way", 2_000));
        manager.branch(tip as string);
        const newest = { mid: tip, sequence: 2 };
        const { call } = daemon((body) => additive(body, newest));
        const answered = call.getMockImplementation() as (input: Json) => Promise<unknown>;
        call.mockImplementation((async (input: Json) =>
            input.method === "transform.boundary"
                ? { anchors: [newest, { mid: left, sequence: 1 }] }
                : answered(input)) as never);
        const notices: string[] = [];
        try {
            for (const prompts of [["first", "second"], ["third"]]) {
                harness = await createTestAgentSession({
                    cwd: root,
                    extensionFactories: [eidnaraPiExtension],
                    sessionManager: manager,
                    ui: { notify: (message) => void notices.push(message) },
                });
                for (const prompt of prompts) await harness.session.prompt(prompt);
                await disposeHarness();
            }
            const said = notices.filter((notice) => notice.startsWith("The agent does not have"));
            expect(said).toEqual([missingTurnsNotice({ prompt: "row 2", end: left })]);
        } finally {
            call.mockRestore();
        }
    });

    it("says once in a session that the block does not fit the window", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body, null, "m".repeat(400_000)));
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow: 16_000,
                ui: { notify: (message) => void notices.push(message) },
            });
            await harness.session.prompt("first");
            await harness.session.prompt("second");

            expect(harness.requests.map(served)).toEqual([["first"], ["first", "ok", "second"]]);
            expect(notices.filter(isOverLimit)).toEqual([
                expect.stringMatching(
                    /with them the request is about 143,\d{3} tokens, and the model can use 12,000, so its requests go out without them\. They cannot come back while they are this large\./,
                ),
            ]);
        } finally {
            call.mockRestore();
        }
    });

    describe("a model whose window Pi states under 16,000 tokens", () => {
        const NOTICE =
            "Eidnara has no context window for this model: the harness states 12,000 tokens, and Eidnara reads a " +
            "window from 16,000 tokens on. It makes no summary to keep this session inside that window. " +
            "The model can cut its answers or refuse a long session; a model with a larger window has more room.";
        const SMALL = "faux-small";
        let notices: string[];

        const opened = async (more: Partial<Parameters<typeof createTestAgentSession>[0]>) => {
            writeUserConfig(CHAIN);
            notices = [];
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
                ...more,
            });
            return harness;
        };

        it("is told of once in a session, with the figure", async () => {
            const { call, transforms } = daemon(keepWindow);
            try {
                const { session } = await opened({ contextWindow: 12_000 });
                for (const turn of ["first", "second", "third"]) await session.prompt(turn);
                expect(transforms.map(({ geometry }) => geometry)).toEqual([
                    undefined,
                    undefined,
                    undefined,
                ]);
                expect(notices).toEqual([NOTICE]);
            } finally {
                call.mockRestore();
            }
        });

        it("is told of once also behind a switch that was called off, and anew in the next session", async () => {
            const { call } = daemon(keepWindow);
            try {
                const { session, sessionManager } = await opened({ contextWindow: 12_000 });
                await session.prompt("first");
                await session.extensionRunner?.emit({
                    type: "session_before_switch",
                    reason: "new",
                });
                await session.prompt("second");
                expect(notices).toEqual([NOTICE]);
                sessionManager.newSession();
                await session.prompt("third");
                expect(notices).toEqual([NOTICE, NOTICE]);
            } finally {
                call.mockRestore();
            }
        });

        it("is told of where the daemon refuses the pass as well", async () => {
            const { call } = daemon(daemonError("store_load_failed"));
            try {
                const { session } = await opened({ contextWindow: 12_000 });
                await session.prompt("first");
                expect(notices).toEqual([NOTICE]);
            } finally {
                call.mockRestore();
            }
        });

        it("is not told of at 16,000 tokens, and not where the model states none", async () => {
            const { call, transforms } = daemon(keepWindow);
            try {
                for (const [contextWindow, isRead] of [
                    [16_000, true],
                    [0, false],
                ] as const) {
                    const { session } = await opened({ contextWindow });
                    for (const turn of ["first", "second"]) await session.prompt(turn);
                    expect([contextWindow, notices]).toEqual([contextWindow, []]);
                    expect(transforms.at(-1)?.geometry !== undefined).toBe(isRead);
                    await disposeHarness();
                }
                expect(transforms).toHaveLength(4);
            } finally {
                call.mockRestore();
            }
        });

        it("is told of once where an open session changes into it", async () => {
            const { call } = daemon(keepWindow);
            try {
                const { session, modelRuntime } = await opened({
                    contextWindow: 200_000,
                    additionalModelId: SMALL,
                    additionalContextWindow: 12_000,
                });
                const large = session.model;
                const small = modelRuntime.getModel("faux", SMALL);
                if (!large || !small) throw new Error("the test session has no second model");
                await session.prompt("first");
                expect(notices).toEqual([]);
                for (const model of [small, large, small]) {
                    await session.setModel(model);
                    await session.prompt("on");
                }
                expect(notices).toEqual([NOTICE]);
            } finally {
                call.mockRestore();
            }
        });

        it("still has the tools and the guidance that Eidnara registers in each request", async () => {
            const { call } = daemon(keepWindow);
            const tools = [
                "eidnara_memory",
                "eidnara_note",
                "eidnara_reduce",
                "eidnara_search",
                "todowrite",
            ];
            const offered: string[][] = [];
            const answer: FauxResponseStep = ({ messages }) => {
                offered.push(
                    getCurrentTools(messages)
                        .map(({ name }) => name)
                        .sort(),
                );
                return fauxAssistantMessage("ok");
            };
            try {
                // Pi enables of these the ones that an extension registered.
                const h = await opened({ contextWindow: 12_000, tools });
                h.respond([answer, answer]);
                for (const turn of ["first", "second"]) await h.session.prompt(turn);
                expect(offered).toEqual([tools, tools]);
                const guidance = "Pass the COMPLETE updated todo list every time.";
                const guided = h.requests.map(({ systemPrompt }) =>
                    systemPrompt?.includes(guidance),
                );
                expect(guided).toEqual([true, true]);
                expect(notices).toEqual([NOTICE]);
            } finally {
                call.mockRestore();
            }
        });
    });

    it("says once in a session that two requests in a row went out without the summary that it has", async () => {
        writeUserConfig(CHAIN);
        let isAnswered = true;
        const { call } = daemon((body) => {
            if (isAnswered) return additive(body, { mid: rowsOf(body).at(-1)?.id, sequence: 1 });
            throw Object.assign(new Error("transform refused"), { code: "store_load_failed" });
        });
        const notices: string[] = [];
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                ui: { notify: (message) => void notices.push(message) },
            });
            const said = () => notices.filter((notice) => notice === BARE_NOTICE).length;
            for (const [prompt, answered, times] of [
                ["first", true, 0],
                ["second", false, 0],
                ["third", false, 1],
                ["fourth", false, 1],
            ] as const) {
                isAnswered = answered;
                await harness.session.prompt(prompt);
                expect([prompt, said()]).toEqual([prompt, times]);
            }
        } finally {
            call.mockRestore();
        }
    });

    it("waits for a daemon that does not answer where Pi's own messages are longer than the model takes", async () => {
        writeUserConfig(CHAIN);
        const { call } = daemon(keepWindow);
        const answers = call.getMockImplementation() as (input: Json) => Promise<unknown>;
        const waits: string[] = Object.values(SUMMARY_WAIT_NOTICES);
        try {
            for (const [words, told, counted] of [
                [20_000, [SUMMARY_WAIT_NOTICES.absent], 0],
                // Pi counts the request before in the room that Eidnara leaves for an answer.
                [20_000, [SUMMARY_WAIT_NOTICES.absent], 15_900],
                // Over what Eidnara fills, and not over the window.
                [15_000, [], 0],
            ] as const) {
                let looks = 0;
                call.mockImplementation((async (input: Json) => {
                    if (input.method === "transform.boundary" && (looks += 1) === 1)
                        throw Object.assign(new Error("connect"), { code: "ECONNREFUSED" });
                    return answers(input);
                }) as never);
                const notices: string[] = [];
                const manager = SessionManager.inMemory(root);
                manager.appendMessage(userMessage("word ".repeat(words), 1_000));
                if (counted > 0) {
                    const answer = fauxAssistantMessage("ok");
                    Object.assign(answer, { provider: "faux", model: "faux-model" });
                    Object.assign(answer.usage, { input: counted, totalTokens: counted });
                    manager.appendMessage(answer);
                }
                harness = await createTestAgentSession({
                    cwd: root,
                    extensionFactories: [eidnaraPiExtension],
                    contextWindow: 16_000,
                    sessionManager: manager,
                    ui: { notify: (message) => void notices.push(message) },
                });
                await harness.session.prompt("go on");
                expect(notices.filter((notice) => waits.includes(notice))).toEqual([...told]);
                expect(looks).toBe(1 + told.length);
                expect(harness.requests).toHaveLength(1);
                await disposeHarness();
            }
        } finally {
            call.mockRestore();
        }
    });

    it("goes on where showing that notice fails, and shows it with a later request", async () => {
        writeUserConfig({});
        const { call } = daemon((body) => additive(body, null, "m".repeat(400_000)));
        const logged = spyOn(loggerModule.sessionLog, "info");
        const notices: string[] = [];
        let fails = true;
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
                contextWindow: 16_000,
                ui: {
                    notify: (message) => {
                        if (!isOverLimit(message)) return;
                        if (fails) {
                            fails = false;
                            throw new Error("this context was replaced");
                        }
                        notices.push(message);
                    },
                },
            });
            for (const turn of ["first", "second", "third"]) await harness.session.prompt(turn);

            expect(harness.requests).toHaveLength(3);
            expect(notices).toHaveLength(1);
            const lines = logged.mock.calls.map(([, message]) => message);
            expect(lines.filter((line) => line.includes("notice not shown"))).toHaveLength(1);
            expect(lines.join("\n")).not.toContain("context transform declined");
        } finally {
            logged.mockRestore();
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

    it("ends the pass of a prompt that the user aborts while the daemon is asked, and sends no transform for it", async () => {
        writeUserConfig({});
        const transforms: Json[] = [];
        const question = () => ({
            asked: Promise.withResolvers<void>(),
            answer: Promise.withResolvers<Json>(),
        });
        let look = question();
        const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async (input) => {
                const body = input.body as Json;
                if (input.method === "transform.boundary") {
                    const { asked, answer } = look;
                    asked.resolve();
                    // The transport ends a call whose signal is aborted, whatever the daemon does.
                    return await new Promise((resolve, reject) => {
                        answer.promise.then(resolve);
                        input.signal?.addEventListener("abort", () => reject(input.signal?.reason));
                    });
                }
                if (input.method !== "transform") return { state: "accepted" };
                transforms.push(body);
                return additive(body);
            },
        );
        try {
            harness = await createTestAgentSession({
                cwd: root,
                extensionFactories: [eidnaraPiExtension],
            });
            const aborted = harness.session.prompt("first").catch(() => undefined);
            await look.asked.promise;
            const ended = harness.session.abort().then(() => "ended");
            const waits = Bun.sleep(3_000).then(() => "waits for the daemon");
            // The daemon has not answered yet, so the abort alone can end the prompt.
            expect(await Promise.race([ended, waits])).toBe("ended");
            await aborted;
            look.answer.resolve({ anchors: [] });
            await Bun.sleep(20);
            expect(transforms).toHaveLength(0);

            // The same question of a prompt that goes on.
            look = question();
            const second = harness.session.prompt("second");
            await look.asked.promise;
            look.answer.resolve({ anchors: [] });
            await second;
            expect(transforms).toHaveLength(1);
            expect(harness.requests.slice(-1).map(blockServed)).toEqual([true]);
        } finally {
            look.answer.resolve({ anchors: [] });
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
        ["both", ["read", "eidnara_reduce", "todowrite"], [true, true], CHAIN],
        ["neither", ["read", "eidnara_search"], [false, false], CHAIN],
        ["the task list alone", ["read", "todowrite"], [false, true], CHAIN],
        ["both, for drops alone", ["eidnara_reduce", "todowrite"], [true, true], EDITS],
    ])("reports the tools a tool list of Pi's keeps: %s", async (_, tools, kept, config) => {
        writeUserConfig(config);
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
        ["without its marks beside eidnara_reduce", ["read", "eidnara_reduce"], SHOWN, CHAIN],
        ["without its marks where it has drops alone", ["read", "eidnara_reduce"], SHOWN, EDITS],
        ["as written where the list leaves eidnara_reduce out", ["read"], STREAMED, CHAIN],
    ])("streams and saves a session's answer %s", async (_, tools, shown, config) => {
        writeUserConfig(config);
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
