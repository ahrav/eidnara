// Outside seat h478: whether the word of a state outlives a restart. On a seeded root whose daemon runs, a host
// holds a result with its state, ends its gateway, and asks again on a new gateway; then the daemon is stopped and
// started, and it asks twice more on a new gateway.
//
//   H478_SCRATCH=<scratch> bun restart.ts <root name> <out.json>
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { bound, host as hostCommand, payloadDir, SCRATCH } from "./rig";
import { pairsOf, same } from "./held";

const [name, out] = process.argv.slice(2);
const root = join(SCRATCH, name);
const record: Record<string, unknown> = { root: name };
const ready = async () => {
    const gateway = await bound(root, "ws-cost", "p-1");
    for (let tries = 0; tries < 600; tries++) {
        const probe = await gateway.find("harbor", 1);
        if (probe.answer.sources[0].outcome !== "unavailable") break;
        await new Promise((done) => setTimeout(done, 200));
    }
    return gateway;
};
let gateway = await ready();
const first = await gateway.find("harbor", 10, { expected_state: "" });
const held = pairsOf(first);
let state: string = first.answer.state;
await gateway.close();
const ask = async (what: string) => {
    const asked = await gateway.find("harbor", 10, { expected_state: state });
    const unchanged = asked.answer.sources.every((report: any) => report.outcome === "unchanged");
    const said = unchanged ? "unchanged" : same(pairsOf(asked), held) ? "a whole answer, equal results" : "a whole answer, other results";
    if (typeof asked.answer.state === "string") state = asked.answer.state;
    record[what] = said;
    console.log(`${what.padEnd(64)} ${said}`);
};
gateway = await ready();
await ask("on a new gateway, the daemon as it was");
await gateway.close();
const stopped = hostCommand(root, ["stop"]);
const started = hostCommand(root, ["start", "--payload-dir", payloadDir()]);
record.restart = { stop: stopped.status, start: started.status };
gateway = await ready();
await ask("on a new gateway behind a stop and a start of the daemon");
await ask("once more");
await new Promise((done) => setTimeout(done, 15000));
await ask("behind a wait of 15 s");
await gateway.close();
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
