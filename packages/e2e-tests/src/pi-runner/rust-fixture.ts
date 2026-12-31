import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { EVAL_RUNNER } from "../rust-runner/daemon-examples";
import { noteFixtureRoot, removeFixtureRoot } from "../rust-runner/fixture-root";
import {
    buildDaemonExample,
    buildDirectHostFixture,
    HermeticHostStack,
} from "../rust-runner/hermetic-host";
import { PI_PLUGIN_ROOT, REPO_ROOT } from "./spawn";

type Json = Record<string, unknown>;

export const COVERED = 40;
export const MESSAGES = 50;
export const BASE_MS = Date.UTC(2026, 0, 1);
export const body = (n: number) => `message ${n} body`;
export const TOOL_CALL_ID = "call-covered-end";

export function textOf(message: unknown): string {
    const record = message as { content?: unknown; parts?: unknown } | undefined;
    const content = record?.content ?? record?.parts;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as { type?: string; text?: string }[])
        .filter((part) => part.type === "text")
        .map((part) => part.text ?? "")
        .join("");
}

/** A deterministic memory object id for `label`, in the kernel's `mem_` id shape. */
export function memoryId(label: string): string {
    return `mem_${createHash("sha256").update(label).digest("hex").slice(0, 32)}`;
}

export function occurrences(haystack: string, needle: string): number {
    return haystack.split(needle).length - 1;
}

/** The id and the text of each message of a transcript, by its number from 1. */
export interface Told {
    id: (n: number) => string;
    text: (n: number) => string;
}

const OWN_TOLD: Told = { id: (n) => `m${n}`, text: body };

/**
 * Writes `m1`..`m<count>`, or what `told` names, alternating user and assistant text. With `toolResultAt`,
 * message `toolResultAt - 1` is an assistant tool call and `toolResultAt` its `toolResult`.
 */
export function writeTextSession(
    path: string,
    sessionId: string,
    cwd: string,
    count: number,
    toolResultAt?: number,
    { id, text }: Told = OWN_TOLD,
): void {
    const lines = [
        JSON.stringify({
            type: "session",
            version: 3,
            id: sessionId,
            timestamp: new Date(BASE_MS).toISOString(),
            cwd,
        }),
    ];
    for (let n = 1; n <= count; n += 1) {
        const timestamp = BASE_MS + n * 1_000;
        const message =
            n === toolResultAt
                ? {
                      role: "toolResult",
                      toolCallId: TOOL_CALL_ID,
                      toolName: "read",
                      content: [{ type: "text", text: text(n) }],
                      isError: false,
                      timestamp,
                  }
                : n % 2 === 1 && n !== (toolResultAt ?? 0) - 1
                  ? { role: "user", content: [{ type: "text", text: text(n) }], timestamp }
                  : {
                        role: "assistant",
                        content:
                            n === (toolResultAt ?? 0) - 1
                                ? [
                                      {
                                          type: "toolCall",
                                          id: TOOL_CALL_ID,
                                          name: "read",
                                          arguments: { path: "notes.md" },
                                      },
                                  ]
                                : [{ type: "text", text: text(n) }],
                        api: "anthropic-messages",
                        provider: "anthropic",
                        model: "claude-sonnet-4-5",
                        usage: {
                            input: 0,
                            output: 0,
                            cacheRead: 0,
                            cacheWrite: 0,
                            totalTokens: 0,
                            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
                        },
                        stopReason: n === (toolResultAt ?? 0) - 1 ? "toolUse" : "stop",
                        timestamp,
                    };
        lines.push(
            JSON.stringify({
                type: "message",
                id: id(n),
                parentId: n === 1 ? null : id(n - 1),
                timestamp: new Date(timestamp).toISOString(),
                message,
            }),
        );
    }
    writeFileSync(path, `${lines.join("\n")}\n`);
}

export function openCodeTranscript(
    sessionId: string,
    count: number,
    { id, text }: Told = OWN_TOLD,
): Json[] {
    return Array.from({ length: count }, (_, index) => {
        const n = index + 1;
        const user = n % 2 === 1;
        return {
            info: {
                id: id(n),
                sessionID: sessionId,
                role: user ? "user" : "assistant",
                time: { created: BASE_MS + n * 1_000 },
                ...(user ? {} : { providerID: "anthropic", modelID: "claude-sonnet-4-5" }),
            },
            parts: [{ id: `p${n}`, type: "text", text: text(n) }],
        };
    });
}

export interface Binaries {
    fixtureBin: string;
    evalRunner: string;
}

export function buildBinaries(): Promise<Binaries> {
    return Promise.all([buildDirectHostFixture(), buildDaemonExample(EVAL_RUNNER)]).then(
        ([fixtureBin, evalRunner]) => ({ fixtureBin, evalRunner }),
    );
}

/**
 * Seeds `sessions` into a fresh store under `parent`, or under a root it makes, `segments`
 * two-message segments each (or the count selected for each session), then starts the fixture over it.
 * `prepareSeed` can change the disposable seeded state before the daemon opens it. Where the stores
 * do not open, the fixture stops and removes the root it made.
 */
export async function startFixture(
    binaries: Binaries,
    sessions: string[],
    parent?: string,
    segments: number | ReadonlyMap<string, number> = COVERED / 2,
    prepareSeed?: (dataDir: string) => void,
): Promise<{ root: string; stack: HermeticHostStack }> {
    const { fixtureBin, evalRunner } = binaries;
    const root =
        parent ?? noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-rust-"))));
    const dataDir = noteFixtureRoot(mkdtempSync(join(root, "data-")));
    for (const session of sessions) {
        const count = typeof segments === "number" ? segments : segments.get(session);
        if (count === undefined) throw new Error(`no segment count for ${session}`);
        const result = spawnSync(
            evalRunner,
            [
                "scale-seed",
                "--state-root",
                dataDir,
                "--session",
                session,
                "--segments",
                String(count),
            ],
            { encoding: "utf8" },
        );
        if (result.status !== 0) throw new Error(`scale-seed failed: ${result.stderr}`);
    }
    prepareSeed?.(dataDir);
    const stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000 });
    try {
        await awaitStore(stack, root);
    } catch (error) {
        try {
            await stack.stop();
            if (parent === undefined) removeFixtureRoot(root);
        } catch {
            // The caller needs the reason the stores did not open more than the failed teardown.
        }
        throw error;
    }
    return { root, stack };
}

/**
 * The fixture opens its context store and then its kernel store after it reports ready. A pass sent
 * before the first is open declines. A session's first pass sent before the second is open renders m0
 * without project memory, and the pass that finds the kernel store open rebuilds m0 from every
 * published row. The kernel read names no object, so its answer is small whatever the store holds.
 */
export async function awaitStore(stack: HermeticHostStack, root: string): Promise<void> {
    const deadline = Date.now() + 60_000;
    const project = resolve(root);
    const identity = { project_root: project, harness: "opencode", session: "store-probe" };
    const ask = (method: string, extra: Json = {}) =>
        stack.contextRequest(
            identity,
            { ...extra, method, session_id: identity.session },
            Math.max(0, deadline - Date.now()),
        );
    for (;;) {
        let opening: unknown;
        try {
            await ask("session.status");
            const { state } = (await ask("kernel.read", {
                project_root: project,
                surface: "explicit_search",
                object_ids: [],
            })) as { state?: { kind?: string; reason?: string } };
            if (state?.kind === "available") return;
            opening = new Error(`the kernel store did not open: ${JSON.stringify(state)}`);
            if (state?.reason !== "store_starting") throw opening;
        } catch (error) {
            if ((error as { code?: unknown }).code !== "store_unavailable") throw error;
            opening = error;
        }
        await Bun.sleep(100);
        if (Date.now() > deadline) throw opening;
    }
}

export async function pluginModules() {
    const opencode = join(REPO_ROOT, "packages/opencode-plugin/src");
    const [adapter, transport, maps, limits, ahead, logger, agent, extension] = await Promise.all([
        import(join(opencode, "hooks/context/opencode-transform-adapter.ts")),
        import(join(opencode, "hooks/context/module-transport.ts")),
        import(join(opencode, "shared/bounded-session-map.ts")),
        import(join(opencode, "hooks/context/event-resolvers.ts")),
        import(join(opencode, "hooks/context/request-ahead.ts")),
        import(join(opencode, "shared/logger.ts")),
        import(join(PI_PLUGIN_ROOT, "src/__tests__/agent-session.ts")),
        import(join(PI_PLUGIN_ROOT, "src/index.ts")),
    ]);
    return { adapter, transport, maps, limits, ahead, logger, agent, extension };
}

/** A turn that a faux provider answers with. */
export function assistantTurn(content: unknown[], stopReason: "stop" | "toolUse") {
    return {
        role: "assistant",
        content,
        api: "faux",
        provider: "faux",
        model: "faux-model",
        usage: {
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
            totalTokens: 0,
            cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
        },
        stopReason,
        timestamp: Date.now(),
    };
}

/** What a scripted tool call needs of an in-process Pi session. */
export interface ScriptedPiSession {
    session: { prompt(text: string): Promise<void>; messages: { role?: string }[] };
    respond(steps: unknown[]): void;
    dispose(): Promise<void>;
}

/**
 * Waits until Pi has ended the compaction at work, if there is one. Pi writes its row ahead of that end, and takes no
 * prompt and no move in the session's tree until then.
 */
export async function compactionEnd(session: { isCompacting: boolean }): Promise<void> {
    for (const end = Date.now() + 60_000; session.isCompacting; await Bun.sleep(10))
        if (Date.now() > end) throw new Error("a compaction did not end within a minute");
}

let toolCalls = 0;

/** The text of the result of one call of the tool `name` in the open session `harness`. */
export async function toolResult(
    harness: ScriptedPiSession,
    name: string,
    args: Json,
): Promise<string> {
    toolCalls += 1;
    const id = `call-tool-${toolCalls}`;
    harness.respond([
        assistantTurn([{ type: "toolCall", id, name, arguments: args }], "toolUse"),
        assistantTurn([{ type: "text", text: "done" }], "stop"),
    ]);
    await harness.session.prompt("Use the tool.");
    const results = harness.session.messages as { role?: string; toolCallId?: string }[];
    return textOf(
        results.find(({ role, toolCallId }) => role === "toolResult" && toolCallId === id),
    );
}

/** `toolResult` in a session of its own. */
export async function callTool(
    open: (options: Json) => Promise<ScriptedPiSession>,
    name: string,
    args: Json,
): Promise<string> {
    const setup = await open({ tools: [name] });
    try {
        return await toolResult(setup, name, args);
    } finally {
        await setup.dispose();
    }
}

export function userConfig(configHome: string, connectionFile: string, extra: Json = {}): void {
    mkdirSync(join(configHome, "eidnara"), { recursive: true });
    writeFileSync(
        join(configHome, "eidnara", "eidnara.jsonc"),
        JSON.stringify({
            history_summarizer: { model: "fixture/deterministic" },
            host: { connection_file: connectionFile },
            memory: { auto_search: { enabled: false } },
            ...extra,
        }),
    );
}

export interface PiRun {
    harness: {
        session: {
            prompt(text: string): Promise<void>;
            messages: unknown[];
            navigateTree(id: string): Promise<unknown>;
            isCompacting: boolean;
        };
        requests: { messages: unknown[]; systemPrompt: string | undefined }[];
        dispose(): Promise<void>;
    };
    close(): Promise<void>;
}

/**
 * Opens a Pi session over a fresh transcript of `writeTextSession` with the plugin dialing `stack`. With `notify` it has
 * an interface, whose notices go there.
 */
export async function openPiSession(
    root: string,
    stack: HermeticHostStack,
    sessionId: string,
    project: string,
    settings?: Record<string, unknown>,
    toolResultAt?: number,
    count = MESSAGES,
    tools?: string[],
    told?: Told,
    notify?: (notice: string) => void,
): Promise<PiRun> {
    const modules = await pluginModules();
    const configHome = join(root, `${sessionId}-config`);
    mkdirSync(project, { recursive: true });
    userConfig(configHome, stack.connectionFile);
    const file = join(root, `${sessionId}.jsonl`);
    writeTextSession(file, sessionId, project, count, toolResultAt, told);
    const saved = process.env.XDG_CONFIG_HOME;
    const restore = () => {
        if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = saved;
    };
    process.env.XDG_CONFIG_HOME = configHome;
    try {
        modules.extension.__test.clearPiEidnaraActive();
        const harness = await modules.agent.createTestAgentSession({
            cwd: project,
            extensionFactories: [modules.extension.default],
            sessionManager: modules.agent.openSessionFile(file, project),
            contextWindow: 1_000_000,
            settings,
            ...(tools ? { tools } : {}),
            ...(notify ? { ui: { notify } } : {}),
        });
        return {
            harness,
            async close() {
                try {
                    await harness.dispose();
                } finally {
                    restore();
                }
            },
        };
    } catch (error) {
        restore();
        throw error;
    }
}

export const CROSS_ROOT = "this session is not open on this route; start a new session.";

export function noteCall(
    client: { call(args: Record<string, unknown>): Promise<unknown> },
    sessionId: string,
    projectRoot: string,
): Promise<unknown> {
    return client.call({
        sessionId,
        projectRoot,
        method: "eidnara_note",
        body: { name: "eidnara_note", arguments: { action: "read" } },
    });
}

export function untagged(text: string): string {
    return text.replace(/^(<!--[^>]*-->\n)?§\d+§ /, "");
}

/** The `## a-b` ranges an m0 text renders, oldest first. */
export function segmentRanges(m0: string): string[] {
    return [...m0.matchAll(/^## (\d+-\d+) ·/gm)].map((match) => match[1] as string);
}

/**
 * Gives the last compaction in the entries of a Pi session the text that builds up to 26 December 2026 wrote: the history
 * as it was last written anew, without the summaries that came since. Returns what is left out.
 */
export function compactAsEarlierBuild(entries: Json[]): string {
    const compaction = entries.filter(({ type }) => type === "compaction").at(-1);
    const [history = "", since, ...others] = String(compaction?.summary).split(
        "\n\n<session-history-since>\n",
    );
    if (!compaction || since === undefined || others.length > 0)
        throw new Error("Pi's last compaction has no summaries behind the history");
    const digest = createHash("sha256").update(history).digest("hex");
    compaction.summary = history;
    compaction.details = { ...(compaction.details as Json), eidnaraSummarySha256: digest };
    return since;
}
