// Outside seat h478: a Find over two sources of memory, Bind's own and an alias that a `reach` maps to a second
// workspace, with the state it expects. Behind a put in the alias's workspace, in a third workspace and in Bind's
// own, the host sends the Find again.
//
//   H478_SCRATCH=<scratch> bun reach.ts <out.json> [writes]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, Gateway, startedDaemon } from "./rig";

const writes = Number(process.argv[3] ?? "5");
const root = await startedDaemon("c-reach");
const out: Record<string, unknown> = { writes };
try {
    const own = await bound(root, "ws-r1", "p-1");
    const team = await bound(root, "ws-r2", "p-1");
    const third = await bound(root, "ws-r3", "p-1");
    await own.put("the harbor opens at six");
    await team.put("the harbor of the team's workspace closes at ten");
    await third.put("the harbor of a third workspace");
    // The daemon's own commits behind the setup land ahead of the host's Find.
    await new Promise((done) => setTimeout(done, 12000));
    const host = new Gateway(root);
    await host.bind("ws-r1", "p-1", ["find", "read", "reach"], { sources: ["memory", "team"] });
    const reached = await host.call("reach", { handle: host.handle, sources: [{ source: "team", workspace: "ws-r2" }] });
    out.reach = reached.answer;
    const find = (more: Record<string, unknown>) =>
        host.call("find", { handle: host.handle, query: "harbor", sources: ["memory", "team"], limit: 4, deadline_ms: 5000, ...more });
    const first = await find({ expected_state: "" });
    out.first = first.answer;
    let held = (first.answer.results as any[]).map(({ source, key, revision }) => `${source}:${key}@${revision}`);
    let state: string = first.answer.state;
    console.log(`the reach: ${JSON.stringify(reached.answer)}; the first Find: ${first.answer.results.length} results of ${JSON.stringify(first.answer.sources)}`);
    const count = async (name: string, writer: Gateway) => {
        const tally = { unchanged: 0, whole_equal: 0, whole_other: 0 };
        for (let at = 0; at < writes; at++) {
            await writer.put(`the harbor log of ${name}, entry ${at}`);
            const answer = (await find({ expected_state: state })).answer;
            const unchanged = answer.sources.every((report: any) => report.outcome === "unchanged");
            const now = unchanged ? held : (answer.results as any[]).map(({ source, key, revision }) => `${source}:${key}@${revision}`);
            if (unchanged) tally.unchanged++;
            else if (now.join(" ") === held.join(" ")) tally.whole_equal++;
            else tally.whole_other++;
            held = now;
            state = answer.state;
        }
        out[name] = tally;
        console.log(`a put in ${name.padEnd(28)} unchanged ${tally.unchanged}/${writes} | a whole answer, equal results ${tally.whole_equal}/${writes} | a whole answer, other results ${tally.whole_other}/${writes}`);
    };
    await count("a third workspace", third);
    await count("the alias's workspace", team);
    await count("Bind's own workspace", own);
    for (const gateway of [own, team, third, host]) await gateway.close();
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "reach.json", JSON.stringify(out, null, 1) + "\n");
