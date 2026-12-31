// reach.ts: one version 2 binding of the neighbour's workspace that maps a second source to the other workspace, and
// one Find over both sources for a term that one record of each workspace holds.
// usage: bun reach.ts <root> <workspace> <other-workspace> <own-term> <other-term> <label>
// prints one JSON line: {label, root, bind, reach, find_own, find_other}
const [root, workspace, other, ownTerm, otherTerm, label] = process.argv.slice(2);
const S = "/data/tsw/tmp/h435-fFtx8a";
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
const bound = await ask("b-1", { bind: { request_id: "b-1", versions: [2], workspace, principal: "sam", host_session: `s-${label}`, sources: ["memory", "nb"], operations: ["find", "read", "reach"] } });
const handle = bound.handle;
const reach = handle ? await ask("h-1", { reach: { request_id: "h-1", handle, sources: [{ source: "nb", workspace: other }] } }) : null;
const find = async (id: string, term: string) => {
    const a = await ask(id, { find: { request_id: id, handle, query: term, sources: ["memory", "nb"], limit: 8, deadline_ms: 5000 } });
    return { sources: (a.sources ?? []).map((s: any) => [s.source, s.outcome]), results: (a.results ?? []).map((r: any) => r.source), refusal: a.refusal ?? null };
};
const findOwn = handle ? await find("f-1", ownTerm) : null;
const findOther = handle ? await find("f-2", otherTerm) : null;
child.stdin.end();
await child.exited;
console.log(JSON.stringify({ label, root, bind: bound.handle ? { version: bound.version, scope: bound.scope } : bound, reach, find_own: findOwn, find_other: findOther }));
