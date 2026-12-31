// Outside seat h478: generated histories between a Find and the use of its result. Each history has a workspace of
// its own with six records, a host that holds the Find's result with the word of its state, and one to three
// changes drawn from a seeded generator, a put in a neighbour workspace among them. Behind the changes stand, side by
// side: the refresh by the client rules (a Read of each held pair), a new Find, and the Find that names the state
// it expects.
//
//   H478_SCRATCH=<scratch> bun histories.ts <out.json> [histories] [seed]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, startedDaemon, type Gateway } from "./rig";
import { pairsOf, refresh, same, type Pair } from "./held";

const histories = Number(process.argv[3] ?? "300");
let seed = Number(process.argv[4] ?? "478");
const draw = () => {
    // mulberry32
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = <T>(items: T[]): T => items[Math.floor(draw() * items.length)];

const QUERY = "harbor";
const KINDS = [
    "put matching",
    "put matching, other principal",
    "put not matching",
    "correct held, still matching",
    "correct held, no longer matching",
    "correct matching below the cut",
    "correct into matching",
    "retire held",
    "retire matching below the cut",
    "retire not matching",
    "put in a neighbour workspace",
] as const;
type Kind = (typeof KINDS)[number];

const root = await startedDaemon("c-histories");
const lines: unknown[] = [];
const tally = {
    histories,
    new_find_equal_to_held: 0,
    new_find_differs: 0,
    reads_told: 0,
    reads_silent_and_new_find_differs: 0,
    reads_told_and_rule_ends_other_than_new_find: 0,
    expected_unchanged: 0,
    expected_unchanged_and_new_find_differs: 0,
    expected_whole_and_other_than_new_find: 0,
    expected_whole_and_new_find_equal_to_held: 0,
    of_those_with_neighbour_puts_alone: 0,
    skipped_changes: 0,
};
try {
    for (let at = 0; at < histories; at++) {
        const workspace = `ws-h${at}`;
        const writer = await bound(root, workspace, "p-1");
        const other = await bound(root, workspace, "p-2");
        const host = await bound(root, workspace, "p-1");
        const neighbour = await bound(root, `ws-n${at}`, "p-9");
        // The records by name: their pair, and whether their text holds the query's term.
        const records = new Map<string, Pair & { matches: boolean; live: boolean }>();
        const put = async (name: string, summary: string, by: Gateway = writer) => {
            const written = await by.put(summary);
            if (written.answer.outcome !== "written") throw new Error(`${at} put: ${JSON.stringify(written.answer)}`);
            records.set(name, { key: written.answer.key, revision: written.answer.revision, matches: summary.includes(QUERY), live: true });
        };
        await put("N1", "the lighthouse keeper logs the tide");
        await put("M1", "harbor fees are paid monthly");
        await put("M2", "the harbor master is Ilse");
        await put("M3", "ferries leave the harbor hourly");
        await put("M4", "the harbor opens at six");
        await put("N2", "the pier lamp is green");
        const limit = pick([1, 2, 3]);
        const found = await host.find(QUERY, limit, { expected_state: "" });
        const held = pairsOf(found);
        const state: string = found.answer.state;
        const isHeld = (name: string) => held.some((pair) => pair.key === records.get(name)!.key);
        const names = () => [...records].filter(([, record]) => record.live).map(([name]) => name);
        const done: Kind[] = [];
        const changes = 1 + Math.floor(draw() * 3);
        for (let change = 0; change < changes; change++) {
            const kind = pick([...KINDS]);
            const correct = async (name: string, summary: string) => {
                const record = records.get(name)!;
                const written = await writer.correct(record.key, record.revision, summary);
                if (written.answer.outcome !== "written") throw new Error(`${at} correct: ${JSON.stringify(written.answer)}`);
                records.set(name, { ...record, revision: written.answer.revision, matches: summary.includes(QUERY) });
            };
            const retire = async (name: string) => {
                const record = records.get(name)!;
                const written = await writer.retire(record.key, record.revision);
                if (written.answer.outcome !== "written") throw new Error(`${at} retire: ${JSON.stringify(written.answer)}`);
                record.live = false;
            };
            const live = names();
            const of = (wanted: (name: string) => boolean) => live.filter(wanted);
            const matching = (name: string) => records.get(name)!.matches;
            let target: string | undefined;
            const tag = `${at}.${change}`;
            switch (kind) {
                case "put matching":
                    await put(`P${tag}`, `the harbor log, entry ${tag}`);
                    break;
                case "put matching, other principal":
                    await put(`P${tag}`, `the harbor log of the second person, entry ${tag}`, other);
                    break;
                case "put not matching":
                    await put(`P${tag}`, `the pier lamp was checked, entry ${tag}`);
                    break;
                case "put in a neighbour workspace":
                    await neighbour.put(`the harbor of the neighbour, entry ${tag}`);
                    break;
                case "correct held, still matching":
                    if ((target = pick(of((name) => isHeld(name))))) await correct(target, `the harbor entry ${tag}, corrected`);
                    break;
                case "correct held, no longer matching":
                    if ((target = pick(of((name) => isHeld(name))))) await correct(target, `the port entry ${tag}, corrected`);
                    break;
                case "correct matching below the cut":
                    if ((target = pick(of((name) => matching(name) && !isHeld(name))))) await correct(target, `harbor entry ${tag}, corrected`);
                    break;
                case "correct into matching":
                    if ((target = pick(of((name) => !matching(name))))) await correct(target, `now of the harbor, entry ${tag}`);
                    break;
                case "retire held":
                    if ((target = pick(of((name) => isHeld(name))))) await retire(target);
                    break;
                case "retire matching below the cut":
                    if ((target = pick(of((name) => matching(name) && !isHeld(name))))) await retire(target);
                    break;
                case "retire not matching":
                    if ((target = pick(of((name) => !matching(name))))) await retire(target);
                    break;
            }
            const isSkipped = kind.startsWith("correct") || kind.startsWith("retire") ? target === undefined : false;
            if (isSkipped) tally.skipped_changes++;
            else done.push(kind);
        }
        const refreshed = await refresh(host, held);
        const fresh = await host.find(QUERY, limit);
        const freshPairs = pairsOf(fresh);
        const expected = await host.find(QUERY, limit, { expected_state: state });
        const unchanged = expected.answer.sources.every((report: any) => report.outcome === "unchanged");
        const equal = same(held, freshPairs);
        const ends = refreshed.findsAgain ? freshPairs : refreshed.used;
        if (equal) tally.new_find_equal_to_held++;
        else tally.new_find_differs++;
        if (refreshed.told) tally.reads_told++;
        if (!refreshed.told && !equal) tally.reads_silent_and_new_find_differs++;
        if (refreshed.told && !same(ends, freshPairs)) tally.reads_told_and_rule_ends_other_than_new_find++;
        if (unchanged) tally.expected_unchanged++;
        if (unchanged && !equal) tally.expected_unchanged_and_new_find_differs++;
        if (!unchanged && !same(pairsOf(expected), freshPairs)) tally.expected_whole_and_other_than_new_find++;
        if (!unchanged && equal) {
            tally.expected_whole_and_new_find_equal_to_held++;
            if (done.length > 0 && done.every((kind) => kind === "put in a neighbour workspace")) tally.of_those_with_neighbour_puts_alone++;
        }
        lines.push({ history: at, limit, changes: done, reads: refreshed.words, told: refreshed.told, new_find_equal: equal, expected: unchanged ? "unchanged" : "whole" });
        for (const gateway of [writer, other, host, neighbour]) await gateway.close();
    }
} finally {
    endDaemon(root);
}
console.log(JSON.stringify(tally, null, 1));
writeFileSync(process.argv[2] ?? "histories.json", JSON.stringify({ tally, lines }, null, 1) + "\n");
