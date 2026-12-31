// ask.ts: one workspace's questions through the portable gateway: one `eidnara-host gateway`, one Bind, then
// QUESTIONS Finds in PASSES passes, one after the other. A question's time is the median of its passes; the answer
// digest is the sha256 over each question's results (key, revision, label) of the first pass, so two askings of one
// state can be compared as one value.
// usage: bun ask.ts <root> <workspace> <version> <principal> <marker> <questions> <passes> <label>
// prints one JSON line: {label, root, workspace, version, principal, questions, median_ms, p95_ms, min_ms, max_ms,
//   pass_medians_ms, outcomes, results, answers_sha256, bind_ms}
import { createHash } from "node:crypto";
const [root, workspace, versionArg, principal, marker, questionsArg, passesArg, label] = process.argv.slice(2);
const S = "/data/tsw/tmp/h435-fFtx8a";
const version = Number(versionArg);
const questions = Number(questionsArg);
const passes = Number(passesArg);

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
const median = (xs: number[]) => {
    const s = [...xs].sort((a, b) => a - b);
    return s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
};
const round = (x: number) => Math.round(x * 1000) / 1000;

const b0 = performance.now();
const bound = await ask("b-1", { bind: { request_id: "b-1", versions: [version], workspace, principal, host_session: `s-${label}`, sources: ["memory"], operations: ["find", "read"] } });
const bindMs = performance.now() - b0;
if (!bound.handle) {
    console.log(JSON.stringify({ label, root, workspace, version, principal, bind_failed: bound }));
    child.stdin.end();
    process.exit(1);
}
const handle = bound.handle;
const times: number[][] = Array.from({ length: questions }, () => []);
const outcomes: Record<string, number> = {};
let results = 0;
const hash = createHash("sha256");
for (let pass = 0; pass < passes; pass += 1) {
    for (let q = 0; q < questions; q += 1) {
        const term = `u${marker}${String(q * 3 + 1).padStart(7, "0")}`;
        const id = `f-${pass}-${q}`;
        const t0 = performance.now();
        const answer = await ask(id, { find: { request_id: id, handle, query: term, sources: ["memory"], limit: 8, deadline_ms: 5000 } });
        times[q].push(performance.now() - t0);
        if (pass === 0) {
            const outcome = String(answer.refusal?.reason ?? answer.sources?.[0]?.outcome ?? "none");
            outcomes[outcome] = (outcomes[outcome] ?? 0) + 1;
            const rows = (answer.results ?? []).map((r: any) => [r.key ?? r.object_id, r.revision, r.label ?? null]);
            results += rows.length;
            hash.update(JSON.stringify([term, outcome, rows]) + "\n");
        }
    }
}
child.stdin.end();
await child.exited;
const perQuestion = times.map(median);
const sorted = [...perQuestion].sort((a, b) => a - b);
const passMedians = Array.from({ length: passes }, (_, p) => round(median(times.map((t) => t[p]))));
console.log(
    JSON.stringify({
        label, root, workspace, version, principal, questions,
        median_ms: round(median(perQuestion)),
        p95_ms: round(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * 0.95))]),
        min_ms: round(sorted[0]),
        max_ms: round(sorted[sorted.length - 1]),
        pass_medians_ms: passMedians,
        outcomes, results,
        answers_sha256: hash.digest("hex"),
        bind_ms: round(bindMs),
    }),
);
