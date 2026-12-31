// Outside seat h478: fills one workspace of a new data root with records through `write` and leaves its daemon up.
//
//   H478_SCRATCH=<scratch> bun seed.ts <root name> <records> [writers]
//
// Record i says where a made-up team keeps a thing; one in a hundred also holds the word `harbor`, and one in ten
// thousand the word `lighthouse`. Each rationale is one sentence of about 300 bytes.
import { bound, startDaemon } from "./rig";

const [name, count, writers = "4"] = process.argv.slice(2);
const total = Number(count);
const TEAMS = ["billing", "search", "ingest", "mobile", "ledger", "routing", "storage", "identity"];
const THINGS = ["runbooks", "dashboards", "fixtures", "schemas", "keys of the test rig", "release notes", "alerts"];
const PLACES = ["north", "south", "east", "west", "upper", "lower"];

export function summaryOf(at: number): string {
    const team = TEAMS[at % TEAMS.length];
    const thing = THINGS[(at >> 3) % THINGS.length];
    const place = PLACES[(at >> 6) % PLACES.length];
    let text = `note ${at}: the ${team} team keeps its ${thing} in the ${place} wing`;
    if (at % 100 === 0) text += " near the harbor";
    if (at % 10000 === 0) text += " under the lighthouse";
    return text;
}

export function rationaleOf(at: number): string {
    return (
        `Recorded while the ${TEAMS[at % TEAMS.length]} team moved; the earlier place was given up because the ` +
        `shelves there were shared with two other teams and the weekly review kept finding papers of one team among ` +
        `those of another, which cost the reviewers about an hour each time (entry ${at}).`
    );
}

if (import.meta.main) {
    const root = startDaemon(name);
    const began = performance.now();
    const share = Math.ceil(total / Number(writers));
    const run = async (writer: number) => {
        const gateway = await bound(root, "ws-cost", "p-1");
        for (let at = writer * share; at < Math.min(total, (writer + 1) * share); at++) {
            let put = await gateway.write({ put: { content: { category: "FACT", summary: summaryOf(at), rationale: rationaleOf(at) } } });
            for (let again = 0; put.answer.outcome !== "written" && again < 5; again++) {
                await new Promise((done) => setTimeout(done, 200));
                put = await gateway.write({ put: { content: { category: "FACT", summary: summaryOf(at), rationale: rationaleOf(at) } } });
            }
            if (put.answer.outcome !== "written") throw new Error(`put ${at}: ${JSON.stringify(put.answer)}`);
        }
        await gateway.close();
    };
    await Promise.all(Array.from({ length: Number(writers) }, (_, writer) => run(writer)));
    const seconds = (performance.now() - began) / 1000;
    console.log(`${name}: ${total} records in ${seconds.toFixed(1)} s (${(total / seconds).toFixed(0)} a second), root ${root}`);
}
