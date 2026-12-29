// Seat h258: the facts of each run, one line an act. bun matrix.ts <person> <tag> <n>
import { readFileSync } from "node:fs";
import { moveCorrection, moveMark, moveRule } from "/home/tsw/research/outside/rig/words";
const [person, tag, nArg] = process.argv.slice(2) as [string, string, string];
const S = "/data/tsw/tmp/h258.i2UgIP";
const n = Number(nArg);
const j = JSON.parse(readFileSync(`${S}/out/acts-${person}-${tag}.json`, "utf8"));
const step = (re: RegExp): any => j.steps.find((s: any) => re.test(s.step));
const check = step(/made-up words/);
const given: string[] = check?.rulesGiven ?? [];
const out: string[] = [];
const req = (s: any): string => (s?.modelWasSent ?? []).filter((r: any) => r.caller === "conversation").map((r: any) => `blk${r.marks?.block > 0 ? "+" : "0"} tools${(r.eidnaraTools ?? "").split(",").filter(Boolean).length} sum${r.marks?.summary}`).join(",");
for (const which of ["old", "new"] as const) {
    const L = `${tag}-${which}`;
    const opened = step(new RegExp(`^${L}: opened`));
    out.push(`${L} opened: ${opened ? "yes" : "NO"}; told at open ${(opened?.toldAtOpen ?? []).filter((t: string) => !/setStatus/.test(t)).length}; stderr ${JSON.stringify((opened?.stderrAtOpen ?? "").slice(0, 120))}`);
    const first = step(new RegExp(`^${L}: a typed message$`));
    out.push(`${L} typed: ${JSON.stringify((first?.answered ?? "").slice(0, 40))} ${req(first)}`);
    const rule = moveRule(n, which);
    const rw = /zarquon\d+/.exec(rule)?.[0] as string;
    const rs = j.steps[j.steps.indexOf(step(new RegExp(`^${L}: state a rule`))) + 1];
    out.push(`${L} rule ${rw}: extractor ${rs?.extractorNamed}/${rs?.of}; given later ${given.includes(rw)}`);
    const fix = moveCorrection(n, which);
    const fs2 = j.steps[j.steps.indexOf(step(new RegExp(`^${L}: correct one`))) + 1];
    out.push(`${L} correction ${fix.oldWord}->${fix.newWord}: extractor ${fs2?.extractorNamed}/${fs2?.of}; new given ${given.includes(fix.newWord)}; old given ${given.includes(fix.oldWord)}`);
    if (which === "old") {
        const fold = step(new RegExp(`^${L}: fold$`));
        const msgs = (fold?.turns ?? []).map((t: any) => t.requests?.[0]?.messages ?? 0);
        const sums = (fold?.turns ?? []).map((t: any) => t.requests?.[0]?.summaries ?? 0);
        out.push(`${L} fold: summarizer calls ${fold?.summarizerCalls}; messages per turn ${msgs.join(",")}; summaries ${sums.join(",")}; agent ${(fold?.summarizerAgents ?? []).map((a: string) => /(pi\/[\d.]+|opencode\/[\d.]+)/.exec(a)?.[1]).join(",")}; told ${(fold?.turns ?? []).flatMap((t: any) => t.toldUnasked ?? []).length}`);
        const c = step(/own compaction, once/);
        out.push(`${L} compaction: ${JSON.stringify((c?.said ?? "").slice(0, 110))}; sent ${(c?.modelWasSent ?? []).map((r: any) => `${r.caller}:${r.bytes}`).join(",")}; told ${JSON.stringify(c?.toldUnasked ?? [])}`);
        const b = step(/behind the compaction/);
        out.push(`${L} behind compaction: ${JSON.stringify((b?.answered ?? "").slice(0, 40))} ${req(b)}`);
        const td = step(/to-do list/);
        out.push(`${L} todo: ${JSON.stringify((td?.answered ?? "").slice(0, 60))} todo marks ${(td?.modelWasSent ?? []).map((r: any) => r.marks?.todo).join(",")}`);
    } else {
        const nt = step(new RegExp(`^${L}: a note`));
        out.push(`${L} note: ${JSON.stringify((nt?.answered ?? "").slice(0, 60))}`);
        const wt = step(/list waitword99/);
        out.push(`${L} waiting: ${JSON.stringify((wt?.said ?? "").replace(/\n/g, " ").slice(0, 200))}`);
    }
    const se = step(new RegExp(`^${L}: search`));
    out.push(`${L} search: ${JSON.stringify((se?.answered ?? "").replace(/\n/g, " ").slice(0, 150))}`);
    const mw = moveMark(n, which);
    const mk = step(new RegExp(`^${L}: /eidnara-memory-mark list ${mw} \\(behind`));
    const ap = step(new RegExp(`^${L}: /eidnara-memory-mark mark_stale`));
    out.push(`${L} mark ${mw}: applied ${JSON.stringify((ap?.said ?? "").replace(/\n/g, " ").slice(0, 60))}; behind: ${/stale, not in block/.test(mk?.said ?? "")}; given later ${given.includes(mw)}`);
    const st = step(new RegExp(`^${L}: /eidnara-status \\(end\\)`));
    out.push(`${L} status: ${JSON.stringify((st?.said ?? "").replace(/\n/g, " ").slice(0, 60))}`);
    const cl = step(new RegExp(`^${L}: closed`));
    out.push(`${L} closed: requests ${cl?.conversationRequests} noBlock ${cl?.withoutBlock} noTools ${cl?.withoutEidnaraTools} noTodo ${cl?.withoutTodowrite} noSummary ${cl?.withoutSummary}; calls ${JSON.stringify(cl?.allCalls)}; stderr ${JSON.stringify((cl?.stderrAtClose ?? "").slice(-150))}`);
}
const cc = step(new RegExp(`^${tag}-check: closed`));
out.push(`${tag}-check: rules given ${given.length}: ${given.join(" ")}; waiting ${check?.waiting}; requests ${cc?.conversationRequests} noBlock ${cc?.withoutBlock} noTools ${cc?.withoutEidnaraTools}`);
const errs = step(/extension_error|own log/);
out.push(`errors: ${JSON.stringify(errs?.count ?? errs?.said ?? "").slice(0, 200)}`);
for (const k of ["before: eidnara doctor", "behind: eidnara doctor"]) {
    const d = step(new RegExp(`^${k}`));
    out.push(`${k}: exit ${d?.exit}; ${(d?.said ?? "").split("\n").filter((l: string) => /Summary|FAIL|WARN|copy|closure|file by file|This is/.test(l)).map((l: string) => l.trim().slice(0, 230)).join(" | ")}`);
}
console.log(out.join("\n"));
