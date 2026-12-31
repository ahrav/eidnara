// archive-live.ts: a gateway bound to workspace A before an archive, asked across the archive and the restore, and a
// gateway bound to the neighbour B asked at the same moments.
// usage: bun archive-live.ts <root>
const root = process.argv[2];
const S = "/data/tsw/tmp/h420-73783g";
const host = process.env.EID_HOST ?? `${S}/host.sh`;

function gateway(workspace: string) {
    const child = Bun.spawn([host, root, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
    const waiting = new Map<string, (answer: any) => void>();
    (async () => {
        const decoder = new TextDecoder();
        let buffer = "";
        for await (const chunk of child.stdout) {
            buffer += decoder.decode(chunk, { stream: true });
            for (;;) {
                const at = buffer.indexOf("\n");
                if (at < 0) break;
                const answer = JSON.parse(buffer.slice(0, at));
                buffer = buffer.slice(at + 1);
                waiting.get(answer.request_id)?.(answer);
            }
        }
    })();
    let n = 0;
    const ask = (body: object): Promise<any> =>
        new Promise((resolve) => {
            const id = `${workspace}-${n++}`;
            waiting.set(id, resolve);
            const [kind, fields] = Object.entries(body)[0];
            child.stdin.write(JSON.stringify({ [kind]: { request_id: id, ...(fields as object) } }) + "\n");
            child.stdin.flush();
        });
    return { ask, end: () => child.stdin.end() };
}

async function run(args: string[]): Promise<string> {
    const child = Bun.spawn([host, root, ...args], { stdout: "pipe", stderr: "pipe" });
    const [out, , code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]);
    return `${out.trim()} (exit ${code})`;
}

const a = gateway("ws-a");
const b = gateway("ws-b");
const bind = (workspace: string) => ({ bind: { versions: [1], workspace, principal: "p-1", host_session: `s-${workspace}`, sources: ["memory"], operations: ["find", "read"] } });
const ha = (await a.ask(bind("ws-a"))).handle;
const hb = (await b.ask(bind("ws-b"))).handle;
const find = async (g: ReturnType<typeof gateway>, handle: string, query: string) => {
    const t0 = performance.now();
    const answer = await g.ask({ find: { handle, query, sources: ["memory"], limit: 5, deadline_ms: 5000 } });
    const report = answer.sources?.[0] ?? {};
    return `${answer.refusal ? `refused ${JSON.stringify(answer.refusal)}` : `${report.outcome}, ${answer.results?.length} results`} in ${(performance.now() - t0).toFixed(1)} ms`;
};
const lines: string[] = [];
const look = async (label: string) => {
    lines.push(`${label}: A's gateway: ${await find(a, ha, "alpha")}; B's gateway: ${await find(b, hb, "bravo")}`);
};
await look("before the archive");
lines.push(`archive: ${await run(["workspace", "archive", "--workspace", "ws-a", "--operator", "op1"])}`);
await look("at once behind the archive");
lines.push(`restore: ${await run(["workspace", "restore", "--workspace", "ws-a", "--operator", "op1"])}`);
await look("at once behind the restore");
a.end();
b.end();
console.log(lines.join("\n"));
