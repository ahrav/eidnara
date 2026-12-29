// Seat h231: the reader-by-place matrix over the gateway's roads on one daemon.
// usage: bun matrix.ts <gateway program> <project dir> [query]
// For each reader (ana, ben, cyd) in each place (own, project, otherteam, task) and by each road
// (v1: one version 1 binding of the place; v1x: one version 1 gateway for each scope the host grants the reader;
//  v2: one version 2 binding of the place; v2r: one version 2 binding with one reach of every granted scope;
//  tool1/tool2: the tool mode launched with version 1 or 2 at the place), make one retrieval and print
// which sentences came back, in which order, under which source name and provenance, from how many request lines
// and gateway processes.
const [program, project, queryArg] = process.argv.slice(2);
if (!program || !project) throw new Error("usage: bun matrix.ts <gateway program> <project dir> [query]");
const query = queryArg ?? "zorvex";

type Ws = { workspace: string; directory?: string; existing_project?: boolean };
const scopes: Record<string, Ws> = {
    project: { workspace: "acme/orchard", directory: project, existing_project: true },
    task: { workspace: "acme/task-pruning" },
    team: { workspace: "acme/team-red" },
    teamblue: { workspace: "acme/team-blue" },
    shared: { workspace: "acme/shared-ana-ben" },
    organization: { workspace: "acme/org" },
};
// What the host of each person grants (the build holds none of it).
const granted: Record<string, string[]> = {
    ana: ["project", "task", "team", "shared", "organization"],
    ben: ["project", "teamblue", "shared", "organization"],
    cyd: ["project", "task", "team", "teamblue", "organization"],
};
const otherTeam: Record<string, string> = { ana: "teamblue", ben: "team", cyd: "teamblue" };
const names: Record<string, string> = {};
function place(reader: string, where: string): [string, Ws] {
    if (where === "own") return [`person-${reader}`, { workspace: `acme/person-${reader}` }];
    if (where === "otherteam") return [otherTeam[reader] ?? "", scopes[otherTeam[reader] ?? ""] as Ws];
    return [where, scopes[where] as Ws];
}

async function session(argv: string[], lines: string[]): Promise<{ answers: any[]; sent: number }> {
    const child = Bun.spawn([program as string, ...argv], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
    const reader = child.stdout.getReader();
    const decoder = new TextDecoder();
    let pending = "";
    let handle = "";
    const answers: any[] = [];
    let sent = 0;
    const next = async (): Promise<string | null> => {
        for (;;) {
            const at = pending.indexOf("\n");
            if (at >= 0) {
                const text = pending.slice(0, at);
                pending = pending.slice(at + 1);
                return text;
            }
            const { value, done } = await reader.read();
            if (done) return null;
            pending += decoder.decode(value, { stream: true });
        }
    };
    for (const template of lines) {
        child.stdin.write(`${template.replaceAll("$H", handle)}\n`);
        child.stdin.flush();
        sent += 1;
        if (template.includes('"notifications/initialized"')) continue;
        const answer = await next();
        if (answer === null) break;
        const parsed = JSON.parse(answer);
        if (typeof parsed.handle === "string") handle = parsed.handle;
        answers.push(parsed);
    }
    child.stdin.end();
    await child.exited;
    return { answers, sent };
}

function bind(version: number, reader: string, ws: Ws, sources: string[], operations: string[]): Record<string, unknown> {
    return { request_id: "b", versions: [version], workspace: ws.workspace, principal: reader, host_session: `${reader}-s`, sources, operations,
        ...(ws.directory ? { directory: ws.directory, existing_project: true } : {}) };
}
function find(sources: string[]): string {
    return JSON.stringify({ find: { request_id: "f", handle: "$H", query, sources, limit: 32, deadline_ms: 5000 } });
}
function show(results: any[], rename?: (source: string) => string): string {
    if (!results) return "(no results member)";
    if (results.length === 0) return "(none)";
    return results.map((r) => {
        const p = r.provenance;
        const source = rename ? rename(r.source) : r.source;
        const facts = p ? `scope=${p.scope} author=${p.author ?? "-"} applies_to=${p.applies_to ?? "-"}` : "no provenance";
        return `${names[r.key] ?? r.key}[source=${source}; ${facts}]`;
    }).join(" > ");
}

// Name each key by one read of every scope as ana, ben and cyd under version 2.
for (const reader of ["ana", "ben", "cyd"]) {
    for (const [scope, ws] of Object.entries(scopes)) {
        const { answers } = await session(["gateway"], [JSON.stringify({ bind: bind(2, reader, ws, ["memory"], ["find", "read"]) }), find(["memory"])]);
        for (const result of answers[1]?.results ?? []) {
            if (names[result.key]) continue;
            const read = await session(["gateway"], [JSON.stringify({ bind: bind(2, reader, ws, ["memory"], ["find", "read"]) }),
                JSON.stringify({ read: { request_id: "r", handle: "$H", source: "memory", key: result.key, revision: result.revision, deadline_ms: 5000 } })]);
            const summary: string = read.answers[1]?.content?.summary ?? "?";
            const marked = /tabmark ([a-z]+)/.exec(summary);
            names[result.key] = marked ? (marked[1] as string) : (summary.replace(/^zorvex /, "").split(":")[0] ?? scope);
        }
    }
}
console.log(`keys: ${JSON.stringify(names)}`);

for (const reader of ["ana", "ben", "cyd"]) {
    for (const where of ["own", "project", "otherteam", "task"]) {
        const [placeName, ws] = place(reader, where);
        const rest = (granted[reader] ?? []).filter((scope) => scope !== placeName);
        const head = `${reader} @ ${where}(${placeName})`;
        // v1: one binding of the place.
        let run = await session(["gateway"], [JSON.stringify({ bind: bind(1, reader, ws, ["memory"], ["find", "read"]) }), find(["memory"])]);
        console.log(`${head} | v1 | lines=${run.sent} processes=1 | ${show(run.answers[1]?.results)}`);
        // v1x: one version 1 gateway for the place and for each granted scope; the host merges.
        let lines = 0;
        const parts: string[] = [];
        for (const [scope, target] of [[placeName, ws] as [string, Ws], ...rest.map((scope) => [scope, scopes[scope] as Ws] as [string, Ws])]) {
            const one = await session(["gateway"], [JSON.stringify({ bind: bind(1, reader, target, ["memory"], ["find", "read"]) }), find(["memory"])]);
            lines += one.sent;
            parts.push(show(one.answers[1]?.results, () => `memory of ${scope}`));
        }
        console.log(`${head} | v1x | lines=${lines} processes=${rest.length + 1} | ${parts.join(" || ")}`);
        // v2: one binding of the place.
        run = await session(["gateway"], [JSON.stringify({ bind: bind(2, reader, ws, ["memory"], ["find", "read"]) }), find(["memory"])]);
        console.log(`${head} | v2 | lines=${run.sent} processes=1 | ${show(run.answers[1]?.results)}`);
        // v2r: one binding, one reach of every granted scope, one Find.
        const reach = { reach: { request_id: "r", handle: "$H", sources: rest.map((scope) => ({ source: scope, ...(scopes[scope] as Ws) })) } };
        run = await session(["gateway"], [JSON.stringify({ bind: bind(2, reader, ws, ["memory", ...rest], ["find", "read", "reach"]) }), JSON.stringify(reach), find(["memory", ...rest])]);
        const reached = run.answers[1]?.outcome ?? run.answers[1]?.refusal;
        console.log(`${head} | v2r | lines=${run.sent} processes=1 reach=${reached} | ${show(run.answers[2]?.results, (source) => (source === "memory" ? `memory(${placeName})` : source))}`);
        // tool mode, launched with version 1 and with version 2.
        for (const version of [1, 2]) {
            const launch = JSON.stringify(bind(version, reader, ws, ["memory"], ["find", "read"]));
            const rpc = [
                '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h231","version":"0"}}}',
                '{"jsonrpc":"2.0","method":"notifications/initialized"}',
                JSON.stringify({ jsonrpc: "2.0", id: 2, method: "tools/call", params: { name: "memory_find", arguments: { query, sources: ["memory"], limit: 32 } } }),
            ];
            const tool = await session(["gateway", "--tools", launch], rpc);
            const structured = tool.answers[1]?.result?.structuredContent;
            console.log(`${head} | tool${version} | calls=1 servers=1 | ${structured ? show(structured.results) : JSON.stringify(tool.answers).slice(0, 300)}`);
        }
    }
}
