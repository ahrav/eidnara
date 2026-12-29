/**
 * Outside seat h283: prints the scores of the calibration's runs side by side, one line a run, means and age.
 *
 *   bun outside-h283/table.ts <runs directory> [<means>]
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2] ?? "";
const only = process.argv[3];
const of = ({ numerator, denominator }: { numerator: number; denominator: number }) => `${numerator}/${denominator}`;
const lines: string[] = [];
const head = "run\tage\tmeans\tcorrect\tmissed\tunseen\tstale\tdup\tlost(c,r,s,m,f,i)\treplaced_entered\tp50ms\tp95ms\tmodel\ttool\ttok_in\ttok_out\tupk_in\tupk_out\tfile\twal\tshm|log\tcpu_ms\tprod_calls";
lines.push(head);
for (const run of readdirSync(root).sort()) {
    const file = join(root, run, "scores.json");
    if (!existsSync(file)) continue;
    const { scores } = JSON.parse(readFileSync(file, "utf8"));
    for (const s of scores) {
        if (only && s.means !== only) continue;
        const stages = (c: Record<string, number>) => [c.capture, c.retrieval, c.selection, c.model_input, c.final_action, c.indeterminate].join(",");
        const p = (at: number) => s.latency.percentiles.find((x: { p: number }) => x.p === at)?.value;
        const upkeep = s.index_upkeep;
        const index = upkeep?.index;
        lines.push(
            [
                run, s.age, s.means, of(s.correctness), of(s.missed_evidence), s.unseen_inputs, of(s.stale_answers), s.duplicate_actions,
                stages(s.lost), stages(s.replaced_entered), p(50), p(95), s.calls.model_calls, s.calls.tool_calls,
                s.tokens.tokens_in, s.tokens.tokens_out, s.upkeep_tokens?.tokens_in ?? "-", s.upkeep_tokens?.tokens_out ?? "-",
                index?.store.file ?? "-", index?.store.wal ?? "-", index ? index.store.shm : (upkeep?.log?.bytes ?? "-"),
                index?.processor_ms ?? "-", index?.product_calls ?? "-",
            ].join("\t"),
        );
    }
}
console.log(lines.join("\n"));
