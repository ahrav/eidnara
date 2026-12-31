// load.ts: a neighbour's steady traffic on one workspace, open loop, with each request's time from its scheduled send.
// usage: bun load.ts <root> <workspace> <kind:find|read|put> <rate-per-s> <log-file> <stop-file> [<keys-file>|<marker> <start>]
// find: one gateway, Bind, then a Find for a term that one record of the workspace holds, every 1/rate s.
// read: one gateway, Bind, then a Read of a seeded key, every 1/rate s. put: one seeding statement every 1/rate s.
const [root, workspace, kind, rateArg, logFile, stopFile, extra1, extra2] = process.argv.slice(2);
const S = "/data/tsw/tmp/h420-73783g";
const rate = Number(rateArg);
const interval = 1000 / rate;
const log = Bun.file(logFile).writer();
const exists = async (p: string) => await Bun.file(p).exists();

function record(sched: number, done: number, outcome: string): void {
    log.write(JSON.stringify({ kind, sched: Math.round(sched), ms: Math.round((done - sched) * 1000) / 1000, outcome }) + "\n");
}

if (kind === "put") {
    const marker = extra1;
    let i = Number(extra2);
    const epoch0 = Date.now() - performance.now();
    const t0 = performance.now();
    let n = 0;
    const pending: Promise<void>[] = [];
    while (!(await exists(stopFile))) {
        const sched = t0 + n * interval;
        const wait = sched - performance.now();
        if (wait > 0) await Bun.sleep(wait);
        const id = String(i).padStart(7, "0");
        const stmt = JSON.stringify({
            workspace,
            existing_project: false,
            write: { put: { name: `${marker}-${id}`, memory: { category: "FACT", summary: `${marker} rule ${id}: written while the neighbour worked u${marker}${id}`, rationale: `stated for ${marker} at step ${id}`, source_kind: "assistant", lineage: "eidnara_memory" } } },
        });
        const child = Bun.spawn([process.env.EID_HOST ?? `${S}/host.sh`, root, "gateway", "--seed", stmt], { stdout: "pipe", stderr: "pipe" });
        pending.push(
            (async () => {
                const [, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
                record(epoch0 + sched, epoch0 + performance.now(), code === 0 ? "written" : `exit${code}:${err.trim().slice(0, 80)}`);
            })(),
        );
        i += 1;
        n += 1;
    }
    await Promise.all(pending);
    await log.end();
    process.exit(0);
}

const child = Bun.spawn([process.env.EID_HOST ?? `${S}/host.sh`, root, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
const waiting = new Map<string, (answer: any) => void>();
(async () => {
    const decoder = new TextDecoder();
    let buffer = "";
    for await (const chunk of child.stdout) {
        buffer += decoder.decode(chunk, { stream: true });
        for (;;) {
            const at = buffer.indexOf("\n");
            if (at < 0) break;
            const line = buffer.slice(0, at);
            buffer = buffer.slice(at + 1);
            const answer = JSON.parse(line);
            const id = answer.request_id ?? answer.refusal?.request_id;
            const resolve = waiting.get(id);
            if (resolve) {
                waiting.delete(id);
                resolve(answer);
            }
        }
    }
})();
function ask(id: string, line: object): Promise<any> {
    return new Promise((resolve) => {
        waiting.set(id, resolve);
        child.stdin.write(JSON.stringify(line) + "\n");
        child.stdin.flush();
    });
}
const bound = await ask("b-1", { bind: { request_id: "b-1", versions: [1], workspace, principal: "p-load", host_session: `s-${kind}`, sources: ["memory"], operations: ["find", "read"] } });
if (!bound.handle) {
    console.error(`bind failed: ${JSON.stringify(bound)}`);
    process.exit(1);
}
const handle = bound.handle;
let keys: { object_id: string; revision: number }[] = [];
let term = extra1 ?? "";
if (kind === "read") {
    const text = await Bun.file(extra1).text();
    keys = text.trim().split("\n").map((l) => JSON.parse(l.slice(l.indexOf(" ") + 1)));
}
const epoch0 = Date.now() - performance.now();
const t0 = performance.now();
let n = 0;
const pending: Promise<void>[] = [];
while (!(await exists(stopFile))) {
    const sched = t0 + n * interval;
    const wait = sched - performance.now();
    if (wait > 0) await Bun.sleep(wait);
    const id = `${kind}-${n}`;
    const line =
        kind === "find"
            ? { find: { request_id: id, handle, query: term, sources: ["memory"], limit: 8, deadline_ms: 5000 } }
            : { read: { request_id: id, handle, source: "memory", key: keys[n % keys.length].object_id, revision: keys[n % keys.length].revision, deadline_ms: 5000 } };
    pending.push(
        ask(id, line).then((answer) => {
            const outcome = answer.refusal?.reason ?? answer.refusal?.word ?? (kind === "find" ? `${answer.sources?.[0]?.outcome}:${answer.results?.length}` : answer.outcome) ?? JSON.stringify(answer).slice(0, 80);
            record(epoch0 + sched, epoch0 + performance.now(), String(outcome));
        }),
    );
    n += 1;
}
await Promise.all(pending);
child.stdin.end();
await child.exited;
await log.end();
