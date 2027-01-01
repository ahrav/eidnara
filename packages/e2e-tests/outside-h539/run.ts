/**
 * Outside seat h539 (explore, fields; O5.3): the roads of the seat's first table through a daemon process and the
 * wire, with the profile `pi`. The daemon is the fixture example (`direct_host_fixture`, the daemon's own handler
 * with the repository's scripted summarizer); the consumer and the rig are those of outside seat h365
 * (`h365-consumer.ts`, `h365-rig.ts`, copied from `eid-outside/eid-1/outside-h365-ergonomics` at `15ffe4e889`,
 * with the one import's path changed), since that consumer was written from the wire document alone.
 *
 * `H365_SCRATCH=<scratch> bun outside-h539/run.ts [road...]` runs each road under each arm: the fixture takes its
 * arm from `H539_UNDECLARED_ADVANCE` (`advances` is the default branch's way, `declared` holds the rendered
 * boundary where a request declares an older one, `held` also where it declares none).
 *
 * No part of a tree that lands: the file asserts nothing about the product and stands on the seat's own branch.
 */
import { type Exchange, type Json, type Row, textOf } from "./h365-consumer";
import { body, type Cell, cell, row } from "./h365-rig";

const USAGE = { current_total_input_tokens: 60_200, context_limit_tokens: 70_000 };
const FIRST = 201;
const ARMS = ["advances", "declared", "held"] as const;

/** What the consumer does at one request. */
type Step = "applies" | "loses" | "loses-then-edits" | "never" | "anew" | "again";

const A: Step = "applies";
const ROADS: Record<string, Step[]> = {
    "applies-every-answer": [A, A, A, A, A, A, A],
    "applies-none-sends-null": ["never", "never", "never", "never", "never", "never", "never"],
    "one-answer-lost": [A, A, A, "loses", A, A, A],
    "starts-anew-once": [A, A, A, "anew", A, A, A],
    "one-body-sent-twice": [A, A, A, "loses", "again", A, A, A],
    "two-answers-lost-in-a-row": [A, A, A, "loses", "loses", A, A],
    /** Behind the lost answer a row under the segment that it rendered gets another text under its id. */
    "edited-behind-a-lost-answer": [A, A, A, "loses-then-edits", A, A, A],
};

interface PassRow {
    pass: number;
    step: Step;
    declared: string;
    declaredSequence: number;
    action: string;
    committed: unknown;
    answered: string;
    renderedBefore: number;
    renderedAfter: number;
    recipe: string;
    toModel: string;
    missing: number;
    twice: number;
    sha: string;
    /** Whether the request to the model holds the edited row as it is now. */
    editedInRequest: boolean;
}

function grow(c: Cell, to: number): void {
    const host: Row[] = c.consumer.host;
    for (let n = host.length + 1; n <= to; n += 1) host.push(row(n, body(n)));
}

const short = (boundary: unknown): string => {
    const b = boundary as { mid?: string; sequence?: number } | null | undefined;
    return b ? `${b.mid}/${b.sequence}` : "null";
};

const sequenceOf = (boundary: unknown): number => (boundary as { sequence?: number } | null | undefined)?.sequence ?? 0;

/** The newest anchor that `transform.boundary` lists: the rendered boundary. */
async function rendered(c: Cell): Promise<number> {
    const seen = await c.look("rendered");
    c.looks.pop();
    const anchors = (seen.anchors ?? []) as { sequence: number }[];
    return anchors[0]?.sequence ?? 0;
}

async function runRoad(c: Cell, steps: Step[]): Promise<PassRow[]> {
    const rows: PassRow[] = [];
    for (const [index, step] of steps.entries()) {
        if (step !== "again") {
            grow(c, c.consumer.host.length === 0 ? FIRST : c.consumer.host.length + 2);
            await c.script();
        }
        if (step === "anew") {
            c.consumer.boundary = null;
            c.consumer.previous = null;
        }
        const before = await rendered(c);
        const declared = short(c.consumer.boundary);
        const declaredSequence = sequenceOf(c.consumer.boundary);
        const applies = step === "applies" || step === "anew" || step === "again";
        const exchange: Exchange = await c.consumer.pass(`pass ${index + 1}: ${step}`, {
            apply: applies,
            overrides: { usage: USAGE },
        });
        await c.settle(`behind pass ${index + 1}`);
        if (exchange.answer === undefined) throw new Error(`pass ${index + 1}: ${JSON.stringify(exchange.error)}`);
        const answer = exchange.answer as Json;
        const toModel = c.consumer.lastToModel;
        const hostIds = new Set(c.consumer.host.map((r) => r.id));
        const kept = toModel.filter((r) => hostIds.has(r.id)).map((r) => r.id);
        rows.push({
            pass: index + 1,
            step,
            declared,
            declaredSequence,
            action: String(answer.action),
            committed: answer.committed,
            answered: short(answer.boundary),
            renderedBefore: before,
            renderedAfter: sequenceOf(answer.boundary),
            recipe: ((answer.operations_shape as string[] | undefined) ?? []).join(" "),
            toModel: `${kept[0] ?? "-"}..${kept.at(-1) ?? "-"} (${kept.length} of the host's, ${toModel.length - kept.length} of the daemon's)`,
            missing: exchange.applied?.missing.length ?? -1,
            twice: exchange.applied?.kept.twice ?? -1,
            sha: exchange.applied?.sha256.slice(0, 12) ?? "-",
            editedInRequest: toModel.some((r) => textOf(r.message).includes("EDITED text")),
        });
        if (step === "loses-then-edits") {
            // The sixth row ahead of the message that the lost answer's segment ends on: the same id, another text.
            const end = Number(String((answer.boundary as { mid?: string } | null)?.mid ?? "m0").slice(1));
            const n = end - 6;
            if (n < 1) throw new Error(`pass ${index + 1}: the lost answer names no segment to edit under`);
            c.consumer.host[n - 1] = row(n, `EDITED text, typed behind the lost answer. ${body(n)}`);
            c.note(`behind pass ${index + 1} the row m${n} has another text under its id`);
        }
    }
    return rows;
}

/** The pass moved the rendered boundary on though its request did not declare the boundary rendered before it. */
const unconfirmed = (r: PassRow): boolean =>
    r.renderedBefore > 0 && r.renderedAfter > r.renderedBefore && r.declaredSequence !== r.renderedBefore;

async function main(): Promise<void> {
    const wanted = process.argv.slice(2);
    const names = wanted.length > 0 ? wanted : Object.keys(ROADS);
    const lines: string[] = [];
    for (const name of names) {
        const steps = ROADS[name];
        if (!steps) throw new Error(`no road ${name}`);
        const byArm: Record<string, PassRow[]> = {};
        for (const arm of ARMS) {
            let rows: PassRow[] = [];
            await cell(
                `${name}.${arm}`,
                async (c) => {
                    rows = await runRoad(c, steps);
                    c.note(JSON.stringify({ road: name, arm, rows }));
                },
                { daemonEnv: { H539_UNDECLARED_ADVANCE: arm } },
            );
            byArm[arm] = rows;
            console.log(`h539wire road=${name} arm=${arm}`);
            console.log(
                "h539wire   pass | step             | declared  | action | committed | answered  | rendered | unconfirmed advance | recipe | to the model | missing | twice | edited row in the request",
            );
            for (const r of rows) {
                console.log(
                    `h539wire   ${String(r.pass).padStart(4)} | ${r.step.padEnd(16)} | ${r.declared.padEnd(9)} | ${r.action.padEnd(6)} | ${String(r.committed).padEnd(9)} | ${r.answered.padEnd(9)} | ${r.renderedBefore}->${r.renderedAfter}     | ${(unconfirmed(r) ? "YES" : "-").padEnd(19)} | ${r.recipe} | ${r.toModel} | ${r.missing} | ${r.twice} | ${r.editedInRequest ? "yes" : "no"}`,
                );
            }
            lines.push(
                `h539wire SUMMARY road=${name} arm=${arm} passes=${rows.length} applied=${rows.filter((r) => r.sha !== "-").length} advances=${rows.filter((r) => r.renderedAfter > r.renderedBefore).length} advances_past_unconfirmed=${rows.filter(unconfirmed).length} rendered_at_end=${rows.at(-1)?.renderedAfter ?? 0} missing_in_applied_outputs=${rows.reduce((sum, r) => sum + Math.max(0, r.missing), 0)} edited_row_in_an_applied_request=${rows.some((r) => r.sha !== "-" && r.editedInRequest)}`,
            );
        }
        const same = (arm: string): boolean =>
            JSON.stringify(byArm[arm]?.map((r) => [r.action, r.answered, r.recipe, r.sha])) ===
            JSON.stringify(byArm.advances?.map((r) => [r.action, r.answered, r.recipe, r.sha]));
        lines.push(
            `h539wire EQUAL road=${name} actions_boundaries_recipes_and_applied_outputs_equal_to_advances: declared=${same("declared")} held=${same("held")}`,
        );
    }
    for (const line of lines) console.log(line);
}

await main();
