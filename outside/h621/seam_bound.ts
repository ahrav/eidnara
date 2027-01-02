// "The count of the other's acts in a value that an answer carries": the scan bound of a Find. The contract says: "the
// scan bound counts only records the binding may see". Mirel's gateway runs with `--scan-bound`; she holds three records
// of her own, and Tovik holds N records that are kept for him alone in the same workspace. What her Find reports for
// each N and each bound: `complete`, or `partial` with a gap.
import { Gateway, scene, stop, extraction } from "./lib";

const rows: unknown[] = [];
for (const hisCount of [0, 40]) {
    const s = scene(`sb${hisCount}`);
    try {
        const setup = new Gateway(s, "mirel0");
        await setup.bind("ward", "mirel", "s-1");
        for (let i = 0; i < 3; i += 1) {
            await setup.offer([{ id: `m-${i}`, by: "user", text: `Keep the harbour rule zqm number ${i} as it stands.` }]);
            const w = await setup.work();
            await setup.result(w.work_id, extraction(w, ["zqm"]));
        }
        await setup.end();
        const tovik = new Gateway(s, "tovik");
        await tovik.bind("ward", "tovik", "s-1");
        for (let at = 0; at < hisCount; at += 8) {
            const parts = [];
            for (let i = at; i < Math.min(hisCount, at + 8); i += 1) parts.push({ id: `t-${i}`, by: "user", text: `Keep the harbour rule zqt number ${i} as it stands.` });
            await tovik.offer(parts);
            let w = await tovik.work();
            while (w.outcome === "work") {
                await tovik.result(w.work_id, extraction(w, ["zqt"]));
                w = await tovik.work();
            }
        }
        const hisFound = (await tovik.find("harbour rule zqt", 32)).results.length;
        await tovik.end();
        for (const bound of [2, 3, 4, 8, 16, 64]) {
            const mirel = new Gateway(s, `mirel-b${bound}`, ["--scan-bound", String(bound)]);
            await mirel.bind("ward", "mirel", "s-1");
            const found = await mirel.find("harbour rule", 32);
            rows.push({ records_kept_for_tovik: hisCount, tovik_finds_of_his: hisFound, scan_bound: bound, mirel_results: found.results?.length, mirel_sources: found.sources });
            await mirel.end();
        }
    } finally {
        stop(s);
    }
}
console.log(JSON.stringify(rows));
