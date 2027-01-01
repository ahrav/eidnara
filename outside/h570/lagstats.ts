// Seat h570: the remote's position at each instant of the lag series, and the steps between it and the questions' instant.
import { T1, openedAt, position, records } from "./lib";
for (const hours of [1, 3, 6, 12, 24, 48, 96, 168]) {
    const at = T1 - hours * 3600;
    console.log(`${hours} h before: ${new Date(at * 1000).toISOString()}, ${records.filter((record) => openedAt(record) <= at).length} records, position ${position(at)}, ${position(T1) - position(at)} steps behind`);
}
