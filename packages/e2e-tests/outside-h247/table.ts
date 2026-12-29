/**
 * Outside seat h247: reads the run records of `<runs>/<build>/` for each build named and prints the tables of
 * class by build and harness. These are made-up messages behind a scripted model, and no count over real ones.
 *
 *   bun outside-h247/table.ts <runs-dir> <build> [<build> ...]
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { CLASSES, type Harness, type RunRecord, ruleOf, type StoredRow } from "./lib";

const [dir = ".", ...builds] = process.argv.slice(2);
const HARNESSES: Harness[] = ["pi", "opencode"];

function load(build: string, harness: Harness, klass: string): RunRecord | undefined {
    const path = join(dir, build, `${harness}-${klass}.json`);
    return existsSync(path) ? (JSON.parse(readFileSync(path, "utf8")) as RunRecord) : undefined;
}

const summaryOf = (row: StoredRow): string => String(row.decision?.payload?.summary ?? "");
const scrub = (text: string): string =>
    text
        .replace(/\b(?:mem|stm)_[0-9a-f]{32}\b/g, "ID")
        .replace(/\/data\/\S+?\/work\b/g, "PROJECT")
        .replace(/\|/g, "\\|")
        .replace(/\n/g, " ⏎ ");

interface Cell {
    offered: string;
    stored: string;
    block: string;
    inBlock: boolean;
    search: string;
}

/** What one run did with one rule. */
function cell(run: RunRecord, token: string): Cell {
    const sources = run.offered.filter((source) => source.role === "user" && source.tokens.includes(token));
    const rows = run.rows.filter((row) => summaryOf(row).includes(token));
    const statements = rows.filter((row) => row.object.domain_id === "user-statements");
    const memories = rows.filter((row) => row.object.domain_id === "memory");
    const lines = run.block.split("\n").filter((line) => line.includes(token));
    const label = (row: StoredRow): string =>
        /^(User stated|Relayed text|Assistant reported): /.exec(summaryOf(row))?.[1] ?? "no label";
    const result = (run.search[token] ?? "").split("\n");
    const hits = result.filter((line, at) => /^\[\d+\] \[memory\]/.test(line) && (result[at + 1] ?? "").includes(token));
    const searchOnly = hits.filter((line) => line.includes("kept for search")).length;
    const first = sources[0];
    return {
        offered:
            first === undefined
                ? "not offered"
                : `${sources.length === 1 ? "" : `${sources.length} times; `}"${scrub(first.head.slice(0, 44))}…" (${first.bytes} bytes)`,
        stored:
            statements.length > 0 && memories.length === 0
                ? "taken out: no memory row is served, and its statement record stays"
                : statements.length > 0
                  ? `a rule for the block${memories.length === 1 ? "" : ` (${memories.length} memory rows, ${statements.length} approved)`}`
                  : memories.length > 0
                  ? `kept for search alone ("${label(memories[0] as StoredRow)}"${memories.length === 1 ? "" : `, ${memories.length} rows`})`
                  : "nothing",
        block:
            lines.length === 0
                ? "not in the block"
                : `${lines.length === 1 ? "" : `${lines.length} lines; `}${scrub(lines[0] as string).replace(/^ID: /, "")}`,
        inBlock: lines.length > 0,
        search:
            hits.length === 0
                ? "no hit"
                : `${hits.length} ${hits.length === 1 ? "hit" : "hits"}${searchOnly > 0 ? `, ${searchOnly === hits.length ? "" : `${searchOnly} `}marked "kept for search; no line of its own"` : ""}`,
    };
}

/** The builds grouped by an equal value, in the builds' order: `[builds joined, value]`. */
function grouped<T>(values: Array<[string, T]>): Array<[string, T]> {
    const groups: Array<[string[], T, string]> = [];
    for (const [build, value] of values) {
        const key = JSON.stringify(value);
        const group = groups.find((candidate) => candidate[2] === key);
        if (group) group[0].push(build);
        else groups.push([[build], value, key]);
    }
    return groups.map(([names, value]) => [names.length === builds.length ? "every build" : names.join(", "), value]);
}

const out: string[] = [];
out.push("## Counts: rules in the next session's block, of the rules asked");
out.push("");
out.push("Made-up messages behind a scripted model that proposes every rule it is shown; no count over real messages.");
out.push("");
out.push(`| class | ${HARNESSES.flatMap((harness) => builds.map((build) => `${harness} ${build}`)).join(" | ")} |`);
out.push(`|---|${HARNESSES.flatMap(() => builds.map(() => "---")).join("|")}|`);
const totals = new Map<string, [number, number]>();
for (const klass of CLASSES) {
    const cells = HARNESSES.flatMap((harness) =>
        builds.map((build) => {
            if (!klass.harnesses.includes(harness)) return "-";
            const run = load(build, harness, klass.name);
            if (!run) return "no run";
            const failed = run.notes.some((note) => note.startsWith("FAILED"));
            const held = run.asked.filter((token) => cell(run, token).inBlock).length;
            const key = `${harness} ${build}`;
            const [sum, of] = totals.get(key) ?? [0, 0];
            totals.set(key, [sum + held, of + run.asked.length]);
            const waits = run.notes.find((note) => note.includes("capture rows still wait"));
            return `${held} of ${run.asked.length}${failed ? " (run failed)" : ""}${waits ? ` (not judged: the queue did not drain)` : ""}`;
        }),
    );
    out.push(`| ${klass.name} | ${cells.join(" | ")} |`);
}
out.push(
    `| all | ${HARNESSES.flatMap((harness) => builds.map((build) => (totals.get(`${harness} ${build}`) ?? [0, 0]).join(" of "))).join(" | ")} |`,
);

const RIG = /^pi confirm asked: |Your configuration sends the calls to|Eidnara.s daemon was started without the ANTHROPIC_API_KEY|^pi footer eidnara: eidnara: \d|^--- the next session ---$/;
/** What a run's surfaces told the person, without the rig's own lines, each distinct line once. */
function toldOf(run: RunRecord): string {
    const lines = [...new Set([...run.told, ...run.printed].filter((line) => !RIG.test(line)))];
    const failed = run.notes.filter((note) => note.startsWith("FAILED"));
    const waits = run.notes.filter((note) => note.includes("capture rows still wait"));
    return [
        lines.length === 0 ? "nothing" : lines.map((line) => `\`${scrub(line).replace(/\d{4,} bytes of events/, "N bytes of events").replace(/Warning: Extension package .*?runtime modules\.\\n/g, "(Pi.s own warning about the extension.s package file)").slice(0, 700)}\``).join("; "),
        ...(failed.length > 0 ? [`THE RUN FAILED: ${scrub(failed[0] as string).slice(0, 300)}`] : []),
        ...waits.map((note) => `(the run ended with the queue undrained: ${note}, and the model was shown ${run.offered.length} sources)`),
    ].join(" ");
}

out.push("");
out.push("## Detail: one row a rule and harness; builds that agree share a row");
for (const klass of CLASSES) {
    out.push("");
    out.push(`### ${klass.name}: ${klass.says}`);
    out.push("");
    out.push("| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |");
    out.push("|---|---|---|---|---|---|---|");
    const tokens = [...new Set(klass.harnesses.flatMap((harness) => klass.asked(harness)))];
    const corrections: string[] = [];
    for (const token of tokens) {
        const asked = ruleOf(token);
        for (const harness of klass.harnesses) {
            if (!klass.asked(harness).includes(token)) continue;
            const cells = builds.map((build): [string, Omit<Cell, "inBlock"> | string] => {
                const run = load(build, harness, klass.name);
                if (!run) return [build, "no run"];
                const { offered, stored, block, search } = cell(run, token);
                return [build, { offered, stored, block, search }];
            });
            for (const [names, value] of grouped(cells))
                out.push(
                    typeof value === "string"
                        ? `| ${token} | ${harness} | ${names} | ${value} | | | |`
                        : `| ${token} | ${harness} | ${names} | ${value.offered} | ${value.stored} | ${value.block} | ${value.search} |`,
                );
            const old = asked.corrects;
            if (old === undefined) continue;
            const states = builds.map((build): [string, string] => {
                const run = load(build, harness, klass.name);
                if (!run) return [build, "no run"];
                const alone = run.block.split("\n").filter((line) => line.includes(old) && !line.includes(token));
                return [build, alone.length > 0 ? `the block holds the old value alone: "${scrub(alone[0] as string).replace(/^ID: /, "")}"` : "no line of the block holds the old value alone"];
            });
            for (const [names, value] of grouped(states)) corrections.push(`- ${token} corrects ${old}, ${harness}, ${names}: ${value}`);
        }
    }
    out.push("");
    for (const token of tokens) out.push(`- ${token}: ${ruleOf(token).how}: "${scrub(ruleOf(token).text)}"`);
    if (corrections.length > 0) out.push("", ...corrections);
    out.push("", "What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):", "");
    for (const harness of klass.harnesses) {
        const lines = builds.flatMap((build): Array<[string, string]> => {
            const run = load(build, harness, klass.name);
            return run ? [[build, toldOf(run)]] : [];
        });
        for (const [names, value] of grouped(lines)) out.push(`- ${harness}, ${names}: ${value}`);
    }
}
console.log(out.join("\n"));
