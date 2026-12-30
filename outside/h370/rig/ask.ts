// Seat h370: a small host of the portable contract: bun ask.ts <root> <workspace> <principal> <directory or -> <query> [<key>:<revision> ...]
// One gateway of the build under the data root, one Bind of versions 1 and 2, one Find of the query with every result
// read, then a Read of each key given. One line an answer, the paths of the scratch directory shortened.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
const S = "/data/tsw/tmp/h370.YO45xI";
const [root, workspace, principal, directory, query, ...keys] = process.argv.slice(2) as string[];
const host = process.env.EH ?? "/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host";
const child = spawn(host, ["gateway"], { env: { HOME: `${S}/home`, XDG_CONFIG_HOME: `${S}/cfg-${root}`, XDG_DATA_HOME: `${S}/${root}`, PATH: "/usr/local/bin:/usr/bin:/bin", TMPDIR: `${S}/t`, LANG: "C.UTF-8" }, stdio: ["pipe", "pipe", "ignore"] });
const lines = createInterface({ input: child.stdout! })[Symbol.asyncIterator]();
const ask = async (request: unknown): Promise<any> => {
    child.stdin!.write(`${JSON.stringify(request)}\n`);
    const next = await lines.next();
    return next.done ? { ended: true } : JSON.parse(next.value);
};
const bind: Record<string, unknown> = { request_id: "b-1", versions: [1, 2], workspace, principal, host_session: "h370-ask", sources: ["memory"], operations: ["find", "read"] };
if (directory !== "-") Object.assign(bind, { directory, existing_project: true });
const bound = await ask({ bind });
if (!bound.handle) {
    console.log(`bind: ${JSON.stringify(bound)}`);
} else {
    const handle = bound.handle as string;
    console.log(`bind: version ${bound.version}, scope ${JSON.stringify(bound.scope)}`);
    const read = async (key: string, revision: number, tag: string): Promise<void> => {
        const a = await ask({ read: { request_id: "r", handle, source: "memory", key, revision, deadline_ms: 5000 } });
        const c = a.content ? `${a.content.category} | ${a.content.summary}${a.content.rationale ? ` | rationale: ${a.content.rationale}` : ""}` : "";
        const p = a.provenance ? ` | ${JSON.stringify(a.provenance)}` : "";
        console.log(`${tag} ${key} r${revision}: ${a.outcome ?? a.refusal}${a.key ? ` -> ${a.key} r${a.revision}` : ""} ${c}${p}`);
    };
    if (query !== "-") {
        const found = await ask({ find: { request_id: "f", handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 } });
        console.log(`find "${query}": ${found.results?.length ?? "-"} results, ${JSON.stringify(found.sources ?? found.refusal)}`);
        for (const r of found.results ?? []) await read(r.key, r.revision, `  found${r.label ? ` [${r.label}]` : ""}`);
    }
    for (const k of keys) {
        const [key, revision] = k.split(":") as [string, string];
        await read(key, Number(revision), "  read");
    }
}
child.stdin!.end();
