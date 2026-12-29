// The cells of the table, of the first day and of its repeat, side by side: bun compare.ts   (seat h252)
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const kind = (a: string): string => (/NO SUCH TOOL/.test(a) ? "no tool" : /"outcome":"applied"/.test(a) ? "applied" : /Saved session note/.test(a) ? "saved" : /Memory is disabled/.test(a) ? "refused" : /Found (\d+) result/.test(a) ? `found ${/Found (\d+) result/.exec(a)?.[1]}` : /No results found/.test(a) ? "none found" : /Noted\./.test(a) ? "no call" : "?");
function row(cell: string): Record<string, string> {
    const o = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8"));
    const st: any[] = o.steps;
    const t = (re: RegExp) => st.find((s) => s.turn !== undefined && re.test(s.step));
    const tools = [...new Set(st.filter((s) => s.turn !== undefined).flatMap((s) => s.modelWasSent?.at(-1)?.eidnaraTools ?? []))].sort().join(",");
    const blk = t(/next morning/)?.modelWasSent?.at(-1)?.block as string | undefined;
    const sc = o.store?.byWord ?? {};
    const where = (w: string) => [...new Set(Object.keys(sc[w] ?? {}).map((f) => (/store\.db/.test(f) ? "S" : /kernel\.sqlite/.test(f) ? "K" : "A")))].sort().join("");
    const status = (re: RegExp) => String([...st].reverse().find((s) => re.test(String(s.step)))?.said ?? "").split("\n").filter((l) => /\*\*Memory|Memories:|\*\*Compaction/.test(l)).join(" ").replace(/Memories: \d+(, \d+ by search alone)?/, (m) => m).slice(0, 400);
    return {
        tools,
        write1: kind(t(/tool write 1/).answered), write2: kind(t(/tool write 2/).answered), revise: kind(t(/correction by the tool/).answered), note: kind(t(/tool write 3/).answered),
        search1: kind(t(/search 1/).answered), search2: kind(t(/search 2/).answered),
        captureAny: String((o.callsByCaller.memory_capture ?? 0) > 0), summarizer: String(o.callsByCaller.history_summarizer ?? 0), foldAt: String(o.fold.foldedAtLongTurn),
        nextBlockRules: String(blk ? (blk.match(/User stated:/g) ?? []).length : 0),
        storeWhere: ["ostrava", "plovdiv", "zq17", "kestrelbox", "quillcheck", "brindlemoor", "tamarisk", "wolfsbane", "orlaith", "moonrake", "SUMMARY-H252"].map((w) => `${w}:${where(w) || "-"}`).join(" "),
        statusS2: status(/^S2 \/eidnara-status/),
        turns: String(o.turns),
    };
}
let same = 0, differ = 0;
for (const c of ["pi-ship", "oc-ship", "pi-w1", "oc-w1", "pi-w2", "oc-w2", "pi-w3", "oc-w3", "pi-w4", "oc-w4", "pi-w5", "oc-w5"]) {
    const a = row(c), b = row(`${c}-r2`);
    const diffs = Object.keys(a).filter((k) => a[k] !== b[k]);
    same += Object.keys(a).length - diffs.length;
    differ += diffs.length;
    console.log(`${c}: ${Object.keys(a).length - diffs.length} of ${Object.keys(a).length} entries alike${diffs.length ? `; differ: ${diffs.map((k) => `${k}: [${a[k]}] against [${b[k]}]`).join(" ;; ")}` : ""}`);
}
console.log(`entries alike ${same}, different ${differ}`);
