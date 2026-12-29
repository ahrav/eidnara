// The runs beside the day and their repeats, side by side: bun compare2.ts   (seat h252)
import { readFileSync, existsSync } from "node:fs";
const S = "/data/tsw/tmp/h252.y1G6YZ";
const load = (n: string): any => (existsSync(`${S}/out/${n}.json`) ? JSON.parse(readFileSync(`${S}/out/${n}.json`, "utf8")) : undefined);
const kind = (a: string): string => (/NO SUCH TOOL/.test(a) ? "no tool" : /"outcome":"applied"/.test(a) ? "applied" : /rests on the user's own statement/.test(a) ? "refused: rests on the user's statement" : /Memory is disabled/.test(a) ? "refused: memory off" : /Found (\d+) result/.test(a) ? `found ${/Found (\d+) result/.exec(a)?.[1]}${/Constraint \(/.test(a) ? " +constraint" : ""}` : /No results found/.test(a) ? `none found${/Constraint \(/.test(a) ? " +constraint in summaries" : ""}` : /Noted\./.test(a) ? "no call" : "?");
function facts(name: string): Record<string, string> {
    const o = load(name);
    if (!o) return { missing: "yes" };
    const st: any[] = o.steps;
    const reqs = st.flatMap((s) => (s.modelWasSent ?? []).map((r: any) => ({ step: s.step, session: s.session, ...r })));
    const f: Record<string, string> = {};
    if (/-[tu][024]/.test(name)) {
        const behind = reqs.filter((r) => r.summaryInRequest);
        f.behind = String(behind.length);
        f.withRule = String(behind.filter((r) => String(r.requestHas).includes("quillcheck")).length);
        f.asked = kind(String(st.find((s) => /asks for the rule/.test(s.step))?.answered));
    } else if (/-[pq][24]/.test(name)) {
        const lists = st.filter((s) => /memory-mark list/.test(String(s.step)));
        f.lists = lists.map((s) => `${s.session}:${(String(s.said).match(/block: User stated/g) ?? []).length}`).join(" ");
        f.waits = st.filter((s) => /eidnara-status/.test(String(s.step))).map((s) => `${s.session}:${/(\d+) (earlier )?messages? (wait|are still stored)/.exec(String(s.said))?.[1] ?? "-"}`).join(" ");
        f.lastBlock = String(reqs.at(-1)?.blockHas);
        f.extractorNamed = st.filter((s) => s.session).flatMap((s) => (s.ownCalls ?? []).filter((c: any) => c.caller === "memory_capture" && c.replyHas).map((c: any) => `${s.session}:${c.replyHas}`)).filter((v, i, a) => a.indexOf(v) === i).join(" ");
    } else {
        f.revise = kind(String(st.find((s) => /explicit road on yesterday/.test(String(s.step)))?.answered));
        f.correctionCaptureCalls = String((st.find((s) => /typed correction/.test(String(s.step)))?.ownCalls ?? []).filter((c: any) => c.caller === "memory_capture").length);
        f.laterBlock = String(reqs.filter((r) => r.session === "b").at(0)?.blockHas);
        f.laterSearch = String(st.find((s) => s.session === "b" && /question/.test(String(s.step)))?.modelWasSent?.at(-1)?.toolHas);
        const mark = st.filter((s) => /mark_stale/.test(String(s.step))).map((s) => (/Applied/.test(String(s.said)) ? "applied" : /Confirmation Needed|\[confirm\]/.test(String(s.said)) ? "asks" : String(s.said).length === 0 ? "(no text)" : "?")).join(",");
        if (mark) f.mark = mark;
    }
    return f;
}
let same = 0, differ = 0;
for (const n of ["pi-t0", "oc-t0", "pi-t2", "oc-t2", "pi-t4", "oc-t4", "pi-u2", "oc-u2", "pi-p2", "oc-p2", "pi-p4", "oc-p4", "pi-q2", "oc-q2", "pi-q4", "oc-q4", "pi-x2-day2", "oc-x2-day2", "pi-x2-c", "oc-x2-c"]) {
    const a = facts(n), b = facts(n.replace(/^((pi|oc)-\w+?)(-day2|-c)?$/, (_m, c, _h, suf) => `${c}-r2${suf ?? ""}`));
    const keys = Object.keys(a);
    const diffs = keys.filter((k) => a[k] !== b[k]);
    same += keys.length - diffs.length; differ += diffs.length;
    console.log(`${n}: ${JSON.stringify(a)}${diffs.length ? ` DIFFERS in the repeat: ${diffs.map((k) => `${k}=[${b[k]}]`).join("; ")}` : " (repeat alike)"}`);
}
console.log(`entries alike ${same}, different ${differ}`);
