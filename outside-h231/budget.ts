// Seat h231: the budget of one Find over several scopes, one of them wide (acme/org-big, tens of thousands of records).
// As ana at the project with one reach, for the word brindlow, with the wide scope listed last and listed first,
// at several deadlines: what each source reports, how many results stand in the answer, where ana's own record and the
// team's stand, and the wall time of the Find.
// usage: bun budget.ts <gateway program> <project dir> [repeats]
const [program, project, repeatsArg] = process.argv.slice(2);
if (!program || !project) throw new Error("usage: bun budget.ts <gateway program> <project dir> [repeats]");
const repeats = Number(repeatsArg ?? "3");
const decoder = new TextDecoder();
async function session(lines: string[]): Promise<{ answers: any[]; ms: number[] }> {
    const child = Bun.spawn([program as string, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
    const reader = child.stdout.getReader();
    let pending = "";
    let handle = "";
    const answers: any[] = [];
    const ms: number[] = [];
    for (const template of lines) {
        const started = performance.now();
        child.stdin.write(`${template.replaceAll("$H", handle)}\n`);
        child.stdin.flush();
        for (;;) {
            const at = pending.indexOf("\n");
            if (at >= 0) {
                const parsed = JSON.parse(pending.slice(0, at));
                pending = pending.slice(at + 1);
                if (typeof parsed.handle === "string") handle = parsed.handle;
                answers.push(parsed);
                ms.push(performance.now() - started);
                break;
            }
            const { value, done } = await reader.read();
            if (done) throw new Error("gateway ended");
            pending += decoder.decode(value, { stream: true });
        }
    }
    child.stdin.end();
    await child.exited;
    return { answers, ms };
}
const aliases = ["task", "team", "shared", "organization"];
const workspaces: Record<string, string> = { task: "acme/task-pruning", team: "acme/team-red", shared: "acme/shared-ana-ben", organization: "acme/org-big" };
const bind = JSON.stringify({ bind: { request_id: "b", versions: [2], workspace: "acme/orchard", principal: "ana", host_session: "ana-budget", sources: ["memory", ...aliases],
    operations: ["find", "read", "reach"], directory: project, existing_project: true } });
const reach = JSON.stringify({ reach: { request_id: "r", handle: "$H", sources: aliases.map((source) => ({ source, workspace: workspaces[source] })) } });
const orders: [string, string[]][] = [
    ["wide last", ["memory", "task", "team", "shared", "organization"]],
    ["wide first", ["organization", "shared", "team", "task", "memory"]],
    ["wide alone", ["organization"]],
    ["narrow four", ["memory", "task", "team", "shared"]],
];
for (const deadline of [20, 50, 100, 250, 1000, 5000]) {
    for (const [name, sources] of orders) {
        const find = JSON.stringify({ find: { request_id: "f", handle: "$H", query: "brindlow", sources, limit: 5, deadline_ms: deadline } });
        const times: number[] = [];
        let last = "";
        for (let run = 0; run < repeats; run += 1) {
            const { answers, ms } = await session([bind, reach, find]);
            const answer = answers[2];
            times.push(ms[2] as number);
            const results: any[] = answer?.results ?? [];
            const own = results.findIndex((result) => result.provenance?.scope === "principal");
            const team = results.findIndex((result) => result.source === "team");
            const reports = (answer?.sources ?? []).map((report: any) => `${report.source}:${report.outcome}${report.gap ? `(${report.gap})` : ""}`).join(" ");
            last = `results=${results.length} own=${own < 0 ? "absent" : `place ${own + 1}`} team=${team < 0 ? "absent" : `place ${team + 1}`} | ${reports}`;
        }
        times.sort((a, b) => a - b);
        console.log(`deadline=${deadline}ms ${name}: Find ms min/median/max=${times[0]!.toFixed(0)}/${times[Math.floor(times.length / 2)]!.toFixed(0)}/${times[times.length - 1]!.toFixed(0)} | ${last}`);
    }
}
