// Seat h428 (explore, system): the portable contract's gateway with a host's own records as a Find's candidates, and the memory of the gateway and of the daemon read at chosen instants.
// bun outside/h428/rig/mem-gateway.ts <tag> <outDir> ; TMPDIR is the cell's own directory; H428_MEMSCAN names the built scanner,
// H428_FIXTURE the daemon (the direct-host fixture), H428_GATEWAY the `eidnara-host` whose `gateway` is started.
// The contract says of such candidates that the provider "keeps nothing: no candidate, field or result enters a log, a file or a store".
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";

const [tag, outDir] = process.argv.slice(2) as [string, string];
const FIXTURE = process.env.H428_FIXTURE ?? `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const GATEWAY = process.env.H428_GATEWAY ?? `${import.meta.dir}/../../../target/release/eidnara-host`;
const MEMSCAN = process.env.H428_MEMSCAN as string;
if (!/^[a-z0-9]{6}$/.test(tag ?? "") || !outDir || !MEMSCAN) throw new Error("mem-gateway.ts <tag of six [a-z0-9]> <outDir>, with H428_MEMSCAN set");
mkdirSync(outDir, { recursive: true });

const mark = (family: string, n: number) => `h428${family}${tag}${String(n).padStart(2, "0")}q`;
// hc: a field of a candidate. hk: a candidate's key. hq: the query of the Find that carries the candidates. mq: the query of a Find of `memory` alone. nv: never sent.
const FAMILIES = ["hc", "hk", "hq", "mq", "nv"];
const WORDS = FAMILIES.flatMap((family) => [1, 2].map((n) => mark(family, n)));
const fieldText = (n: number) => `The prepared record ${n} follows on the next line.\n${mark("hc", n)}\n${ballastProse(300)}`;

const env = createPiIsolatedEnv();
const base = env.baseDir;
const root = process.env.TMPDIR as string;
const dataDir = join(base, "host");
mkdirSync(dataDir);
const t0 = Date.now();
interface Scan { at: string; ms: number; pid: number; who: string; totals: Record<string, { copies: number; inCore: number; kinds: Record<string, number> }>; stat: string; requestHolds: Record<string, number>; onDisk: Record<string, number> }
const report = { tag, arm: "G", families: FAMILIES, daemonEnv: process.env.H428_DAEMON_ENV ?? "", commit: process.env.H428_COMMIT ?? "", fixture: FIXTURE, gateway: GATEWAY, dataDir, notes: [] as string[], scans: [] as Scan[], answers: {} as Record<string, string>, failed: false };
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };

const stack = await HermeticHostStack.start({ dataDir, fixtureBin: FIXTURE, daemonConfig: { memory: { enabled: true } } });
// SAFETY: the rig reads the stack's child for its process id alone.
const daemonPid = () => (stack as unknown as { child: ChildProcess | null }).child?.pid ?? 0;

/** How many files below the daemon's data root hold each word, as raw bytes. */
function onDisk(): Record<string, number> {
    const held: Record<string, number> = Object.fromEntries(WORDS.map((word) => [word, 0]));
    const walk = (dir: string) => {
        for (const name of existsSync(dir) ? readdirSync(dir) : []) {
            const path = join(dir, name);
            const stat = statSync(path, { throwIfNoEntry: false });
            if (!stat) continue;
            if (stat.isDirectory()) { walk(path); continue; }
            if (!stat.isFile()) continue;
            const bytes = readFileSync(path);
            for (const word of WORDS) if (bytes.includes(word)) held[word] = (held[word] ?? 0) + 1;
        }
    };
    walk(dataDir);
    return held;
}
function scan(at: string, pid: number, who: string): void {
    if (!pid) { note(`scan ${who}:${at}: no process`); return; }
    const ran = spawnSync(MEMSCAN, [String(pid), `${who}:${at}`, ...WORDS], { encoding: "utf8", maxBuffer: 512 << 20 });
    writeFileSync(join(outDir, `scan-G-${tag}-${who}-${at}.tsv`), ran.stdout ?? "");
    const totals: Scan["totals"] = {};
    let stat = "";
    for (const line of (ran.stdout ?? "").split("\n")) {
        const f = line.split("\t");
        if (f[0] === "TOTAL") totals[f[2] as string] = { copies: Number(f[3]), inCore: Number(f[4]), kinds: totals[f[2] as string]?.kinds ?? {} };
        if (f[0] === "SUM") { const entry = (totals[f[2] as string] ??= { copies: 0, inCore: 0, kinds: {} }); entry.kinds[`${f[3]}/${f[4]}`] = Number(f[5]); }
        if (f[0] === "STAT") stat = f.slice(2).join(" ");
    }
    report.scans.push({ at, ms: Date.now() - t0, pid, who, totals, stat, requestHolds: {}, onDisk: who === "daemon" ? onDisk() : {} });
    if (ran.status !== 0) note(`scan ${who}:${at} exited ${ran.status}: ${String(ran.stderr).slice(0, 200)}`);
}

interface Gateway { child: ChildProcess; ask(line: object): Promise<string>; end(): Promise<void> }
/** Starts `eidnara-host gateway` on the daemon's data root; `ask` writes one request line and gives its answer line. */
function startGateway(number: number): Gateway {
    const child = spawn(GATEWAY, ["gateway"], { cwd: env.workdir, env: { PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "", TMPDIR: root, XDG_DATA_HOME: dataDir }, stdio: ["pipe", "pipe", "pipe"] });
    let out = "";
    let log = "";
    let closed = false;
    const waiters: Array<(line: string) => void> = [];
    child.stdout?.on("data", (chunk: Buffer) => {
        out += chunk.toString();
        for (let at = out.indexOf("\n"); at >= 0; at = out.indexOf("\n")) {
            const line = out.slice(0, at);
            out = out.slice(at + 1);
            waiters.shift()?.(line);
        }
    });
    child.stderr?.on("data", (chunk: Buffer) => { log += chunk.toString(); });
    child.on("close", () => { closed = true; writeFileSync(join(outDir, `gateway-G-${tag}-${number}.log`), log); for (const waiter of waiters.splice(0)) waiter("(the gateway ended before this answer)"); });
    return {
        child,
        ask: (line) => new Promise((resolve) => {
            if (closed) { resolve("(the gateway had ended)"); return; }
            const timer = setTimeout(() => resolve("(no answer within 10 s)"), 10_000);
            waiters.push((answer) => { clearTimeout(timer); resolve(answer); });
            child.stdin?.write(`${JSON.stringify(line)}\n`);
        }),
        end: async () => { child.stdin?.end(); for (let i = 0; i < 50 && !closed; i += 1) await Bun.sleep(100); if (!closed) child.kill("SIGKILL"); await Bun.sleep(200); },
    };
}
const handleOf = (answer: string) => (JSON.parse(answer.startsWith("{") ? answer : "{}") as { handle?: string }).handle;
const short = (answer: string) => answer.slice(0, 700);
try {
    await awaitStore(stack, env.workdir);
    const gateway = startGateway(1);
    const bind = await gateway.ask({ bind: { request_id: "b-1", versions: [2], workspace: `ws-h428-${tag}`, principal: "me", host_session: "g-1", sources: ["memory", "host_records"], operations: ["find", "read"], directory: env.workdir } });
    report.answers.bind = short(bind);
    const handle = handleOf(bind);
    if (!handle) throw new Error(`no handle: ${bind.slice(0, 400)}`);
    const both = (at: string) => { scan(at, gateway.child.pid ?? 0, "gateway"); scan(at, daemonPid(), "daemon"); };
    both("0-bound");
    const candidates = [
        { source: "host_records", key: `rec-${mark("hk", 1)}`, revision: 1, fields: [fieldText(1)] },
        { source: "host_records", key: "rec-2", revision: 1, fields: ["a line of no weight"] },
    ];
    const first = await gateway.ask({ find: { request_id: "f-1", handle, query: `${mark("hq", 1)} prepared record`, sources: ["host_records"], limit: 5, deadline_ms: 3_000, candidates } });
    report.answers.findWithCandidates = short(first);
    both("1-behind-the-find-with-candidates");
    for (let i = 1; i <= 3; i += 1) report.answers[`findMemory${i}`] = short(await gateway.ask({ find: { request_id: `m-${i}`, handle, query: i === 1 ? `${mark("mq", 1)} memory` : `another question ${i}`, sources: ["memory"], limit: 5, deadline_ms: 3_000 } }));
    both("2-three-finds-of-memory-later");
    await Bun.sleep(15_000);
    both("3-idle-15s");
    for (let i = 1; i <= 30; i += 1) await gateway.ask({ find: { request_id: `r-${i}`, handle, query: `record ${i} ${ballastProse(40)}`, sources: ["host_records"], limit: 5, deadline_ms: 3_000, candidates: [{ source: "host_records", key: `other-${i}`, revision: 1, fields: [`another record ${i}: ${ballastProse(300)}`] }] } });
    both("4-thirty-finds-with-other-candidates-later");
    await gateway.end();
    scan("5-gateway-ended", daemonPid(), "daemon");
    const second = startGateway(2);
    const bind2 = await second.ask({ bind: { request_id: "b-2", versions: [2], workspace: `ws-h428-${tag}-other`, principal: "me", host_session: "g-2", sources: ["memory", "host_records"], operations: ["find", "read"], directory: env.workdir } });
    const handle2 = handleOf(bind2);
    if (handle2) for (let i = 1; i <= 30; i += 1) await second.ask({ find: { request_id: `s-${i}`, handle: handle2, query: `record ${i} ${ballastProse(40)}`, sources: ["host_records"], limit: 5, deadline_ms: 3_000, candidates: [{ source: "host_records", key: `second-${i}`, revision: 1, fields: [`a second gateway's record ${i}: ${ballastProse(300)}`] }] } });
    else note(`the second gateway did not bind: ${bind2.slice(0, 300)}`);
    scan("6-another-gateway-thirty-finds", daemonPid(), "daemon");
    scan("6-another-gateway-thirty-finds", second.child.pid ?? 0, "gateway-2");
    await second.end();
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    writeFileSync(join(outDir, `mem-pi-G-${tag}.json`), JSON.stringify(report, null, 1));
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
console.log(`done mem-gateway ${tag}: ${report.failed ? "FAILED" : "ok"}; scans: ${report.scans.length}`);
console.log(`bind\t${report.answers.bind}`);
console.log(`find\t${report.answers.findWithCandidates}`);
for (const s of report.scans) console.log(`${s.who}\t${s.at}\t${WORDS.map((word) => `${word.slice(4, 6)}${word.slice(12, 14)}=${s.totals[word]?.copies ?? "?"}`).join(" ")}`);
process.exit(0);
