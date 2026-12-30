// Seeds one data root for the timing of a Find over 1 to 5 sources and leaves its daemon stopped.
// Usage: H366_BUILD=tip bun seedstore.ts <data-root-name> <rows per workspace> [concurrency] [again]
// With `again` the root of an earlier run that was cut short is gone on with: its daemon is taken as running, and a
// name that is taken counts as written.
// Each row holds the word quorvane and a word of its workspace (projword, taskword, teamword, sharedword, orgword);
// the first row of each workspace also holds zyxrare. Three rows of the project are aun's own.
import { host, put, seedMany, seedRetries, startDaemon, stopDaemon } from "./lib";

const [root, rowsText, concurrencyText, again] = process.argv.slice(2);
const rows = Number(rowsText);
const concurrency = Number(concurrencyText ?? 32);
const workspaces: [string, string][] = [
    ["proj", "projword"],
    ["ws-task", "taskword"],
    ["ws-team", "teamword"],
    ["ws-shared", "sharedword"],
    ["ws-org", "orgword"],
];
if (again !== "again") await startDaemon(root);
const statements: unknown[] = [];
for (let i = 0; i < rows; i++) {
    for (const [workspace, word] of workspaces) {
        const rare = i === 0 ? " zyxrare" : "";
        const own = workspace === "proj" && i < 3 ? "aun" : undefined;
        statements.push(put(workspace, `${word}-${i}`, `quorvane ${word} filler${i} note${rare}`, own));
    }
}
const began = performance.now();
await seedMany(root, statements, concurrency, again === "again");
const seconds = (performance.now() - began) / 1000;
console.log(`seeded ${statements.length} records in ${seconds.toFixed(1)} s (${(statements.length / seconds).toFixed(0)} a second)`);
console.log(`calls sent again: ${JSON.stringify([...seedRetries])}`);
for (const [workspace] of workspaces) {
    console.log(workspace, (await host(root, ["workspace", "show", "--workspace", workspace])).out.trim());
}
await stopDaemon(root);
