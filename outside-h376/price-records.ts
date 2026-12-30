// Seat h376: what the rows of a run's records state of its model calls, summed as `tokens_cost` of eval-core sums them
// and priced with the tree's own list price (`PRICE` of packages/e2e-tests/src/ab-eval/results.ts).
// bun price-records.ts <records dir> [<records dir> ...]
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { PRICE } from "../packages/e2e-tests/src/ab-eval/results";

interface Call {
    owner: "harness" | "product";
    tokens_in: number | null;
    cache_read: number | null;
    cache_write: number | null;
    tokens_out: number | null;
}

for (const dir of process.argv.slice(2)) {
    for (const file of readdirSync(dir).filter((name) => name.endsWith(".jsonl")).sort()) {
        const [head, ...rows] = readFileSync(join(dir, file), "utf8")
            .split("\n")
            .filter(Boolean)
            .map((line) => JSON.parse(line));
        for (const owner of ["harness", "product"] as const) {
            const calls: Call[] = rows.flatMap((row) => row.model_calls).filter((call: Call) => call.owner === owner);
            if (calls.length === 0) continue;
            const sum = (of: keyof Omit<Call, "owner">) => calls.reduce((all, call) => all + (call[of] ?? 0), 0);
            const [uncached, read, written, out] = [sum("tokens_in"), sum("cache_read"), sum("cache_write"), sum("tokens_out")];
            const usd = (uncached * PRICE.input + read * PRICE.cacheRead + written * PRICE.cacheWrite + out * PRICE.output) / 1e6;
            console.log(
                [
                    dir.split("/").at(-3),
                    `${head.age}/${head.means}`,
                    owner,
                    calls.length,
                    uncached + read + written,
                    uncached,
                    written,
                    read,
                    out,
                    // The input alone, in tokens read anew: what the three kinds cost against one another.
                    Math.round(uncached + (written * PRICE.cacheWrite) / PRICE.input + (read * PRICE.cacheRead) / PRICE.input),
                    usd.toFixed(6),
                ].join("\t"),
            );
        }
    }
}
