// Adds own records of aun to the project of a root that seedstore.ts left, and leaves the daemon stopped.
// Usage: H366_BUILD=tip bun seedown.ts <data-root-name> <count> [concurrency]
// Each holds the words quorvane and projword, as every record of the project does.
import { host, put, seedMany, seedRetries, startDaemon, stopDaemon } from "./lib";

const [root, countText, concurrencyText] = process.argv.slice(2);
const count = Number(countText);
await startDaemon(root, false);
const statements: unknown[] = [];
for (let i = 0; i < count; i++) statements.push(put("proj", `own-extra-${i}`, `quorvane projword own filler${i} note`, "aun"));
const began = performance.now();
await seedMany(root, statements, Number(concurrencyText ?? 16), true);
console.log(`seeded ${count} own records in ${((performance.now() - began) / 1000).toFixed(1)} s; calls sent again: ${JSON.stringify([...seedRetries])}`);
console.log("proj", (await host(root, ["workspace", "show", "--workspace", "proj"])).out.trim());
await stopDaemon(root);
