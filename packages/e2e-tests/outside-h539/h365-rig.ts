/**
 * Outside seat h365: the rig around the consumer. The transport, the fixture daemon and its scripted summarizer are
 * the repository's own (`HermeticHostStack`, OUTSIDE THE DOCUMENT: the document's Sections 4 to 7.2 say how a client
 * finds, proves and binds; the seat borrowed the repository's host client for that part, as its bet says).
 */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { Consumer, type Exchange, type Json, type Row } from "./h365-consumer";

export const SCRATCH = process.env.H365_SCRATCH ?? "";
export const OUT = process.env.H365_OUT ?? join(SCRATCH, "out", "cases");
const BASE_MS = Date.UTC(2026, 0, 1);
export const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);

/** A Pi message row. OUTSIDE THE DOCUMENT: the document names `AgentMessage` and gives no member of it; these are Pi's own. */
export function row(n: number, text: string, role: "user" | "assistant" = n % 2 === 1 ? "user" : "assistant"): Row {
    const timestamp = BASE_MS + n * 1_000;
    const message: Json =
        role === "user"
            ? { role: "user", content: [{ type: "text", text }], timestamp }
            : {
                  role: "assistant",
                  content: [{ type: "text", text }],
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
                  stopReason: "stop",
                  timestamp,
              };
    return { id: `m${n}`, type: "message", parentId: n === 1 ? null : `m${n - 1}`, message };
}

export const body = (n: number) => `message ${n} body ${FILL}`;

export interface Look {
    at: string;
    label: string;
    segments: { start: unknown; end: unknown; seq: unknown }[];
    run_alive: unknown;
    anchors: unknown;
    status_error?: unknown;
    anchors_error?: unknown;
}

export interface Cell {
    name: string;
    root: string;
    stack: HermeticHostStack;
    identity: { project_root: string; harness: string; session: string };
    consumer: Consumer;
    looks: Look[];
    notes: string[];
    send: (body: Json, timeoutMs?: number) => Promise<Json>;
    look: (label: string) => Promise<Look>;
    settle: (label: string, withinMs?: number) => Promise<Look>;
    script: () => Promise<void>;
    note: (text: string) => void;
}

export function errorOf(error: unknown): Json {
    const e = error as Json;
    return {
        name: (error as Error).name,
        code: e.code,
        message: (error as Error).message,
        ...(e.kind === undefined ? {} : { kind: e.kind }),
        ...(e.reason === undefined ? {} : { reason: e.reason }),
    };
}

export async function cell(
    name: string,
    run: (cell: Cell) => Promise<void>,
    options: { daemonConfig?: Json; daemonEnv?: Record<string, string>; harness?: string; base?: Json } = {},
): Promise<void> {
    if (!SCRATCH) throw new Error("H365_SCRATCH names the seat's scratch directory");
    const fixtureBin = await buildDirectHostFixture();
    const root = join(SCRATCH, "d", name);
    rmSync(root, { recursive: true, force: true });
    const dataDir = join(root, "data");
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    mkdirSync(OUT, { recursive: true });
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 120_000,
        ...(options.daemonEnv ? { daemonEnv: options.daemonEnv } : {}),
        ...(options.daemonConfig ? { daemonConfig: options.daemonConfig } : {}),
    });
    const session = `h365-${name}`;
    const identity = { project_root: root, harness: options.harness ?? "pi", session };
    const looks: Look[] = [];
    const notes: string[] = [];
    const send = (requestBody: Json, timeoutMs?: number) => stack.contextRequest(identity, requestBody, timeoutMs);
    const look = async (label: string): Promise<Look> => {
        const seen: Look = { at: new Date().toISOString(), label, segments: [], run_alive: undefined, anchors: undefined };
        try {
            const status = (await send({
                method: "session.status",
                session_id: session,
                include_history_segments_after_seq: -1,
            })) as { history_segments?: Json[]; history_summarizer?: Json };
            seen.segments = (status.history_segments ?? []).map((segment) => ({
                start: segment.start_message_id,
                end: segment.end_message_id,
                seq: segment.sequence ?? segment.seq,
            }));
            seen.run_alive = status.history_summarizer?.run_alive;
        } catch (error) {
            seen.status_error = errorOf(error);
        }
        try {
            seen.anchors = (await send({ method: "transform.boundary", session_id: session })).anchors;
        } catch (error) {
            seen.anchors_error = errorOf(error);
        }
        looks.push(seen);
        return seen;
    };
    const settle = async (label: string, withinMs = 60_000): Promise<Look> => {
        const end = Date.now() + withinMs;
        for (;;) {
            const seen = await look(label);
            if (seen.run_alive !== true || Date.now() > end) return seen;
            looks.pop();
            await Bun.sleep(50);
        }
    };
    const consumer = new Consumer(send, session, options.base ?? {});
    const theCell: Cell = {
        name,
        root,
        stack,
        identity,
        consumer,
        looks,
        notes,
        send,
        look,
        settle,
        script: () => stack.scriptCases(Array.from({ length: 8 }, () => "filler:1")),
        note: (text: string) => {
            notes.push(text);
        },
    };
    let failure: unknown;
    try {
        await awaitStore(stack, root);
        await run(theCell);
    } catch (error) {
        failure = error;
    } finally {
        const record = {
            cell: name,
            session,
            exchanges: consumer.exchanges as Exchange[],
            looks,
            notes,
            ...(failure === undefined ? {} : { failure: errorOf(failure), stack: (failure as Error).stack }),
        };
        writeFileSync(join(OUT, `${name}.json`), `${JSON.stringify(record, null, 1)}\n`);
        if (process.env.H365_KEEP_LOG === "1") writeFileSync(join(OUT, `${name}.daemon.log`), stack.hostLog());
        await stack.stop().catch(() => undefined);
        // The lead's bound on the disk: a case's data directory goes when the case has ended.
        rmSync(root, { recursive: true, force: true });
    }
    if (failure !== undefined) console.error(`cell ${name} failed: ${(failure as Error).message}`);
}
