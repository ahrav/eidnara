/**
 * Outside seat h720: one Pi process of a cell. Pi's own agent loop runs here over a scripted (faux) model, with the
 * plugin as its extension and the real fixture daemon behind it. The process walks the cell's steps from `startStep`
 * on: the turns of the conversation, Eidnara's edit as the daemon makes it, and the person's act at its moment.
 */
import { pluginModules } from "../src/pi-runner/rust-fixture";
import { emit, type Json, MARK, numberOf, rangesIn, requestView, rpc, textFor, textOf, usageOf } from "./lib";

export interface Step {
    op: string;
    /** turn: the prompt's number; tree, fork: the number of the prompt that she goes back to. */
    n?: number;
    /** turn: what the answer says of the window. */
    input?: number;
    /** turn: how the model's answer goes: said, stopped by Escape, an error that Pi tries again, or the process dies there. */
    answer?: "say" | "abort" | "error" | "kill";
    /** compact: the words behind the command. */
    words?: string;
    /** killAt: the event at which the process ends itself. */
    at?: string;
    ms?: number;
    /** tree: whether Pi writes a summary of the branch that she leaves. */
    summarize?: boolean;
    /** tree: to the newest compaction row of the file, wherever it stands. */
    row?: number;
    /** second: the first process goes on at once, and a later `join` waits for the second. */
    detach?: boolean;
    /** second: the steps of the second process. */
    steps?: Step[];
    act?: string;
}
export interface Spec {
    rpc: string;
    events: string;
    session: string;
    project: string;
    file: string;
    configHome: string;
    label: string;
    steps: Step[];
    startStep: number;
    forkedFrom?: string;
    window: number;
    tokens: number;
    /** The cells of the cut: the session has the tools `read` and `eidnara_reduce`. */
    cut?: boolean;
    /** The window of the second model of the session, which a switch goes to. */
    otherWindow?: number;
}

const spec = JSON.parse(process.env.H720_SPEC as string) as Spec;
const out = (event: Json) => emit(spec.events, { who: spec.label, ...event });
const state = {
    step: spec.startStep,
    input: 20_000,
    killAt: undefined as string | undefined,
    during: undefined as { at: string; act: string; n?: number } | undefined,
    pending: undefined as Promise<unknown> | undefined,
    abortAt: undefined as string | undefined,
    /** The key that the plugin named the daemon in its latest pass: the session's id, or a line's own with the prototype. */
    key: undefined as string | undefined,
};
function die(where: string): never {
    out({ ev: "killed", where, step: state.step });
    process.kill(process.pid, "SIGKILL");
    for (;;) Bun.sleepSync(1_000);
}

const { transport, agent, extension } = await pluginModules();
const original = transport.HostModuleTransport.prototype.call;
transport.HostModuleTransport.prototype.call = async function recorded(
    this: unknown,
    args: { method: string; body: Json },
) {
    const logged = args.method === "transform" || args.method === "transform.boundary";
    if (args.method === "transform" && typeof args.body?.session_id === "string") state.key = args.body.session_id;
    const body = args.body ?? {};
    const rows = (body.native_messages as { id: string }[] | undefined)?.map(({ id }) => id);
    if (logged)
        out({
            ev: "call",
            step: state.step,
            method: args.method,
            key: body.session_id,
            boundary: body.boundary,
            base: body.base_revision,
            prev: body.previous_output_revision,
            rows: rows ? [rows.length, rows[0], rows.at(-1)] : undefined,
        });
    try {
        if (args.method === "transform" && state.abortAt === "pass-sent") {
            state.abortAt = undefined;
            out({ ev: "escape", where: "pass-sent", step: state.step });
            void session.abort();
        }
        const answer = (await original.call(this, args)) as Json;
        if (args.method === "transform" && state.abortAt === "pass-answered") {
            state.abortAt = undefined;
            out({ ev: "escape", where: "pass-answered", step: state.step });
            void session.abort();
        }
        if (logged) {
            const run = answer?.history_summarizer as Json | undefined;
            out({
                ev: "answer",
                step: state.step,
                method: args.method,
                status: answer?.status,
                action: answer?.action,
                boundary: answer?.boundary,
                committed: answer?.committed,
                rowVersion: answer?.row_version,
                reconcile: answer?.reconcile_pending,
                output: answer?.output_revision,
                fired: run?.fired,
                noFire: run?.no_fire,
                materialize: answer?.materialize_reason,
                anchors: (answer?.anchors as Json[] | undefined)?.slice(0, 3),
                ops: (answer?.operations as Json[] | undefined)?.map((op) =>
                    op.op === "keep"
                        ? `keep:${op.source}:${op.start}+${op.count}`
                        : `insert:${(op.values as unknown[]).length}`,
                ),
            });
        }
        if (args.method === "transform" && state.killAt === "pass") die("pass");
        return answer;
    } catch (error) {
        if (logged) out({ ev: "thrown", step: state.step, method: args.method, error: String(error).slice(0, 300) });
        throw error;
    }
};

process.env.XDG_CONFIG_HOME = spec.configHome;
extension.__test.clearPiEidnaraActive();
type Pi = { on(event: string, handler: (event: Json, ctx: unknown) => unknown): void };
const notices: string[] = [];
/** Stands ahead of the plugin, so that it hears each event first. */
const probes = (pi: Pi): void => {
    pi.on("message_end", ({ message }) => {
        const answer = message as Json;
        return answer.role === "assistant" && answer.stopReason !== "aborted" && answer.stopReason !== "error"
            ? { message: { ...answer, usage: usageOf(state.input) } }
            : undefined;
    });
    for (const name of ["agent_end", "session_before_compact", "session_compact", "session_compact_failed", "session_tree", "session_before_tree"])
        pi.on(name, (event) => {
            out({
                ev: "pi",
                name,
                step: state.step,
                ...(name === "session_compact" ? { fromExtension: (event as Json).fromExtension } : {}),
                ...(name === "session_before_compact" ? { reason: (event as Json).reason } : {}),
            });
            if (state.killAt === name) die(name);
            const during = state.during;
            if (during && during.at === name) {
                state.during = undefined;
                // Her act falls while Pi is busy with the event: it is begun here and not waited for.
                const done = (result: unknown) =>
                    out({ ev: "during", at: name, act: during.act, step: state.step, result: JSON.stringify(result ?? null).slice(0, 300) });
                const failed = (error: unknown) => done({ threw: String(error).slice(0, 240) });
                try {
                    if (during.act === "prompt") {
                        harness.respond([answers({ op: "turn", n: during.n }, "say")] as never);
                        state.pending = session.prompt(textFor(during.n as number, spec.tokens)).then(() => done("sent"), failed);
                    } else if (during.act === "tree")
                        state.pending = session.navigateTree(String(idOfNumber(during.n as number))).then(done, failed);
                    else if (during.act === "escape") done((session as unknown as { abortCompaction(): void }).abortCompaction());
                    else if (during.act === "compact") state.pending = session.compact().then(done, failed);
                    else if (during.act === "model")
                        state.pending = session.setModel(harness.modelRuntime.getModel("faux", "faux-other")).then(done, failed);
                } catch (error) {
                    failed(error);
                }
            }
        });
};
const harness = await agent.createTestAgentSession({
    cwd: spec.project,
    extensionFactories: [probes, extension.default],
    sessionManager: agent.openSessionFile(spec.file, spec.project),
    contextWindow: spec.window,
    additionalModelId: "faux-other",
    additionalContextWindow: spec.otherWindow ?? spec.window,
    settings: {
        compaction: { enabled: true, keepRecentTokens: 1 },
        retry: { enabled: true, maxRetries: 2, baseDelayMs: 50 },
    },
    ui: { notify: (text: string, kind?: string) => void notices.push(`${kind ?? "info"}: ${text}`) },
    ...(spec.cut ? { tools: ["read", "eidnara_reduce"] } : {}),
    ...(spec.forkedFrom ? { startEvent: { reason: "fork", previousSessionFile: spec.forkedFrom } } : {}),
});
const session = harness.session as unknown as {
    prompt(text: string): Promise<void>;
    navigateTree(id: string, options?: Json): Promise<unknown>;
    compact(words?: string): Promise<unknown>;
    abort(): Promise<void>;
    setModel(model: unknown): Promise<void>;
    isCompacting: boolean;
    isStreaming: boolean;
    model: { id: string; contextWindow: number } | undefined;
    messages: Json[];
};
const manager = harness.sessionManager as unknown as {
    getBranch(): Json[];
    getEntries(): Json[];
    getLeafId(): string | null;
    getSessionId(): string;
    getSessionFile(): string | undefined;
    createBranchedSession(leaf: string): string | undefined;
};
/** The numbers of the branch's messages in its order, and what else stands on it. */
function branchView(): Json {
    const branch = manager.getBranch();
    return {
        leaf: manager.getLeafId(),
        numbers: branch.flatMap((entry) => (entry.type === "message" ? (numberOf(entry.message) ?? []) : [])),
        compactions: branch
            .filter((entry) => entry.type === "compaction")
            .map((entry) => ({
                id: entry.id,
                firstKept: entry.firstKeptEntryId,
                sequence: (entry.details as Json | undefined)?.sequence,
                fromHook: entry.fromHook,
                ranges: rangesIn(String(entry.summary ?? "")),
                head: String(entry.summary ?? "").slice(0, 80),
            })),
        branchSummaries: branch.filter((entry) => entry.type === "branch_summary").length,
        entries: manager.getEntries().length,
    };
}
const idOfNumber = (n: number): string | undefined =>
    manager.getEntries().find((entry) => entry.type === "message" && numberOf(entry.message) === n)?.id as
        | string
        | undefined;
out({ ev: "opened", step: state.step, session: manager.getSessionId(), file: spec.file, branch: branchView() });

const assistant = (text: string, extra: Json = {}) => ({
    role: "assistant",
    content: [{ type: "text", text }],
    api: "faux",
    provider: "faux",
    model: "faux-model",
    usage: usageOf(state.input),
    stopReason: "stop",
    timestamp: Date.now(),
    ...extra,
});
/** How the marked output begins in a request, with the tag that the daemon wrote ahead of it, or nothing where it is not there. */
const markHeadOf = (messages: unknown[]): string | undefined => {
    const result = (messages as Json[]).find((message) => JSON.stringify(message.content ?? "").includes(MARK));
    return result ? `${String(result.role)}: ${textOf(result).slice(0, 24)}` : undefined;
};
/** One answer of the scripted model. It writes down what it was asked. */
const answers = (step: Step, how: "say" | "abort" | "error" | "kill") =>
    async (context: { messages: { role?: string }[] }) => {
        const messages = context.messages.filter((message) => message.role !== "system");
        out({ ev: "request", step: state.step, n: step.n, how, view: requestView(messages), branch: branchView(), ...(spec.cut ? { markHead: markHeadOf(messages) } : {}) });
        if (how === "kill") die("model");
        if (how === "abort") {
            void session.abort();
            await Bun.sleep(60);
        }
        if (how === "error")
            return assistant("", { content: [], stopReason: "error", errorMessage: "503 Service Unavailable: overloaded_error" });
        return assistant(textFor((step.n as number) + 1, spec.tokens));
    };
/** The tag that the daemon gave the marked output, as the model sees it in its request. */
function tagOfMark(messages: unknown[]): string | undefined {
    const result = (messages as Json[]).find((message) => message.role === "toolResult" && JSON.stringify(message.content ?? "").includes(MARK));
    return /§(\d+)§/.exec(JSON.stringify(result?.content ?? ""))?.[1];
}
/** A turn in which the model calls a tool once and then answers: `read` of the marked file, or `eidnara_reduce` of the marked output. */
const toolTurn = (step: Step, tool: "read" | "reduce", behind: "say" | "abort" | "kill") => [
    async (context: { messages: { role?: string }[] }) => {
        const messages = context.messages.filter((message) => message.role !== "system");
        out({ ev: "request", step: state.step, n: step.n, how: `${tool}-call`, view: requestView(messages), branch: branchView() });
        const drop = tool === "reduce" ? tagOfMark(messages) : undefined;
        if (tool === "reduce") out({ ev: "asks-cut", step: state.step, drop });
        return assistant(`I call ${tool}.`, {
            content: [
                { type: "text", text: `I call ${tool}.` },
                tool === "read"
                    ? { type: "toolCall", id: `call-read-${step.n}`, name: "read", arguments: { path: "out-1.txt" } }
                    : { type: "toolCall", id: `call-reduce-${step.n}`, name: "eidnara_reduce", arguments: { drop: drop ?? "0" } },
            ],
            stopReason: "toolUse",
        });
    },
    answers(step, behind),
];
async function idle(): Promise<void> {
    for (const end = Date.now() + 60_000; session.isCompacting || session.isStreaming; await Bun.sleep(10))
        if (Date.now() > end) throw new Error("the session did not come to rest within a minute");
}
async function endOfStep(step: Step): Promise<void> {
    out({
        ev: "step",
        step: state.step,
        op: step.op,
        n: step.n,
        branch: branchView(),
        notices: notices.splice(0),
        key: state.key,
        daemon: await rpc(spec.rpc, "daemon", { session: state.key ?? manager.getSessionId() }).catch((error) => ({ error: String(error).slice(0, 200) })),
    });
}

let code = 0;
try {
    for (; state.step < spec.steps.length; state.step += 1) {
        const step = spec.steps[state.step] as Step;
        if (step.op === "read-turn" || step.op === "reduce-turn") {
            state.input = step.input ?? 20_000;
            await rpc(spec.rpc, "script").catch(() => undefined);
            harness.respond(toolTurn(step, step.op === "read-turn" ? "read" : "reduce", (step.answer as "say" | "abort" | "kill" | undefined) ?? "say") as never);
            await session.prompt(textFor(step.n as number, spec.tokens)).catch((error) => out({ ev: "prompt-threw", step: state.step, n: step.n, error: String(error).slice(0, 300) }));
            const reduced = session.messages.filter((message) => message.role === "toolResult" && String(message.toolCallId).startsWith("call-reduce-")).at(-1);
            if (reduced) out({ ev: "cut-answer", step: state.step, text: JSON.stringify(reduced.content).slice(0, 300) });
            await Bun.sleep(350);
            await idle();
        } else if (step.op === "turn") {
            state.input = step.input ?? 20_000;
            await rpc(spec.rpc, "script").catch(() => undefined);
            const how = step.answer ?? "say";
            harness.respond(
                (how === "error" ? [answers(step, "error"), answers(step, "say")] : [answers(step, how)]) as never,
            );
            const began = performance.now();
            await session.prompt(textFor(step.n as number, spec.tokens)).catch((error) => out({ ev: "prompt-threw", step: state.step, n: step.n, error: String(error).slice(0, 300) }));
            out({ ev: "turn-ms", step: state.step, n: step.n, ms: Math.round((performance.now() - began) * 100) / 100 });
            // The eviction follows the turn's end. A step that is `fast` goes on at once, as a program does that drives Pi.
            if (step.ms !== 0) {
                await Bun.sleep(step.ms ?? 350);
                await idle();
            }
        } else if (step.op === "block") await rpc(spec.rpc, "block");
        else if (step.op === "blocked") await rpc(spec.rpc, "blocked");
        else if (step.op === "release") {
            out({ ev: "released", answer: await rpc(spec.rpc, "release") });
            await Bun.sleep(150);
        } else if (step.op === "settle") {
            await rpc(spec.rpc, "settled");
            await Bun.sleep(step.ms ?? 150);
            await idle();
        } else if (step.op === "sleep") await Bun.sleep(step.ms ?? 100);
        else if (step.op === "tree") {
            const to = step.row !== undefined
                ? (manager.getEntries().filter((entry) => entry.type === "compaction").at(step.row)?.id as string | undefined)
                : idOfNumber(step.n as number);
            const result = await session
                .navigateTree(String(to), step.summarize ? { summarize: true } : {})
                .catch((error) => ({ threw: String(error).slice(0, 300) }));
            out({ ev: "tree", step: state.step, to, n: step.n, result: JSON.stringify(result).slice(0, 300) });
        } else if (step.op === "compact") {
            const result = await session.compact(step.words).catch((error) => ({ threw: String(error).slice(0, 300) }));
            await idle();
            out({ ev: "compact", step: state.step, words: step.words, result: JSON.stringify(result).slice(0, 400) });
        } else if (step.op === "model") {
            const other = harness.modelRuntime.getModel("faux", session.model?.id === "faux-other" ? "faux-model" : "faux-other");
            const result = await session.setModel(other).catch((error) => ({ threw: String(error).slice(0, 300) }));
            out({ ev: "model", step: state.step, now: session.model?.id, window: session.model?.contextWindow, result: JSON.stringify(result ?? null) });
        } else if (step.op === "second") {
            out({
                ev: "second",
                step: state.step,
                answer: await rpc(spec.rpc, "second", { steps: step.steps, detach: step.detach === true }),
            });
        } else if (step.op === "join") {
            out({ ev: "joined", step: state.step, answer: await rpc(spec.rpc, "join") });
        } else if (step.op === "abortAt") {
            state.abortAt = step.at;
        } else if (step.op === "fork") {
            const prompt = step.n === undefined ? undefined : manager.getEntries().find((entry) => entry.id === idOfNumber(step.n as number));
            const leaf = prompt ? String(prompt.parentId) : String(manager.getLeafId());
            const from = manager.getSessionFile();
            const file = manager.createBranchedSession(leaf);
            out({ ev: "forked", step: state.step, from, file, session: manager.getSessionId(), leaf });
            await endOfStep(step);
            code = 42;
            state.step += 1;
            break;
        } else if (step.op === "killAt") state.killAt = step.at;
        else if (step.op === "during") state.during = { at: String(step.at), act: String(step.act), ...(step.n === undefined ? {} : { n: step.n }) };
        else if (step.op === "pending") {
            await Promise.race([state.pending, Bun.sleep(10_000)]);
            await idle();
        }
        else if (step.op === "kill") die("between");
        else if (step.op === "reopen") {
            await endOfStep(step);
            code = 43;
            state.step += 1;
            break;
        } else if (step.op === "daemon") await rpc(spec.rpc, String(step.act));
        else throw new Error(`no step ${step.op}`);
        await endOfStep(step);
    }
    out({ ev: code === 0 ? "end" : "handoff", code, next: state.step });
} catch (error) {
    out({ ev: "failed", step: state.step, error: String((error as Error)?.stack ?? error).slice(0, 800) });
    code = 1;
} finally {
    transport.HostModuleTransport.prototype.call = original;
    await Promise.race([harness.dispose().catch(() => undefined), Bun.sleep(3_000)]);
    process.exit(code);
}
export { textOf };
