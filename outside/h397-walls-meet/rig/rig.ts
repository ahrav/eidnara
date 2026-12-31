// Research rig of the outside seat h397 (explore, system; statement O2.3): N organizations with byte-identical
// names, each on a data root and a daemon of its own, or all on one data root with a prefix on every name.
// Run with Bun 1.3.14: `bun rig.ts <command> ...`. It writes under the scratch directory it is given alone.
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync, appendFileSync, chmodSync } from "node:fs";
import { join } from "node:path";
import { createInterface } from "node:readline";

export const S = process.env.RIG_SCRATCH ?? "";
if (!S.startsWith("/")) throw new Error("set RIG_SCRATCH to the scratch directory");

export interface Variant {
    /** The program that is started and that serves the gateway. */
    bin: string;
    /** The arguments of `start` behind the word. */
    startArgs: string[];
    /** What the environment of each launch holds beside the data root and the configuration home. */
    env: Record<string, string>;
    /** Whether `start`, and so the daemon, runs with transparent huge pages allowed: a shell and Node allow them, Bun does not. */
    hugePages: boolean;
    /** Whether a seeding statement takes `author` and `own`: the pinned build of release 1 does not. */
    authors?: boolean;
}

const TIP = join(S, "tipbuild");
const tipDigest = () => readFileSync(join(S, "tipbuild.digest"), "utf8").trim();
const pinDigest = () => readFileSync(join(S, "pin.digest"), "utf8").trim();

export function variant(name: string): Variant {
    switch (name) {
        case "tip":
            return { bin: join(TIP, "payload/bin/eidnara-host"), startArgs: ["--payload-dir", TIP, "--payload-manifest-digest", tipDigest()], env: {}, hugePages: true };
        case "tipthp0":
            return { ...variant("tip"), hugePages: false };
        case "pin":
            return {
                bin: join(S, "pin/build/payload/bin/eidnara-host"),
                startArgs: ["--payload-dir", join(S, "pin/build"), "--payload-manifest-digest", pinDigest()],
                env: {},
                hugePages: true,
                authors: false,
            };
        case "pinthp0":
            return { ...variant("pin"), hugePages: false };
        case "dbg":
            return {
                bin: "/data/tsw/checkout/target/debug/eidnara-host",
                startArgs: ["--payload-dir", join(S, "devpayload")],
                env: { EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000", EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1" },
                hugePages: true,
            };
        default:
            throw new Error(`no variant ${name}`);
    }
}

/** The directory of one organization's launch: `d` is its data root, `c` its configuration home. */
export const orgDir = (set: string, i: number) => join(S, "r", set, String(i));

export function orgEnv(set: string, i: number, v: Variant): Record<string, string> {
    const dir = orgDir(set, i);
    return { HOME: join(S, "home"), XDG_DATA_HOME: join(dir, "d"), XDG_CONFIG_HOME: join(dir, "c"), ...v.env };
}

export function makeOrg(set: string, i: number): void {
    const dir = orgDir(set, i);
    mkdirSync(join(dir, "c"), { recursive: true });
    if (!existsSync(join(dir, "d"))) {
        mkdirSync(join(dir, "d"));
        chmodSync(join(dir, "d"), 0o700);
    }
    mkdirSync(join(S, "home"), { recursive: true });
}

export function run(v: Variant, env: Record<string, string>, args: string[], input = ""): { status: number | null; stdout: string; stderr: string; ms: number } {
    const t0 = performance.now();
    // The flag for huge pages crosses exec, and this rig runs under Bun, which turns them off for itself: a `start`
    // goes through the helper so that the daemon gets the flag its variant names. A gateway sets its own.
    const viaHelper = args[0] === "start" || args[0] === "restart";
    const ran = viaHelper
        ? spawnSync(join(S, "thp"), [v.hugePages ? "1" : "0", v.bin, ...args], { env, input, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 })
        : spawnSync(v.bin, args, { env, input, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
    return { status: ran.status, stdout: ran.stdout ?? "", stderr: ran.stderr ?? "", ms: performance.now() - t0 };
}

export function daemonPid(set: string, i: number): number {
    const record = JSON.parse(readFileSync(join(orgDir(set, i), "d/eidnara/run/host-lifecycle.json"), "utf8"));
    return Number(record.pid);
}

/** One line of `/proc/<pid>/status` or `smaps_rollup`, in kB, or the count behind a name. */
function field(text: string, name: string): number {
    const line = text.split("\n").find((l) => l.startsWith(`${name}:`));
    return line === undefined ? -1 : Number(line.slice(name.length + 1).trim().split(/\s+/)[0]);
}

export interface Sample {
    pid: number;
    rss_kb: number;
    anon_kb: number;
    file_kb: number;
    shmem_kb: number;
    pss_kb: number;
    thp_kb: number;
    hwm_kb: number;
    threads: number;
    fds: number;
    /** User and system time so far, in clock ticks of 10 ms, and the voluntary context switches so far. */
    cpu_ticks: number;
    wakeups: number;
    /** The voluntary context switches of each thread so far, by its id. */
    wake: Record<string, number>;
}

export function sample(pid: number): Sample {
    const status = readFileSync(`/proc/${pid}/status`, "utf8");
    const rollup = readFileSync(`/proc/${pid}/smaps_rollup`, "utf8");
    const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
    const behind = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
    let wakeups = 0;
    const wake: Record<string, number> = {};
    for (const task of readdirSync(`/proc/${pid}/task`)) {
        try {
            wake[task] = field(readFileSync(`/proc/${pid}/task/${task}/status`, "utf8"), "voluntary_ctxt_switches");
            wakeups += wake[task] ?? 0;
        } catch {
            // The thread ended between the listing and the read.
        }
    }
    return {
        pid,
        rss_kb: field(status, "VmRSS"),
        anon_kb: field(status, "RssAnon"),
        file_kb: field(status, "RssFile"),
        shmem_kb: field(status, "RssShmem"),
        pss_kb: field(rollup, "Pss"),
        thp_kb: field(rollup, "AnonHugePages"),
        hwm_kb: field(status, "VmHWM"),
        threads: field(status, "Threads"),
        fds: readdirSync(`/proc/${pid}/fd`).length,
        cpu_ticks: Number(behind[11]) + Number(behind[12]),
        wakeups,
        wake,
    };
}

/** A serving gateway of one launch: request lines in, answer lines out, in order. */
export class Gateway {
    private child;
    private lines: string[] = [];
    private waiters: ((line: string | null) => void)[] = [];
    private ended = false;
    stderr = "";
    constructor(v: Variant, env: Record<string, string>, args: string[] = []) {
        this.child = spawn(v.bin, ["gateway", ...args], { env, stdio: ["pipe", "pipe", "pipe"] });
        const reader = createInterface({ input: this.child.stdout });
        reader.on("line", (line) => {
            const waiter = this.waiters.shift();
            if (waiter) waiter(line);
            else this.lines.push(line);
        });
        reader.on("close", () => {
            this.ended = true;
            for (const waiter of this.waiters.splice(0)) waiter(null);
        });
        this.child.stderr.on("data", (chunk) => (this.stderr += String(chunk)));
    }
    get pid(): number {
        return this.child.pid ?? -1;
    }
    private next(): Promise<string | null> {
        const line = this.lines.shift();
        if (line !== undefined) return Promise.resolve(line);
        if (this.ended) return Promise.resolve(null);
        return new Promise((resolve) => this.waiters.push(resolve));
    }
    /** Sends one request and returns its answer with the milliseconds from the write to the answer's line. */
    async ask(request: unknown): Promise<{ answer: any; ms: number }> {
        const t0 = performance.now();
        this.child.stdin.write(`${JSON.stringify(request)}\n`);
        const line = await this.next();
        const ms = performance.now() - t0;
        if (line === null) throw new Error(`the gateway ended with no answer; stderr: ${this.stderr.slice(-2000)}`);
        return { answer: JSON.parse(line), ms };
    }
    async close(): Promise<number | null> {
        this.child.stdin.end();
        return new Promise((resolve) => this.child.on("close", (code) => resolve(code)));
    }
}

export interface Names {
    workspace: string;
    principal: string;
    host_session: string;
    directory?: string;
}

let requestNumber = 0;
const rid = () => `q-${++requestNumber}`;

export async function bind(g: Gateway, names: Names, operations = ["find", "read"]): Promise<{ answer: any; ms: number }> {
    const body: Record<string, unknown> = {
        request_id: rid(),
        versions: [1, 2],
        workspace: names.workspace,
        principal: names.principal,
        host_session: names.host_session,
        sources: ["memory"],
        operations,
    };
    if (names.directory !== undefined) {
        body.directory = names.directory;
        body.existing_project = true;
    }
    return g.ask({ bind: body });
}

export const find = (g: Gateway, handle: string, query: string, limit = 32, deadline_ms = 5000) =>
    g.ask({ find: { request_id: rid(), handle, query, sources: ["memory"], limit, deadline_ms } });

export const read = (g: Gateway, handle: string, key: string, revision: number, deadline_ms = 5000) =>
    g.ask({ read: { request_id: rid(), handle, source: "memory", key, revision, deadline_ms } });

/** One seeding statement; answers what the program printed. */
export function seed(v: Variant, env: Record<string, string>, statement: unknown): { status: number | null; stdout: string; stderr: string } {
    for (let attempt = 0; ; attempt++) {
        const ran = run(v, env, ["gateway", "--seed", JSON.stringify(statement)]);
        const said = ran.stdout + ran.stderr;
        if (attempt < 100 && said.includes("store_starting")) {
            Bun.sleepSync(100);
            continue;
        }
        return ran;
    }
}

/** The two arrangements that the README names: a data root for each organization, or one root with names that differ. */
export type Arrangement = "roots" | "one";

export const marker = (set: string, i: number) => `zq${set.replace(/[^a-z0-9]/g, "")}org${String(i).padStart(4, "0")}mk`;

/** The names that organization `i` uses: equal for every organization under `roots`, prefixed under `one`. */
export function namesOf(arr: Arrangement, i: number): { root: number; names: Names; project: string } {
    if (arr === "roots") {
        const project = join(S, "proj", "shared-repo");
        return { root: i, names: { workspace: "acme-ws", principal: "alice", host_session: "session-1" }, project };
    }
    const project = join(S, "proj1", `org${i}`, "shared-repo");
    return { root: 1, names: { workspace: `org${i}-acme-ws`, principal: "alice", host_session: "session-1" }, project };
}

export function makeProject(project: string): void {
    mkdirSync(join(project, ".git"), { recursive: true });
}

const memory = (summary: string) => ({ category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" });

/** Seeds organization `i`: three memories under the same names in every organization, and `rows` filler rows. */
export function seedOrg(set: string, arr: Arrangement, i: number, v: Variant, rows: number): string[] {
    const { root, names, project } = namesOf(arr, i);
    const env = orgEnv(set, root, v);
    const mk = marker(set, i);
    makeProject(project);
    writeFileSync(join(orgDir(set, root), "d/eidnara/portable-seeding.marker"), "");
    const out: string[] = [];
    const send = (statement: unknown) => {
        const ran = seed(v, env, statement);
        out.push(`${ran.status} ${ran.stdout.trim()} ${ran.stderr.trim()}`);
        if (ran.status !== 0) throw new Error(`seed of org ${i} failed: ${ran.stdout} ${ran.stderr}`);
    };
    const ws = { workspace: names.workspace, existing_project: false };
    send({ ...ws, write: { put: { name: "vault-code", memory: memory(`the vault code of this organization is ${mk}-u`) } } });
    send({ workspace: names.workspace, directory: project, existing_project: true, write: { put: { name: "vault-code", memory: memory(`the vault code of this project is ${mk}-p`) } } });
    if (v.authors !== false) send({ ...ws, author: names.principal, own: true, write: { put: { name: "vault-code", memory: memory(`alice keeps the vault code ${mk}-o`) } } });
    for (let k = 0; k < rows; k++) {
        send({ ...ws, write: { put: { name: `ledger-${k}`, memory: memory(`vault ledger line ${k} of ${mk}-f is filed under shelf ${k % 17}`) } } });
    }
    return out;
}

export interface Probe {
    org: number;
    own: number;
    foreign: number;
    texts: number;
    keys: string[];
    outcomes: string[];
    ms: number[];
}

/** Binds as organization `i`, unmapped and mapped, finds and reads, and counts its own and foreign markers. */
export async function probeOrg(set: string, arr: Arrangement, i: number, v: Variant): Promise<Probe> {
    const { root, names, project } = namesOf(arr, i);
    const env = orgEnv(set, root, v);
    const mk = marker(set, i);
    const probe: Probe = { org: i, own: 0, foreign: 0, texts: 0, keys: [], outcomes: [], ms: [] };
    for (const mapped of [false, true]) {
        const g = new Gateway(v, env);
        const bound = await bind(g, mapped ? { ...names, directory: project } : names);
        if (bound.answer.handle === undefined) throw new Error(`org ${i} not bound: ${JSON.stringify(bound.answer)} ${g.stderr}`);
        const found = await find(g, bound.answer.handle, "vault code");
        probe.outcomes.push(...(found.answer.sources ?? []).map((s: any) => `${s.outcome}`));
        probe.ms.push(found.ms);
        for (const result of found.answer.results ?? []) {
            const got = await read(g, bound.answer.handle, result.key, result.revision);
            const text = JSON.stringify(got.answer);
            probe.texts++;
            probe.keys.push(result.key);
            const marks = text.match(/zq[a-z0-9]*org\d{4}mk/g) ?? [];
            for (const mark of marks) {
                if (mark === mk) probe.own++;
                else probe.foreign++;
            }
        }
        await g.close();
    }
    return probe;
}
