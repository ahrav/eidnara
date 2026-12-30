/**
 * Seat h332: one harness process of a case. Pi's own agent loop runs in this process over a scripted model, with the
 * plugin as its extension and the real daemon behind it. At the case's cut the process does what the fault says: it
 * ends itself with SIGKILL, has the driver end or stop the daemon, or fails, loses, doubles or delays one call.
 */
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { pluginModules } from "../src/pi-runner/rust-fixture";
import { emit, type Json, numberOf, piFileView, rangesIn, requestView, rpc, rpcSync, textFor } from "./lib";

export interface Cut {
    turn: number;
    /** T: the turn's transform call; T+: behind its answer; P: the model's request; E-: the turn's end, ahead of the eviction; E+: behind the eviction; A, A+: the drop's call. */
    point: string;
    fault: string;
    /** Which call of its kind within the turn; the first when unset. */
    nth?: number;
}
export interface Spec {
    rpc: string;
    events: string;
    session: string;
    project: string;
    file: string;
    configHome: string;
    startTurn: number;
    endTurn: number;
    cut?: Cut;
    /** A walk's cuts, one a turn at most, in the place of `cut`. */
    cuts?: Cut[];
    /** From this turn on the answers say that the window is nearly empty, so no further summary begins. */
    quietFrom: number;
    count: number;
    tokens: number;
    scenario: "fold" | "drop";
    /** The turn whose model asks for a drop. */
    actTurn?: number;
    /** The turn ahead of which the user steps back: to a prompt ahead of the folded messages, to the newest prompt, or to the prompt of the turn that asked for the drop. */
    back?: { turn: number; to: "pre" | "post" | "act" };
    /** The turn ahead of which the session goes on in a new file that holds its branch, as `/fork` makes it. */
    fork?: { turn: number };
    /** The file that this process's session was forked from. */
    forkedFrom?: string;
    /** The settings of the user's file that the case sets; the OpenCode child hands the two of a drop to the plugin itself. */
    config?: { protected_tags?: number; execute_threshold_percentage?: number };
    /** What the answers say of the window while a summary is wanted. */
    pressure: number;
    /** What the answer of each turn says of the window, from the first turn on; by `quietFrom` where unset. */
    inputs?: number[];
}

const spec = JSON.parse(process.env.H332_SPEC as string) as Spec;
const out = (event: Json) => emit(spec.events, event);
const WINDOW = 200_000;
const usageOf = (input: number) => ({
    input,
    output: 0,
    cacheRead: 0,
    cacheWrite: 0,
    totalTokens: input,
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
});
const cuts: Cut[] = spec.cuts ?? (spec.cut ? [spec.cut] : []);
const state = {
    turn: 0,
    /** The turns whose cut has fallen in this process. */
    fired: new Set<number>(),
    resume: false,
    /** Whether a call to the daemon threw in the turn before. */
    threw: false,
    down: false,
    input: spec.pressure,
    /** How many calls of each kind the turn has made. */
    calls: {} as Record<string, number>,
    /** A restart of the daemon that an event's handler began. */
    busy: Promise.resolve() as Promise<unknown>,
};
const cutAt = (point: string): string | undefined =>
    // One cut a turn at most, so the turn's cut is the only one that can fall.
    cuts.find(
        (cut) =>
            !state.fired.has(cut.turn) &&
            cut.turn === state.turn &&
            cut.point === point &&
            (cut.nth ?? 1) === (state.calls[point.replace("+", "")] ?? 1),
    )?.fault;
const fire = (point: string, fault: string) => {
    state.fired.add(state.turn);
    out({ ev: "fault", turn: state.turn, point, fault });
};
function die(): never {
    process.kill(process.pid, "SIGKILL");
    for (;;) Bun.sleepSync(1_000);
}

const { transport, agent, extension } = await pluginModules();
const original = transport.HostModuleTransport.prototype.call;
const POINTS: Record<string, string> = { transform: "T", "agent_drops.append": "A" };
transport.HostModuleTransport.prototype.call = async function faulted(
    this: unknown,
    args: { method: string; body: Json },
) {
    const point = POINTS[args.method];
    if (point) state.calls[point] = (state.calls[point] ?? 0) + 1;
    const body = args.body ?? {};
    const logged = point !== undefined || args.method === "transform.boundary";
    const rows = (body.native_messages as { id: string }[] | undefined)?.map(({ id }) => id);
    if (logged)
        out({
            ev: "call",
            turn: state.turn,
            method: args.method,
            boundary: body.boundary,
            base: body.base_revision,
            prev: body.previous_output_revision,
            rows: rows ? [rows.length, rows[0], rows.at(-1)] : undefined,
            drop: (body as { drop?: unknown }).drop,
        });
    const send = async (): Promise<unknown> => {
        try {
            const answer = (await original.call(this, args)) as Json;
            if (logged) {
                const ops = (answer?.operations as Json[] | undefined)?.map((op) =>
                    op.op === "keep"
                        ? `keep:${op.source}:${op.start}+${op.count}`
                        : `insert:${(op.values as unknown[]).length}`,
                );
                out({
                    ev: "answer",
                    turn: state.turn,
                    method: args.method,
                    status: answer?.status,
                    action: answer?.action,
                    boundary: answer?.boundary,
                    committed: answer?.committed,
                    rowVersion: answer?.row_version,
                    reconcile: answer?.reconcile_pending,
                    output: answer?.output_revision,
                    fired: (answer?.history_summarizer as Json | undefined)?.fired,
                    // What the daemon says of its summarizer in this answer: whether a run began, and why not.
                    summarizer: answer?.history_summarizer,
                    anchors: (answer?.anchors as unknown[] | undefined)?.length,
                    ops,
                    ok: answer?.ok,
                    ...(args.method === "agent_drops.append"
                        ? { raw: JSON.stringify(answer).slice(0, 240) }
                        : {}),
                });
            }
            return answer;
        } catch (error) {
            if (logged) out({ ev: "thrown", turn: state.turn, method: args.method, error: String(error).slice(0, 300) });
            state.threw = true;
            throw error;
        }
    };
    const fault = point && cutAt(point);
    if (point && fault) {
        fire(point, fault);
        if (fault === "R-notsent")
            throw new HostCallError("not_sent", "h332: the call was refused ahead of its sending", "server_busy");
        if (fault === "R-terminal")
            throw new HostCallError("terminal", "h332: the daemon has no place for the call", "queue_full");
        if (fault === "L") {
            await send();
            throw new HostCallError("outcome_unknown", "h332: the answer was lost", "request_deadline");
        }
        if (fault === "2x") {
            await send();
            return send();
        }
        if (fault === "D") {
            // The daemon stands still, the call runs out of its time, and the daemon goes on behind the model's request.
            await rpc(spec.rpc, "pause");
            state.resume = true;
            return send();
        }
        throw new Error(`h332: no fault ${fault} at ${point}`);
    }
    const behind = point && cutAt(`${point}+`);
    if (point && behind) {
        const answer = await send();
        fire(`${point}+`, behind);
        if (behind === "Kh") die();
        if (behind === "Kd") await rpc(spec.rpc, "restart");
        return answer;
    }
    return send();
};

process.env.XDG_CONFIG_HOME = spec.configHome;
extension.__test.clearPiEidnaraActive();
type Pi = { on(event: string, handler: (event: Json, ctx: unknown) => unknown): void };
/** Stands ahead of the plugin, so that it hears each event first. */
const probes = (pi: Pi): void => {
    pi.on("message_end", ({ message }) => {
        const answer = message as Json;
        return answer.role === "assistant" ? { message: { ...answer, usage: usageOf(state.input) } } : undefined;
    });
    pi.on("agent_end", () => {
        const fault = cutAt("E-");
        if (!fault) return;
        fire("E-", fault);
        if (fault === "Kh") die();
    });
    pi.on("session_compact", async () => {
        out({ ev: "evicted", turn: state.turn });
        const fault = cutAt("E+");
        if (!fault) return;
        fire("E+", fault);
        if (fault === "Kh") die();
        if (fault === "Kd") {
            state.busy = rpc(spec.rpc, "restart");
            await state.busy;
        }
    });
};
const tools = spec.scenario === "drop" ? ["read", "eidnara_reduce"] : undefined;
const harness = await agent.createTestAgentSession({
    cwd: spec.project,
    extensionFactories: [probes, extension.default],
    sessionManager: agent.openSessionFile(spec.file, spec.project),
    contextWindow: WINDOW,
    settings: { compaction: { enabled: true, keepRecentTokens: 1 } },
    ...(spec.forkedFrom ? { startEvent: { reason: "fork", previousSessionFile: spec.forkedFrom } } : {}),
    ...(tools ? { tools } : {}),
});
out({ ev: "opened", startTurn: spec.startTurn, file: piFileView(spec.file) });

const assistant = (content: unknown[], stopReason: "stop" | "toolUse") => ({
    role: "assistant",
    content,
    api: "faux",
    provider: "faux",
    model: "faux-model",
    usage: usageOf(state.input),
    stopReason,
    timestamp: Date.now(),
});
/** One answer of the scripted model. It writes down what it was asked, and the cut at the model's request falls here. */
const answers = (make: (messages: unknown[]) => unknown) => (context: { messages: { role?: string }[] }) => {
    const messages = context.messages.filter((message) => message.role !== "system");
    state.calls.P = (state.calls.P ?? 0) + 1;
    out({ ev: "request", turn: state.turn, view: requestView(messages, spec.scenario === "drop") });
    if (state.resume) {
        state.resume = false;
        rpcSync(spec.rpc, "resume");
    }
    const fault = cutAt("P");
    if (fault) {
        fire("P", fault);
        if (fault === "Kh") die();
        if (fault === "Kd") rpcSync(spec.rpc, "restart");
    }
    return make(messages);
};


const session = harness.session as unknown as {
    prompt(text: string): Promise<void>;
    navigateTree(id: string): Promise<unknown>;
    messages: Json[];
};
const entries = harness.sessionManager as unknown as { getBranch(): Json[] };
const say = (n: number) => assistant([{ type: "text", text: textFor(n, spec.tokens) }], "stop");
const calls = (id: string, name: string, args: Json) =>
    assistant(
        [
            { type: "text", text: `I call ${name}.` },
            { type: "toolCall", id, name, arguments: args },
        ],
        "toolUse",
    );
/** The tag that the daemon gave the result of the read, as the model sees it in its request. */
function tagOfOutput(messages: unknown[]): string {
    const result = (messages as Json[]).find(
        (message) => message.role === "toolResult" && message.toolCallId === "call-read-1",
    );
    const text = JSON.stringify(result?.content ?? "");
    return /§(\d+)§/.exec(text)?.[1] ?? "0";
}
/** What the scripted model answers in `turn`, whose prompt has the number `first`. */
function steps(turn: number, first: number): unknown[] {
    if (spec.scenario === "drop" && turn === 1)
        return [
            answers(() => calls("call-read-1", "read", { path: "out-1.txt" })),
            answers(() => say(first + 1)),
        ];
    if (spec.scenario === "drop" && turn === spec.actTurn)
        return [
            answers((messages) => {
                const drop = tagOfOutput(messages);
                out({ ev: "asks-drop", turn, drop });
                return calls(`call-reduce-${turn}`, "eidnara_reduce", { drop });
            }),
            answers(() => say(first + 1)),
        ];
    return [answers(() => say(first + 1))];
}
try {
    for (let turn = spec.startTurn; turn <= spec.endTurn; turn += 1) {
        state.turn = turn;
        state.calls = {};
        if (state.threw && spec.cuts) {
            // The plugin's client pauses for a second behind a daemon that it did not reach. A person's next prompt comes later than that.
            await Bun.sleep(1_300);
        }
        state.threw = false;
        state.input = spec.inputs?.[turn - 1] ?? (turn < spec.quietFrom ? spec.pressure : 20_000);
        if (spec.fork?.turn === turn && !spec.forkedFrom) {
            // Pi writes the branch into a new session file, and a new process goes on there.
            const manager = harness.sessionManager as unknown as {
                getLeafId(): string;
                createBranchedSession(leaf: string): string | undefined;
                getSessionId(): string;
            };
            const file = manager.createBranchedSession(manager.getLeafId());
            out({ ev: "forked", turn, from: spec.file, file, session: manager.getSessionId() });
            break;
        }
        await state.busy;
        if (state.down) {
            await rpc(spec.rpc, "restart");
            state.down = false;
            // The plugin's client pauses between two tries to reach a daemon that did not answer. A person's next prompt comes later than that.
            await Bun.sleep(6_000);
        }
        if (cutAt("T") === "down") {
            fire("T", "down");
            await rpc(spec.rpc, "crash");
            state.down = true;
        } else await rpc(spec.rpc, "script");
        const first = spec.count + 2 * turn - 1;
        if (spec.back?.turn === turn) {
            // The user steps back to an earlier prompt and writes another one in its place.
            const prompts = entries
                .getBranch()
                .filter((entry) => entry.type === "message" && (entry.message as Json).role === "user");
            const wanted =
                spec.back.to === "pre"
                    ? prompts.find((entry) => entry.id === "m41")
                    : spec.back.to === "act"
                      ? prompts.at(-(turn - (spec.actTurn ?? 2)))
                      : prompts.at(-1);
            out({ ev: "back", turn, to: wanted?.id, n: numberOf(wanted?.message) });
            await session.navigateTree(String(wanted?.id));
        }
        harness.respond(steps(turn, first) as never);
        await session.prompt(textFor(first, spec.tokens));
        // The eviction follows the turn's end, and a restart that its handler begins follows the eviction.
        await Bun.sleep(400);
        await state.busy;
        if (!state.down) await rpc(spec.rpc, "settled");
        await Bun.sleep(100);
        const reduced = session.messages
            .filter((message) => message.role === "toolResult" && String(message.toolCallId).startsWith("call-reduce-"))
            .at(-1);
        out({
            ev: "turn",
            turn,
            prompt: first,
            branch: entries
                .getBranch()
                .flatMap((entry) => (entry.type === "message" ? (numberOf(entry.message) ?? []) : [])),
            ...(reduced ? { reduced: JSON.stringify(reduced.content).slice(0, 240) } : {}),
            evicted: rangesIn(
                String(
                    entries
                        .getBranch()
                        .filter((entry) => entry.type === "compaction")
                        .at(-1)?.summary ?? "",
                ),
            ),
            file: piFileView(spec.file),
            daemon: state.down ? { error: "down", sha: "down" } : await rpc(spec.rpc, "daemon"),
        });
    }
    if (state.turn === spec.endTurn && !(spec.fork?.turn === state.turn && !spec.forkedFrom)) out({ ev: "end" });
} catch (error) {
    out({ ev: "failed", turn: state.turn, error: String((error as Error)?.stack ?? error).slice(0, 600) });
} finally {
    transport.HostModuleTransport.prototype.call = original;
    await Promise.race([harness.dispose().catch(() => undefined), Bun.sleep(3_000)]);
    process.exit(0);
}
