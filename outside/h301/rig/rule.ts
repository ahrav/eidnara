// Seat h301: the one rule, set from outside by the product's own keys.
// One share of the declared window for everything that Eidnara adds. The fixed parts (tool definitions and
// guidance) come first, on the full prompt surface where they take at most half of the share and on the light
// one otherwise; what is left goes half to the memory block and half to the summaries. The block is off where
// its half is under the smallest budget the product takes (500 tokens), and the summaries keep the smallest
// share the product takes (5 percent of what a session may fill before a fold).
//   bun outside/h301/rig/rule.ts <share, or 0 for the tip's bounds> <config dir> [room|share] [<tokens of the whole block>] [<more flags for each cell>] > <list>
// With `room` the fold's line counts the conversation alone: `execute_threshold_percentage` is set so that the line
// stands at 65 percent of what the window holds beside the output reserve and the fixed parts (the harness's system
// text and tools, Eidnara's tools and guidance, the memory block), in place of 65 percent of the window less the
// output reserve; the product takes at most 90.
// The fixed parts are the measured ones of the arm `all` (tokens, ai-tokenizer `claude`): runs `r1` and `light-f`.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const share = Number(process.argv[2]);
const dir = process.argv[3] as string;
const room = process.argv[4] === "room";
// The harness's own system text and tools in request 1 (run `r1`, the arm `bare`), and the block of 29 rules.
const HARNESS: Record<string, number> = { pi: 1_455, opencode: 7_551 };
const BLOCK = Number(process.argv[5] ?? 1_392);
const suffix = process.argv[5] ? `-b${process.argv[5]}` : "";
const more = process.argv[6] ?? "";
mkdirSync(dir, { recursive: true });
// Eidnara's tool definitions and guidance in request 1 by arm, on the full and on the light surface (tokens).
const FIXED_BY_ARM: Record<string, Record<string, { full: number; light: number }>> = {
    pi: { none: { full: 431, light: 429 }, T: { full: 878, light: 801 }, W: { full: 1_950, light: 1_428 }, C: { full: 431, light: 431 }, H: { full: 821, light: 616 }, all: { full: 2_791, light: 1_985 } },
    opencode: { none: { full: 1_584, light: 1_397 }, T: { full: 2_027, light: 1_762 }, W: { full: 3_029, light: 2_318 }, C: { full: 1_586, light: 1_398 }, H: { full: 2_587, light: 1_845 }, all: { full: 4_473, light: 3_131 } },
};
// The arms: the one with the four on, or `H301_ARMS=none,T,W,C,H,all`. An arm without the block gives the whole rest
// to the summaries, an arm without the fold the whole rest to the block.
const ARMS = (process.env.H301_ARMS ?? "all").split(",");
let arm = "all";
const FIXED = new Proxy({} as Record<string, { full: number; light: number }>, { get: (_, harness: string) => FIXED_BY_ARM[harness]?.[arm] });
const outputLimit = (window: number) => (window <= 8_000 ? 1_024 : window <= 32_000 ? 4_096 : 8_192);
export function rule(harness: string, window: number, s: number) {
    const all = Math.floor(window * s);
    const fixed = FIXED[harness] as { full: number; light: number };
    const preset = fixed.full <= all / 2 ? "full" : "light";
    const rest = Math.max(0, all - fixed[preset]);
    const hasBlock = arm === "C" || arm === "all";
    const hasFold = arm === "H" || arm === "all";
    const half = Math.floor(rest / 2);
    const fill = (window - outputLimit(window)) * 0.65;
    const block = hasBlock ? Math.min(4_000, hasFold ? half : rest) : 4_000;
    const history = hasFold ? Math.min(0.15, (hasBlock ? half : rest) / fill) : 0.15;
    return { all, preset, fixed: fixed[preset], rest, block: block >= 500 ? block : 0, history: Math.max(0.05, Number(history.toFixed(3))), historyTokens: Math.round(Math.max(0.05, history) * fill), over: fixed[preset] > all };
}
// The windows: the matrix's six, or `H301_WINDOWS=20000,24000`.
const WINDOWS = (process.env.H301_WINDOWS ?? "8000,16000,32000,64000,128000,200000").split(",").map(Number);
const lines: string[] = [];
for (const harness of ["pi", "opencode"]) {
  for (const each of ARMS) {
    arm = each;
    for (const window of WINDOWS) {
        const r = share > 0 ? rule(harness, window, share) : { all: 0, preset: "full", fixed: (FIXED[harness] as { full: number }).full, rest: 0, block: 4_000, history: 0.15, historyTokens: 0, over: false };
        const usable = window - outputLimit(window);
        const fixedAll = (HARNESS[harness] as number) + r.fixed + Math.min(r.block, BLOCK);
        const line = Math.min(90, Math.round((100 * (fixedAll + 0.65 * Math.max(0, usable - fixedAll))) / usable));
        const config: Record<string, unknown> = share > 0 ? {
            prompt_surface: { default: r.preset },
            history_budget_percentage: r.history,
            memory: r.block > 0 ? { injection_budget_tokens: r.block } : { auto_inject: { enabled: false } },
        } : {};
        if (room) config.execute_threshold_percentage = line;
        const file = join(dir, `${harness}${arm === "all" ? "" : `-${arm}`}-w${window}-s${Math.round(share * 100)}${room ? "-room" : ""}${suffix}.json`);
        writeFileSync(file, JSON.stringify(config));
        lines.push(`${harness} ${arm} ${window} --config-file ${file}${more ? ` ${more}` : ""}`);
        console.error(`${harness} ${arm} ${window}: share ${r.all}, ${r.preset} surface ${r.fixed}${r.over ? " (over the share)" : ""}, block ${r.block || "off"}, summaries ${r.history} (${r.historyTokens} tokens)${room ? `, the fold's line at ${line} percent` : ""}`);
    }
  }
}
console.log(lines.join("\n"));
