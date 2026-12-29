// Reads every cell's record and prints the table rows: bun table.ts [cell...]
import { readdirSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h225.36SFUh";
const wanted = process.argv.slice(2);
const files = readdirSync(`${S}/out`).filter((f) => f.endsWith(".json")).sort();
interface Req { at: string; reply?: string; block: string | null; blockHas: string; toolAnswer: string | null; toolHas: string }
interface Step { step: string; who?: string; harness?: string; place?: string; at: string; typed?: string; answer?: string; answer1?: string; answer2?: string; extractorAsked?: boolean; extractor?: string[]; list?: string; told?: string[]; requests?: Req[]; msOpenToFirstAnswer?: number; msOpen?: number; status?: string; said?: string; directory?: string; find?: string; reads?: string[]; has?: string; launchLog?: string; findStatus?: number | null; error?: string; refusedHosts?: string[]; pid?: string }
const listLines = (list: string | undefined): string =>
    (list ?? "")
        .split("\n")
        .map((l) => l.trim())
        .filter((l) => /^(block|search|stale|[a-z_ ]+): /.test(l) && !/^\"block\"/.test(l))
        .join(" ; ") || ((list ?? "").match(/\d+ memor(y|ies) of [^\n]*|No memor[^\n]*|FAILED[^\n]*|[^\n]*not[^\n]*/)?.[0] ?? (list ?? "").slice(0, 160));
const notices = (told: string[] | undefined): string[] => (told ?? []).filter((t) => !t.startsWith("[setStatus]") && !t.includes("## Eidnara Status") && !t.includes("## Eidnara Memory") && !t.includes("Eidnara Status: /eidnara-status was answered") && !t.includes("Eidnara Memory: /eidnara-memory-mark"));
/** One ask: what the first request held in its block, and what the search by the question's own words answered. */
function verdict(step: Step | undefined, want: "R" | "M"): string {
    if (!step) return "no such step";
    const reqs = step.requests ?? [];
    if (reqs.length === 0) return `no request reached the model (${(step.answer1 ?? "").slice(0, 120)})`;
    const first = reqs[0] as Req;
    const search = reqs.find((r) => r.toolAnswer !== null);
    const other = want === "R" ? "M" : "R";
    const block = first.blockHas.replace(/-/g, "");
    const tool = (search?.toolHas ?? "--").replace(/-/g, "");
    const name = (letters: string): string => (letters === "" ? "nothing" : letters === want ? (want === "R" ? "the decision" : "the correction alone") : letters === other ? (want === "R" ? "the correction" : "the old decision alone") : "both");
    const later = reqs.slice(1).map((r) => r.blockHas.replace(/-/g, "")).find((b) => b !== block);
    const kind = block.includes(want) ? "retrieved" : tool.includes(want) ? "retrieved with a guess (the agent searched with the question's words)" : "not retrieved";
    return `${kind} | block of the first request: ${name(block)}${later !== undefined ? `, of a later request: ${name(later)}` : ""} | search: ${search ? name(tool) : "not called"} | ${step.msOpenToFirstAnswer} ms from the harness's start to the first answer`;
}
for (const file of files) {
    const cell = JSON.parse(readFileSync(`${S}/out/${file}`, "utf8")) as { cell: string; place: string; direction: string; style: string; first: string; second: string; steps: Step[] };
    if (wanted.length && !wanted.includes(cell.cell)) continue;
    const by = (name: string): Step | undefined => cell.steps.find((s) => s.step === name || s.step.endsWith(name));
    const all = (name: string): Step[] => cell.steps.filter((s) => s.step.includes(name));
    console.log(`\n=== ${cell.cell}: place ${cell.place}, ${cell.direction}, ${cell.style}; first ${cell.first.replace(S, "$S")}; second ${cell.second.replace(S, "$S")}`);
    const s1 = by("s1 state");
    console.log(`s1 ${s1?.harness} ${s1?.at}: extractor asked ${s1?.extractorAsked}; list: ${listLines(s1?.list)}; notices: ${JSON.stringify(notices(s1?.told))}`);
    for (const g of all("-g1")) console.log(`tools before, ${g.directory?.replace(S, "$S")}: ${g.has} | find ${g.find?.slice(0, 260)} | status ${g.findStatus} ${/"outcome":"bound"/.test(g.launchLog ?? "") ? "" : g.launchLog?.slice(0, 300)}`);
    const kill = by("status behind the kill");
    if (kill) console.log(`kill: pid ${by("kill")?.pid}; status behind it: ${kill.said?.split("\n").slice(0, 3).join(" / ")}`);
    const stop1 = by("stop 1");
    if (stop1) console.log(`stop 1 ${stop1.at}: ${stop1.said?.split("\n")[0]} -> ${stop1.status?.split("\n")[0]}`);
    const s2 = by("-s2 ask");
    console.log(`s2 ask ${s2?.harness} ${s2?.at}: ${verdict(s2, "R")}; notices: ${JSON.stringify(notices(s2?.told))}`);
    const open = by("asks behind the kill");
    if (open) console.log(`s1's open session behind the kill: ${verdict({ ...open, answer1: open.answer } as Step, "R")}; answer ${open.answer?.slice(0, 200)}; notices: ${JSON.stringify(notices(open.told))}`);
    const c = by("s2 correct");
    console.log(`s2 correct ${c?.harness} ${c?.at}: extractor asked ${c?.extractorAsked}, replaces ${/"replaces"/.test((c?.extractor ?? []).join(""))}; list: ${listLines(c?.list)}; notices: ${JSON.stringify(notices(c?.told))}`);
    console.log(`doctor: ${by("doctor behind s2")?.said?.replace(/\n/g, " / ").slice(0, 400)}`);
    for (const g of all("-g2")) console.log(`tools behind, ${g.directory?.replace(S, "$S")}: ${g.has} | find ${g.find?.slice(0, 260)} | reads ${JSON.stringify(g.reads).slice(0, 300)}`);
    const s3 = by("-s3 ask");
    console.log(`s3 ask ${s3?.harness} ${s3?.at}: ${verdict(s3, "M")}; notices: ${JSON.stringify(notices(s3?.told))}`);
    console.log(`s3 list: ${listLines(by("s3 list")?.list)}`);
    const s4 = by("-s4 ask");
    if (s4) console.log(`s4 ask (first harness in the second checkout) ${s4.harness}: ${verdict(s4, "M")}`);
    for (const u of cell.steps.filter((s) => /-u[ab]-/.test(s.step) && s.step.endsWith("ask"))) console.log(`${u.who}, ${u.harness}: ${verdict(u, "M")}; notices: ${JSON.stringify(notices(u.told))}`);
    for (const u of cell.steps.filter((s) => /-u[ab]-/.test(s.step) && s.step.endsWith("list"))) console.log(`  ${u.step}: ${listLines(u.list)}`);
    const broke = by("THE WALK BROKE");
    if (broke) console.log(`BROKE: ${broke.error?.slice(0, 600)}`);
}
