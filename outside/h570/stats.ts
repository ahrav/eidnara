// Seat h570: how the remote stands at the instants of the runs, and its position at each.
import { T1, copyAt, openedAt, position, records, questions, memories } from "./lib";
const DAY = 86400;
console.log(`records ${records.length}, questions ${questions.length}, memories ${memories.length}`);
for (const [name, at] of [["level (T1)", T1], ["a day before", T1 - DAY], ["a week before", T1 - 7 * DAY]] as const) {
    const there = records.filter((record) => openedAt(record) <= at);
    const merged = there.filter((record) => record.merged_at <= at);
    console.log(`${name}: ${there.length} records, ${merged.length} merged, ${there.length - merged.length} open, position ${position(at)}`);
}
for (const [name, from] of [["the last day", T1 - DAY], ["the last week", T1 - 7 * DAY]] as const) {
    const came = records.filter((record) => openedAt(record) > from && openedAt(record) <= T1);
    const turned = records.filter((record) => openedAt(record) <= from && record.merged_at > from && record.merged_at <= T1);
    console.log(`in ${name}: ${came.length} records came to be, ${turned.length} that stood then were merged; steps ${position(T1) - position(from)}`);
}
const families: Record<string, number> = {};
for (const question of questions) families[question.family] = (families[question.family] ?? 0) + 1;
console.log(`question families: ${JSON.stringify(families)}`);
console.log(`a copy: ${JSON.stringify(copyAt(records[0], T1)).slice(0, 400)}`);
