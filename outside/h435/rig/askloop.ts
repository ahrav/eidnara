// askloop.ts: a neighbour's steady Finds while another workspace acts. One gateway, one Bind, then one Find every
// 1000/RATE ms, open loop: each request is timed from the moment it was due, so a stall shows in every request that
// was due inside it. Stops when the stop file stands. (The open loop is the shape of seat h420's load.ts.)
// usage: bun askloop.ts <root> <workspace> <version> <principal> <marker> <rate-per-s> <log-file> <stop-file>
// log lines: {"at": <epoch ms when due>, "ms": <due to answer>, "outcome": "<outcome>", "results": <count>}
const [root, workspace, versionArg, principal, marker, rateArg, logFile, stopFile] = process.argv.slice(2);
const S = "/data/tsw/tmp/h435-fFtx8a";
const interval = 1000 / Number(rateArg);
const log = Bun.file(logFile).writer();
const child = Bun.spawn([`${S}/rig/host.sh`, root, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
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
const bound = await ask("b-1", { bind: { request_id: "b-1", versions: [Number(versionArg)], workspace, principal, host_session: `loop-${versionArg}`, sources: ["memory"], operations: ["find", "read"] } });
if (!bound.handle) {
    console.error(`bind failed: ${JSON.stringify(bound)}`);
    process.exit(1);
}
const handle = bound.handle;
const epoch0 = Date.now() - performance.now();
const t0 = performance.now();
let n = 0;
const pending: Promise<void>[] = [];
while (!(await Bun.file(stopFile).exists())) {
    const due = t0 + n * interval;
    const wait = due - performance.now();
    if (wait > 0) await Bun.sleep(wait);
    const id = `f-${n}`;
    const term = `u${marker}${String((n % 50) * 3 + 1).padStart(7, "0")}`;
    pending.push(
        ask(id, { find: { request_id: id, handle, query: term, sources: ["memory"], limit: 8, deadline_ms: 5000 } }).then((answer) => {
            const outcome = String(answer.refusal?.reason ?? answer.sources?.[0]?.outcome ?? "none");
            log.write(JSON.stringify({ at: Math.round(epoch0 + due), ms: Math.round((performance.now() - due) * 1000) / 1000, outcome, results: (answer.results ?? []).length }) + "\n");
        }),
    );
    n += 1;
}
await Promise.all(pending);
child.stdin.end();
await child.exited;
await log.end();
