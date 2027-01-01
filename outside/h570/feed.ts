// Seat h570: the remote's change feed over the last day and the last week, by kind of step: the steps that change a
// title or a state (a record came to be, a record was merged), which a reference index holds, and the steps that
// change content alone (a commit on a record that stood), which it does not. No gateway.
// Run: bun feed.ts
import { T1, openedAt, records } from "./lib";
for (const [name, from] of [["the last day", T1 - 86400], ["the last week", T1 - 7 * 86400]] as const) {
    let opened = 0, merged = 0, commits = 0;
    const hours = new Set<number>(), hoursAny = new Set<number>();
    for (const record of records) {
        const open = openedAt(record);
        if (open > from && open <= T1) { opened += 1; hours.add(Math.floor(open / 3600)); hoursAny.add(Math.floor(open / 3600)); }
        if (open <= T1 && record.merged_at > from && record.merged_at <= T1) { merged += 1; hours.add(Math.floor(record.merged_at / 3600)); hoursAny.add(Math.floor(record.merged_at / 3600)); }
        for (const commit of record.commits) if (commit.at > from && commit.at <= T1 && commit.at !== open) { commits += 1; hoursAny.add(Math.floor(commit.at / 3600)); }
    }
    const span = Math.round((T1 - from) / 3600);
    console.log(`${name}: ${opened} records came to be, ${merged} merges (${opened + merged} steps of title or state), ${commits} commits on records that stood (content alone); of ${span} hours, ${hours.size} hold a step of title or state and ${hoursAny.size} hold a step of any kind`);
}
