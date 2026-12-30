// run.ts: plays histories of concurrent callers against one daemon and records every call and its answer with its
// start and end time on the coordinator's one monotonic clock.
//   H313_SCRATCH=<dir> bun run.ts --kind <nokill3|kill3|repeat3|one|onekill|wide3|widekill3> --seed <n> --count <m> --root <name> --out <dir>
// Every history has a project directory of its own, so its memories meet no other history's; histories of one run
// share one daemon and one data root. The seed of a history is --seed plus its index, and it fixes the kind and the
// order of each caller's calls and the choice of every target among what the callers know at that moment; what the
// callers know at a moment depends on the answers' timing, so the recorded history, and not the seed alone, is what
// the checker reads.
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { command, Daemon, GatewayCaller, type Json, now, PluginCaller, REPO, SCRATCH, seedMemory, seedStatement, sleep } from "./lib";

const { deriveObjectId, sha256Hex } = await import(`${process.env.H313_PLUGIN_SRC ?? resolve(REPO, "packages/opencode-plugin/src")}/shared/kernel-client/client.ts`);

const flag = (name: string, fallback: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? fallback : (process.argv[at + 1] ?? fallback);
};
const KIND = flag("kind", "nokill3");
const SEED = Number(flag("seed", "1"));
const COUNT = Number(flag("count", "1"));
const ROOT = `${SCRATCH}/${flag("root", "r1")}`;
const OUT = flag("out", `${SCRATCH}/out`);
const CALLS = Number(flag("calls", "7"));
mkdirSync(OUT, { recursive: true });

export type Answer = Json & { k: string };
export type Event = {
    i: number;
    caller: string;
    road: "plugin" | "gateway" | "operator";
    op: string;
    args: Json;
    /** The identity under which a write is known again: the tool call, the mark's line, the seeding statement. */
    key?: string;
    /** The object id that a plugin's create or revise writes, which the plugin derives from its identity. */
    makes?: string;
    t0: number;
    t1: number | null;
    ans: Answer;
    raw: string;
    /** The daemon's life in which the call began: 0 before the kill, 1 behind the restart. */
    life: number;
    again?: true;
};

function mulberry32(seed: number): () => number {
    let a = seed >>> 0;
    return () => {
        a = (a + 0x6d2b79f5) >>> 0;
        let t = a;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}
const letters = (n: number): string => {
    let out = "";
    let v = n;
    do {
        out = String.fromCharCode(97 + (v % 26)) + out;
        v = Math.floor(v / 26);
    } while (v > 0);
    return out;
};

/** What the callers of one history know of its memories, from the answers they were given. */
type Known = { key: string; versions: { id: string; rev: number }[]; seenRev: number };
class Knowledge {
    recs: Known[] = [];
    of(id: string): Known | undefined {
        return this.recs.find((rec) => rec.versions.some((version) => version.id === id));
    }
    created(id: string): void {
        if (this.of(id) === undefined) this.recs.push({ key: id, versions: [{ id, rev: 1 }], seenRev: 1 });
    }
    corrected(from: string, id: string, rev?: number): void {
        const rec = this.of(from);
        if (rec === undefined || this.of(id) !== undefined) return;
        const before = rec.versions.find((version) => version.id === from);
        rec.versions.push({ id, rev: rev ?? (before?.rev ?? 0) + 1 });
        rec.seenRev = Math.max(rec.seenRev, rev ?? (before?.rev ?? 0) + 1);
    }
    seen(key: string, rev: number): void {
        const rec = this.recs.find((known) => known.key === key);
        if (rec !== undefined) rec.seenRev = Math.max(rec.seenRev, rev);
    }
}
const UNKNOWN: Answer = { k: "unknown" };
const REFUSALS = [
    "memory not found or not visible",
    "The object changed since it was read",
    "The object was retracted",
    "The object was superseded",
    "The named object does not exist, is not live, or is not scoped to this project",
];

/** The plugin tool's answer to a create, a revise or an archive, as one of five words. */
function normWrite(answer: Json | null): Answer {
    if (answer === null) return UNKNOWN;
    const text = typeof answer.answer === "string" ? answer.answer : typeof answer.threw === "string" ? answer.threw : "";
    if (text.startsWith("{")) {
        const body = JSON.parse(text) as Json;
        if (body.outcome === "applied") return { k: "applied", id: body.objectId ?? null, seq: body.commitSeq ?? null };
        if (body.outcome === "already applied") return { k: "replayed", id: body.objectId ?? null, seq: body.commitSeq ?? null };
        return UNKNOWN;
    }
    if (text.includes("The operation key was already used")) return { k: "key_reused" };
    if (REFUSALS.some((refusal) => text.includes(refusal))) return { k: "refused" };
    return UNKNOWN;
}
function normMark(answer: Json | null): Answer {
    const mark = answer?.mark as Json | undefined;
    if (mark === undefined) return UNKNOWN;
    const result = mark.result as Json | undefined;
    if (mark.kind === "applied") return { k: "applied", prev: result?.previous_disposition ?? null, now: result?.disposition ?? null, seq: mark.commitSeq ?? null, replayed: mark.replayed ?? null };
    if (mark.kind === "unchanged") return { k: "unchanged", prev: result?.previous_disposition ?? null };
    if (mark.kind === "refused") {
        const state = mark.state as Json | undefined;
        if (state?.kind === "invalid" && state.reason === "not_found") return { k: "refused" };
        if (state?.kind === "conflict" || state?.kind === "retracted" || state?.kind === "superseded") return { k: "refused" };
        return { k: "unknown", state: state ?? null };
    }
    return { k: "unknown", kind: mark.kind ?? null };
}
function normGet(answer: Json | null, asked: string[]): Answer {
    const text = typeof answer?.answer === "string" ? answer.answer : "";
    if (!text.startsWith("{")) return UNKNOWN;
    const body = JSON.parse(text) as Json;
    const memories = (body.memories ?? []) as { objectId: string; content: string }[];
    const notes = (body.notes ?? []) as string[];
    const missing = (body.missingObjectIds ?? []) as string[];
    const map: Record<string, { head: string; text: string } | null> = {};
    for (const id of asked) {
        const own = memories.find((memory) => memory.objectId === id);
        if (own !== undefined) {
            map[id] = { head: id, text: own.content };
            continue;
        }
        const note = notes.map((line) => /^(mem_[0-9a-f]+) is an earlier version of (mem_[0-9a-f]+);/.exec(line)).find((match) => match?.[1] === id);
        const head = note ? memories.find((memory) => memory.objectId === note[2]) : undefined;
        if (note && head) map[id] = { head: head.objectId, text: head.content };
        else if (missing.includes(id)) map[id] = null;
        else return { k: "unknown", why: `get named neither ${id} nor its absence` };
    }
    return { k: "got", map, asOf: body.knownAsOf ?? null };
}
function normSeed(result: { out: string; err: string; status: number | null }): Answer {
    if (result.status === 0 && result.out.startsWith("{")) {
        const body = JSON.parse(result.out) as Json;
        return { k: "printed", id: body.object_id as string, rev: body.revision as number };
    }
    const word = /seeding rejected \(invalid: ([a-z_]+)\); nothing was written/.exec(result.err)?.[1];
    if (word !== undefined) return { k: "refused", word };
    return { k: "unknown", err: result.err.slice(0, 160) };
}
function normErase(result: { out: string; err: string; status: number | null }): Answer {
    if (result.out.startsWith("{")) {
        const body = JSON.parse(result.out) as Json;
        return { k: "erased", state: body.state as string, cause: body.cause ?? null };
    }
    if (result.err.includes("no memory of that workspace or project has that key")) return { k: "refused" };
    return { k: "unknown", err: result.err.slice(0, 160) };
}
function normFind(answer: Json | null): Answer {
    const report = (answer?.sources as Json[] | undefined)?.[0];
    if (answer === null || report === undefined) return UNKNOWN;
    const results = (answer.results as Json[]).map((result) => [result.key, result.revision, result.label ?? ""]);
    return { k: "found", results, outcome: report.outcome as string, freshness: (report.freshness as string) ?? "", gap: (report.gap as string) ?? "" };
}
function normRead(answer: Json | null): Answer {
    if (answer === null) return UNKNOWN;
    if (answer.outcome === "content") {
        const content = answer.content as Json;
        const provenance = answer.provenance as Json;
        return { k: "content", text: content.summary as string, label: (provenance.label as string) ?? "", rev: answer.revision as number };
    }
    if (answer.outcome === "changed") return { k: "changed", key: answer.key as string, rev: answer.revision as number };
    if (answer.outcome === "missing") return { k: "missing" };
    return { k: "unknown", outcome: answer.outcome ?? answer.refusal ?? null };
}
type Sent = { op: string; args: Json; key: string; makes?: string };
type Caller = {
    name: string;
    idx: number;
    road: "plugin" | "gateway" | "operator";
    rand: () => number;
    n: number;
    /** The writes this caller sent and was answered, which a `repeat` history sends again under their own keys. */
    answered: Sent[];
    /** The write whose answer never came, sent again once the daemon is back. */
    open?: Sent;
    plugin?: PluginCaller;
    gateway?: GatewayCaller;
    session: string;
    mode?: "tools" | "lines";
};

class History {
    events: Event[] = [];
    know = new Knowledge();
    life = 0;
    started = 0;
    inflight = 0;
    tKill: number | null = null;
    /** The instant just before the kill was sent; `tKill` is the instant at which the daemon was gone. */
    tKill0: number | null = null;
    private gate: Promise<void> | null = null;
    private openGate: (() => void) | undefined;
    readonly word: string;
    readonly project: string;
    readonly rootDigest: string;
    constructor(readonly seed: number, readonly daemon: Daemon) {
        this.word = `zq${letters(seed)}`;
        this.project = `${SCRATCH}/p/${KIND}-${seed}`;
        mkdirSync(this.project, { recursive: true });
        this.rootDigest = sha256Hex(this.project);
    }
    close(): void {
        this.gate = new Promise((done) => {
            this.openGate = done;
        });
    }
    open(): void {
        this.openGate?.();
        this.gate = null;
    }
    async up(): Promise<void> {
        while (this.gate !== null) await this.gate;
    }
    text(caller: Caller): string {
        caller.n += 1;
        return `${this.word} t${letters(caller.idx)}${letters(caller.n)}`;
    }
    async record(caller: Caller, sent: Sent, again: boolean, work: () => Promise<{ ans: Answer; raw: unknown }>): Promise<Answer> {
        const event: Event = { i: this.events.length, caller: caller.name, road: caller.road, op: sent.op, args: sent.args, t0: 0, t1: null, ans: UNKNOWN, raw: "", life: this.life };
        if (sent.key !== "") event.key = sent.key;
        if (sent.makes !== undefined) event.makes = sent.makes;
        if (again) event.again = true;
        this.events.push(event);
        this.started += 1;
        this.inflight += 1;
        event.t0 = now();
        let result: { ans: Answer; raw: unknown };
        try {
            result = await work();
        } catch (error) {
            result = { ans: { k: "unknown", threw: String(error).slice(0, 200) }, raw: "" };
        }
        if (result.ans.k !== "unknown") event.t1 = now();
        event.ans = result.ans;
        event.raw = (typeof result.raw === "string" ? result.raw : JSON.stringify(result.raw ?? null)).slice(0, 700);
        this.inflight -= 1;
        return result.ans;
    }
    /** A memory the callers know and one of its versions: mostly the newest they know, else any. */
    pick(rand: () => number): { rec: Known; version: { id: string; rev: number } } | undefined {
        const rec = this.know.recs[Math.floor(rand() * this.know.recs.length)];
        if (rec === undefined) return undefined;
        const last = rec.versions[rec.versions.length - 1] as { id: string; rev: number };
        const version = rand() < 0.7 ? last : (rec.versions[Math.floor(rand() * rec.versions.length)] as { id: string; rev: number });
        return { rec, version };
    }
    learn(sent: Sent, ans: Answer): void {
        if (sent.op === "create" && (ans.k === "applied" || ans.k === "replayed") && typeof ans.id === "string") this.know.created(ans.id);
        if (sent.op === "revise" && (ans.k === "applied" || ans.k === "replayed") && typeof ans.id === "string") this.know.corrected(sent.args.objectId as string, ans.id);
        if (sent.op === "put" && ans.k === "printed") this.know.created(ans.id as string);
        if (sent.op === "correct" && ans.k === "printed") this.know.corrected(sent.args.id as string, ans.id as string, ans.rev as number);
        if (sent.op === "find" && ans.k === "found") for (const [key, rev] of ans.results as [string, number, string][]) this.know.seen(key, rev);
        if (sent.op === "read" && ans.k === "changed") this.know.seen(ans.key as string, ans.rev as number);
    }
    /** Sends one call down its road and records it. */
    async send(caller: Caller, sent: Sent, again = false): Promise<Answer> {
        const ans = await this.record(caller, sent, again, async () => {
            if (caller.road === "plugin") {
                const plugin = caller.plugin as PluginCaller;
                if (sent.op === "mark") {
                    const raw = await plugin.call({ kind: "mark", line: `mark_stale ${sent.args.objectId as string} --yes` });
                    return { ans: normMark(raw), raw };
                }
                const { call, ...args } = sent.args as { call: string } & Json;
                const raw = await plugin.call({ kind: "memory", toolCallId: call, action: sent.op, args: { action: sent.op, ...args } });
                return { ans: sent.op === "get" ? normGet(raw, args.objectIds as string[]) : normWrite(raw), raw };
            }
            if (caller.road === "gateway") {
                const gateway = caller.gateway as GatewayCaller;
                if (sent.op === "find") {
                    const raw = await gateway.find(this.word);
                    return { ans: normFind(raw), raw };
                }
                const raw = await gateway.read(sent.args.key as string, sent.args.rev as number);
                return { ans: normRead(raw), raw };
            }
            if (sent.op === "erase") {
                const raw = await command(this.daemon.root, ["workspace", "erase-record", "--workspace", "any", "--directory", this.project, "--key", sent.args.key as string, "--operator", "h313"]);
                return { ans: normErase(raw), raw: { out: raw.out, err: raw.err.slice(0, 120), status: raw.status } };
            }
            const write: Json =
                sent.op === "put"
                    ? { put: { name: sent.args.name, memory: seedMemory(sent.args.text as string) } }
                    : sent.op === "correct"
                      ? { correct: { predecessor: { object_id: sent.args.id, revision: sent.args.rev }, memory: seedMemory(sent.args.text as string) } }
                      : { retire: { memory: { object_id: sent.args.id, revision: sent.args.rev } } };
            const raw = await command(this.daemon.root, ["gateway", "--seed", seedStatement(this.project, write)]);
            return { ans: normSeed(raw), raw };
        });
        this.learn(sent, ans);
        const isWrite = sent.key !== "";
        if (isWrite && ans.k === "unknown") caller.open = sent;
        else if (isWrite) {
            if (caller.open === sent) caller.open = undefined;
            if (!again && sent.op !== "mark") caller.answered.push(sent);
        }
        return ans;
    }
}
const REPEATS = KIND === "repeat3";

/** The next call of a caller, chosen by its own random numbers among what all callers know now. */
function choose(history: History, caller: Caller): Sent {
    const rand = caller.rand;
    const r = rand();
    const picked = history.pick(rand);
    const id = (): string => {
        caller.n += 1;
        return `${caller.name}-${caller.n}`;
    };
    if (REPEATS && caller.answered.length > 0 && rand() < 0.35) {
        return caller.answered[Math.floor(rand() * caller.answered.length)] as Sent;
    }
    if (caller.road === "plugin") {
        const create = (): Sent => {
            const call = id();
            return { op: "create", args: { call, content: history.text(caller), category: "PROJECT_RULES" }, key: `${caller.session}/${call}`, makes: deriveObjectId("mem", history.rootDigest, caller.session, call, "mem", "0") };
        };
        if (picked === undefined || r < (history.know.recs.length < 4 ? 0.2 : 0.05)) return create();
        const earlier = caller.answered.filter((sent) => sent.op === "create");
        if (r < 0.24 && earlier.length > 0) return earlier[Math.floor(rand() * earlier.length)] as Sent;
        if (r < 0.52) {
            const call = id();
            return { op: "revise", args: { call, objectId: picked.version.id, content: history.text(caller), category: "PROJECT_RULES" }, key: `${caller.session}/${call}`, makes: deriveObjectId("mem", history.rootDigest, caller.session, call, "mem", "0") };
        }
        if (r < 0.6) {
            const call = id();
            return { op: "archive", args: { call, objectId: picked.version.id, reason: "h313" }, key: `${caller.session}/${call}` };
        }
        if (r < 0.74) return { op: "mark", args: { objectId: picked.version.id }, key: `${caller.session}/mark/${picked.version.id}` };
        const ids = new Set<string>([picked.version.id]);
        for (let more = 0; more < 2; more += 1) {
            const other = history.pick(rand);
            if (other !== undefined) ids.add(rand() < 0.5 ? other.rec.key : other.version.id);
        }
        return { op: "get", args: { call: id(), objectIds: [...ids] }, key: "" };
    }
    if (caller.road === "operator") {
        const put = (): Sent => {
            const name = id();
            return { op: "put", args: { name, text: history.text(caller) }, key: `put/${name}` };
        };
        if (picked === undefined || r < (history.know.recs.length < 4 ? 0.2 : 0.05)) return put();
        const earlier = caller.answered.filter((sent) => sent.op === "put");
        if (r < 0.26 && earlier.length > 0) return earlier[Math.floor(rand() * earlier.length)] as Sent;
        if (r < 0.66) return { op: "correct", args: { id: picked.version.id, rev: picked.version.rev, text: history.text(caller) }, key: `correct/${picked.version.id}@${picked.version.rev}` };
        if (r < 0.78) return { op: "retire", args: { id: picked.version.id, rev: picked.version.rev }, key: `retire/${picked.version.id}@${picked.version.rev}` };
        return { op: "erase", args: { key: picked.version.id }, key: `erase/${picked.version.id}/${id()}` };
    }
    if (picked === undefined || r < 0.45) return { op: "find", args: {}, key: "" };
    const how = rand();
    if (how < 0.6) return { op: "read", args: { key: picked.rec.key, rev: picked.rec.seenRev }, key: "" };
    if (how < 0.8) return { op: "read", args: { key: picked.rec.key, rev: 1 + Math.floor(rand() * (picked.rec.seenRev + 1)) }, key: "" };
    return { op: "read", args: { key: picked.version.id, rev: picked.version.rev }, key: "" };
}

async function openCaller(history: History, caller: Caller): Promise<void> {
    const root = history.daemon.root;
    if (caller.road === "plugin") {
        caller.plugin = new PluginCaller(root, history.daemon.connectionFile, history.project, caller.session, caller.name.startsWith("PI") ? "user:pi" : "user:opencode");
        const warm = await caller.plugin.call({ kind: "warm" }, 30_000);
        if (warm === null) throw new Error(`${caller.name} did not come up`);
    } else if (caller.road === "gateway") {
        caller.gateway = await GatewayCaller.open(root, caller.mode as "tools" | "lines", history.project, caller.session);
    }
}
async function closeCaller(caller: Caller): Promise<void> {
    await caller.plugin?.close();
    await caller.gateway?.close();
    caller.plugin = undefined;
    caller.gateway = undefined;
}

function callersOf(history: History): Caller[] {
    const make = (idx: number, name: string, road: Caller["road"], mode?: "tools" | "lines"): Caller => ({
        name,
        idx,
        road,
        rand: mulberry32(history.seed * 1000 + idx * 7919 + 13),
        n: 0,
        answered: [],
        session: `${name.toLowerCase()}-${history.seed}`,
        ...(mode === undefined ? {} : { mode }),
    });
    if (KIND === "one" || KIND === "onekill") return [make(0, "PI1", "plugin"), make(1, "OC1", "plugin"), make(2, "PI2", "plugin"), make(3, "OC2", "plugin")];
    const six = [make(0, "PI1", "plugin"), make(1, "OC1", "plugin"), make(2, "T1", "gateway", "tools"), make(3, "G1", "gateway", "lines"), make(4, "OP1", "operator"), make(5, "OP2", "operator")];
    // The wide kinds play eight callers: a third plugin session and a second tool-mode gateway beside the six.
    return KIND.startsWith("wide") ? [...six, make(6, "PI2", "plugin"), make(7, "T2", "gateway", "tools")] : six;
}
const KILLS = KIND === "kill3" || KIND === "onekill" || KIND === "widekill3";

async function play(daemon: Daemon, seed: number): Promise<void> {
    const history = new History(seed, daemon);
    const callers = callersOf(history);
    const rand = mulberry32(seed * 31 + 7);
    await Promise.all(callers.map((caller) => openCaller(history, caller)));
    const killAt = KILLS ? 4 + Math.floor(rand() * (callers.length * CALLS - 8)) : -1;
    const killDelay = rand() * 6;
    let killed: Promise<void> | null = null;
    const kill = async (): Promise<void> => {
        await sleep(killDelay);
        history.close();
        history.tKill0 = now();
        await daemon.kill();
        history.tKill = now();
        // Answers that were already on their way are taken; then every caller's process is ended, as a harness whose daemon is gone ends its turn.
        await sleep(150);
        await Promise.all(callers.map(closeCaller));
        while (history.inflight > 0) await sleep(5);
        await daemon.start();
        history.life = 1;
        await Promise.all(callers.map((caller) => openCaller(history, caller)));
        history.open();
    };
    const loop = async (caller: Caller): Promise<void> => {
        const calls = caller.road === "gateway" ? CALLS * 3 : KIND.startsWith("one") ? CALLS + 3 : CALLS;
        for (let call = 0; call < calls; call += 1) {
            await history.up();
            if (caller.open !== undefined) {
                // The call whose answer never came is sent again as it was, under its own key, up to three times.
                for (let attempt = 0; attempt < 3 && caller.open !== undefined; attempt += 1) {
                    await history.send(caller, caller.open, true);
                    await history.up();
                }
                caller.open = undefined;
            }
            if (KILLS && killed === null && history.started >= killAt) killed = kill();
            await history.send(caller, choose(history, caller));
            if (caller.road === "gateway") await sleep(caller.rand() * 4);
            else if (caller.rand() < 0.3) await sleep(caller.rand() * 2);
        }
        await history.up();
        for (let attempt = 0; attempt < 3 && caller.open !== undefined; attempt += 1) {
            await history.send(caller, caller.open, true);
            await history.up();
        }
    };
    await Promise.all(callers.map(loop));
    if (killed !== null) await killed;
    await history.up();
    // The audit: with every caller done, one caller asks for everything that the callers know, one call after the other.
    const reader = callers.find((caller) => caller.road === "gateway");
    const plugin = callers.find((caller) => caller.road === "plugin") as Caller;
    const audit: Caller = { ...(reader ?? plugin), name: "AUDIT" };
    if (reader !== undefined) {
        await history.send(audit, { op: "find", args: {}, key: "" });
        for (const rec of history.know.recs) await history.send(audit, { op: "read", args: { key: rec.key, rev: rec.seenRev }, key: "" });
    }
    const ids = history.know.recs.flatMap((rec) => [rec.key, (rec.versions[rec.versions.length - 1] as { id: string }).id]);
    const asked = [...new Set(ids)];
    for (let at = 0; at < asked.length; at += 20) {
        await history.send({ ...plugin, name: "AUDIT", road: "plugin" }, { op: "get", args: { call: `audit-${at}`, objectIds: asked.slice(at, at + 20) }, key: "" });
    }
    await Promise.all(callers.map(closeCaller));
    const file = `${OUT}/${KIND}-${seed}.json`;
    const head = await command(daemon.root, ["--version"]);
    writeFileSync(
        file,
        JSON.stringify({ kind: KIND, seed, word: history.word, project: history.project, build: head.out.split("\n")[0], callers: callers.map((caller) => caller.name), tKill0: history.tKill0, tKill: history.tKill, events: history.events }),
    );
    const unknown = history.events.filter((event) => event.ans.k === "unknown").length;
    console.log(`history ${KIND} seed=${seed} calls=${history.events.length} unanswered=${unknown} killed=${history.tKill !== null} file=${file}`);
}

const daemon = new Daemon(ROOT);
await daemon.start();
for (let index = 0; index < COUNT; index += 1) {
    try {
        await play(daemon, SEED + index);
    } catch (error) {
        console.log(`history ${KIND} seed=${SEED + index} FAILED TO PLAY: ${String(error).slice(0, 300)}`);
        await daemon.kill();
        await daemon.start();
    }
}
await daemon.kill();
process.exit(0);
