// Seat h376: the result tables of the bet, from the records of the runs kept under ~/research/outside/h376/runs.
// bun tables.ts <the directory of the kept runs> > tables.md
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { PRICE } from "../packages/e2e-tests/src/ab-eval/results";

/** The directory of the kept runs, each with its `records/`. */
const ROOT = process.argv[2] ?? "runs";

interface Sum {
    calls: number;
    uncached: number;
    read: number;
    written: number;
    out: number;
}
const scoredOf = ({ uncached, read, written, out }: Sum) => uncached + read + written + out;
const pricedIn = ({ uncached, read, written }: Sum) =>
    uncached + (written * PRICE.cacheWrite) / PRICE.input + (read * PRICE.cacheRead) / PRICE.input;
const usdOf = ({ uncached, read, written, out }: Sum) =>
    (uncached * PRICE.input + read * PRICE.cacheRead + written * PRICE.cacheWrite + out * PRICE.output) / 1e6;

function sums(run: string): Map<string, Sum> {
    const dir = join(ROOT, run, "records");
    const all = new Map<string, Sum>();
    for (const file of readdirSync(dir).filter((name) => name.endsWith(".jsonl")).sort()) {
        const [head, ...rows] = readFileSync(join(dir, file), "utf8")
            .split("\n")
            .filter(Boolean)
            .map((line) => JSON.parse(line));
        for (const owner of ["harness", "product"]) {
            const calls = rows.flatMap((row) => row.model_calls).filter((call: any) => call.owner === owner);
            const sum = (of: string) => calls.reduce((total: number, call: any) => total + (call[of] ?? 0), 0);
            all.set(`${head.age}/${head.means}/${owner}`, {
                calls: calls.length,
                uncached: sum("tokens_in"),
                read: sum("cache_read"),
                written: sum("cache_write"),
                out: sum("tokens_out"),
            });
        }
    }
    return all;
}

const fixed = (figure: number, digits = 2) => figure.toFixed(digits);

function lived(run: string, title: string) {
    const all = sums(run);
    console.log(`\n### ${title}\n`);
    console.log(
        "| cell | calls | scored in | out | uncached | written | read | priced in | USD | scored / none | priced in / none | USD / none |",
    );
    console.log("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (const age of ["fresh", "aged"]) {
        const none = all.get(`${age}/none/harness`);
        for (const means of ["none", "keyed", "eidnara", "eidnara_off"]) {
            const sum = all.get(`${age}/${means}/harness`);
            if (!sum) continue;
            const against = (of: (sum: Sum) => number) => (none ? fixed(of(sum) / of(none)) : "-");
            console.log(
                `| ${age}/${means} | ${sum.calls} | ${sum.uncached + sum.read + sum.written} | ${sum.out} | ${sum.uncached} | ${sum.written} | ${sum.read} | ${Math.round(pricedIn(sum))} | ${fixed(usdOf(sum), 6)} | ${against(scoredOf)} | ${against(pricedIn)} | ${against(usdOf)} |`,
            );
        }
    }
    console.log("\nThe product's own calls behind the same task rows (`upkeep_tokens`):\n");
    console.log("| cell | calls | scored in | out | uncached | written | read | priced in | USD |");
    console.log("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for (const [key, sum] of all) {
        if (!key.endsWith("/product") || sum.calls === 0) continue;
        console.log(
            `| ${key.replace("/product", "")} | ${sum.calls} | ${sum.uncached + sum.read + sum.written} | ${sum.out} | ${sum.uncached} | ${sum.written} | ${sum.read} | ${Math.round(pricedIn(sum))} | ${fixed(usdOf(sum), 6)} |`,
        );
    }
}

lived("c", "Run c: OpenCode 1.19.6, clean build, the gateway's cache model with OpenCode's own marks");
lived("p", "Run p: Pi (the pinned release), clean build, the gateway's cache model with Pi's own marks");
lived("d", "Run d: OpenCode, the planted build (a clock line in the agent's system prompt), means `eidnara` alone");
