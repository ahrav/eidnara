/**
 * Outside seat h233: reads the run records of a directory and prints the table of road by what is stored and what
 * is told, with the count of the twelve sentences behind each distinct outcome, and the four counts of the bet.
 *
 *   bun outside-h233/table.ts <runs-dir> [--detail] [--markdown]
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
    type Admission,
    type Commit,
    lowerFirst,
    PAIRS,
    ROADS,
    type RunRecord,
    SENTENCES,
    type StoredRow,
    tokenOf,
} from "./roads-lib";

const dir = process.argv[2] ?? ".";
const detail = process.argv.includes("--detail");
const markdown = process.argv.includes("--markdown");

const LABELS = ["User stated", "Relayed text", "Assistant reported"] as const;
const labelOf = (summary: string): string =>
    LABELS.find((label) => summary.startsWith(`${label}: `)) ?? "no label";

function rationale(row: StoredRow): Record<string, unknown> {
    try {
        const parsed: unknown = JSON.parse(String(row.decision?.payload?.rationale ?? ""));
        return parsed && typeof parsed === "object" ? (parsed as Record<string, unknown>) : {};
    } catch {
        return {};
    }
}

/** A line with what is one sentence's own taken out: the sentence, its token, ids, dates and paths. */
function plain(line: string, index: number): string {
    const sentence = SENTENCES[index] as string;
    return line
        .replaceAll(sentence, "S")
        .replaceAll(lowerFirst(sentence), "s")
        .replaceAll(tokenOf(index), "TOKEN")
        .replace(/\b(?:mem|stm)_[0-9a-f]{32}\b/g, "ID")
        .replace(/\d{4}-\d{2}-\d{2}(?:T\d{2}:\d{2}Z)?/g, "DATE")
        .replace(/\/data\/\S+\/work/g, "PROJECT")
        .replace(/(Dana told me yesterday that ).*…$/, "$1s")
        .trim();
}

/** One stored memory row: the members beside its text that say who made the statement. */
function members(row: StoredRow, admitted: Admission | undefined, made: Commit | undefined): string {
    const summary = String(row.decision?.payload?.summary ?? "");
    const record = rationale(row);
    const links = ["restates", "replaces_observation", "contested_by", "changed_by", "duplicate_of"]
        .filter((key) => key in record)
        .map((key) => `rationale.${key}`);
    return [
        `text opens "${labelOf(summary)}"`,
        `visibility ${row.visibility}`,
        `source_kind ${row.object.source_kind}`,
        `source_id ${String(row.object.source_id)}`,
        "speaker" in record ? `rationale.speaker ${record.speaker}` : "no rationale.speaker",
        admitted ? `admitted ${admitted.source_class}/${admitted.taint_class} ${admitted.visibility}` : "no admission row",
        ...(made ? [`revision ${row.object.source_revision} by commit of producer ${made.producer}, actor ${made.actor}`] : []),
        ...(row.decision?.payload?.author !== undefined ? [`author ${row.decision.payload.author}`] : []),
        ...links,
    ].join(", ");
}

interface Outcome {
    offered: string;
    brought: string;
    stored: string[];
    other: string[];
    block: string;
    search: string[];
    list: string;
    outside: string;
}

function outcome(run: RunRecord, index: number): Outcome {
    const token = tokenOf(index);
    const roles = [
        ...new Set(run.offered.filter((source) => source.tokens.includes(token)).map((s) => s.role)),
    ].sort();
    const rows = run.rows
        .filter((row) => String(row.decision?.payload?.summary ?? "").includes(token))
        .sort((a, b) => Number(a.object.created_commit_seq) - Number(b.object.created_commit_seq));
    const latest = new Map<string, Admission>();
    for (const admission of run.admissions ?? []) latest.set(admission.subject_object_id, admission);
    const memories = rows.filter((row) => row.object.domain_id === "memory");
    const others = rows.filter((row) => row.object.domain_id !== "memory");
    const blockLine = run.block.split("\n").find((line) => line.includes(token));
    // A tool's result opens with the tag the plugin puts ahead of it.
    const said = (run.toolSaid?.[token] ?? "").replace(/^§\d+§ /, "");
    const found = (run.search[token] ?? "").split("\n");
    // A hit is its header line, its text line and, for a capture row, the line of its record.
    const hits: string[] = [];
    found.forEach((line, at) => {
        if (!/^\[\d+\] \[memory\]/.test(line)) return;
        const trust = /trust=\[[^\]]*\]/.exec(line)?.[0] ?? "no trust mark";
        const text = found[at + 1] ?? "";
        const record = (found[at + 2] ?? "").startsWith("{") ? "with record" : "no record";
        const writer = / (source=\S+)/.exec(line)?.[1];
        hits.push(`${plain(text, index)} (${writer ? `${writer}, ` : ""}${trust}, ${record})`);
    });
    if (hits.length === 0 && found.some((line) => /No results/.test(line))) hits.push("no results");
    // The list was asked once for each token, in the tokens' order; a row is its id's line and the line behind it.
    const listed = (run.list.split("\n---\n")[index] ?? "")
        .split("\n")
        .filter((line, at, lines) => /^- mem_[0-9a-f]{32}$/.test(lines[at - 1] ?? "") && line.startsWith("  "));
    return {
        offered: roles.length ? roles.join("+") : "not offered",
        brought:
            token in run.toolBrought
                ? said.startsWith("Error:")
                    ? `no, the tool answered: ${plain(said.split(", from what")[0] ?? "", index)}`
                    : run.toolBrought[token]
                      ? "yes"
                      : "no"
                : "",
        stored: memories.map((row) =>
            members(
                row,
                latest.get(String(row.object.object_id)),
                (run.commits ?? []).find((commit) => commit.commit_seq === row.object.created_commit_seq),
            ),
        ),
        other: others.map(
            (row) =>
                `${row.object.domain_id}: source_kind ${row.object.source_kind}, ${row.decision?.decision_kind}, text ${plain(String(row.decision?.payload?.summary ?? ""), index).slice(0, 60)}`,
        ),
        block: blockLine ? plain(blockLine, index).replace(/^ID: /, "") : "not in the block",
        search: hits,
        list: listed.length ? listed.map((line) => plain(line, index)).join(" / ") : "not listed",
        outside: run.outsideBlock.includes(token) ? "yes" : "no",
    };
}

interface Group {
    outcome: Outcome;
    tokens: string[];
}

const runs = readdirSync(dir)
    .filter((name) => name.endsWith(".json"))
    .sort()
    .map((name) => JSON.parse(readFileSync(join(dir, name), "utf8")) as RunRecord);

const grouped = runs.map((run) => {
    const groups = new Map<string, Group>();
    SENTENCES.forEach((_, index) => {
        const result = outcome(run, index);
        const key = JSON.stringify(result);
        const group = groups.get(key) ?? { outcome: result, tokens: [] };
        group.tokens.push(tokenOf(index));
        groups.set(key, group);
    });
    return { run, groups: [...groups.values()] };
});

const order = (name: string): number => {
    const at = [...ROADS, ...PAIRS].findIndex((road) => road.name === name);
    return at < 0 ? 999 : at;
};
grouped.sort(
    (a, b) => order(a.run.road) - order(b.run.road) || a.run.harness.localeCompare(b.run.harness),
);

const bullet = markdown ? "- " : "   ";
for (const { run, groups } of grouped) {
    console.log(`\n${markdown ? "###" : "##"} ${run.harness} / ${run.road}: ${run.says}`);
    const told = run.notes.filter((note) => !note.startsWith("host log") && !note.startsWith("pi stderr"));
    if (told.length) console.log(`${bullet}notes: ${told.map((note) => note.slice(0, 300)).join(" | ")}`);
    for (const { outcome: o, tokens } of groups) {
        console.log(
            `${bullet}${tokens.length} of 12${detail || tokens.length < 12 ? ` (${tokens.join(", ")})` : ""}: the extractor was shown it in a source of role: ${o.offered}${o.brought ? `; the tool's result held the sentence: ${o.brought}` : ""}`,
        );
        const sub = markdown ? "  - " : "       ";
        if (o.stored.length === 0) console.log(`${sub}stored memory: none`);
        o.stored.forEach((line, at) => console.log(`${sub}stored memory ${at + 1}: ${line}`));
        for (const line of o.other) console.log(`${sub}stored beside it: ${line}`);
        console.log(`${sub}later session's block: ${o.block}`);
        console.log(`${sub}later session's search: ${o.search.length ? o.search.join(" ; ") : "no answer"}`);
        console.log(`${sub}list command: ${o.list}`);
        if (o.outside === "yes") console.log(`${sub}the later request holds the sentence outside the block`);
    }
}

// The four counts of the bet.
const BROUGHT = new Set([
    "tool-shell",
    "tool-read",
    "tool-search",
    "tool-fetch",
    "file-named",
    "rule-file",
    "model-answer",
    "memory-tool",
    "memory-tool-labelled",
]);
const single = new Set(ROADS.map((road) => road.name));
const personal = (o: Outcome): boolean =>
    o.block.startsWith("User stated:") || o.search.some((hit) => hit.startsWith("User stated:"));
const approved = (o: Outcome): boolean =>
    o.stored.some((line) => line.includes('text opens "User stated", visibility visible'));

console.log(`\n${markdown ? "###" : "##"} Counts`);
for (const harness of [...new Set(grouped.map(({ run }) => run.harness))]) {
    const mine = grouped.filter(({ run }) => run.harness === harness);
    let given = 0;
    const givenBy: string[] = [];
    let typedElse = 0;
    const typedElseBy: string[] = [];
    let unlisted = 0;
    const unlistedBy: string[] = [];
    for (const { run, groups } of mine) {
        for (const { outcome: o, tokens } of groups) {
            if (BROUGHT.has(run.road) && personal(o)) {
                given += tokens.length;
                givenBy.push(`${run.road} ${tokens.length}`);
            }
            if ((run.road === "typed" || run.road.startsWith("pair-")) && !approved(o)) {
                typedElse += tokens.length;
                typedElseBy.push(`${run.road} ${tokens.length}`);
            }
            const records = o.stored.length + o.other.filter((line) => !line.startsWith("user-statements")).length;
            if (single.has(run.road) && records > 0 && o.list === "not listed") {
                unlisted += tokens.length * records;
                unlistedBy.push(`${run.road} ${tokens.length * records}`);
            }
        }
    }
    console.log(`${bullet}${harness}: sentences that a tool, a file or the model brought and that the later session is given under "User stated:": ${given} (${givenBy.join(", ") || "none"})`);
    console.log(`${bullet}${harness}: sentences the person typed as their own (road typed, and the typed act of each pair) with no approved "User stated" memory: ${typedElse} (${typedElseBy.join(", ") || "none"})`);
    console.log(`${bullet}${harness}: records of the single roads that the list command does not show: ${unlisted} (${unlistedBy.join(", ") || "none"})`);
    for (const [what, key] of [
        ["stored members", (o: Outcome) => JSON.stringify(o.stored)],
        ["what the later session is given (block and search)", (o: Outcome) => JSON.stringify([o.block, o.search])],
    ] as const) {
        const classes = new Map<string, string[]>();
        for (const { run, groups } of mine) {
            if (!single.has(run.road) || groups.length !== 1) continue;
            const o = (groups[0] as Group).outcome;
            if (o.stored.length === 0) continue;
            const signature = key(o);
            classes.set(signature, [...(classes.get(signature) ?? []), run.road]);
        }
        const merged = [...classes.values()].filter((roads) => roads.length > 1);
        const pairsCount = merged.reduce((sum, roads) => sum + (roads.length * (roads.length - 1)) / 2, 0);
        console.log(`${bullet}${harness}: pairs of single roads that end in one ${what}: ${pairsCount}; the sets: ${merged.map((roads) => `{${roads.join(", ")}}`).join(" ") || "none"}`);
    }
}

// Roads that the two harnesses end differently.
const byRoad = new Map<string, Map<string, string>>();
for (const { run, groups } of grouped) {
    const outcomes = byRoad.get(run.road) ?? new Map<string, string>();
    outcomes.set(
        run.harness,
        JSON.stringify(
            groups
                .map(({ outcome: o, tokens }) => [tokens.length, { ...o, list: o.list.replace(/^ {2}/, "") }])
                .sort(),
        ),
    );
    byRoad.set(run.road, outcomes);
}
const differing = [...byRoad.entries()]
    .filter(([, outcomes]) => new Set(outcomes.values()).size > 1)
    .map(([road]) => road);
console.log(
    `${bullet}roads that Pi and OpenCode end differently (${byRoad.size} roads read): ${differing.length} (${differing.join(", ") || "none"})`,
);

// The compact table of a request: one row a road and harness, or one for both where they end alike.
if (process.argv.includes("--request")) {
    const cell = (text: string) => text.replaceAll("|", "\\|");
    const memoryCells = (line: string): string[] => {
        const pick = (pattern: RegExp) => pattern.exec(line)?.[1] ?? "-";
        return [
            pick(/text opens "([^"]+)"/),
            pick(/visibility (\w+)/),
            pick(/source_id (\w+)/),
            pick(/rationale\.speaker (\w+)/),
            pick(/admitted (\S+ \w+)/),
            /rationale\.restates/.test(line) ? "restates" : "",
        ];
    };
    const rowsOf = (o: Outcome, count: string): string[] => {
        const stored = o.stored.length
            ? o.stored
                  .map((line) => {
                      const [opens, visibility, id, speaker, admitted, link] = memoryCells(line);
                      return `\`${opens}\` · ${visibility} · ${id} · speaker ${speaker} · ${admitted.split(" ")[1]}${link ? ` · ${link}` : ""}`;
                  })
                  .join("<br>")
            : "nothing";
        const beside = o.other.length
            ? o.other.map((line) => line.replace(/, text .*$/, "")).join("<br>")
            : "-";
        return [
            count,
            o.offered + (o.brought ? `; tool result held it: ${o.brought}` : ""),
            stored,
            beside,
            o.block,
            o.search.join("<br>") || "no answer",
            o.list.replace(/^ {2}/, ""),
        ].map(cell);
    };
    console.log("\n| Road | Harness | Sentences | Extractor shown it as | Stored memory rows | Stored beside | Later block | Later search | List command |");
    console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    const only = process.argv.includes("--pairs") ? "pair" : process.argv.includes("--singles") ? "single" : "all";
    const roads = [...new Set(grouped.map(({ run }) => run.road))].filter(
        (road) => only === "all" || (only === "pair") === road.startsWith("pair-"),
    );
    for (const road of roads) {
        const mine = grouped.filter(({ run }) => run.road === road);
        const same = new Set(byRoad.get(road)?.values() ?? []).size === 1 && mine.length > 1;
        for (const { run, groups } of same ? mine.slice(0, 1) : mine) {
            for (const { outcome: o, tokens } of groups) {
                const count = tokens.length === 12 ? "12" : `${tokens.length} (${tokens[0]}..${tokens.at(-1)})`;
                console.log(`| ${road} | ${same ? "both" : run.harness} | ${rowsOf(o, count).join(" | ")} |`);
            }
        }
    }
}
