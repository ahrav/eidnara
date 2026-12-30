// Drawn stores against one sort: for each seed a handful of records is drawn into the six scopes (a person's own
// records in the project and in the team's workspace among them), each with one or both of two words of the seed, and
// written one behind another. Finds for each word and for both, at six limits, with the sources in the narrow order and
// in a drawn one, are held against a reference sort of the records that the person may see:
//   tip:      more terms, then the newer commit;
//   place:    more terms, then the place of the source in the request, then the newer commit;
//   ownfirst: more terms, then the place of the source, then the person's own ahead of the workspace's, then the commit.
//   turns:    more terms, then the turn (the newest of each source ahead of the second newest of any), then the place;
//   turnsown: the same with each source in two places, the person's own records and the workspace's.
// Usage: H366_BUILD=<build> [H366_OWN_FIRST=1] [H366_TURNS=1] bun drawn.ts <data-root-name> <tip|place|ownfirst|turns|turnsown> <seeds>
import { BUILD, Gateway, put, seed, startDaemon, stopDaemon } from "./lib";

const [root, model, seedsText] = process.argv.slice(2);
const seeds = Number(seedsText);
const aliases = ["task", "team", "shared", "org"];
const narrow = ["memory", ...aliases];
// A drawn place: the workspace, the source that reaches it, and whether the record is the person's own.
const PLACES: [string, string, boolean][] = [
    ["proj", "memory", true],
    ["proj", "memory", false],
    ["ws-task", "task", false],
    ["ws-team", "team", true],
    ["ws-team", "team", false],
    ["ws-shared", "shared", false],
    ["ws-org", "org", false],
];
const LIMITS = [1, 2, 3, 5, 8, 32];
function mulberry(state: number) {
    return () => {
        state = (state + 0x6d2b79f5) | 0;
        let t = Math.imul(state ^ (state >>> 15), 1 | state);
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}
interface Drawn {
    key: string;
    source: string;
    own: boolean;
    terms: Set<string>;
    seq: number;
}

await startDaemon(root);
const reach = aliases.map((source) => ({ source, workspace: `ws-${source}` }));
const aun = await Gateway.bound(root, "proj", "aun", narrow, reach);
let [seq, finds, differing, records] = [0, 0, 0, 0];
const shown: string[] = [];
for (let s = 1; s <= seeds; s++) {
    const random = mulberry(s);
    const [a, b] = [`dq${s}xa`, `dq${s}xb`];
    const drawn: Drawn[] = [];
    const count = 4 + Math.floor(random() * 10);
    for (let i = 0; i < count; i++) {
        const [workspace, source, own] = PLACES[Math.floor(random() * PLACES.length)];
        const held = [[a], [b], [a, b]][Math.floor(random() * 3)];
        const pair = await seed(root, put(workspace, `dq${s}-${i}`, `${held.join(" ")} note ${i}`, own ? "aun" : undefined));
        drawn.push({ key: pair.object_id, source, own, terms: new Set(held), seq: ++seq });
    }
    records += count;
    const shuffled = [...narrow].sort(() => random() - 0.5);
    for (const sources of [narrow, shuffled]) {
        for (const query of [[a], [b], [a, b]]) {
            const matched = (record: Drawn) => query.filter((term) => record.terms.has(term)).length;
            const place = (record: Drawn) => (model === "tip" ? 0 : sources.indexOf(record.source));
            const tier = (record: Drawn) =>
                (model === "ownfirst" || model === "turnsown") && !record.own ? 1 : 0;
            // The turn of a record: how many newer records of its place hold as many of the query's terms.
            const turn = (record: Drawn) =>
                model === "turns" || model === "turnsown"
                    ? drawn.filter(
                          (other) =>
                              matched(other) === matched(record) &&
                              place(other) === place(record) &&
                              tier(other) === tier(record) &&
                              other.seq > record.seq,
                      ).length
                    : 0;
            const ranked = drawn
                .filter((record) => matched(record) > 0)
                .sort(
                    (x, y) =>
                        matched(y) - matched(x) ||
                        turn(x) - turn(y) ||
                        place(x) - place(y) ||
                        tier(x) - tier(y) ||
                        y.seq - x.seq,
                );
            for (const limit of LIMITS) {
                const expected = ranked.slice(0, limit).map((record) => `${record.source}:${record.key}`);
                const { answer } = await aun.find(query.join(" "), sources, limit);
                const got = (answer.results ?? []).map((result: any) => `${result.source}:${result.key}`);
                const complete = (answer.sources ?? []).every((report: any) => report.outcome === "complete");
                finds += 1;
                if (!complete || got.join(" ") !== expected.join(" ")) {
                    differing += 1;
                    if (shown.length < 5) {
                        shown.push(`seed ${s}, sources ${sources.join(",")}, query ${query.join(" ")}, limit ${limit}: expected ${expected.join(" ")}; got ${got.join(" ")}; every source complete: ${complete}`);
                    }
                }
            }
        }
    }
}
console.log(`build ${BUILD}${process.env.H366_OWN_FIRST ? ", own first" : ""}${process.env.H366_TURNS ? ", by turns" : ""}, reference ${model}: ${seeds} seeds, ${records} records, ${finds} Finds; answers that differ from the reference or hold a source that is not complete: ${differing}`);
for (const line of shown) console.log(line);
console.log(`gateway exit ${await aun.close()}`);
await stopDaemon(root, true);
