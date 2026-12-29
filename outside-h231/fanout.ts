// Seat h231: what one Find costs by the count of its sources: 16 small workspaces of one record each (word quorvil),
// one binding of version 2 with one reach of 15 aliases, then one Find over the first k sources for k in 1, 2, 4, 8, 16.
// usage: bun fanout.ts <eidnara-host wrapper> [repeats]
const [program, repeatsArg] = process.argv.slice(2);
if (!program) throw new Error("usage: bun fanout.ts <eidnara-host wrapper> [repeats]");
const repeats = Number(repeatsArg ?? "7");
const decoder = new TextDecoder();
for (let n = 0; n < 16; n += 1) {
    const statement = JSON.stringify({ workspace: `acme/fan-${n}`, write: { put: { name: `fan-${n}`, memory: { category: "FACT", summary: `quorvil note of workspace ${n}`, rationale: "", source_kind: "user", lineage: "h231" } } } });
    const seeded = Bun.spawnSync([program, "gateway", "--seed", statement]);
    const said = `${decoder.decode(seeded.stdout)}${decoder.decode(seeded.stderr)}`.trim();
    if (seeded.exitCode !== 0 && !said.includes("operation_key_reused")) console.log(`seed ${n}: ${said}`);
}
const aliases = Array.from({ length: 15 }, (_, index) => `s${index + 1}`);
const bind = JSON.stringify({ bind: { request_id: "b", versions: [2], workspace: "acme/fan-0", principal: "ana", host_session: "fan", sources: ["memory", ...aliases], operations: ["find", "read", "reach"] } });
const reach = JSON.stringify({ reach: { request_id: "r", handle: "$H", sources: aliases.map((source, index) => ({ source, workspace: `acme/fan-${index + 1}` })) } });
const child = Bun.spawn([program, "gateway"], { stdin: "pipe", stdout: "pipe", stderr: "ignore" });
const reader = child.stdout.getReader();
let pending = "";
let handle = "";
async function ask(template: string): Promise<{ answer: any; ms: number }> {
    const started = performance.now();
    child.stdin.write(`${template.replaceAll("$H", handle)}\n`);
    child.stdin.flush();
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const answer = JSON.parse(pending.slice(0, at));
            pending = pending.slice(at + 1);
            if (typeof answer.handle === "string") handle = answer.handle;
            return { answer, ms: performance.now() - started };
        }
        const { value, done } = await reader.read();
        if (done) throw new Error("gateway ended");
        pending += decoder.decode(value, { stream: true });
    }
}
const bound = await ask(bind);
const reached = await ask(reach);
console.log(`bind ${bound.ms.toFixed(1)} ms; reach of 15 aliases ${reached.ms.toFixed(1)} ms (${reached.answer.outcome ?? reached.answer.refusal})`);
for (const k of [1, 2, 4, 8, 16]) {
    const sources = ["memory", ...aliases].slice(0, k);
    const find = JSON.stringify({ find: { request_id: "f", handle: "$H", query: "quorvil", sources, limit: 32, deadline_ms: 5000 } });
    const times: number[] = [];
    let results = 0;
    let complete = 0;
    for (let run = 0; run < repeats; run += 1) {
        const { answer, ms } = await ask(find);
        times.push(ms);
        results = (answer.results ?? []).length;
        complete = (answer.sources ?? []).filter((report: any) => report.outcome === "complete").length;
    }
    times.sort((a, b) => a - b);
    console.log(`sources=${k}: results=${results} complete=${complete}/${k} Find ms min/median/max of ${repeats} = ${times[0]!.toFixed(1)}/${times[Math.floor(times.length / 2)]!.toFixed(1)}/${times[times.length - 1]!.toFixed(1)}`);
}
child.stdin.end();
await child.exited;
