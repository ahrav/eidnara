/**
 * Outside seat h406 (explore, system; O5.3): scripted sessions of the shipped pass client
 * (`createTransformSessionClient`, the one that the OpenCode plugin and the Pi plugin both run their passes
 * through) against the fixture daemon of this branch, over the plugins' own transport, with a source of the seat's
 * own in the place of a harness: an array of Pi rows that grows by two messages a turn.
 *
 * A tap between the client and the transport writes down what each `transform` request names
 * (`previous_output_revision`, the tip's member; `applied_output_revision`, this branch's) and what the daemon
 * answered, and can disturb a pass: lose the answer behind the daemon's commit, refuse the publication, change a
 * message in place. The client's own outcome says whether the answer was applied.
 *
 * `H406_SCRATCH=<dir> bun outside-h406/scripted.ts [case...]`. The fixture rows and the scripted summarizer follow
 * seat h365's rig (`outside-h365/rig.ts` on `eid-outside/eid-1/outside-h365-ergonomics`). No part of a tree that lands.
 */
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { TransformCaptureAdmission } from "@eidnara/opencode/hooks/context/transform-capture";
import {
    createTransformSessionClient,
    observePassLedgers,
    type PassLedger,
    type RustModeModuleClient,
    type TransformPassOutcome,
    type TransformPassSource,
    type TransformSessionClient,
} from "@eidnara/opencode/hooks/context/transform-session-client";
import { resolveProjectIdentityForSession } from "@eidnara/opencode/features/context/project-identity";
import { setHarness } from "@eidnara/opencode/shared/harness";
import { HostCallError } from "@eidnara/opencode/shared/host-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { ledgerLines, ledgerRaw } from "./ledger";

type Json = Record<string, unknown>;
interface Row {
    id: string;
    type: string;
    parentId: string | null;
    message: Json;
}

const SCRATCH = process.env.H406_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H406_SCRATCH names the seat's scratch directory");
const OUT = process.env.H406_OUT ?? join(SCRATCH, "out");
const BASE_MS = Date.UTC(2026, 0, 1);
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);
/** The model's window as the source tells it, and the count that each pass tells the daemon: 86 percent of it. */
const LIMIT = 200_000;
const USAGE = { current_total_input_tokens: 172_000, context_limit_tokens: LIMIT };
const FIRST = 201;
/** A fixture binary built elsewhere, for a run against another build of the daemon; this tree's own where absent. */
const FIXTURE_BIN = process.env.H406_FIXTURE_BIN;
/** Behind a record's name, for runs of one case against several builds. */
const SUFFIX = process.env.H406_SUFFIX ?? "";
const fixtureBin = async (): Promise<string> => FIXTURE_BIN ?? (await buildDirectHostFixture());

function row(n: number): Row {
    const timestamp = BASE_MS + n * 1_000;
    const text = `message ${n} body ${FILL}`;
    const message: Json =
        n % 2 === 1
            ? { role: "user", content: [{ type: "text", text }], timestamp }
            : {
                  role: "assistant",
                  content: [{ type: "text", text }],
                  api: "anthropic-messages",
                  provider: "anthropic",
                  model: "claude-sonnet-4-5",
                  usage: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, totalTokens: 0, cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 } },
                  stopReason: "stop",
                  timestamp,
              };
    return { id: `m${n}`, type: "message", parentId: n === 1 ? null : `m${n - 1}`, message };
}

/** What a turn does to its pass. */
interface Disturbance {
    /** The daemon answers and commits; the client gets an error in the answer's place. */
    loseAnswer?: boolean;
    /** The harness takes no array of this pass: the source refuses the publication, behind the daemon's answer. */
    refusePublication?: boolean;
    /** While the daemon works, a message of the window changes in place. */
    editDuringPass?: boolean;
    /** Ahead of the pass, the newest message of the turn before grows in place, as an answer that still streams does. */
    growNewestAhead?: boolean;
    /** Ahead of the pass, the process is begun anew: a new client and a new transport. */
    beginAnew?: boolean;
    /** Ahead of the pass, the agent writes this note with `eidnara_note`. */
    writeNoteAhead?: string;
}

interface PassRecord {
    turn: number;
    disturbance: string;
    sent?: { boundary: unknown; previous_output_revision: string | null; applied_output_revision: string | null; rows: number };
    answer?: { status: unknown; action: unknown; output_revision: unknown; boundary: unknown; committed: unknown; row_version: unknown; note_deliveries: string[] };
    requests: number;
    /** The client's other calls of the pass, by method, the acknowledgements of its notes among them. */
    calls: Record<string, number>;
    /** What `eidnara_note` reads of the notes behind the pass. */
    notes?: string;
    error?: string;
    outcome: string;
    /** The client's own word: it published the daemon's output. */
    applied: boolean;
    served_last_applied?: boolean;
    /** The client's own times of the pass in milliseconds, and the daemon's whole time of it in microseconds. */
    elapsed_ms?: number;
    transport_ms?: number;
    daemon_total_us?: number;
    /** The wall time of the client's `run`, which a harness waits for: the pass and what it tells the daemon behind it. */
    run_ms?: number;
}

interface Tap {
    client: RustModeModuleClient;
    transport: HostModuleTransport;
    hooks: { lose: boolean; during?: () => void };
    sent: NonNullable<PassRecord["sent"]>[];
    answers: NonNullable<PassRecord["answer"]>[];
    calls: Record<string, number>;
}

function tapOn(connectionFile: string): Tap {
    const transport = new HostModuleTransport(connectionFile);
    const tap: Tap = { transport, hooks: { lose: false }, sent: [], answers: [], calls: {}, client: undefined as unknown as RustModeModuleClient };
    const through = transport as unknown as Record<string, (...args: unknown[]) => unknown>;
    tap.client = {
        call: async (args) => {
            if (args.method !== "transform") {
                tap.calls[args.method] = (tap.calls[args.method] ?? 0) + 1;
                return transport.call(args);
            }
            const body = args.body as Json;
            tap.sent.push({
                boundary: body.boundary ?? null,
                previous_output_revision: (body.previous_output_revision as string | undefined) ?? null,
                applied_output_revision: (body.applied_output_revision as string | undefined) ?? null,
                rows: Array.isArray(body.native_messages) ? body.native_messages.length : -1,
            });
            const answer = (await transport.call(args)) as Json;
            tap.answers.push({
                status: answer.status,
                action: answer.action,
                output_revision: answer.output_revision,
                boundary: answer.boundary,
                committed: answer.committed,
                row_version: answer.row_version,
                note_deliveries: Array.isArray(answer.note_deliveries)
                    ? (answer.note_deliveries as Json[]).map((delivery) => String(delivery.transform_pass_id))
                    : [],
            });
            tap.hooks.during?.();
            if (tap.hooks.lose) throw new HostCallError("outcome_unknown", "h406: the answer was lost on its way");
            return answer;
        },
        deleteSession: (sessionId, projectRoot) => through.deleteSession?.call(transport, sessionId, projectRoot) as Promise<void>,
        closeSession: (sessionId) => void through.closeSession?.call(transport, sessionId),
        hasSessionRoute: (sessionId) => Boolean(through.hasSessionRoute?.call(transport, sessionId)),
        generation: () => Number(through.generation?.call(transport) ?? 0),
        endBackoff: () => void through.endBackoff?.call(transport),
    };
    return tap;
}

interface CaseOptions {
    turns: number;
    disturb: (turn: number) => Disturbance;
    /** The bytes that the client may retain of applied outputs; the plugins' own bound where absent. */
    retainedOutputBudgetBytes?: number;
    /** Reads the notes with `eidnara_note` behind each pass. */
    notes?: boolean;
    /** The largest request that goes out whole; a longer one goes out in pages. The plugins' own bound where absent. */
    unpagedTransformMaxBytes?: number;
}

async function runCase(name: string, options: CaseOptions): Promise<void> {
    const root = join(SCRATCH, "d", name);
    rmSync(root, { recursive: true, force: true });
    const dataDir = join(root, "data");
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    mkdirSync(OUT, { recursive: true });
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await fixtureBin(),
        startTimeoutMs: 120_000,
        ...(process.env.H406_SERVE_AT_CONFIRMATION ? { daemonEnv: { EIDNARA_H406_SERVE_AT_CONFIRMATION: process.env.H406_SERVE_AT_CONFIRMATION } } : {}),
    });
    const session = `h406-${name}`;
    const identity = { project_root: root, harness: "pi", session };
    const passes: PassRecord[] = [];
    const memoryProject = resolveProjectIdentityForSession(root, true);
    const record: Json = { cell: name, session, passes };
    const admission = new TransformCaptureAdmission();
    let tap = tapOn(stack.connectionFile);
    const clientOf = (): TransformSessionClient =>
        createTransformSessionClient({
            moduleClient: tap.client,
            ...(options.retainedOutputBudgetBytes === undefined ? {} : { retainedOutputBudgetBytes: options.retainedOutputBudgetBytes }),
            ...(options.unpagedTransformMaxBytes === undefined ? {} : { unpagedTransformMaxBytes: options.unpagedTransformMaxBytes }),
        });
    let client = clientOf();
    const host: Row[] = [];
    let failure: unknown;
    let lastLedger: PassLedger | undefined;
    const unobserve = observePassLedgers((ledger) => {
        if (ledger.sessionId === session) lastLedger = ledger;
    });
    try {
        await awaitStore(stack, root);
        for (let turn = 1; turn <= options.turns; turn += 1) {
            const disturbance = options.disturb(turn);
            if (disturbance.beginAnew) {
                tap.transport.disconnect();
                tap = tapOn(stack.connectionFile);
                client = clientOf();
            }
            if (disturbance.growNewestAhead) {
                const newest = host.at(-1);
                const part = (newest?.message.content as { text: string }[] | undefined)?.[0];
                if (part) part.text += " And one more line of the answer.";
            }
            for (let n = host.length + 1, to = host.length === 0 ? FIRST : host.length + 2; n <= to; n += 1) host.push(row(n));
            if (disturbance.writeNoteAhead !== undefined) {
                const wrote = (await tap.transport.call({
                    sessionId: session,
                    projectRoot: root,
                    method: "eidnara_note",
                    body: {
                        name: "eidnara_note",
                        arguments: { action: "write", content: disturbance.writeNoteAhead, memory_project: memoryProject, command_id: `h406-note-${turn}` },
                    },
                })) as Json;
                (record.notes_written ??= [] as unknown[]) as unknown[];
                (record.notes_written as unknown[]).push({ turn, answer: JSON.stringify(wrote).slice(0, 400) });
            }
            await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            const hostLength = host.length;
            let published: unknown[] | undefined;
            tap.hooks.lose = disturbance.loseAnswer === true;
            tap.hooks.during = disturbance.editDuringPass
                ? () => {
                      const part = (host[hostLength - 2]?.message.content as { text: string }[] | undefined)?.[0];
                      if (part) part.text += " (edited while the pass waited)";
                  }
                : undefined;
            const source: TransformPassSource = {
                serializerProfile: "pi",
                invocationProfile: "pi-heuristic",
                host: { length: hostLength, idAt: (index) => host[index]?.id },
                preflight: async () => root,
                readWindow: (start, end) => host.slice(start, end),
                idOf: (value) => (value as Row).id,
                liveWindow: (start, end) => host.slice(start, end),
                contextLimit: () => LIMIT,
                prepare: async () => ({ fields: { render_config: "h406", usage: USAGE } }),
                publicationRejection: () => (disturbance.refusePublication ? "h406: the harness takes no array of this pass" : null),
                failOpen: false,
                publish(values, _window, _boundaryIndex, end) {
                    published = [...values, ...host.slice(end)];
                    return undefined;
                },
            };
            const sentBefore = tap.sent.length;
            tap.calls = {};
            lastLedger = undefined;
            const answersBefore = tap.answers.length;
            const admitted = admission.admit(session);
            let outcome: TransformPassOutcome | undefined;
            let error: string | undefined;
            const runStartedAt = performance.now();
            if ("declined" in admitted) error = `not admitted: ${admitted.declined}`;
            else {
                try {
                    outcome = await client.run(session, admitted.lease, source);
                } catch (caught) {
                    error = `${(caught as Error).name}: ${(caught as Error).message}`.slice(0, 300);
                }
            }
            const runMs = performance.now() - runStartedAt;
            tap.hooks.lose = false;
            tap.hooks.during = undefined;
            client.settle(session, true);
            let notes: string | undefined;
            if (options.notes) {
                try {
                    const read = await tap.transport.call({
                        sessionId: session,
                        projectRoot: root,
                        method: "eidnara_note",
                        body: { name: "eidnara_note", arguments: { action: "read", memory_project: memoryProject } },
                    });
                    notes = JSON.stringify(read).slice(0, 600);
                } catch (caught) {
                    notes = `read failed: ${(caught as Error).message}`.slice(0, 300);
                }
            }
            passes.push({
                turn,
                disturbance: Object.keys(disturbance).join("+") || "none",
                sent: tap.sent.at(-1) && tap.sent.length > sentBefore ? tap.sent.at(-1) : undefined,
                answer: tap.answers.length > answersBefore ? tap.answers.at(-1) : undefined,
                requests: tap.sent.length - sentBefore,
                run_ms: runMs,
                calls: { ...tap.calls },
                ...(notes === undefined ? {} : { notes }),
                ...(lastLedger
                    ? {
                          elapsed_ms: lastLedger.elapsedMs,
                          transport_ms: lastLedger.transportMs,
                          daemon_total_us: (lastLedger.daemonLedger as { total_us?: number } | undefined)?.total_us,
                      }
                    : {}),
                ...(error ? { error } : {}),
                outcome: outcome?.kind ?? "none",
                applied: outcome?.kind === "applied" && published !== undefined,
                ...(outcome?.kind === "declined" ? { served_last_applied: outcome.servedLastApplied } : {}),
            });
            // The summarizer's run ends in the daemon; the next turn begins behind it, as in h365's cases.
            for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(50)) {
                const status = await stack.contextRequest(identity, { method: "session.status", session_id: session });
                if ((status.history_summarizer as { run_alive?: boolean } | undefined)?.run_alive !== true) break;
            }
        }
        const status = await stack.contextRequest(identity, { method: "session.status", session_id: session, include_history_segments_after_seq: -1 });
        record.edit_confirmation = status.edit_confirmation ?? null;
        record.segments = ((status.history_segments as unknown[] | undefined) ?? []).length;
        record.all_sent = tap.sent;
        record.all_answers = tap.answers;
        await Bun.sleep(300);
        record.ledger = ledgerLines(stack.hostLog(), session);
        record.ledger_raw = ledgerRaw(stack.hostLog(), session);
    } catch (caught) {
        failure = caught;
        record.failure = { message: (caught as Error).message, stack: (caught as Error).stack };
    } finally {
        record.table = tableOf(passes);
        unobserve();
        writeFileSync(join(OUT, `scripted-${name}${SUFFIX}.json`), `${JSON.stringify(record, null, 1)}\n`);
        tap.transport.disconnect();
        await stack.stop().catch(() => undefined);
        rmSync(root, { recursive: true, force: true });
    }
    console.log(`${name}: ${failure ? `FAILED ${(failure as Error).message}` : JSON.stringify(record.table)} ledger=${JSON.stringify(record.edit_confirmation)}`);
}

/**
 * The counts of a case, by the tap alone: for each pass that the daemon answered `ok` and that a later answered pass
 * followed, whether the client applied it (its own outcome) and whether the later request named it.
 */
function tableOf(passes: PassRecord[]): Json {
    const answered = passes.filter((pass) => pass.answer?.status === "ok" && typeof pass.answer.output_revision === "string");
    let followed = 0;
    let applied = 0;
    const previous = { hit: 0, miss: 0, false_confirmation: 0 };
    const named = { hit: 0, miss: 0, false_confirmation: 0 };
    for (let at = 0; at + 1 < answered.length; at += 1) {
        const pass = answered[at];
        const next = answered[at + 1];
        if (!pass || !next?.sent) continue;
        followed += 1;
        if (pass.applied) applied += 1;
        for (const [counts, member] of [
            [previous, next.sent.previous_output_revision],
            [named, next.sent.applied_output_revision],
        ] as const) {
            const names = member === pass.answer?.output_revision;
            if (pass.applied && names) counts.hit += 1;
            else if (pass.applied) counts.miss += 1;
            else if (names) counts.false_confirmation += 1;
        }
    }
    return {
        passes: passes.length,
        answered_ok: answered.length,
        followed,
        applied_of_followed: applied,
        not_applied_of_followed: followed - applied,
        previous_output_revision: previous,
        applied_output_revision: named,
    };
}

const none = (): Disturbance => ({});
const CASES: Record<string, CaseOptions> = {
    /** Nothing disturbs the session. */
    plain: { turns: 12, disturb: none },
    /** The same, longer, for the times of a pass. */
    "plain-40": { turns: 40, disturb: none },
    /** Every third answer is lost behind the daemon's commit. */
    "lost-answer": { turns: 12, disturb: (turn) => (turn % 3 === 0 ? { loseAnswer: true } : {}) },
    /** Every third pass, the harness takes no array: the publication is refused behind the daemon's answer. */
    "refused-publication": { turns: 12, disturb: (turn) => (turn % 3 === 0 ? { refusePublication: true } : {}) },
    /** Every third pass, a message of the window changes in place while the daemon works. */
    "edit-during-pass": { turns: 12, disturb: (turn) => (turn % 3 === 0 ? { editDuringPass: true } : {}) },
    /** Ahead of every third pass, the newest message of the turn before has grown in place. */
    "grown-in-place": { turns: 12, disturb: (turn) => (turn % 3 === 0 ? { growNewestAhead: true } : {}) },
    /** Ahead of every third pass, the process is begun anew. */
    "begun-anew": { turns: 12, disturb: (turn) => (turn % 3 === 0 ? { beginAnew: true } : {}) },
    /** The client may retain nothing of an applied output, as a process does whose retained outputs are full. */
    "nothing-retained": { turns: 12, disturb: none, retainedOutputBudgetBytes: 0 },
    /** Every request of more than 64 KiB goes out in pages. */
    paged: { turns: 12, disturb: none, unpagedTransformMaxBytes: 64 * 1024 },
    /** No answer is applied: the harness takes no array of any pass. */
    "never-applied": { turns: 6, disturb: () => ({ refusePublication: true }) },
    /** The agent writes a note ahead of the fourth pass; every answer is applied. */
    "note-applied": { turns: 8, notes: true, disturb: (turn) => (turn === 4 ? { writeNoteAhead: "N-MARK run the linter before a commit" } : {}) },
};

/**
 * Seat h365's case c02 against this branch's daemon: a consumer of its own that sends the whole array with no boundary
 * each turn, applies no answer and names nothing. The ledger counts what it could not see at the tip.
 */
async function rawNothingApplied(name: string, turns: number): Promise<void> {
    const root = join(SCRATCH, "d", name);
    rmSync(root, { recursive: true, force: true });
    const dataDir = join(root, "data");
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    mkdirSync(OUT, { recursive: true });
    const stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await fixtureBin(),
        startTimeoutMs: 120_000,
        ...(process.env.H406_SERVE_AT_CONFIRMATION ? { daemonEnv: { EIDNARA_H406_SERVE_AT_CONFIRMATION: process.env.H406_SERVE_AT_CONFIRMATION } } : {}),
    });
    const session = `h406-${name}`;
    const identity = { project_root: root, harness: "pi", session };
    const record: Json = { cell: name, session, answers: [] as unknown[] };
    try {
        await awaitStore(stack, root);
        const host: Row[] = [];
        for (let turn = 1; turn <= turns; turn += 1) {
            for (let n = host.length + 1, to = host.length === 0 ? FIRST : host.length + 2; n <= to; n += 1) host.push(row(n));
            await stack.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
            const answer = await stack.contextRequest(identity, {
                kind: "transform",
                session_id: session,
                boundary: null,
                base_revision: `h406-${name}-${turn}`,
                serializer_profile: "pi",
                render_config: "h406",
                native_messages: host,
                usage: USAGE,
            });
            (record.answers as unknown[]).push({
                turn,
                action: answer.action,
                committed: answer.committed,
                boundary: answer.boundary,
                output_revision: answer.output_revision,
                row_version: answer.row_version,
            });
            for (const end = Date.now() + 60_000; Date.now() < end; await Bun.sleep(50)) {
                const status = await stack.contextRequest(identity, { method: "session.status", session_id: session });
                if ((status.history_summarizer as { run_alive?: boolean } | undefined)?.run_alive !== true) break;
            }
        }
        const status = await stack.contextRequest(identity, { method: "session.status", session_id: session });
        record.edit_confirmation = status.edit_confirmation ?? null;
        await Bun.sleep(300);
        record.ledger = ledgerLines(stack.hostLog(), session);
        record.ledger_raw = ledgerRaw(stack.hostLog(), session);
    } catch (caught) {
        record.failure = { message: (caught as Error).message };
    } finally {
        writeFileSync(join(OUT, `scripted-${name}${SUFFIX}.json`), `${JSON.stringify(record, null, 1)}\n`);
        await stack.stop().catch(() => undefined);
        rmSync(root, { recursive: true, force: true });
    }
    console.log(`${name}: ledger=${JSON.stringify(record.edit_confirmation ?? record.failure)}`);
}

/**
 * More sessions in one process than the pass client retains outputs for (64): each session gets one pass, then each a
 * second one. Every answer is applied. The record says for each second request whether it names the session's first
 * answer, by either member.
 */
async function manySessions(name: string, count: number): Promise<void> {
    const root = join(SCRATCH, "d", name);
    rmSync(root, { recursive: true, force: true });
    const dataDir = join(root, "data");
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    mkdirSync(OUT, { recursive: true });
    const stack = await HermeticHostStack.start({ dataDir, fixtureBin: await fixtureBin(), startTimeoutMs: 120_000 });
    const tap = tapOn(stack.connectionFile);
    const client = createTransformSessionClient({ moduleClient: tap.client });
    const admission = new TransformCaptureAdmission();
    const record: Json = { cell: name, sessions: count };
    const hosts = new Map<string, Row[]>();
    const first = new Map<string, string>();
    const counts = { applied: 0, previous: { hit: 0, miss: 0 }, applied_output_revision: { hit: 0, miss: 0 } };
    try {
        await awaitStore(stack, root);
        for (const round of [1, 2]) {
            for (let k = 1; k <= count; k += 1) {
                const session = `h406-${name}-${k}`;
                const host = hosts.get(session) ?? [];
                hosts.set(session, host);
                for (let n = host.length + 1, to = host.length === 0 ? 21 : host.length + 2; n <= to; n += 1) host.push(row(n));
                const hostLength = host.length;
                const source: TransformPassSource = {
                    serializerProfile: "pi",
                    invocationProfile: "pi-heuristic",
                    host: { length: hostLength, idAt: (index) => host[index]?.id },
                    preflight: async () => root,
                    readWindow: (start, end) => host.slice(start, end),
                    idOf: (value) => (value as Row).id,
                    liveWindow: (start, end) => host.slice(start, end),
                    contextLimit: () => LIMIT,
                    prepare: async () => ({ fields: { render_config: "h406" } }),
                    publicationRejection: () => null,
                    failOpen: false,
                    publish: () => undefined,
                };
                const admitted = admission.admit(session);
                if ("declined" in admitted) throw new Error(`not admitted: ${admitted.declined}`);
                const before = tap.answers.length;
                const outcome = await client.run(session, admitted.lease, source);
                client.settle(session, true);
                if (outcome.kind === "applied") counts.applied += 1;
                const answer = tap.answers.length > before ? tap.answers.at(-1) : undefined;
                const sent = tap.sent.at(-1);
                if (round === 1 && typeof answer?.output_revision === "string") first.set(session, answer.output_revision);
                if (round === 2) {
                    const revision = first.get(session);
                    counts.previous[sent?.previous_output_revision === revision ? "hit" : "miss"] += 1;
                    counts.applied_output_revision[sent?.applied_output_revision === revision ? "hit" : "miss"] += 1;
                }
            }
        }
        record.counts = counts;
    } catch (caught) {
        record.failure = { message: (caught as Error).message, stack: (caught as Error).stack };
    } finally {
        writeFileSync(join(OUT, `scripted-${name}${SUFFIX}.json`), `${JSON.stringify(record, null, 1)}\n`);
        tap.transport.disconnect();
        await stack.stop().catch(() => undefined);
        rmSync(root, { recursive: true, force: true });
    }
    console.log(`${name}: ${JSON.stringify(record.counts ?? record.failure)}`);
}

setHarness("pi");
const asked = process.argv.slice(2);
for (const name of asked.length > 0 ? asked : [...Object.keys(CASES), "raw-nothing-applied"]) {
    const many = /^many-sessions-(\d+)$/.exec(name);
    if (many) {
        await manySessions(name, Number(many[1]));
        continue;
    }
    if (name === "raw-nothing-applied") {
        await rawNothingApplied(name, 6);
        continue;
    }
    const options = CASES[name];
    if (!options) {
        console.error(`no case ${name}`);
        continue;
    }
    await runCase(name, options);
}
process.exit(0);
