/**
 * Seat h332: one harness process of an OpenCode case. The plugin's own transform runs in this process over an array
 * of OpenCode messages that the case keeps in a file, as OpenCode keeps its session in its database: the plugin edits
 * what goes to the model and never that file. The real daemon stands behind it. The faults are those of `child-pi.ts`.
 */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { BASE_MS, pluginModules } from "../src/pi-runner/rust-fixture";
import type { Spec } from "./child-pi";
import { emit, type Json, MARK, numberOf, requestView, rpc, SENTENCE, sha, textFor, textOf } from "./lib";

const spec = JSON.parse(process.env.H332_SPEC as string) as Spec & { connection: string };
const out = (event: Json) => emit(spec.events, event);
const cuts = spec.cuts ?? (spec.cut ? [spec.cut] : []);
const state = {
    turn: 0,
    /** The turns whose cut has fallen in this process. */
    fired: new Set<number>(),
    resume: false,
    /** Whether a call to the daemon threw in the turn before. */
    threw: false,
    down: false,
    calls: {} as Record<string, number>,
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

const { adapter, transport, maps } = await pluginModules();
const connected = transport.createHostModuleClient(spec.connection);
const POINTS: Record<string, string> = { transform: "T", "agent_drops.append": "A" };
const moduleClient = {
    async call(args: { method: string; body: Json }): Promise<unknown> {
        const point = POINTS[args.method];
        if (point) state.calls[point] = (state.calls[point] ?? 0) + 1;
        const body = args.body ?? {};
        const logged = point !== undefined || args.method === "transform.boundary";
        const rows = (body.native_messages as { info?: { id?: string } }[] | undefined)?.map(({ info }) => info?.id);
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
                const answer = (await connected.call(args)) as Json;
                if (logged)
                    out({
                        ev: "answer",
                        turn: state.turn,
                        method: args.method,
                        status: answer?.status,
                        action: answer?.action,
                        boundary: answer?.boundary,
                        committed: answer?.committed,
                        rowVersion: answer?.row_version,
                        output: answer?.output_revision,
                        fired: (answer?.history_summarizer as Json | undefined)?.fired,
                    // What the daemon says of its summarizer in this answer: whether a run began, and why not.
                    summarizer: answer?.history_summarizer,
                        ops: (answer?.operations as Json[] | undefined)?.map((op) =>
                            op.op === "keep" ? `keep:${op.source}:${op.start}+${op.count}` : `insert:${(op.values as unknown[]).length}`,
                        ),
                        ...(args.method === "agent_drops.append" ? { raw: JSON.stringify(answer).slice(0, 240) } : {}),
                    });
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
    },
    endBackoff: () => connected.endBackoff(),
};

type Message = { info: Json; parts: Json[] };
const created = (n: number) => BASE_MS + n * 1_000;
const byAssistant = { providerID: "anthropic", modelID: "claude-sonnet-4-5" };
const says = (n: number): Message => ({
    info: {
        id: `m${n}`,
        sessionID: spec.session,
        role: n % 2 === 1 ? "user" : "assistant",
        time: { created: created(n) },
        ...(n % 2 === 1 ? {} : byAssistant),
    },
    parts: [{ id: `p${n}`, type: "text", text: textFor(n, spec.tokens) }],
});
/** A step of the model that calls one tool, with the tool's result in it, as OpenCode stores it. */
const callsTool = (id: string, at: number, tool: string, input: Json, output: string): Message => ({
    info: { id, sessionID: spec.session, role: "assistant", time: { created: created(at) + 1 }, ...byAssistant },
    parts: [
        { id: `${id}-text`, type: "text", text: `I call ${tool}.` },
        {
            id: `${id}-call`,
            sessionID: spec.session,
            messageID: id,
            type: "tool",
            callID: `call-${id}`,
            tool,
            state: {
                status: "completed",
                input,
                output,
                title: tool,
                metadata: {},
                time: { start: created(at) + 1, end: created(at) + 2 },
            },
        },
    ],
});
/** A message as one text: its text parts, then the outputs of its tool parts. */
const flat = (message: unknown): Json => {
    const { info, parts = [] } = message as { info?: Json; parts?: Json[] };
    const texts = parts.filter((part) => part.type === "text").map((part) => String(part.text ?? ""));
    const outputs = parts
        .filter((part) => part.type === "tool")
        .map((part) => String((part.state as Json | undefined)?.output ?? ""));
    const text = outputs.length > 0 ? [...texts, ...outputs].join("\n") : texts.join("");
    return { role: info?.role, content: [{ type: "text", text }] };
};
let array: Message[] = existsSync(spec.file)
    ? (JSON.parse(readFileSync(spec.file, "utf8")) as Message[])
    : Array.from({ length: spec.count }, (_, index) => says(index + 1));
const keep = () => writeFileSync(spec.file, JSON.stringify(array));
const fileView = () => ({
    sha: sha(array.map((message) => [message.info.id, message.info.role, message.parts.map((part) => [part.type, part.text ?? (part.state as Json)?.output])])),
    entries: array.length,
    messages: array.length,
    compactions: [],
    others: {},
});

const usages = new maps.BoundedSessionMap(8);
const transform = adapter.createRustModeTransform(
    {
        client: {
            app: { agents: async () => ({ data: [] }) },
            session: { get: async () => ({ data: { directory: spec.project } }) },
        },
        contextUsageMap: usages,
        historyBudgetPercentage: 0.15,
        clearReasoningAge: 50,
        cacheTtl: "5m",
        directory: spec.project,
        sessionDirectoryBySession: new Map(),
        isSubagentSession: () => false,
        systemPromptHashFor: () => "",
        ...(spec.config?.protected_tags === undefined ? {} : { protectedTags: spec.config.protected_tags }),
        ...(spec.config?.execute_threshold_percentage === undefined
            ? {}
            : { executeThresholdPercentage: spec.config.execute_threshold_percentage }),
    },
    { moduleClient, projectRoot: spec.project },
);
out({ ev: "opened", startTurn: spec.startTurn, file: fileView() });

/** One request to the model over the array as it stands: the plugin's pass, and what it leaves for the model. */
async function asks(): Promise<unknown[]> {
    const output = { messages: structuredClone(array) as unknown[] };
    let applied: unknown;
    try {
        applied = await transform.run(spec.session, output);
    } catch (error) {
        out({ ev: "pass-threw", turn: state.turn, error: String(error).slice(0, 200) });
    }
    state.calls.P = (state.calls.P ?? 0) + 1;
    out({
        ev: "request",
        turn: state.turn,
        applied: (applied as { kind?: string } | undefined)?.kind,
        view: requestView(
            output.messages.map(flat),
            spec.scenario === "drop",
            (output.messages as { parts?: Json[] }[]).map(({ parts = [] }) =>
                parts.some((part) => part.type === "text" && String(part.text ?? "").includes(MARK)),
            ),
        ),
    });
    if (state.resume) {
        state.resume = false;
        await rpc(spec.rpc, "resume");
    }
    const fault = cutAt("P");
    if (fault) {
        fire("P", fault);
        if (fault === "Kh") die();
        if (fault === "Kd") await rpc(spec.rpc, "restart");
    }
    return output.messages;
}

const inputAt = (turn: number): number =>
    turn === 1 ? spec.pressure : (spec.inputs?.[turn - 2] ?? (turn - 1 < spec.quietFrom ? spec.pressure : 20_000));
try {
    for (let turn = spec.startTurn; turn <= spec.endTurn; turn += 1) {
        state.turn = turn;
        state.calls = {};
        if (state.threw && spec.cuts) {
            // The plugin's client pauses for a second behind a daemon that it did not reach. A person's next prompt comes later than that.
            await Bun.sleep(1_300);
        }
        state.threw = false;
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
            // The user takes back what stands behind an earlier point, as `/undo` does, and writes another prompt.
            const actPrompt = spec.count + 2 * (spec.actTurn ?? 2) - 1;
            const to =
                spec.back.to === "pre"
                    ? 40
                    : spec.back.to === "act"
                      ? array.findIndex((message) => numberOf(flat(message)) === actPrompt)
                      : array.length - 2;
            out({ ev: "back", turn, n: to });
            array = array.slice(0, to);
        }
        array.push(says(first));
        keep();
        const input = inputAt(turn);
        usages.set(spec.session, { usage: { percentage: (input / 200_000) * 100, inputTokens: input }, updatedAt: Date.now() });
        let request = await asks();
        let reduced: string | undefined;
        if (spec.scenario === "drop" && turn === 1) {
            array.push(callsTool("read-1", first, "read", { filePath: "out-1.txt" }, `${MARK} ${SENTENCE.repeat(60)}\n`.repeat(4)));
            keep();
            request = await asks();
        }
        if (spec.scenario === "drop" && turn === spec.actTurn) {
            const drop = /§(\d+)§[^§]{0,12}H332MARK/.exec(JSON.stringify(request))?.[1] ?? "0";
            out({ ev: "asks-drop", turn, drop });
            try {
                const answer = (await moduleClient.call({
                    sessionId: spec.session,
                    projectRoot: spec.project,
                    method: "agent_drops.append",
                    body: { method: "agent_drops.append", session_id: spec.session, drop, command_id: `oc-${spec.session}-reduce-${turn}` },
                } as never)) as Json;
                reduced = `said ${JSON.stringify(answer).slice(0, 160)}`;
            } catch (error) {
                reduced = `Error: ${String(error).slice(0, 160)}`;
            }
            // The stored result has the same length whatever the call said, so that the requests stay comparable.
            array.push(callsTool(`reduce-${turn}`, first, "eidnara_reduce", { drop }, reduced.startsWith("Error") ? "Error: not queued." : "Queued for a drop."));
            keep();
            request = await asks();
        }
        array.push(says(first + 1));
        keep();
        if (!state.down) await rpc(spec.rpc, "settled");
        await Bun.sleep(100);
        out({
            ev: "turn",
            turn,
            prompt: first,
            branch: array.flatMap((message) => numberOf(flat(message)) ?? []),
            ...(reduced ? { reduced } : {}),
            file: fileView(),
            daemon: state.down ? { error: "down", sha: "down" } : await rpc(spec.rpc, "daemon"),
        });
    }
    out({ ev: "end" });
} catch (error) {
    out({ ev: "failed", turn: state.turn, error: String((error as Error)?.stack ?? error).slice(0, 600) });
} finally {
    connected.disconnect();
    process.exit(0);
}
