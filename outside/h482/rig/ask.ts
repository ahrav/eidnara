// Seat h482: a small host of the portable contract, after the seats h342 and h370.
// bun ask.ts <root> <workspace> <principal or -> <directory or -> <query> [<key>:<revision> ...]
// One gateway of the build under the data root, one Bind of versions 1 and 2, one Find of the query (limit 32) with
// every result read, then a Read of each key given. One line an answer; the results in the order of their keys.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
const S = "/data/tsw/tmp/h482.IDlIqV";
const [root, workspace, principalArg, directory, query, ...keys] = process.argv.slice(2) as string[];
const principal = principalArg === "-" ? "h482-nobody" : principalArg;
const host = process.env.EH ?? `${S}/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const child = spawn(host, ["gateway"], {
    env: { HOME: `${S}/h-${root}`, XDG_CONFIG_HOME: `${S}/c-${root}`, XDG_DATA_HOME: `${S}/${root}`, PATH: "/usr/local/bin:/usr/bin:/bin", TMPDIR: `${S}/t`, LANG: "C.UTF-8" },
    stdio: ["pipe", "pipe", "ignore"],
});
const lines = createInterface({ input: child.stdout! })[Symbol.asyncIterator]();
const ask = async (request: unknown): Promise<any> => {
    child.stdin!.write(`${JSON.stringify(request)}\n`);
    const next = await lines.next();
    return next.done ? { ended: true } : JSON.parse(next.value);
};
const versions = (process.env.VERSIONS ?? "1,2").split(",").map(Number);
const bind: Record<string, unknown> = { request_id: "b-1", versions, workspace, principal, host_session: "h482-ask", sources: ["memory"], operations: ["find", "read"] };
if (directory !== "-") Object.assign(bind, { directory, existing_project: true });
const bound = await ask({ bind });
if (!bound.handle) {
    console.log(`bind: ${JSON.stringify(bound)}`);
} else {
    const handle = bound.handle as string;
    console.log(`bind: version ${bound.version}, scope ${JSON.stringify(bound.scope)}`);
    const read = async (key: string, revision: number, tag: string): Promise<string> => {
        const a = await ask({ read: { request_id: "r", handle, source: "memory", key, revision, deadline_ms: 5000 } });
        const c = a.content ? `${a.content.category} | ${a.content.summary}${a.content.rationale ? ` | rationale: ${a.content.rationale}` : ""}` : "";
        const p = a.provenance ? ` | ${JSON.stringify(a.provenance)}` : "";
        return `${tag} ${key} r${revision}: ${a.outcome ?? a.refusal}${a.key ? ` -> ${a.key} r${a.revision}` : ""} ${c}${p}`;
    };
    if (query !== "-") {
        const found = await ask({ find: { request_id: "f", handle, query, sources: ["memory"], limit: 32, deadline_ms: 5000 } });
        console.log(`find "${query}": ${found.results?.length ?? "-"} results, ${JSON.stringify(found.sources ?? found.refusal)}`);
        const out: string[] = [];
        for (const r of found.results ?? []) out.push(await read(r.key, r.revision, `  found${r.label ? ` [${r.label}]` : ""}`));
        out.sort();
        for (const l of out) console.log(l);
    }
    for (const k of keys) {
        const [key, revision] = k.split(":") as [string, string];
        console.log(await read(key, Number(revision), "  read"));
    }
}
child.stdin!.end();
