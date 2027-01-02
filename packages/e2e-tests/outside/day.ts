/**
 * One scripted day of Eidnara's optional model work in a real Pi, held against a meter: the outside seat h701.
 *
 * `H701_OUT=<dir> H701_DATA=<short dir> bun day.ts <group>` starts three meter peers, the repository's fixture daemon
 * whose model runs go through the pinned Pi to the `closure` peer, and a Pi in RPC mode whose own requests go to the
 * `live` peer. It writes `meter.jsonl` (one line a request), `readings.jsonl` (`model_usage` of `session.status`),
 * `bills.jsonl` (the text of `/eidnara-status`, Pi's usage entries and its session stats) and `events.log`.
 */
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CAPTURED_FACT } from "../src/bedrock-peer/answers";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../src/bedrock-peer/harness-runtime";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, type Peers } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { type Fault, type MeterLine, MeterPeer } from "./meter-peer";

const group = process.argv[2] ?? "base";
const OUT = process.env.H701_OUT ?? "";
const DATA = process.env.H701_DATA ?? "";
if (!OUT || !DATA) throw new Error("H701_OUT and H701_DATA name the run's two directories");
mkdirSync(OUT, { recursive: true });
mkdirSync(DATA, { recursive: true });
const zero = Date.now();
const t = (): number => Date.now() - zero;
const log = (text: string): void => {
    const line = `${String(t()).padStart(7)} ${text}`;
    appendFileSync(join(OUT, "events.log"), `${line}\n`);
    console.log(line);
};
const rec = (file: string, value: unknown): void =>
    appendFileSync(join(OUT, file), `${JSON.stringify(value)}\n`);
const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

/** A second model of the chain, which the peer knows as it knows every id but one. */
const SECOND = "us.anthropic.claude-sonnet-4-5-20250929-v1:0";
const SECOND_REF = `amazon-bedrock/${SECOND}`;

interface Rule {
    peer: "live" | "closure";
    match: (line: MeterLine, capture: CapturedBedrockRequest) => boolean;
    fault: () => Fault;
    /** How many requests the rule takes; `Infinity` for each. */
    times: number;
}
const rules: Rule[] = [];
const make = (label: "live" | "closure" | "sentinel"): MeterPeer => {
    const peer = new MeterPeer(CREDENTIALS);
    peer.label = label;
    peer.zero = zero;
    peer.countsBySize = process.env.H701_BY_SIZE !== "0";
    peer.onLine = (line) => rec("meter-events.jsonl", { at: t(), ...line });
    peer.plan = (line, capture) => {
        const rule = rules.find(
            (one) => one.peer === label && one.times > 0 && one.match(line, capture),
        );
        if (!rule) return undefined;
        rule.times -= 1;
        return rule.fault();
    };
    return peer;
};
const peers = { live: make("live"), closure: make("closure"), sentinel: make("sentinel") };
const allLines = (): MeterLine[] =>
    [...peers.live.lines, ...peers.closure.lines, ...peers.sentinel.lines].sort(
        (a, b) => a.t_in - b.t_in,
    );

/** Waits for a line of the meter, and says so where none came. */
async function lineOf(
    label: string,
    found: () => MeterLine | undefined,
    timeoutMs: number,
): Promise<MeterLine | undefined> {
    const end = Date.now() + timeoutMs;
    while (Date.now() < end) {
        const line = found();
        if (line) return line;
        await sleep(100);
    }
    log(`NO LINE within ${timeoutMs} ms: ${label}`);
    return undefined;
}

/** A promise with its own resolver, for an answer that the day lets go later. */
function gate(): { release: Promise<void>; open(): void } {
    let open: () => void = () => undefined;
    const release = new Promise<void>((resolve) => {
        open = resolve;
    });
    return { release, open };
}

const sources = detectHarnessRuntimeSources();
if (!sources.ok) throw new Error(sources.reason);
await Promise.all(Object.values(peers).map((peer) => peer.start()));
const harnessRuntime = writeHarnessRuntime({
    dir: join(OUT, "runtime"),
    sources: sources.sources,
    piInstall: ensurePiInstall(),
    opencodeBaseUrl: peers.closure.http1Url,
    piBaseUrl: peers.closure.h2Url,
    anthropicSentinelUrl: peers.sentinel.http1Url,
    credentials: CREDENTIALS,
});
const fixtureBin = await buildDirectHostFixture();
const chain =
    group === "fallback"
        ? { module_model: MODEL_REF, module_fallback_models: [SECOND_REF] }
        : { module_model: MODEL_REF };
const host = await HermeticHostStack.start({
    dataDir: DATA,
    fixtureBin,
    startTimeoutMs: 180_000,
    harnessRuntime,
    credentialSource: AWS_ENV,
    daemonConfig: {
        history_summarizer: chain,
        ...(group === "review"
            ? { memory_reviewer: { enabled: true, model: MODEL_REF }, source_capture: { enabled: true } }
            : {}),
    },
});
const env = createPiIsolatedEnv();
await awaitStore(host, env.workdir);
log(`host up pid ${host.hostPid()} data ${DATA} pi ${PI_CLI} workdir ${env.workdir}`);

type Talk = ReturnType<typeof piTalk>;
interface Session {
    mark: string;
    talk: Talk;
    id: string;
    file: string | undefined;
}
const sessions: Session[] = [];
const tagOf = (mark: string): string => `h701case${mark}x`;

/** A Pi whose own user file turns the review of sessions on, with the members of a talk that the day uses. */
function reviewingTalk(): Talk {
    let rpc: PiRpcClient | undefined;
    const client = (): PiRpcClient => {
        if (!rpc) throw new Error("no session is open");
        return rpc;
    };
    const talk = {
        client,
        host,
        peer: peers.live,
        notices: [] as string[],
        diagnostics: () => `pi stderr:\n${rpc?.getStderr().slice(-2_000)}`,
        close: async () => {
            await rpc?.shutdown();
            rpc = undefined;
        },
        open: async () => {
            rpc = new PiRpcClient({
                mockProviderURL: peers.sentinel.http1Url,
                env,
                extraEnv: { PWD: env.workdir },
                modelContextLimit: 30_000,
                bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
                eidnaraConfig: {
                    host: { connection_file: host.connectionFile },
                    execute_threshold_percentage: 25,
                    history_summarizer: { model: MODEL_REF },
                    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
                    memory_reviewer: { enabled: true, model: MODEL_REF },
                    source_capture: { enabled: true },
                },
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state");
            return String(data?.sessionId);
        },
        reopen: async () => undefined,
        prompt: async (message: string) => {
            const end = client().waitForEvent((event) => event.type === "agent_end", { timeoutMs: 180_000, label: "agent_end" });
            end.catch(() => undefined);
            await client().sendCommand("prompt", { message }, { timeoutMs: 180_000 });
            await end;
        },
        identity: (session: string) => ({ project_root: env.workdir, harness: "pi", session }),
    };
    return talk as unknown as Talk;
}

async function open(mark: string): Promise<Session> {
    const talk = group === "review" ? reviewingTalk() : piTalk(peers as unknown as Peers, env, host, {});
    const id = await talk.open();
    const state = await talk
        .client()
        .sendCommand<{ sessionFile?: string }>("get_state");
    const session = { mark, talk, id, file: state.data?.sessionFile };
    sessions.push(session);
    log(`session ${mark} id ${id} file ${session.file}`);
    return session;
}

/** One typed message with the case's mark, and the end of its turn. */
async function say(session: Session, text: string): Promise<void> {
    await session.talk.prompt(`${text} ${tagOf(session.mark)}`);
}

/** The message goes out, and nobody waits for the turn's end. */
function sayAndLeave(session: Session, text: string): void {
    void session.talk
        .client()
        .sendCommand("prompt", { message: `${text} ${tagOf(session.mark)}` }, { timeoutMs: 900_000 })
        .catch((error) => log(`prompt of ${session.mark} ended: ${String(error).slice(0, 200)}`));
}

const identity = (session: Session) => session.talk.identity(session.id);

async function status(session: Session): Promise<Record<string, unknown>> {
    return host.contextRequest(identity(session), {
        method: "session.status",
        session_id: session.id,
    });
}

/** The reading: the daemon's own count for the session's route. */
async function reading(session: Session, label: string): Promise<void> {
    try {
        const all = await status(session);
        const summarizer = (all.history_summarizer ?? {}) as Record<string, unknown>;
        rec("readings.jsonl", {
            at: t(),
            mark: session.mark,
            label,
            model_usage: all.model_usage ?? null,
            segments: all.history_segment_count ?? null,
            run_alive: summarizer.run_alive ?? null,
            last_failure: summarizer.last_failure ?? null,
            model_failures: summarizer.model_failures ?? null,
        });
        log(`reading ${session.mark} ${label}: ${JSON.stringify(all.model_usage ?? null)}`);
    } catch (error) {
        rec("readings.jsonl", { at: t(), mark: session.mark, label, error: String(error).slice(0, 400) });
        log(`reading ${session.mark} ${label} FAILED ${String(error).slice(0, 200)}`);
    }
}

/** The bill: what the person is shown. The status's text, Pi's totals and the usage entries of the session's file. */
async function bill(session: Session, label: string): Promise<void> {
    const client = session.talk.client();
    let shown = "";
    try {
        const notice = client.waitForEvent(
            (event) =>
                event.type === "extension_ui_request" &&
                event.method === "notify" &&
                String(event.message).startsWith("## Eidnara Status"),
            { label: "/eidnara-status", timeoutMs: 30_000 },
        );
        void client.sendCommand("prompt", { message: "/eidnara-status" }).catch(() => undefined);
        shown = String((await notice).message);
    } catch (error) {
        shown = `NO STATUS: ${String(error).slice(0, 200)}`;
    }
    const at = shown.indexOf("### Model calls of Eidnara");
    const calls =
        at < 0
            ? []
            : shown
                  .slice(at)
                  .split("\n")
                  .filter((line, index) => index === 0 || line.startsWith("- ") || line.startsWith("  - "));
    let stats: unknown = null;
    try {
        stats = (await client.sendCommand("get_session_stats")).data ?? null;
    } catch (error) {
        stats = `NO STATS: ${String(error).slice(0, 200)}`;
    }
    const entries =
        session.file && existsSync(session.file)
            ? readFileSync(session.file, "utf8")
                  .split("\n")
                  .filter((line) => line.includes('"type":"usage"'))
                  .map((line) => {
                      const { kind, provider, model, usage, note } = JSON.parse(line);
                      return {
                          kind,
                          provider,
                          model,
                          input: usage?.input,
                          output: usage?.output,
                          cache_read: usage?.cacheRead,
                          cache_write: usage?.cacheWrite,
                          cost: usage?.cost?.total,
                          note,
                      };
                  })
            : [];
    rec("bills.jsonl", { at: t(), mark: session.mark, label, status_calls: calls, stats, entries });
    writeFileSync(join(OUT, `status-${session.mark}-${label}.txt`), shown);
    log(`bill ${session.mark} ${label}: ${calls.length} status lines, ${entries.length} usage entries`);
}

/** Ten turns under a low count, and one that reports a count over the fold's threshold. The next pass fires a summary. */
async function buildUp(session: Session, turns = 10): Promise<void> {
    peers.live.conversationInputTokens = 3_000;
    for (let turn = 1; turn <= turns; turn += 1)
        await say(session, `history turn ${turn}: ${"ballast words ".repeat(400)}`);
    peers.live.conversationInputTokens = 27_000;
    await say(session, `history trigger: ${"ballast words ".repeat(400)}`);
    peers.live.conversationInputTokens = 500;
}

const summaryLine = (mark: string, from = 0) => () =>
    peers.closure.lines.find(
        (line) => line.n > from && line.caller === "history_summarizer" && line.mark === mark,
    );

async function untilSegment(session: Session, timeoutMs: number): Promise<boolean> {
    const end = Date.now() + timeoutMs;
    while (Date.now() < end) {
        try {
            if (Number((await status(session)).history_segment_count ?? 0) > 0) return true;
        } catch {
            // The daemon can be away.
        }
        await sleep(500);
    }
    return false;
}

async function untilCaptured(session: Session, timeoutMs: number): Promise<unknown> {
    const end = Date.now() + timeoutMs;
    let last: unknown;
    while (Date.now() < end) {
        try {
            last = await host.contextRequest(identity(session), {
                method: "memory.capture.status",
                session_id: session.id,
            });
            const { completed, failed } = last as { completed?: number; failed?: number };
            if (Number(completed ?? 0) + Number(failed ?? 0) >= 1) return last;
        } catch {
            // The daemon can be away.
        }
        await sleep(500);
    }
    return last;
}

const closureRule = (mark: string, fault: () => Fault, times = 1): Rule => ({
    peer: "closure",
    match: (line) => line.caller === "history_summarizer" && line.mark === mark,
    fault,
    times,
});
const liveRule = (mark: string, fault: () => Fault, times = 1): Rule => ({
    peer: "live",
    match: (line) => line.caller === "memory_capture" && line.mark === mark,
    fault,
    times,
});
const refusal = (status: number, type: string): Fault => ({
    kind: "status",
    status,
    type,
    message: `scripted ${type}`,
});

/** A summary of a session's own, with the extraction of its first message ahead of it where `fact` is set. */
async function summaryCase(mark: string, fact: boolean, settleMs = 240_000): Promise<Session> {
    const session = await open(mark);
    if (fact) {
        await say(session, `Please note for this project: ${CAPTURED_FACT}`);
        log(`capture ${mark}: ${JSON.stringify(await untilCaptured(session, 120_000))}`);
        await reading(session, "after-extraction");
        await bill(session, "after-extraction");
    }
    await buildUp(session);
    await say(session, "history follow-up");
    log(`segment ${mark}: ${await untilSegment(session, settleMs)}`);
    await reading(session, "after-summary");
    await say(session, "closing turn");
    await reading(session, "end");
    await bill(session, "end");
    return session;
}

/** An extraction alone: one stated fact, and what the count says behind it. */
async function extractionCase(mark: string, settleMs = 120_000): Promise<Session> {
    const session = await open(mark);
    await say(session, `Please note for this project: ${CAPTURED_FACT}`);
    log(`capture ${mark}: ${JSON.stringify(await untilCaptured(session, settleMs))}`);
    await say(session, "closing turn");
    await reading(session, "end");
    await bill(session, "end");
    return session;
}

async function end(): Promise<void> {
    // What was under way at the last turn's end has settled by now.
    await sleep(3_000);
    for (const session of sessions) {
        let isOpen = true;
        try {
            session.talk.client();
        } catch {
            isOpen = false;
        }
        if (host.hostPid() === undefined) break;
        await reading(session, "final");
        if (isOpen) await bill(session, "final").catch((error) => log(`bill ${session.mark} final: ${error}`));
    }
    for (const line of allLines()) rec("meter.jsonl", line);
    for (const session of sessions) {
        if (session.file && existsSync(session.file))
            writeFileSync(join(OUT, `pi-session-${session.mark}.jsonl`), readFileSync(session.file));
        await session.talk.close().catch((error) => log(`close ${session.mark}: ${error}`));
    }
    writeFileSync(join(OUT, "host-log-tail.txt"), host.hostLog().slice(-200_000));
    await host.stop().catch((error) => log(`host stop: ${error}`));
    await Promise.all(Object.values(peers).map((peer) => peer.stop().catch(() => undefined)));
    writeFileSync(join(OUT, "pi-env.path"), env.baseDir);
    log("done");
}

/** Says when the client ended a request, in milliseconds behind `from`, or that it did not within `timeoutMs`. */
async function watch(line: MeterLine | undefined, from: number, timeoutMs: number, label: string): Promise<boolean> {
    if (!line) return false;
    const end = Date.now() + timeoutMs;
    while (Date.now() < end && line.delivered === "pending") await sleep(50);
    const closed = line.delivered !== "pending";
    const at = line.t_client_close ?? line.t_done ?? t();
    log(
        closed
            ? `WATCH ${label}: request ${line.peer}#${line.n} ended as ${line.delivered} ${at - from} ms behind the act`
            : `WATCH ${label}: request ${line.peer}#${line.n} still open ${t() - from} ms behind the act`,
    );
    rec("watches.jsonl", { label, peer: line.peer, n: line.n, closed, delivered: line.delivered, ms_behind_act: (closed ? at : t()) - from });
    return closed;
}

/** A session whose first summary is begun by the provider and kept back in its middle. */
async function heldSummary(mark: string) {
    const hold = gate();
    rules.push(closureRule(mark, () => ({ kind: "hold", release: hold.release }), 1));
    const session = await open(mark);
    await buildUp(session);
    sayAndLeave(session, "history follow-up");
    const line = await lineOf(`held summary of ${mark}`, summaryLine(mark), 180_000);
    log(`held ${mark}: ${line ? `closure#${line.n} read at ${line.t_in}` : "no request"}`);
    return { session, line, hold };
}

/** The children of the daemon, as `ps` names them. */
function childrenOf(pid: number | undefined): string {
    if (pid === undefined) return "";
    const listed = Bun.spawnSync(["ps", "-o", "pid=,ppid=,etimes=,args=", "--ppid", String(pid)]);
    return listed.stdout.toString().trim().split("\n").map((line) => line.slice(0, 160)).join(" | ");
}
const alive = (pid: number): boolean => existsSync(`/proc/${pid}`);

const groups: Record<string, () => Promise<void>> = {
    /** One session: an extraction and a summary, with nothing in their way. */
    async smoke() {
        await summaryCase("Sok", true);
    },
    /** The summaries and extractions of a day whose provider errs. */
    async base() {
        await summaryCase("Sok", true);
        rules.push(closureRule("Snu", () => ({ kind: "no_usage" }), Number.POSITIVE_INFINITY));
        await summaryCase("Snu", false, 30_000);
        rules.push(closureRule("Srt", () => refusal(429, "ThrottlingException")));
        await summaryCase("Srt", false, 20_000);
        rules.push(closureRule("Scut", () => ({ kind: "cut" })));
        await summaryCase("Scut", false, 20_000);
        // A count with tokens read from the cache and written to it.
        peers.closure.usageFor = (line) =>
            line.mark === "Sca" && line.caller === "history_summarizer"
                ? { input: 1_000, output: 77, cacheRead: 5_000, cacheWrite: 300 }
                : undefined;
        await summaryCase("Sca", false, 30_000);
        rules.push(liveRule("Enu", () => ({ kind: "no_usage" }), Number.POSITIVE_INFINITY));
        await extractionCase("Enu");
        rules.push(liveRule("Ert", () => refusal(429, "ThrottlingException")));
        await extractionCase("Ert");
        rules.push(liveRule("Ecut", () => ({ kind: "cut" })));
        await extractionCase("Ecut");
        for (const session of sessions) await reading(session, "day-end");
    },
    /** The chain's first model is refused each time, and its second answers. */
    async fallback() {
        rules.push({
            peer: "closure",
            match: (line) => line.caller === "history_summarizer" && line.model === MODEL,
            fault: () => refusal(400, "ValidationException"),
            times: Number.POSITIVE_INFINITY,
        });
        await summaryCase("Sfb", false);
    },
    /** The session is deleted at the daemon while its summary is under way. */
    async forget() {
        const { session, line, hold } = await heldSummary("Kfg");
        await reading(session, "held");
        const at = t();
        const answer = await host
            .contextRequest(identity(session), { method: "session.delete", session_id: session.id })
            .catch((error) => ({ error: String(error).slice(0, 300) }));
        log(`session.delete answered ${JSON.stringify(answer).slice(0, 400)} in ${t() - at} ms`);
        await watch(line, at, 150_000, "session.delete");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-delete");
    },
    /** Pi quits while the summary is under way: the session's last route closes. */
    async routeless() {
        const { session, line, hold } = await heldSummary("Krl");
        const at = t();
        await session.talk.close();
        log(`pi of Krl closed in ${t() - at} ms`);
        await watch(line, at, 200_000, "last route closed");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-close");
    },
};

Object.assign(groups, {
    /** The daemon is stopped by its signal for a clean stop while a summary is under way, and started again. */
    async stop() {
        const { session, line, hold } = await heldSummary("Kst");
        await reading(session, "held");
        const pid = host.hostPid();
        log(`children of the daemon ${pid}: ${childrenOf(pid)}`);
        const at = t();
        const code = await host.terminateHost();
        log(`daemon ended with status ${code} in ${t() - at} ms`);
        await watch(line, at, 60_000, "daemon stopped");
        hold.open();
        await sleep(2_000);
        await host.restartHost();
        log(`daemon started again, pid ${host.hostPid()}`);
        await reading(session, "after-restart");
        await say(session, "turn behind the restart");
        log(`segment Kst: ${await untilSegment(session, 240_000)}`);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
    /** The daemon is killed while a summary is under way. */
    async kill() {
        const { session, line, hold } = await heldSummary("Kkl");
        await reading(session, "held");
        const pid = host.hostPid();
        const kids = childrenOf(pid);
        log(`children of the daemon ${pid}: ${kids}`);
        const kidPids = [...kids.matchAll(/(?:^| \| )\s*(\d+)\s+\d+/g)].map((match) => Number(match[1]));
        const at = t();
        await host.crashHost();
        log(`daemon killed in ${t() - at} ms; its children alive: ${kidPids.map((kid) => `${kid}:${alive(kid)}`).join(" ")}`);
        const closed = await watch(line, at, 45_000, "daemon killed");
        log(`children alive 45 s behind the kill: ${kidPids.map((kid) => `${kid}:${alive(kid)}`).join(" ")}`);
        if (!closed) {
            const let_go = t();
            hold.open();
            await watch(line, let_go, 15_000, "held answer let go behind the kill");
        }
        hold.open();
        await sleep(2_000);
        log(`children alive at the end: ${kidPids.map((kid) => `${kid}:${alive(kid)}`).join(" ")}`);
        await host.restartHost();
        log(`daemon started again, pid ${host.hostPid()}`);
        await reading(session, "after-restart");
        await say(session, "turn behind the restart");
        log(`segment Kkl: ${await untilSegment(session, 240_000)}`);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
    /** Nobody lets the answer go: the run meets its own time limit. */
    async deadline() {
        const { session, line, hold } = await heldSummary("Kdl");
        await reading(session, "held");
        await watch(line, line?.t_in ?? t(), 780_000, "the run's time limit");
        await sleep(3_000);
        await reading(session, "after-limit");
        hold.open();
        await sleep(65_000);
        await say(session, "turn behind the limit");
        log(`segment Kdl: ${await untilSegment(session, 240_000)}`);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** The stop key while a reading of a message for memory is under way. */
    async abort() {
        const hold = gate();
        rules.push(liveRule("Eab", () => ({ kind: "hold", release: hold.release })));
        const session = await open("Eab");
        await say(session, `Please note for this project: ${CAPTURED_FACT}`);
        const line = await lineOf(
            "held extraction of Eab",
            () => peers.live.lines.find((one) => one.caller === "memory_capture" && one.mark === "Eab"),
            90_000,
        );
        // A second turn whose answer is kept back too, so that the stop key has a turn to stop.
        const turn = gate();
        rules.push({
            peer: "live",
            match: (one) => one.caller === "conversation" && one.mark === "Eab",
            fault: () => ({ kind: "hold", release: turn.release }),
            times: 1,
        });
        sayAndLeave(session, "a second turn that is stopped");
        const asked = await lineOf(
            "held turn of Eab",
            () => peers.live.lines.find((one) => one.fault === "hold" && one.caller === "conversation"),
            60_000,
        );
        const at = t();
        const aborted = await session.talk.client().sendCommand("abort");
        log(`abort answered ${JSON.stringify(aborted).slice(0, 200)} in ${t() - at} ms`);
        await watch(asked, at, 10_000, "stop key, the turn's own request");
        await watch(line, at, 20_000, "stop key, the reading for memory");
        const let_go = t();
        hold.open();
        turn.open();
        await watch(line, let_go, 15_000, "reading let go behind the stop key");
        log(`capture Eab: ${JSON.stringify(await untilCaptured(session, 60_000))}`);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
    /** Pi quits while a reading of a message for memory is under way, and a second Pi opens in the project. */
    async quit() {
        const hold = gate();
        rules.push(liveRule("Equ", () => ({ kind: "hold", release: hold.release })));
        const session = await open("Equ");
        await say(session, `Please note for this project: ${CAPTURED_FACT}`);
        const line = await lineOf(
            "held extraction of Equ",
            () => peers.live.lines.find((one) => one.caller === "memory_capture" && one.mark === "Equ"),
            90_000,
        );
        await reading(session, "held");
        const at = t();
        await session.talk.close();
        log(`pi of Equ closed in ${t() - at} ms`);
        await watch(line, at, 20_000, "Pi quit during a reading");
        hold.open();
        const next = await open("Eq2");
        await sleep(20_000);
        await say(next, "a turn of the second session");
        log(`capture Equ: ${JSON.stringify(await untilCaptured(session, 120_000))}`);
        await say(next, "closing turn");
        await reading(next, "end");
        await bill(next, "end");
    },
});

Object.assign(groups, {
    /** A hosted review: one session states a fact and corrects it, and a second session begins behind it. */
    async review() {
        const first = await open("Rva");
        await say(first, `Please note for this project: ${CAPTURED_FACT}`);
        log(`capture Rva: ${JSON.stringify(await untilCaptured(first, 60_000))}`);
        await say(first, "Correction for this project: the build listens on port 4343 now, and no longer on port 4242.");
        await say(first, "closing turn");
        await reading(first, "before-second-session");
        const second = await open("Rvb");
        await say(second, "a first turn in the second session");
        const other = () =>
            peers.closure.lines.find(
                (line) => line.caller !== "history_summarizer" && line.caller !== "memory_classifier",
            );
        const drained = await host.reviewDrain(120_000).catch((error) => `drain failed: ${String(error).slice(0, 300)}`);
        log(`review drain: ${JSON.stringify(drained)}`);
        writeFileSync(join(OUT, "status-whole.json"), JSON.stringify(await status(second).catch((error) => String(error)), null, 1));
        const line = await lineOf("a request of the review", other, 45_000);
        log(`review request: ${JSON.stringify(line)}`);
        await sleep(8_000);
        await say(second, "closing turn");
        await reading(second, "end");
        await bill(second, "end");
        await bill(first, "end");
    },
    /** A sorting: enough lasting statements that the block's order is judged. */
    async sorting() {
        const stated = Array.from(
            { length: 120 },
            (_, n) =>
                `Always keep rule number ${n} of the h701 list in mind when you edit module ${n} of the billing service, whatever the deadline says.`,
        );
        peers.live.captures = stated.map((quote) => ({ category: "PROJECT_RULES", quote }));
        const session = await open("Sso");
        for (let part = 0; part < 3; part += 1) {
            await say(session, stated.slice(part * 40, part * 40 + 40).join(" "));
            log(`capture Sso ${part}: ${JSON.stringify(await untilCaptured(session, 60_000))}`);
        }
        await say(session, "a turn behind the rules");
        const judged = () => peers.closure.lines.find((line) => line.caller !== "history_summarizer");
        const line = await lineOf("a request of the sorting", judged, 150_000);
        log(`sorting request: ${JSON.stringify(line)}`);
        await sleep(8_000);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** The answer goes on with a few words every fifteen seconds, and nobody ends it: the run meets the daemon's own limit. */
    async deadline2() {
        const hold = gate();
        rules.push(closureRule("Kd2", () => ({ kind: "drip", everyMs: 15_000, release: hold.release })));
        const session = await open("Kd2");
        await buildUp(session);
        sayAndLeave(session, "history follow-up");
        const line = await lineOf("trickling summary of Kd2", summaryLine("Kd2"), 180_000);
        await reading(session, "held");
        await watch(line, line?.t_in ?? t(), 900_000, "the daemon's own limit on a flowing answer");
        await sleep(3_000);
        await reading(session, "after-limit");
        hold.open();
        await bill(session, "after-limit");
    },
    /** The provider of the daemon's runs is not there: nothing listens at its address. */
    async unreached() {
        const session = await open("Sun");
        await peers.closure.stop();
        log("the closure peer listens no more");
        await buildUp(session);
        await say(session, "history follow-up");
        await sleep(20_000);
        await reading(session, "after-summary");
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
    /** A summary that ends behind its turn, and a daemon that is stopped and started ahead of the next turn's end. */
    async late() {
        const { session, line, hold } = await heldSummary("Lat");
        const turnEnded = session.talk
            .client()
            .waitForEvent((event) => event.type === "agent_end", { timeoutMs: 120_000, label: "agent_end" })
            .then(() => true, () => false);
        log(`the turn behind the held summary ended: ${await turnEnded}`);
        await bill(session, "turn-ended-summary-held");
        const let_go = t();
        hold.open();
        await watch(line, let_go, 15_000, "held answer let go");
        log(`segment Lat: ${await untilSegment(session, 60_000)}`);
        await reading(session, "summary-done-no-turn-since");
        const code = await host.terminateHost();
        log(`daemon ended with status ${code}`);
        await host.restartHost();
        await reading(session, "after-restart");
        await say(session, "turn behind the restart");
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
    /** A summary that ends after Pi has quit, and the session opened again. */
    async reopen() {
        const { session, line, hold } = await heldSummary("Reo");
        await session.talk.close();
        log("pi of Reo closed");
        await sleep(3_000);
        const let_go = t();
        hold.open();
        await watch(line, let_go, 15_000, "held answer let go behind the quit");
        log(`segment Reo: ${await untilSegment(session, 60_000)}`);
        await reading(session, "summary-done-pi-closed");
        await session.talk.reopen(session.id);
        log("pi of Reo opened again");
        await sleep(4_000);
        const entries = () =>
            session.file && existsSync(session.file)
                ? readFileSync(session.file, "utf8").split("\n").filter((one) => one.includes('"kind":"eidnara_summary"')).length
                : -1;
        log(`eidnara_summary entries 4 s behind the opening, with nothing typed: ${entries()}`);
        await say(session, "a turn behind the opening");
        log(`eidnara_summary entries behind one turn: ${entries()}`);
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** Pi quits while the summary is under way, and the session is opened again thirty seconds later: the call goes on. */
    async rejoin() {
        const { session, line, hold } = await heldSummary("Rej");
        const at = t();
        await session.talk.close();
        log(`pi of Rej closed in ${t() - at} ms`);
        await sleep(30_000);
        await session.talk.reopen(session.id);
        log(`pi of Rej opened again ${t() - at} ms behind the quit`);
        await watch(line, at, 170_000, "the session asked again 30 s behind the quit");
        const let_go = t();
        hold.open();
        await watch(line, let_go, 15_000, "held answer let go behind the two minutes");
        log(`segment Rej: ${await untilSegment(session, 60_000)}`);
        await say(session, "a turn behind the summary");
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** The daemon is stopped and started while a reading of a message for memory is under way in Pi. */
    async restartread() {
        const hold = gate();
        rules.push(liveRule("Rrd", () => ({ kind: "hold", release: hold.release })));
        const session = await open("Rrd");
        await say(session, `Please note for this project: ${CAPTURED_FACT}`);
        const line = await lineOf(
            "held extraction of Rrd",
            () => peers.live.lines.find((one) => one.caller === "memory_capture" && one.mark === "Rrd"),
            90_000,
        );
        await reading(session, "held");
        const at = t();
        const code = await host.terminateHost();
        log(`daemon ended with status ${code} in ${t() - at} ms`);
        await watch(line, at, 5_000, "daemon stopped under a reading");
        await host.restartHost();
        log(`daemon started again, pid ${host.hostPid()}`);
        const let_go = t();
        hold.open();
        await watch(line, let_go, 15_000, "reading let go behind the daemon's start");
        await sleep(3_000);
        await reading(session, "behind-the-answer");
        await bill(session, "behind-the-answer");
        await say(session, "a turn behind the restart");
        await sleep(3_000);
        await reading(session, "end");
        await bill(session, "end");
    },
    /** The person leaves the session with a new one in the same Pi while its summary is under way. */
    async newsession() {
        const { session, line, hold } = await heldSummary("Nws");
        const at = t();
        const answer = await session.talk.client().sendCommand("new_session");
        log(`new_session answered ${JSON.stringify(answer).slice(0, 200)} in ${t() - at} ms`);
        await watch(line, at, 200_000, "a new session in the same Pi");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-close");
    },
    /** Pi quits while a sorting is under way. */
    async sortquit() {
        const stated = Array.from(
            { length: 120 },
            (_, n) =>
                `Always keep rule number ${n} of the h701 list in mind when you edit module ${n} of the billing service, whatever the deadline says.`,
        );
        peers.live.captures = stated.map((quote) => ({ category: "PROJECT_RULES", quote }));
        const hold = gate();
        rules.push({
            peer: "closure",
            match: (one) => one.caller !== "history_summarizer",
            fault: () => ({ kind: "hold", release: hold.release }),
            times: 1,
        });
        const session = await open("Sqt");
        for (let part = 0; part < 3; part += 1) {
            await say(session, stated.slice(part * 40, part * 40 + 40).join(" "));
            log(`capture Sqt ${part}: ${JSON.stringify(await untilCaptured(session, 60_000))}`);
        }
        await say(session, "a turn behind the rules");
        const line = await lineOf(
            "a held request of the sorting",
            () => peers.closure.lines.find((one) => one.caller !== "history_summarizer"),
            150_000,
        );
        log(`held sorting: ${line ? `closure#${line.n} read at ${line.t_in}` : "no request"}`);
        const at = t();
        await session.talk.close();
        log(`pi of Sqt closed in ${t() - at} ms`);
        await watch(line, at, 200_000, "Pi quit during a sorting");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-close");
    },
});

Object.assign(groups, {
    /** A session whose text is over the window: its next request waits for a summary, and the stop key ends the wait. */
    async escape() {
        const session = await open("Esc");
        const shown: string[] = [];
        session.talk.client().onEvent((event) => {
            if (event.type !== "extension_ui_request" || event.method !== "notify") return;
            shown.push(String(event.message));
            log(`notice: ${String(event.message).slice(0, 220).replaceAll("\n", " | ")}`);
        });
        // Each summary of the session is kept back, and the turn behind the trigger reports a count at the window.
        const hold = gate();
        const from = 0;
        // The session's first summary is answered, and each later one is kept back.
        rules.push({
            peer: "closure",
            match: (one) => one.caller === "history_summarizer" && one.mark === "Esc" && summaryLine("Esc")()?.n !== one.n,
            fault: () => ({ kind: "hold", release: hold.release }),
            times: Number.POSITIVE_INFINITY,
        });
        await buildUp(session, 40);
        peers.live.conversationInputTokens = 29_900;
        const turnEnd = session.talk
            .client()
            .waitForEvent((event) => event.type === "agent_end", { timeoutMs: 150_000, label: "agent_end" })
            .then(() => t(), () => -1);
        const asked = t();
        sayAndLeave(session, "a turn that has to wait");
        const waitsSince = await (async () => {
            const end = Date.now() + 60_000;
            while (Date.now() < end) {
                if (shown.some((notice) => notice.includes("waits for a summary"))) return t();
                await sleep(50);
            }
            return -1;
        })();
        const line = peers.closure.lines.find((one) => one.fault === "hold" && one.n > from);
        log(`the wait's notice came ${waitsSince < 0 ? "not" : `${waitsSince - asked} ms behind the message`}; held: ${line ? `closure#${line.n} read at ${line.t_in}` : "no request"}`);
        await sleep(10_000);
        const turnRequests = () =>
            peers.live.lines.filter((one) => one.caller === "conversation" && one.t_in > asked).length;
        log(`10 s into the wait: requests of the waiting turn at the meter: ${turnRequests()}`);
        const at = t();
        const aborted = await session.talk.client().sendCommand("abort");
        log(`abort answered ${JSON.stringify(aborted).slice(0, 160)} in ${t() - at} ms`);
        const ended = await Promise.race([turnEnd, sleep(15_000).then(() => -2)]);
        log(`the waiting turn ended ${ended < 0 ? `not within 15 s (${ended})` : `${ended - at} ms behind the stop key`}; its requests at the meter: ${turnRequests()}`);
        await watch(line, at, 20_000, "stop key in the wait for a summary");
        const let_go = t();
        hold.open();
        await watch(line, let_go, 15_000, "held answer let go behind the stop key");
        peers.live.conversationInputTokens = 500;
        await sleep(2_000);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** The stop key while a sorting is under way. */
    async sortstop() {
        const stated = Array.from(
            { length: 120 },
            (_, n) =>
                `Always keep rule number ${n} of the h701 list in mind when you edit module ${n} of the billing service, whatever the deadline says.`,
        );
        peers.live.captures = stated.map((quote) => ({ category: "PROJECT_RULES", quote }));
        const hold = gate();
        rules.push({
            peer: "closure",
            match: (one) => one.caller !== "history_summarizer",
            fault: () => ({ kind: "hold", release: hold.release }),
            times: 1,
        });
        const session = await open("Sst");
        for (let part = 0; part < 3; part += 1) {
            await say(session, stated.slice(part * 40, part * 40 + 40).join(" "));
            log(`capture Sst ${part}: ${JSON.stringify(await untilCaptured(session, 60_000))}`);
        }
        await say(session, "a turn behind the rules");
        const line = await lineOf(
            "a held request of the sorting",
            () => peers.closure.lines.find((one) => one.caller !== "history_summarizer"),
            150_000,
        );
        log(`held sorting: ${line ? `closure#${line.n} read at ${line.t_in}` : "no request"}`);
        // A turn whose answer is kept back too, so that the stop key has a turn to stop.
        const turn = gate();
        rules.push({
            peer: "live",
            match: (one) => one.caller === "conversation" && one.mark === "Sst",
            fault: () => ({ kind: "hold", release: turn.release }),
            times: 1,
        });
        sayAndLeave(session, "a turn that is stopped");
        const asked = await lineOf(
            "held turn of Sst",
            () => peers.live.lines.find((one) => one.fault === "hold" && one.caller === "conversation"),
            60_000,
        );
        const at = t();
        const aborted = await session.talk.client().sendCommand("abort");
        log(`abort answered ${JSON.stringify(aborted).slice(0, 160)} in ${t() - at} ms`);
        await watch(asked, at, 10_000, "stop key, the turn's own request");
        await watch(line, at, 20_000, "stop key, the sorting");
        const let_go = t();
        hold.open();
        turn.open();
        await watch(line, let_go, 15_000, "sorting let go behind the stop key");
        await sleep(3_000);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** A sorting whose provider gives no count. */
    async sortnu() {
        const stated = Array.from(
            { length: 120 },
            (_, n) =>
                `Always keep rule number ${n} of the h701 list in mind when you edit module ${n} of the billing service, whatever the deadline says.`,
        );
        peers.live.captures = stated.map((quote) => ({ category: "PROJECT_RULES", quote }));
        rules.push({
            peer: "closure",
            match: (one) => one.caller !== "history_summarizer",
            fault: () => ({ kind: "no_usage" }),
            times: Number.POSITIVE_INFINITY,
        });
        const session = await open("Snc");
        for (let part = 0; part < 3; part += 1) {
            await say(session, stated.slice(part * 40, part * 40 + 40).join(" "));
            log(`capture Snc ${part}: ${JSON.stringify(await untilCaptured(session, 60_000))}`);
        }
        await say(session, "a turn behind the rules");
        const line = await lineOf(
            "a request of the sorting",
            () => peers.closure.lines.find((one) => one.caller !== "history_summarizer"),
            150_000,
        );
        log(`sorting request: ${line ? `closure#${line.n}, ${line.request_bytes} bytes` : "none"}`);
        await sleep(6_000);
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
});

Object.assign(groups, {
    /** The summaries that a person asks for by a command. */
    async wrapup() {
        const session = await open("Wru");
        session.talk.client().onEvent((event) => {
            if (event.type === "extension_ui_request" && event.method === "notify")
                log(`notice: ${String(event.message).slice(0, 200).replaceAll("\n", " | ")}`);
        });
        await buildUp(session, 24);
        await say(session, "history follow-up");
        log(`segment Wru: ${await untilSegment(session, 60_000)}`);
        await reading(session, "before-wrapup");
        const before = peers.closure.lines.length;
        void session.talk
            .client()
            .sendCommand("prompt", { message: "/eidnara-wrapup 4" }, { timeoutMs: 300_000 })
            .catch((error) => log(`wrapup command ended: ${String(error).slice(0, 200)}`));
        await sleep(20_000);
        log(`requests of the daemon behind the command: ${peers.closure.lines.length - before}`);
        await reading(session, "after-wrapup");
        await say(session, "a turn behind the wrapup");
        await say(session, "closing turn");
        await reading(session, "end");
        await bill(session, "end");
    },
});

const run = groups[group];
if (!run) throw new Error(`no group ${group}`);
try {
    await run();
} catch (error) {
    log(`GROUP FAILED: ${error instanceof Error ? error.stack : String(error)}`.slice(0, 3_000));
    for (const session of sessions) log(session.talk.diagnostics().slice(-2_500));
} finally {
    await end().catch((error) => log(`end failed: ${error}`));
}
process.exit(0);
