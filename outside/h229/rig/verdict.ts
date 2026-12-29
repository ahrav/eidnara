// One line a cell: what each capability did. bun verdict.ts
import { existsSync, readFileSync, readdirSync } from "node:fs";
const S = "/data/tsw/tmp/h229.nEBdg8";
const cells = readdirSync(`${S}/out`).filter((f) => /^(pi|oc)-.*\.json$/.test(f) && !/run1/.test(f)).map((f) => f.replace(/\.json$/, "")).sort();
const find = (steps: any[], re: RegExp): any => steps.find((s) => re.test(s.step));
console.log("cell | tools given | write | search S1 | capture asked/named | list after passing | revise | list after correction | S2 block | S2 search agent | S2 search captured | fold turn | summarizer calls | refused too long | notices");
for (const cell of cells) {
    const r = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8"));
    const st = r.steps as any[];
    const hello = find(st, /S1 hello|S2 first/);
    const tools = hello?.modelWasSent?.[0]?.eidnaraTools?.map((t: string) => t.replace("eidnara_", "")).join(",") ?? "";
    const w = find(st, /S1 memory write: the agent stores/);
    const write = !w ? "" : /"outcome":"applied"/.test(w.answered) ? "applied" : /NO SUCH TOOL/.test(w.answered) ? "no tool" : /Error: ([^.]*)/.exec(w.answered)?.[0]?.slice(0, 50) ?? w.answered.slice(0, 40);
    const s1 = find(st, /S1 tool access/);
    const search1 = !s1 ? "" : /NO SUCH TOOL/.test(s1.answered) ? "no tool" : /Error/.test(s1.answered) ? "Error" : `found[${s1.answerHas}]`;
    const c1 = find(st, /S1 wait: was the sentence/);
    const l1 = find(st, /list \(after the sentence/);
    const rv = find(st, /agent corrects/);
    const revise = !rv ? "" : /"outcome":"applied"/.test(rv.answered) ? "applied" : /NO SUCH TOOL/.test(rv.answered) ? "no tool" : "Error";
    const l2 = find(st, /list \(after the correction/);
    const b = find(st, /S2 first/);
    const sa = find(st, /S2 tool access: search for the agent/);
    const sc = find(st, /S2 tool access: search for the captured/);
    const fold = r.fold;
    const sums = fold ? fold.turns.reduce((n: number, t: any) => n + t.summarizerCalls.length, 0) : "";
    const refused = fold ? fold.turns.filter((t: any) => t.otherCalls.some((c: string) => /refused-too-long/.test(c))).length : "";
    const notices = new Set<string>();
    for (const s of st) for (const t of [...(s.toldUnasked ?? []), ...(s.toldAtOpen ?? [])]) if (!/^\[setStatus\]/.test(t) && !/was answered, but its text/.test(t)) notices.add(String(t).slice(0, 90));
    if (fold) for (const t of fold.turns) for (const n of t.toldUnasked ?? []) notices.add(String(n).slice(0, 90));
    console.log([cell, tools, write, search1, c1 ? `${c1.extractorAsked}/${c1.extractorNamedAMemory}` : "", l1 ? `[${l1.saidHas}]` : "", revise, l2 ? `[${l2.saidHas}]` : "", b ? `[${b.modelWasSent?.[0]?.blockHas}]` : "", sa ? (/NO SUCH/.test(sa.answered) ? "no tool" : /Error/.test(sa.answered) ? "Error" : `[${sa.answerHas}]`) : "", sc ? (/NO SUCH/.test(sc.answered) ? "no tool" : /Error/.test(sc.answered) ? "Error" : `[${sc.answerHas}]`) : "", fold ? fold.foldedAtTurn : "", sums, refused, [...notices].join(" ## ")].join(" | "));
}
