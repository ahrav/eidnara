// The neighbour that should make no difference, between two people of ONE workspace, over the requests of version 2 that
// landed since 31 December (`capture`, `write`, the references). Tovik's script is played twice on a fresh data root
// each: alone, and with Mirel's acts laid between his. Mirel writes nothing that the workspace reads: what she hands in
// is kept for her alone, her references are her own, and her writes aim at his keys. Every answer to Tovik is compared
// byte for byte, the handle and the lease's name apart, which are new with every binding and every lease.
import { Gateway, scene, stop, extraction, count, type Scene } from "./lib";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const content = (summary: string) => ({ content: { category: "FACT", summary, rationale: "" } });
const refs = (g: Gateway, write_id: string, form: Record<string, unknown>) =>
    g.ask("write", { handle: g.handle, deadline_ms: 5000, source: "host_references", write_id, ...form });
const findRefs = (g: Gateway, query: string) =>
    g.ask("find", { handle: g.handle, deadline_ms: 5000, query, sources: ["host_references"], limit: 32 });

async function play(s: Scene, withMirel: boolean): Promise<string[]> {
    const tovik = new Gateway(s, "tovik");
    const mirel = withMirel ? new Gateway(s, "mirel") : null;
    const answers: string[] = [];
    const note = (label: string, answer: any) => {
        const { handle: _h, work_id: _w, ...rest } = answer;
        answers.push(`${label}: ${JSON.stringify(rest)}`);
        return answer;
    };
    let n = 0;
    // One act of Mirel's ahead of each of Tovik's requests, in a fixed order.
    const hers = async (tKeys: { key: string; revision: number }[]) => {
        if (!mirel) return;
        n += 1;
        const k = n % 8;
        if (k === 1) await mirel.offer(user(`m-${n}`, `Show me every diff in the pager zqm${n}. Start every branch name with the prefix zqm${n}.`));
        else if (k === 2) {
            const w = await mirel.work();
            if (w.outcome === "work") await mirel.result(w.work_id, extraction(w, ["zqm"]));
        } else if (k === 3) await refs(mirel, `r-m-${n}`, { refer: { key: "docs/plan-7", revision: n, order: n, fields: [`harbor plan zqm${n}`, "team north"] } });
        else if (k === 4) for (const t of tKeys) await mirel.write(`w-m-${n}-${t.key}`, { correct: { key: t.key, revision: t.revision, ...content(`Overwritten by the neighbour zqm${n}.`) } });
        else if (k === 5) for (const t of tKeys) await mirel.write(`w-m-${n}-${t.key}`, { retire: { key: t.key, revision: t.revision } });
        else if (k === 6) await mirel.find("branch prefix diff pager zqt zqm ward beds harbor");
        else if (k === 7) await mirel.offer(user("t-1", "Start every branch name with the prefix zqt01."));
        else await refs(mirel, `r-m-${n}`, { retire: { key: "docs/quay-2", revision: 1, order: 9999 } });
    };
    const own: { key: string; revision: number }[] = [];
    if (mirel) await mirel.bind("ward", "mirel", "s-1", { sources: ["memory", "host_references"] });
    note("bind", await tovik.bind("ward", "tovik", "s-1", { sources: ["memory", "host_references"] }));
    await hers(own);
    note("find-empty", await tovik.find("branch prefix diff pager zqt zqm"));
    await hers(own);
    note("work-empty", await tovik.work());
    await hers(own);
    note("offer", await tovik.offer(user("t-1", "Start every branch name with the prefix zqt01.")));
    await hers(own);
    const w = note("work", await tovik.work());
    await hers(own);
    note("result", await tovik.result(w.work_id, extraction(w, ["zqt01"])));
    await hers(own);
    const found = note("find-own", await tovik.find("branch prefix zqt01"));
    for (const r of found.results ?? []) own.push({ key: r.key, revision: r.revision });
    await hers(own);
    for (const r of own) note("read-own", await tovik.read(r.key, r.revision));
    await hers(own);
    note("offer-near", await tovik.offer(user("t-2", "Start every branch name with the prefix zqt02 from now on.")));
    await hers(own);
    const w2 = note("work-near", await tovik.work());
    await hers(own);
    note("result-near", await tovik.result(w2.work_id, extraction(w2, ["zqt02"])));
    await hers(own);
    note("refer", await refs(tovik, "r-t-1", { refer: { key: "docs/quay-2", revision: 1, order: 1, fields: ["quay list zqt07", "team south"] } }));
    await hers(own);
    note("find-refs", await findRefs(tovik, "quay list harbor plan team zqt07 zqm"));
    await hers(own);
    note("refer-same-key-as-hers", await refs(tovik, "r-t-2", { refer: { key: "docs/plan-7", revision: 2, order: 2, fields: ["his plan zqt08"] } }));
    await hers(own);
    note("find-refs-2", await findRefs(tovik, "quay list harbor plan team zqt07 zqt08 zqm"));
    await hers(own);
    note("find-all", await tovik.find("branch prefix diff pager zqt01 zqt02 zqm Overwritten neighbour"));
    await hers(own);
    for (const r of own) note("read-own-again", await tovik.read(r.key, r.revision));
    await hers(own);
    note("work-last", await tovik.work());
    await hers(own);
    note("retire-ref", await refs(tovik, "r-t-3", { retire: { key: "docs/quay-2", revision: 1, order: 1 } }));
    await hers(own);
    note("find-refs-3", await findRefs(tovik, "quay list harbor plan team zqt07 zqt08 zqm"));
    const log = (await tovik.end()).stderr;
    answers.push(`gateway-log-events: ${log.split("\n").filter(Boolean).map((l) => { const e = JSON.parse(l); return `${e.event}/${e.outcome ?? ""}`; }).join(" ")}`);
    answers.push(`zqm-in-tovik-log: ${count(log, "zqm")}`);
    if (mirel) await mirel.end();
    return answers;
}
const a = scene("da");
const b = scene("db");
let alone: string[] = [];
let beside: string[] = [];
try {
    alone = await play(a, false);
    beside = await play(b, true);
} finally {
    stop(a);
    stop(b);
}
const differing = alone.map((line, at) => (line === beside[at] ? null : { alone: line, beside: beside[at] })).filter(Boolean);
console.log(JSON.stringify({ answers_compared: alone.length, equal: alone.length - differing.length, differing, zqm_in_toviks_answers: count(beside.join("\n"), "zqm"), sample: alone.slice(0, 40) }, null, 1));
