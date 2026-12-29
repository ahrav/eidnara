// Seat h231: one Find of version 2 over several scopes, as ana at the project with one reach, for the word vintrel:
// how many results of each source stand in the answer at each limit, where ana's own record and the team's stand,
// and whether the order of the request's `sources` changes the answer.
// usage: bun cut.ts <gateway program> <project dir>
const [program, project] = process.argv.slice(2);
if (!program || !project) throw new Error("usage: bun cut.ts <gateway program> <project dir>");
const decoder = new TextDecoder();
async function session(lines: string[]): Promise<any[]> {
    const child = Bun.spawn([program as string, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
    const reader = child.stdout.getReader();
    let pending = "";
    let handle = "";
    const answers: any[] = [];
    for (const template of lines) {
        child.stdin.write(`${template.replaceAll("$H", handle)}\n`);
        child.stdin.flush();
        for (;;) {
            const at = pending.indexOf("\n");
            if (at >= 0) {
                const parsed = JSON.parse(pending.slice(0, at));
                pending = pending.slice(at + 1);
                if (typeof parsed.handle === "string") handle = parsed.handle;
                answers.push(parsed);
                break;
            }
            const { value, done } = await reader.read();
            if (done) throw new Error("gateway ended");
            pending += decoder.decode(value, { stream: true });
        }
    }
    child.stdin.end();
    await child.exited;
    return answers;
}
const aliases = ["task", "team", "shared", "organization"];
const workspaces: Record<string, string> = { task: "acme/task-pruning", team: "acme/team-red", shared: "acme/shared-ana-ben", organization: "acme/org" };
const bind = JSON.stringify({ bind: { request_id: "b", versions: [2], workspace: "acme/orchard", principal: "ana", host_session: "ana-cut", sources: ["memory", ...aliases],
    operations: ["find", "read", "reach"], directory: project, existing_project: true } });
const reach = JSON.stringify({ reach: { request_id: "r", handle: "$H", sources: aliases.map((source) => ({ source, workspace: workspaces[source] })) } });
function describe(results: any[]): string {
    const bySource: Record<string, number> = {};
    let own = "absent";
    let team = "absent";
    results.forEach((result, index) => {
        bySource[result.source] = (bySource[result.source] ?? 0) + 1;
        if (result.provenance?.scope === "principal") own = `place ${index + 1}`;
        if (result.source === "team") team = `place ${index + 1}`;
    });
    return `results=${results.length} by source=${JSON.stringify(bySource)}; ana's own record: ${own}; team red's record: ${team}`;
}
const orders: [string, string[]][] = [
    ["inner first", ["memory", "task", "team", "shared", "organization"]],
    ["outer first", ["organization", "shared", "team", "task", "memory"]],
];
for (const limit of [3, 32]) {
    const lists: string[] = [];
    for (const [name, sources] of orders) {
        const find = JSON.stringify({ find: { request_id: "f", handle: "$H", query: "vintrel", sources, limit, deadline_ms: 5000 } });
        const answers = await session([bind, reach, find]);
        const results = answers[2]?.results ?? [];
        lists.push(results.map((result: any) => `${result.source}/${result.key}`).join(","));
        console.log(`limit=${limit} sources ${name} ${JSON.stringify(sources)}: ${describe(results)}; reports=${(answers[2]?.sources ?? []).map((report: any) => `${report.source}:${report.outcome}`).join(",")}`);
    }
    console.log(`limit=${limit}: the two orders of sources gave ${lists[0] === lists[1] ? "the same list" : "different lists"}`);
}
// The same word, one Find for each source, as a host must ask today to keep the best of each scope.
let lines = 0;
for (const source of ["memory", ...aliases]) {
    const find = JSON.stringify({ find: { request_id: "f", handle: "$H", query: "vintrel", sources: [source], limit: 32, deadline_ms: 5000 } });
    const answers = await session([bind, reach, find]);
    lines += 1;
    console.log(`one Find of ${source} alone, limit=32: ${describe(answers[2]?.results ?? [])}`);
}
console.log(`Finds sent to see the best of each of the five sources: ${lines}`);
