// Seat h376: replays the requests that each arm of a comparison sent (the gateway's trace) through the cache model of
// packages/e2e-tests/src/ab-eval/cache-model.ts and prices what it read, wrote and found uncached.
// bun cache-sim.ts --trace <dir> --marks explicit|implicit [--pace ms] [--gap ms] [--tasks N] [--detail arm]
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
    type CacheRules,
    PromptCache,
} from "../packages/e2e-tests/src/ab-eval/cache-model";
import {
    type ConverseBody,
    estimateTokens,
    PRODUCT_CALLERS,
} from "../packages/e2e-tests/src/ab-eval/gateway";

const arg = (name: string, fallback: string) => {
    const at = process.argv.indexOf(`--${name}`);
    return at >= 0 ? (process.argv[at + 1] as string) : fallback;
};
const TRACE = arg("trace", "");
const MARKS = arg("marks", "explicit") as CacheRules["marks"];
/** The time between two turns of a session and between two sessions, as the model's clock counts them. */
const PACE = Number(arg("pace", "60000"));
const GAP = Number(arg("gap", "3600000"));
/** How many turns at the end of the last session are tasks. */
const TASKS = Number(arg("tasks", "4"));
const DETAIL = arg("detail", "");
/** What a byte costs by how the cache met it, against a byte read anew. */
const WEIGHT = {
    // The ratios of `PRICE` in packages/e2e-tests/src/ab-eval/results.ts: 0.2 and 5 against 4 USD a million tokens.
    read: Number(arg("read-weight", "0.05")),
    written: Number(arg("write-weight", MARKS === "explicit" ? "1.25" : "1")),
};
const RULES: CacheRules = {
    marks: MARKS,
    ttl_ms: Number(arg("ttl", "300000")),
    // 1,024 tokens at the 2.4 bytes a token of `estimateTokens`.
    min_bytes: Number(arg("min-bytes", "2458")),
    lookback: MARKS === "explicit" ? 20 : 0,
};

interface Line {
    ts: number;
    caller: string;
    turn: string | null;
    body: ConverseBody;
}
interface Sum {
    calls: number;
    bytes: number;
    read: number;
    written: number;
    uncached: number;
}
const none = (): Sum => ({ calls: 0, bytes: 0, read: 0, written: 0, uncached: 0 });
const priced = ({ read, written, uncached }: Sum) =>
    uncached + WEIGHT.written * written + WEIGHT.read * read;

const out: Record<string, unknown>[] = [];
for (const file of readdirSync(TRACE).sort()) {
    const arm = file.replace(/\.main\.jsonl$|\.closure\.jsonl$/, "");
    const lines = readFileSync(join(TRACE, file), "utf8")
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as Line);
    const sessions = lines.map(({ turn }) => Number((turn ?? "0:0").split(":")[0]));
    const last = Math.max(...sessions);
    const turnsOfLast = lines
        .filter((_, i) => sessions[i] === last)
        .map(({ turn }) => Number((turn ?? "0:0").split(":")[1]));
    const firstTask = Math.max(...turnsOfLast) - TASKS + 1;
    const cache = new PromptCache(RULES);
    let clock = 0;
    let before: string | null = null;
    const sums = { task: none(), work: none(), product: none() };
    for (const [i, { caller, turn, body }] of lines.entries()) {
        if (turn !== before) {
            const isNewSession = before !== null && before.split(":")[0] !== (turn ?? "").split(":")[0];
            clock += isNewSession ? GAP : PACE;
            before = turn;
        } else {
            clock += 1000;
        }
        const split = cache.take(body, clock);
        const bytes = split.read + split.written + split.uncached;
        const index = Number((turn ?? "0:0").split(":")[1]);
        const isTask = sessions[i] === last && index >= firstTask;
        const isProduct = PRODUCT_CALLERS.includes(caller as never);
        const sum = isProduct ? sums.product : isTask ? sums.task : sums.work;
        sum.calls++;
        sum.bytes += bytes;
        sum.read += split.read;
        sum.written += split.written;
        sum.uncached += split.uncached;
        if (DETAIL && arm.endsWith(DETAIL))
            console.log([turn, caller, isTask ? "task" : "", bytes, split.read, split.written, split.uncached].join("\t"));
    }
    const row = (kind: string, sum: Sum) => ({
        arm,
        kind,
        calls: sum.calls,
        tokens: estimateTokens(sum.bytes),
        read: estimateTokens(sum.read),
        written: estimateTokens(sum.written),
        uncached: estimateTokens(sum.uncached),
        priced: Math.round(estimateTokens(priced(sum))),
    });
    out.push(row("task", sums.task), row("work", sums.work), row("product", sums.product));
}
if (!DETAIL) for (const row of out) console.log(JSON.stringify(row));
