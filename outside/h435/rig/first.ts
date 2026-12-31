// first.ts: how long a workspace waits for its first complete Find behind a start of its daemon.
// One gateway; a Bind every 25 ms until it is bound; then one Find every 25 ms until its outcome is `complete`.
// usage: bun first.ts <root> <workspace> <marker> <label>   (run right behind `eidnara-host start` returned)
// prints one JSON line: {label, root, bound_ms, first_complete_ms, tries, outcomes}
const [root, workspace, marker, label] = process.argv.slice(2);
const S = "/data/tsw/tmp/h435-fFtx8a";
const t0 = performance.now();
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
let handle = "";
let boundMs = -1;
for (let i = 0; i < 2400 && !handle; i += 1) {
    const bound = await ask(`b-${i}`, { bind: { request_id: `b-${i}`, versions: [1], workspace, principal: "sam", host_session: `s-${label}`, sources: ["memory"], operations: ["find", "read"] } });
    if (bound.handle) {
        handle = bound.handle;
        boundMs = performance.now() - t0;
    } else await Bun.sleep(25);
}
const outcomes: Record<string, number> = {};
let firstMs = -1;
let tries = 0;
for (let i = 0; i < 2400 && handle; i += 1) {
    tries += 1;
    const answer = await ask(`f-${i}`, { find: { request_id: `f-${i}`, handle, query: `u${marker}0000001`, sources: ["memory"], limit: 8, deadline_ms: 5000 } });
    const outcome = String(answer.refusal?.reason ?? answer.sources?.[0]?.outcome ?? "none");
    outcomes[outcome] = (outcomes[outcome] ?? 0) + 1;
    if (outcome === "complete") {
        firstMs = performance.now() - t0;
        break;
    }
    await Bun.sleep(25);
}
child.stdin.end();
await child.exited;
const round = (x: number) => Math.round(x * 10) / 10;
console.log(JSON.stringify({ label, root, workspace, bound_ms: round(boundMs), first_complete_ms: round(firstMs), tries, outcomes }));
