import { readFileSync } from "node:fs";
const jsonl = (f: string) => readFileSync(f, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
let arms = 0, agree = 0, outside = 0, other = 0, eid = 0, stopEq = 0, stopPlus: number[] = [];
const lags: Record<string, number[]> = {};
for (const run of process.argv.slice(2)) {
    const lay = JSON.parse(readFileSync(`${run}/lay.json`, "utf8")) as any[];
    for (const a of lay) {
        arms++;
        const m = (k: string) => a.meter[k] ?? { calls: 0, tokensIn: 0, tokensOut: 0 };
        const ok =
            a.harnessInTasks.calls === a.reported.harness.calls &&
            a.harnessInTasks.tokensIn === a.reported.harness.tokensIn &&
            a.harnessInTasks.tokensOut === a.reported.harness.tokensOut &&
            m("capture/task").calls === a.reported.product.calls &&
            m("capture/task").tokensIn === a.reported.product.tokensIn &&
            m("capture/task").tokensOut === a.reported.product.tokensOut &&
            m("agent/history").calls === a.reported.work.calls &&
            m("agent/history").tokensIn === a.reported.work.tokensIn &&
            m("capture/history").calls === a.reported.toldProductBehindHistory;
        if (ok) agree++; else console.log("DIFFERS", run, a.arm);
        outside += Object.keys(a.meter).filter((k) => k.endsWith("/outside")).length;
        other += m("other/all").calls;
        if (a.upkeep.daemon) {
            eid++;
            const d = a.upkeep.daemon.own_at_stop_begin_ms - a.upkeep.daemon.own_at_last_reading_ms;
            if (d === 0) stopEq++; else stopPlus.push(d);
        }
    }
    // how far behind a turn's end its capture request begins
    const marks = jsonl(`${run}/meter/marks.jsonl`);
    const reqs = jsonl(`${run}/meter/requests.jsonl`).filter((r) => (r.system ?? "").startsWith("Extract durable"));
    const ends = marks.filter((x) => x.ev === "prompt:end");
    const firsts = new Set<number>();
    let afterOpen = false;
    for (const x of marks) {
        if (x.ev === "openSession:end") afterOpen = true;
        if (x.ev === "prompt:end") { if (afterOpen) firsts.add(x.t); afterOpen = false; }
    }
    for (const r of reqs) {
        const arm = r.label.split("|")[0];
        const end = ends.filter((x) => x.arm === arm && x.t <= r.t0 + 1).at(-1);
        const begins = marks.filter((x) => x.ev === "prompt:begin" && x.arm === arm && x.t <= r.t0).at(-1);
        const inside = begins && end && begins.t > end.t; // the request began inside a prompt window
        const key = `${run.split("/").at(-1)![0]} ${inside ? "inside-prompt" : firsts.has(end?.t) ? "first-turn" : "later-turn"}`;
        (lags[key] ??= []).push(Math.round(r.t0 - (inside ? begins.t : end.t)));
    }
}
console.log({ arms, agree, outside, other, eid, stopEq, stopPlus });
for (const [k, v] of Object.entries(lags)) { v.sort((a, b) => a - b); console.log(k, "n", v.length, "min", v[0], "median", v[Math.floor(v.length / 2)], "max", v.at(-1)); }
