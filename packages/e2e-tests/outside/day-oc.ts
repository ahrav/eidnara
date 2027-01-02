/**
 * The same day in a real OpenCode, held against the meter: the outside seat h701.
 *
 * `H701_OUT=<dir> bun day-oc.ts <group>` starts three meter peers, the repository's fixture daemon whose model runs go
 * through the pinned OpenCode to the `closure` peer over HTTP/1.1, and an OpenCode server whose own requests go to the
 * `live` peer. It writes `meter.jsonl`, `readings.jsonl`, `bills.jsonl` and `events.log`.
 */
import { appendFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { CAPTURED_FACT } from "../src/bedrock-peer/answers";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk, spawnFoldingOpencode } from "../src/bedrock-peer/opencode-talk";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, type Peers } from "../src/bedrock-peer/scenario";
import { createIsolatedEnv, pluginEntryPath } from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { type Fault, type MeterLine, MeterPeer } from "./meter-peer";

const group = process.argv[2] ?? "ocbase";
const OUT = process.env.H701_OUT ?? "";
if (!OUT) throw new Error("H701_OUT names the run's directory");
mkdirSync(OUT, { recursive: true });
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

interface Rule {
    peer: "live" | "closure";
    match: (line: MeterLine) => boolean;
    fault: () => Fault;
    times: number;
}
const rules: Rule[] = [];
const make = (label: "live" | "closure" | "sentinel"): MeterPeer => {
    const peer = new MeterPeer(CREDENTIALS);
    peer.label = label;
    peer.zero = zero;
    peer.countsBySize = process.env.H701_BY_SIZE !== "0";
    peer.onLine = (line) => rec("meter-events.jsonl", { at: t(), ...line });
    peer.plan = (line) => {
        const rule = rules.find((one) => one.peer === label && one.times > 0 && one.match(line));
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
const env = createIsolatedEnv();
writeFileSync(
    join(env.workdir, "opencode.json"),
    JSON.stringify({ plugin: [`file://${pluginEntryPath()}`] }),
);
const emptyHome = join(OUT, "home");
mkdirSync(emptyHome, { recursive: true });
const host = await HermeticHostStack.start({
    dataDir: env.dataDir,
    fixtureBin,
    startTimeoutMs: 180_000,
    harnessRuntime,
    credentialSource: AWS_ENV,
    daemonConfig: { history_summarizer: { module_model: MODEL_REF } },
});
await awaitStore(host, env.workdir);
const opencode = await spawnFoldingOpencode(peers as unknown as Peers, env, host, {
    extraEnv: {
        OPENCODE_TEST_HOME: emptyHome,
        OPENCODE_TEST_MANAGED_CONFIG_DIR: emptyHome,
        OPENCODE_DISABLE_MODELS_FETCH: "1",
        npm_config_offline: "true",
    },
    openCodeConfigExtra: { plugin: [] },
});
log(`host up pid ${host.hostPid()} data ${env.dataDir} (${env.dataDir.length} bytes) opencode ${opencode.url}`);

const sdk = await import("@opencode-ai/sdk");
interface Message {
    info?: { role?: string; cost?: number; tokens?: { input?: number; output?: number; reasoning?: number; cache?: { read?: number; write?: number } } };
}
const client = sdk.createOpencodeClient({ baseUrl: opencode.url }) as unknown as {
    session: {
        messages(args: unknown): Promise<{ data?: Message[] }>;
        list(args?: unknown): Promise<{ data?: Array<{ id: string; title?: string; parentID?: string }> }>;
        delete(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        abort(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
    };
};
type Talk = Awaited<ReturnType<typeof opencodeTalk>>;
interface Session {
    mark: string;
    talk: Talk;
    id: string;
}
const sessions: Session[] = [];
const tagOf = (mark: string): string => `h701case${mark}x`;

async function open(mark: string): Promise<Session> {
    const talk = await opencodeTalk(peers as unknown as Peers, env, host, opencode);
    const id = await talk.open();
    const session = { mark, talk, id };
    sessions.push(session);
    log(`session ${mark} id ${id}`);
    return session;
}
const say = (session: Session, text: string): Promise<void> =>
    session.talk.prompt(`${text} ${tagOf(session.mark)}`);
const identity = (session: Session) => session.talk.identity(session.id);
const status = (session: Session): Promise<Record<string, unknown>> =>
    host.contextRequest(identity(session), { method: "session.status", session_id: session.id });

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
            last_failure: summarizer.last_failure ?? null,
        });
        log(`reading ${session.mark} ${label}: ${JSON.stringify(all.model_usage ?? null)}`);
    } catch (error) {
        log(`reading ${session.mark} ${label} FAILED ${String(error).slice(0, 200)}`);
    }
}

/** The bill: the status's text, the tokens and the cost of the session's own messages, and the sessions that stand. */
async function bill(session: Session, label: string): Promise<void> {
    const shown = await session.talk.command("eidnara-status", "").catch((error) => `NO STATUS ${error}`);
    const at = shown.indexOf("### Model calls of Eidnara");
    const calls =
        at < 0
            ? []
            : shown
                  .slice(at)
                  .split("\n")
                  .filter((line, index) => index === 0 || line.startsWith("- ") || line.startsWith("  - "));
    const messages = (await client.session.messages({ path: { id: session.id } })).data ?? [];
    const sum = { answers: 0, input: 0, output: 0, cost: 0 };
    for (const { info } of messages) {
        if (info?.role !== "assistant") continue;
        sum.answers += 1;
        sum.input += info.tokens?.input ?? 0;
        sum.output += info.tokens?.output ?? 0;
        sum.cost += info.cost ?? 0;
    }
    const listed = (await client.session.list({ query: { directory: env.workdir } })).data ?? [];
    rec("bills.jsonl", {
        at: t(),
        mark: session.mark,
        label,
        status_calls: calls,
        own_messages: sum,
        sessions: listed.map(({ id, title, parentID }) => ({ id, title, parentID })),
    });
    writeFileSync(join(OUT, `status-${session.mark}-${label}.txt`), shown);
    log(`bill ${session.mark} ${label}: ${calls.length} status lines; own answers ${JSON.stringify(sum)}; ${listed.length} sessions listed`);
}

async function buildUp(session: Session, turns = 10): Promise<void> {
    peers.live.conversationInputTokens = 3_000;
    for (let turn = 1; turn <= turns; turn += 1)
        await say(session, `history turn ${turn}: ${"ballast words ".repeat(400)}`);
    peers.live.conversationInputTokens = 27_000;
    await say(session, `history trigger: ${"ballast words ".repeat(400)}`);
    peers.live.conversationInputTokens = 500;
}

async function untilSegment(session: Session, timeoutMs: number): Promise<boolean> {
    const end = Date.now() + timeoutMs;
    while (Date.now() < end) {
        if (Number((await status(session).catch(() => ({}))).history_segment_count ?? 0) > 0) return true;
        await sleep(500);
    }
    return false;
}

async function untilCaptured(session: Session, timeoutMs: number): Promise<unknown> {
    const end = Date.now() + timeoutMs;
    let last: unknown;
    while (Date.now() < end) {
        last = await host
            .contextRequest(identity(session), { method: "memory.capture.status", session_id: session.id })
            .catch(() => undefined);
        const { completed, failed } = (last ?? {}) as { completed?: number; failed?: number };
        if (Number(completed ?? 0) + Number(failed ?? 0) >= 1) return last;
        await sleep(500);
    }
    return last;
}

async function summaryCase(mark: string, fact: boolean): Promise<Session> {
    const session = await open(mark);
    if (fact) {
        await say(session, `Please note for this project: ${CAPTURED_FACT}`);
        log(`capture ${mark}: ${JSON.stringify(await untilCaptured(session, 120_000))}`);
        await reading(session, "after-extraction");
        await bill(session, "after-extraction");
    }
    await buildUp(session);
    await say(session, "history follow-up");
    log(`segment ${mark}: ${await untilSegment(session, 240_000)}`);
    await reading(session, "after-summary");
    await say(session, "closing turn");
    await sleep(3_000);
    await reading(session, "end");
    await bill(session, "end");
    return session;
}

const groups: Record<string, () => Promise<void>> = {
    /** One session: an extraction and a summary, with nothing in their way. */
    async ocbase() {
        await summaryCase("Ook", true);
    },
    /** The summary's provider gives no count. */
    async ocnousage() {
        rules.push({
            peer: "closure",
            match: (line) => line.caller === "history_summarizer",
            fault: () => ({ kind: "no_usage" }),
            times: Number.POSITIVE_INFINITY,
        });
        await summaryCase("Onu", false);
    },
    /** The summary's first request is refused as throttled. */
    async ocretry() {
        rules.push({
            peer: "closure",
            match: (line) => line.caller === "history_summarizer",
            fault: () => ({ kind: "status", status: 429, type: "ThrottlingException", message: "scripted ThrottlingException" }),
            times: 1,
        });
        await summaryCase("Ort", false);
    },
};

function gate(): { release: Promise<void>; open(): void } {
    let open: () => void = () => undefined;
    const release = new Promise<void>((resolve) => {
        open = resolve;
    });
    return { release, open };
}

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
    rules.push({
        peer: "closure",
        match: (line) => line.caller === "history_summarizer",
        fault: () => ({ kind: "hold", release: hold.release }),
        times: 1,
    });
    const session = await open(mark);
    await buildUp(session);
    void say(session, "history follow-up").catch((error) => log(`follow-up of ${mark} ended: ${String(error).slice(0, 160)}`));
    const end = Date.now() + 180_000;
    let line: MeterLine | undefined;
    while (Date.now() < end && !line) {
        line = peers.closure.lines.find((one) => one.caller === "history_summarizer");
        await sleep(100);
    }
    log(`held ${mark}: ${line ? `closure#${line.n} read at ${line.t_in}` : "no request"}`);
    return { session, line, hold };
}

function childrenOf(pid: number | undefined): string {
    if (pid === undefined) return "";
    const listed = Bun.spawnSync(["ps", "-o", "pid=,ppid=,etimes=,args=", "--ppid", String(pid)]);
    return listed.stdout.toString().trim().split("\n").map((line) => line.slice(0, 140)).join(" | ");
}
const alive = (pid: number): boolean => existsSync(`/proc/${pid}`);

Object.assign(groups, {
    async ocforget() {
        const { session, line, hold } = await heldSummary("Ofg");
        await reading(session, "held");
        const at = t();
        const answer = await host
            .contextRequest(identity(session), { method: "session.delete", session_id: session.id })
            .catch((error) => ({ error: String(error).slice(0, 300) }));
        log(`session.delete answered ${JSON.stringify(answer).slice(0, 300)} in ${t() - at} ms`);
        await watch(line, at, 150_000, "session.delete");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-delete");
    },
    async ocroute() {
        const { session, line, hold } = await heldSummary("Orl");
        const at = t();
        await opencode.kill().catch((error) => log(`opencode kill: ${error}`));
        log(`opencode ended in ${t() - at} ms`);
        await watch(line, at, 200_000, "OpenCode ended: the last route closed");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-close");
    },
    async ocstop() {
        const { session, line, hold } = await heldSummary("Ost");
        await reading(session, "held");
        const pid = host.hostPid();
        log(`children of the daemon ${pid}: ${childrenOf(pid)}`);
        const at = t();
        const code = await host.terminateHost();
        log(`daemon ended with status ${code} in ${t() - at} ms`);
        await watch(line, at, 60_000, "daemon stopped");
        hold.open();
    },
    async ockill() {
        const { session, line, hold } = await heldSummary("Okl");
        await reading(session, "held");
        const pid = host.hostPid();
        const kids = childrenOf(pid);
        log(`children of the daemon ${pid}: ${kids}`);
        const kidPids = [...kids.matchAll(/(?:^| \| )\s*(\d+)\s+\d+/g)].map((match) => Number(match[1]));
        const at = t();
        await host.crashHost();
        log(`daemon killed in ${t() - at} ms; its children alive: ${kidPids.map((kid) => `${kid}:${alive(kid)}`).join(" ")}`);
        const closed = await watch(line, at, 45_000, "daemon killed");
        log(`children alive behind the watch: ${kidPids.map((kid) => `${kid}:${alive(kid)}`).join(" ")}`);
        if (!closed) {
            const let_go = t();
            hold.open();
            await watch(line, let_go, 15_000, "held answer let go behind the kill");
            await sleep(3_000);
            log(`children alive at the end: ${kidPids.map((kid) => `${kid}:${alive(kid)}`).join(" ")}`);
        }
        hold.open();
    },
});

Object.assign(groups, {
    /** The person deletes the session in OpenCode, as its terminal does, while the summary is under way. */
    async ocdelete() {
        const { session, line, hold } = await heldSummary("Odl");
        await reading(session, "held");
        const at = t();
        const answer = await client.session
            .delete({ path: { id: session.id }, query: { directory: env.workdir } })
            .catch((error) => ({ error: String(error).slice(0, 300) }));
        log(`OpenCode's session.delete answered ${JSON.stringify(answer).slice(0, 300)} in ${t() - at} ms`);
        await watch(line, at, 150_000, "the session deleted in OpenCode");
        hold.open();
        await sleep(3_000);
        await reading(session, "after-delete");
    },
});

Object.assign(groups, {
    /** The stop key in OpenCode while a reading of a message for memory is under way. */
    async ocabort() {
        const hold = gate();
        rules.push({
            peer: "live",
            match: (line) => line.caller === "memory_capture",
            fault: () => ({ kind: "hold", release: hold.release }),
            times: 1,
        });
        const session = await open("Oab");
        await say(session, `Please note for this project: ${CAPTURED_FACT}`);
        const end = Date.now() + 90_000;
        let line: MeterLine | undefined;
        while (Date.now() < end && !line) {
            line = peers.live.lines.find((one) => one.caller === "memory_capture");
            await sleep(100);
        }
        log(`held reading: ${line ? `live#${line.n} read at ${line.t_in}` : "no request"}`);
        // A second turn whose answer is kept back too, so that the stop key has a turn to stop.
        const turn = gate();
        rules.push({
            peer: "live",
            match: (one) => one.caller === "conversation" && one.mark === "Oab",
            fault: () => ({ kind: "hold", release: turn.release }),
            times: 1,
        });
        void say(session, "a second turn that is stopped").catch((error) => log(`second turn ended: ${String(error).slice(0, 200)}`));
        const until = Date.now() + 60_000;
        let asked: MeterLine | undefined;
        while (Date.now() < until && !asked) {
            asked = peers.live.lines.find((one) => one.fault === "hold" && one.caller === "conversation");
            await sleep(100);
        }
        const at = t();
        const aborted = await client.session
            .abort({ path: { id: session.id }, query: { directory: env.workdir } })
            .catch((error) => ({ error: String(error).slice(0, 300) }));
        log(`OpenCode's session.abort answered ${JSON.stringify(aborted).slice(0, 200)} in ${t() - at} ms`);
        await watch(asked, at, 10_000, "stop key, the turn's own request");
        await watch(line, at, 20_000, "stop key, the reading for memory");
        const let_go = t();
        hold.open();
        turn.open();
        await watch(line, let_go, 15_000, "reading let go behind the stop key");
        log(`capture Oab: ${JSON.stringify(await untilCaptured(session, 60_000))}`);
        await sleep(3_000);
        await reading(session, "end");
        await bill(session, "end");
    },
});

/** A session whose first summary begins and then stalls (`everyMs` of zero) or goes on with a few words at a time. */
async function limitCase(mark: string, everyMs: number): Promise<void> {
    const hold = gate();
    rules.push({
        peer: "closure",
        match: (line) => line.caller === "history_summarizer",
        fault: () => (everyMs === 0 ? { kind: "hold", release: hold.release } : { kind: "drip", everyMs, release: hold.release }),
        times: 1,
    });
    const session = await open(mark);
    await buildUp(session);
    void say(session, "history follow-up").catch((error) => log(`follow-up of ${mark} ended: ${String(error).slice(0, 160)}`));
    const end = Date.now() + 180_000;
    let line: MeterLine | undefined;
    while (Date.now() < end && !line) {
        line = peers.closure.lines.find((one) => one.caller === "history_summarizer");
        await sleep(100);
    }
    log(`held ${mark}: ${line ? `closure#${line.n} read at ${line.t_in}` : "no request"}`);
    await watch(line, line?.t_in ?? t(), 900_000, "the run's time limit");
    await sleep(3_000);
    await reading(session, "after-limit");
    hold.open();
    await bill(session, "after-limit");
}

Object.assign(groups, {
    ocstall: () => limitCase("Osl", 0),
    ocflow: () => limitCase("Ofl", 15_000),
});

const run = groups[group];
if (!run) throw new Error(`no group ${group}`);
try {
    await run();
} catch (error) {
    log(`GROUP FAILED: ${error instanceof Error ? error.stack : String(error)}`.slice(0, 3_000));
    for (const session of sessions) log(session.talk.diagnostics().slice(-2_500));
} finally {
    for (const line of allLines()) rec("meter.jsonl", line);
    writeFileSync(join(OUT, "host-log-tail.txt"), host.hostLog().slice(-200_000));
    await opencode.kill().catch((error) => log(`opencode kill: ${error}`));
    await host.stop().catch((error) => log(`host stop: ${error}`));
    await Promise.all(Object.values(peers).map((peer) => peer.stop().catch(() => undefined)));
    writeFileSync(join(OUT, "oc-env.path"), dirname(env.workdir));
    log("done");
}
process.exit(0);
