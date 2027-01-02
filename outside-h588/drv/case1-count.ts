// Counts, for case 1, the results of each source in the mixed Find ahead of the `end`, on both binaries.
import { Gw } from "./gw";
import { bindLine, reachLine, handleOf, findLine, endLine } from "./wire";
const root = "/data/tsw/tmp/h588.M4aabc/d1";
for (const [label, bin] of [["tip", undefined], ["prototype", "/data/tsw/tmp/h588.M4aabc/bin/eidnara-host-final"]] as const) {
    const gw = new Gw(root, { tag: "case1", bin });
    const h = handleOf(await gw.ask(bindLine({ workspace: "ws-arch", principal: "bob", sources: ["memory", "team", "shop"], operations: ["find", "read", "reach", "end"] })));
    await gw.ask(reachLine(h, { team: "ws-big", shop: "ws-team" }));
    const have = gw.answers.length;
    const w = gw.send([findLine(h, "zorvath", ["team"], "in-work"), findLine(h, "zorvath", ["memory", "team", "shop"], "mixed-ahead"), endLine(h, "team", "end-team")]);
    await gw.until(have + 3);
    const mixed = gw.answers[have + 1];
    const by: Record<string, number> = {};
    for (const r of mixed.json.results) by[r.source] = (by[r.source] ?? 0) + 1;
    console.log(label, JSON.stringify(by), JSON.stringify(mixed.json.sources), "mixed at", (mixed.at - w.before).toFixed(1), "ended at", (gw.answers[have + 2].at - w.before).toFixed(1), "bytes", mixed.line.length);
    gw.closeInput();
    await gw.exit();
}
