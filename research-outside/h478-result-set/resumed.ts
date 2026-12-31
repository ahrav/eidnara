// Outside seat h478: the client rule "For a task that will start again" with the state in it, as a host's two
// halves on two gateways, beside the rule as it stands. The first half finds, reads the first result and saves its
// pair, the query and the state. A record that matches the saved query is then put. The second half, on a new
// gateway, goes on by the rule as it stands (a Read of the saved pair; a new Find only behind `missing` or
// `outdated`) and by the rule with the state (the Find with the saved state first; behind `unchanged` the Read of
// the saved pair, and behind a whole answer the Read of its first result).
//
//   H478_SCRATCH=<scratch> bun resumed.ts <out.json>
import { writeFileSync } from "node:fs";
import { bound, endDaemon, startedDaemon } from "./rig";

const QUERY = "harbor opens";
const root = await startedDaemon("c-resumed");
const record: Record<string, unknown> = {};
try {
    const writer = await bound(root, "ws-task", "p-1");
    await writer.put("the harbor opens at six");
    // The daemon's own commits behind the put land ahead of the task's Find.
    await new Promise((done) => setTimeout(done, 12000));
    for (const between of ["nothing", "a put that matches the saved query"] as const) {
        const first = await bound(root, "ws-task", "p-1");
        const found = await first.find(QUERY, 1, { expected_state: "" });
        const { key, revision } = found.answer.results[0];
        const saved = { source: "memory", key, revision, query: QUERY, state: found.answer.state as string };
        await first.close();
        if (between !== "nothing") {
            await writer.put("the harbor opens at nine from January; the opening at six has ended");
        }
        const second = await bound(root, "ws-task", "p-1");
        // The rule as it stands.
        const read = await second.read(saved.key, saved.revision);
        const asItStands = read.answer.outcome === "content" ? read.answer.content.summary : `(${read.answer.outcome})`;
        // The rule with the state.
        const asked = await second.find(saved.query, 1, { expected_state: saved.state });
        const unchanged = asked.answer.sources.every((report: any) => report.outcome === "unchanged");
        const pair = unchanged ? saved : asked.answer.results[0];
        const used = await second.read(pair.key, pair.revision);
        const withTheState = used.answer.outcome === "content" ? used.answer.content.summary : `(${used.answer.outcome})`;
        await second.close();
        record[between] = { as_it_stands: asItStands, the_find_with_the_saved_state: unchanged ? "unchanged" : "a whole answer", with_the_state: withTheState };
        console.log(`between the halves, ${between}:`);
        console.log(`  the rule as it stands goes on with: ${JSON.stringify(asItStands)}`);
        console.log(`  the Find with the saved state: ${unchanged ? "unchanged" : "a whole answer"}; the rule with the state goes on with: ${JSON.stringify(withTheState)}`);
    }
    await writer.close();
} finally {
    endDaemon(root);
}
writeFileSync(process.argv[2] ?? "resumed.json", JSON.stringify(record, null, 1) + "\n");
