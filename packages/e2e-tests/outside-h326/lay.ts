/**
 * Lays the meter's figures beside the report's, arm by arm. Seat h326 (explore, fields).
 *
 * Reads `<out>/meter/{marks,requests,conns,procs,samples}.jsonl`, `<out>/run/records/*.jsonl`, `<out>/run/work.json`
 * and `<out>/scores.json`; prints Markdown tables and writes `<out>/lay.json` with one object an arm.
 *
 * Run: bun outside-h326/lay.ts <out>
 */
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OUT = process.argv[2] ?? "";
if (!OUT) throw new Error("lay.ts <out>");
const jsonl = (file: string): any[] =>
    readFileSync(file, "utf8")
        .split("\n")
        .filter(Boolean)
        .map((text) => JSON.parse(text));
const METER = join(OUT, "meter");
const marks = jsonl(join(METER, "marks.jsonl"));
const requests = jsonl(join(METER, "requests.jsonl"));
const conns = new Map(jsonl(join(METER, "conns.jsonl")).map((conn) => [conn.conn, conn]));
const procLines = jsonl(join(METER, "procs.jsonl"));
const sampleLines = jsonl(join(METER, "samples.jsonl"));

// ---- the process tree by the kernel's accounting ----
interface Sample {
    t: number;
    u: number;
    s: number;
    cu: number;
    cs: number;
    wc: number;
    sw: number;
    wb: number;
    rc: number;
    rss: number;
}
interface Proc {
    key: string;
    pid: number;
    ppid: number;
    comm: string;
    exe: string | null;
    cmdline: string;
    first: number;
    gone?: number;
    samples: Sample[];
    parent?: string;
}
const procs = new Map<string, Proc>();
for (const p of procLines) {
    const known = procs.get(p.key);
    if (known) {
        // A process is named again when it execs: the later line holds what it became.
        known.comm = p.comm;
        known.exe = p.exe ?? known.exe;
        known.cmdline = p.cmdline || known.cmdline;
    } else {
        procs.set(p.key, { ...p, first: p.t, samples: [] });
    }
}
for (const s of sampleLines) {
    const proc = procs.get(s.k);
    if (!proc) continue;
    if (s.gone) proc.gone = s.t;
    else proc.samples.push(s);
}
const TICK_MS = 10;
/** The parent as the process that held the parent's pid while the child was first seen. */
for (const proc of procs.values()) {
    const parents = [...procs.values()].filter(
        (p) => p.pid === proc.ppid && p.first <= proc.first && (p.gone === undefined || p.gone >= proc.first),
    );
    proc.parent = parents.at(-1)?.key;
}
const childrenOf = (key: string) => [...procs.values()].filter((p) => p.parent === key);
/** The last sample of `proc` at or before `t`. */
function at(proc: Proc, t = Number.POSITIVE_INFINITY): Sample | undefined {
    let found: Sample | undefined;
    for (const sample of proc.samples) {
        if (sample.t > t) break;
        found = sample;
    }
    return found;
}
const own = (s?: Sample) => (s ? (s.u + s.s) * TICK_MS : 0);
const reaped = (s?: Sample) => (s ? (s.cu + s.cs) * TICK_MS : 0);
/**
 * The processor time of `proc` and of everything below it as of `t`: its own, that of the children it has reaped, and
 * that of each child still in the process table then, which no parent's count holds yet.
 */
function tree(proc: Proc, t = Number.POSITIVE_INFINITY): { own: number; reaped: number; live: number; wchar: number } {
    const sample = at(proc, t);
    const end = Math.min(t, proc.gone ?? Number.POSITIVE_INFINITY);
    let live = 0;
    // A process that has ended and waits for its parent states no bytes any more: its last living sample holds them.
    let wchar = proc.samples.filter((s) => s.t <= t && s.wc !== undefined).at(-1)?.wc ?? 0;
    for (const child of childrenOf(proc.key)) {
        if (child.first > end) continue;
        const unreaped = child.gone === undefined || child.gone >= end;
        const below = tree(child, end);
        // The bytes a process wrote are never added to its parent's count, reaped or not.
        wchar += below.wchar;
        if (unreaped) live += below.own + below.reaped + below.live;
    }
    return { own: own(sample), reaped: reaped(sample), live, wchar };
}
const total = (of: { own: number; reaped: number; live: number }) => of.own + of.reaped + of.live;
const root = [...procs.values()].find((p) => p.parent === undefined && p.comm === "bun");
if (!root) throw new Error("the driver's process was not sampled");

// ---- the arms, their sessions and their turns, from the marks ----
interface TurnMark {
    key: string;
    kind: string;
    /** The driver's `setTurn`, from which it files calls under this turn. */
    mark: number;
    begin: number;
    end: number;
    settled: number;
    next: number;
    host: { own_ms: number; reaped_ms: number } | null;
    census: Record<string, [number, number, number]>;
}
interface ArmMarks {
    name: string;
    startBegin: number;
    startEnd: number;
    stopBegin: number;
    stopEnd: number;
    hostPid: number | null;
    sessions: { openBegin: number; openEnd: number; closeBegin: number; closeEnd: number; harnessPid: number }[];
    turns: TurnMark[];
    stopCensus: Record<string, [number, number, number]>;
    stopHost: { own_ms: number; reaped_ms: number } | null;
}
const arms = new Map<string, ArmMarks>();
for (const m of marks) {
    if (!m.arm) continue;
    let arm = arms.get(m.arm);
    if (!arm) {
        arm = {
            name: m.arm,
            startBegin: 0,
            startEnd: 0,
            stopBegin: 0,
            stopEnd: 0,
            hostPid: null,
            sessions: [],
            turns: [],
            stopCensus: {},
            stopHost: null,
        };
        arms.set(m.arm, arm);
    }
    const session = arm.sessions.at(-1);
    const turn = arm.turns.at(-1);
    if (m.ev === "start:begin") arm.startBegin = m.t;
    else if (m.ev === "start:end") {
        arm.startEnd = m.t;
        arm.hostPid = m.hostPid;
    } else if (m.ev === "stop:begin") {
        arm.stopBegin = m.t;
        arm.stopCensus = m.census;
        arm.stopHost = m.host;
    } else if (m.ev === "stop:end") arm.stopEnd = m.t;
    else if (m.ev === "openSession:begin")
        arm.sessions.push({ openBegin: m.t, openEnd: 0, closeBegin: 0, closeEnd: 0, harnessPid: 0 });
    else if (m.ev === "openSession:end" && session) {
        session.openEnd = m.t;
        session.harnessPid = m.harnessPid;
    } else if (m.ev === "closeSession:begin" && session && !session.closeBegin) session.closeBegin = m.t;
    else if (m.ev === "closeSession:end" && session && !session.closeEnd) session.closeEnd = m.t;
    else if (m.ev === "turn") {
        if (turn && !turn.next) turn.next = m.t;
        if (m.key !== null)
            arm.turns.push({
                key: m.key,
                kind: m.kind,
                mark: m.t,
                begin: 0,
                end: 0,
                settled: 0,
                next: 0,
                host: null,
                census: {},
            });
    } else if (m.ev === "prompt:begin" && turn) turn.begin = m.t;
    else if (m.ev === "prompt:end" && turn) turn.end = m.t;
    else if (m.ev === "settled" && turn) {
        turn.settled = m.t;
        turn.host = m.host;
        turn.census = m.census;
    }
}

// ---- the requests at the proxy, sorted by what they are and by where in the arm's life they began ----
type Kind = "agent" | "title" | "capture" | "summary" | "other";
function kindOf(request: any): Kind {
    const system: string = request.system ?? "";
    if (system.startsWith("You are a title generator")) return "title";
    if (system.startsWith("Extract durable project memory")) return "capture";
    if (system.startsWith("# History Summarizer")) return "summary";
    if ((request.tools ?? []).includes("bash")) return "agent";
    return "other";
}
/** The turn under which the driver files a call that began at `t`: from one `setTurn` to the next. */
function turnAt(arm: ArmMarks, t: number): TurnMark | undefined {
    return arm.turns.find((turn) => turn.mark <= t && t < (turn.next || Number.POSITIVE_INFINITY));
}
interface Tally {
    calls: number;
    tokensIn: number;
    tokensOut: number;
    bytes: number;
}
const tally = (): Tally => ({ calls: 0, tokensIn: 0, tokensOut: 0, bytes: 0 });
function add(to: Tally, request: any): void {
    to.calls += 1;
    to.tokensIn += request.usage?.inputTokens ?? 0;
    to.tokensOut += request.usage?.outputTokens ?? 0;
    to.bytes += request.requestBytes;
}

const RECORDS = join(OUT, "run/records");
const scores = JSON.parse(readFileSync(join(OUT, "scores.json"), "utf8")).scores as any[];
const work = JSON.parse(readFileSync(join(OUT, "run/work.json"), "utf8")) as any[];
const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);
const STORES = [
    "host-data/eidnara/context/store.db",
    "host-data/eidnara/context/kernel/kernel.sqlite",
];
const laid: any[] = [];
for (const file of readdirSync(RECORDS).filter((name) => name.endsWith(".jsonl")).sort()) {
    const [head, ...rows] = jsonl(join(RECORDS, file));
    const name = file.replace(/\.jsonl$/, "");
    const arm = arms.get(name);
    if (!arm) throw new Error(`no marks of ${name}`);
    const { age, means } = head;
    const score = scores.find((of) => of.age === age && of.means === means);
    const told = work.find((of) => of.age === age && of.means === means);
    const mine = requests.filter((request) => request.label.startsWith(`${name}|`));
    const tasks = arm.turns.filter(({ kind }) => kind === "probe");
    const history = arm.turns.filter(({ kind }) => kind !== "probe");

    // Calls and tokens: the meter's, by kind and by the turn that the driver would file them under.
    const by: Record<string, Tally> = {};
    const senders = new Set<string>();
    const ports = new Set<string>();
    for (const request of mine) {
        const turn = turnAt(arm, request.t0);
        const under = turn ? (turn.kind === "probe" ? "task" : "history") : "outside";
        add((by[`${kindOf(request)}/${under}`] ??= tally()), request);
        add((by[`${kindOf(request)}/all`] ??= tally()), request);
        add((by["all/all"] ??= tally()), request);
        ports.add(`${request.label.split("|")[1]} ${request.protocol}`);
        for (const holder of conns.get(request.conn)?.holders ?? []) {
            const proc = procs.get(holder.key);
            const parent = proc?.parent ? procs.get(proc.parent) : undefined;
            senders.add(`${holder.comm} (child of ${parent?.comm ?? "?"})`);
        }
    }
    const of = (key: string) => by[key] ?? tally();
    const harnessInTasks = ["agent/task", "title/task", "other/task"].map(of);
    const reportedHarness: Tally = {
        calls: score.calls.model_calls,
        tokensIn: score.tokens.tokens_in,
        tokensOut: score.tokens.tokens_out,
        bytes: 0,
    };
    const reportedProduct: Tally = {
        calls: sum(rows.map((row) => (row.upkeep.index ? row.upkeep.index.product_calls : 0))),
        tokensIn: score.upkeep_tokens?.tokens_in ?? 0,
        tokensOut: score.upkeep_tokens?.tokens_out ?? 0,
        bytes: 0,
    };
    const workTurns = head.run?.work_turns?.turns ?? [];
    const reportedWork = {
        calls: sum(workTurns.map((turn: any) => turn.requests)),
        tokensIn: sum(workTurns.map((turn: any) => turn.input_tokens)),
    };

    // Latency: the report's row beside the clock around the same prompt, and what stands around it.
    const taskRows = tasks.map((turn, i) => {
        const inTurn = mine.filter((request) => request.t0 >= turn.begin && request.t0 < turn.end);
        const first = Math.min(...inTurn.map((request) => request.t0));
        const last = Math.max(...inTurn.filter((r) => kindOf(r) !== "capture").map((request) => request.t1));
        return {
            task: rows[i]?.task,
            reported_ms: rows[i]?.elapsed_ms,
            prompt_ms: turn.end - turn.begin,
            before_first_request_ms: first - turn.begin,
            model_span_ms: last - first,
            behind_ms: turn.settled - turn.end,
            read_ms: (turn.next || turn.settled) - turn.settled,
        };
    });
    const sessions = arm.sessions.map((session) => {
        const proc = [...procs.values()].find(
            (p) => p.pid === session.harnessPid && p.first >= session.openBegin - 1 && p.first <= session.closeEnd,
        );
        const turns = arm.turns.filter((turn) => turn.mark >= session.openEnd && turn.mark <= session.closeBegin);
        const cpu = (t?: number) => (proc ? total(tree(proc, t)) : 0);
        return {
            open_ms: session.openEnd - session.openBegin,
            close_ms: session.closeEnd - session.closeBegin,
            turns: turns.length,
            first_turn_ms: turns[0] ? turns[0].end - turns[0].begin : 0,
            later_turns_ms: turns.slice(1).map((turn) => turn.end - turn.begin),
            harness_cpu_at_open_end_ms: cpu(session.openEnd),
            harness_cpu_ms: cpu(),
            // The share of the session's turns in the harness's processor time: from its open's end to its last sample.
            harness_cpu_in_turns_ms: cpu() - cpu(session.openEnd),
            harness_rss_pages: proc ? (at(proc)?.rss ?? 0) : 0,
        };
    });
    const time = {
        arm_wall_ms: arm.stopEnd - arm.startBegin,
        start_ms: arm.startEnd - arm.startBegin,
        stop_ms: arm.stopEnd - arm.stopBegin,
        opens_ms: sum(sessions.map(({ open_ms }) => open_ms)),
        closes_ms: sum(sessions.map(({ close_ms }) => close_ms)),
        history_prompts_ms: sum(history.map((turn) => turn.end - turn.begin)),
        task_prompts_ms: sum(tasks.map((turn) => turn.end - turn.begin)),
        behind_history_ms: sum(history.map((turn) => turn.settled - turn.end)),
        behind_tasks_ms: sum(tasks.map((turn) => turn.settled - turn.end)),
        reported_tasks_ms: sum(rows.map((row) => row.elapsed_ms)),
        sessions: sessions.length,
        by_session: sessions,
        turns: arm.turns.length,
    };

    // Upkeep: the kernel's accounting of every process the arm ran, and every byte under its directory.
    const lastTask = tasks.at(-1) as TurnMark;
    const firstTurn = arm.turns[0] as TurnMark;
    const inArm = (proc: Proc) => proc.first >= arm.startBegin - 1 && proc.first <= arm.stopEnd;
    const daemon = [...procs.values()].find(
        (proc) => proc.pid === arm.hostPid && inArm(proc) && (proc.exe ?? "").includes("direct_host_fixture"),
    );
    const harnesses = arm.sessions.flatMap(({ harnessPid, openBegin }) =>
        [...procs.values()].filter((proc) => proc.pid === harnessPid && proc.first >= openBegin - 1 && inArm(proc)),
    );
    const harnessTrees = harnesses.map((proc) => tree(proc));
    const keyedServers = harnesses.flatMap((proc) =>
        childrenOf(proc.key).filter(({ cmdline }) => cmdline.includes("keyed-server")),
    );
    const others = childrenOf(root.key).filter(
        (proc) => inArm(proc) && proc !== daemon && !harnesses.includes(proc) && proc.comm !== "MainThread",
    );
    const rootOwn = (t: number) => own(at(root, t));
    const lastRow = rows.at(-1);
    const census = lastTask.census;
    const bytesOf = (keep: (key: string) => boolean, from = census) =>
        sum(Object.entries(from).filter(([key]) => keep(key)).map(([, value]) => value[1]));
    const isStore = (key: string) => STORES.some((store) => key === store || key === `${store}-wal` || key === `${store}-shm`);
    const groups: Record<string, number> = {};
    for (const [key, value] of Object.entries(arm.stopCensus)) {
        const group = isStore(key) ? "the two stores of the report" : key.split("/").slice(0, 2).join("/") || "(top)";
        groups[group] = (groups[group] ?? 0) + value[1];
    }
    const upkeep = {
        reported: lastRow?.upkeep ?? null,
        daemon: daemon && {
            own_at_start_end_ms: own(at(daemon, arm.startEnd)),
            own_at_first_prompt_ms: own(at(daemon, firstTurn.begin)),
            own_at_first_settled_ms: firstTurn.host?.own_ms ?? null,
            own_at_last_reading_ms: lastTask.host?.own_ms ?? null,
            reaped_at_last_reading_ms: lastTask.host?.reaped_ms ?? null,
            live_children_at_last_reading_ms: tree(daemon, lastTask.settled).live,
            own_at_stop_begin_ms: arm.stopHost?.own_ms ?? null,
            children_seen: childrenOf(daemon.key).length,
            wchar_at_start_end: at(daemon, arm.startEnd)?.wc ?? 0,
            wchar_at_last_reading: at(daemon, lastTask.settled)?.wc ?? 0,
            syscw_at_last_reading: at(daemon, lastTask.settled)?.sw ?? 0,
            write_bytes_at_last_reading: at(daemon, lastTask.settled)?.wb ?? 0,
            rss_pages_at_last_reading: at(daemon, lastTask.settled)?.rss ?? 0,
        },
        harness: {
            processes: harnesses.length,
            own_ms: sum(harnessTrees.map((of) => of.own)),
            reaped_ms: sum(harnessTrees.map((of) => of.reaped)),
            live_children_ms: sum(harnessTrees.map((of) => of.live)),
            tree_ms: sum(harnessTrees.map(total)),
            wchar: sum(harnessTrees.map((of) => of.wchar)),
            keyed_server_own_ms: sum(keyedServers.map((proc) => own(at(proc)))),
        },
        driver_own_ms: rootOwn(arm.stopEnd) - rootOwn(arm.startBegin),
        other_children_ms: sum(others.map((proc) => total(tree(proc)))),
        other_children: others.map((proc) => `${proc.comm}:${total(tree(proc))}`),
        bytes_at_last_reading: {
            the_two_stores: bytesOf(isStore),
            host_data_eidnara_beside_them: bytesOf((key) => key.startsWith("host-data/eidnara") && !isStore(key)),
            host_data_other: bytesOf((key) => key.startsWith("host-data/") && !key.startsWith("host-data/eidnara")),
            harness_home: bytesOf((key) => key.startsWith("home/")),
            keyed: bytesOf((key) => key.startsWith("keyed")),
            everything: bytesOf(() => true),
        },
        bytes_at_stop_by_place: groups,
    };
    laid.push({
        arm: name,
        age,
        means,
        senders: [...senders],
        ports: [...ports],
        meter: by,
        reported: { harness: reportedHarness, product: reportedProduct, work: reportedWork, toldProductBehindHistory: sum((told?.workTurns ?? []).map((turn: any) => turn.productCalls)) },
        harnessInTasks: {
            calls: sum(harnessInTasks.map(({ calls }) => calls)),
            tokensIn: sum(harnessInTasks.map(({ tokensIn }) => tokensIn)),
            tokensOut: sum(harnessInTasks.map(({ tokensOut }) => tokensOut)),
        },
        latency: { p50_reported: score.latency.percentiles[0]?.value, tasks: taskRows },
        time,
        upkeep,
    });
}
writeFileSync(join(OUT, "lay.json"), `${JSON.stringify(laid, null, 1)}\n`);
