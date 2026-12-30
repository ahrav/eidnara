// Seat h373: the result table, from the final records of both builds. `bun outside/h373/rig/table.ts` in the checkout
// writes `outside/h373/result-table.md`. One row a rule; the calls of a rule stand in the order they were made.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const HERE = join(import.meta.dir, "..");
type Line = Record<string, any>;
const read = (name: string): Line[] =>
    readFileSync(join(HERE, "records", name), "utf8")
        .split("\n")
        .filter((line) => line.trim() !== "")
        .map((line) => JSON.parse(line) as Line);

const memories = (text: string): string => /"memories":(\d+)/.exec(text ?? "")?.[1] ?? "?";
const applied = (cell: Line): boolean => String(cell.told ?? "").includes('"outcome":"applied"');
const cut = (text: string, at: number): string => {
    const one = String(text ?? "").replace(/\s+/g, " ").replace(/\|/g, "\\|").trim();
    return one.length > at ? `${one.slice(0, at)}…` : one;
};

interface Summary {
    tool: string;
    questions: string;
    applied: string;
    chain: string;
    refused: string;
    mentions: string;
}

function summarize(cells: Line[]): Summary {
    const first = cells[0];
    const chain = [memories(first?.before), ...cells.map((cell) => memories(cell.after))].join("→");
    const no = cells.find((cell) => !applied(cell) && String(cell.told ?? "") !== "");
    return {
        tool: (first?.published ?? []).includes("eidnara_memory") ? "yes" : "no",
        questions: cells.map((cell) => (cell.asked ?? []).length).join(" "),
        applied: cells.map((cell) => (applied(cell) ? "y" : "n")).join(" "),
        chain,
        refused: no ? `${no.label}: ${cut(no.told, 130)}` : "",
        mentions: String(first?.mentions ?? ""),
    };
}

function byRule(lines: Line[], writesOnly: boolean): Map<string, Line[]> {
    const rules = new Map<string, Line[]>();
    for (const line of lines) {
        if (typeof line.rule !== "string" || typeof line.label !== "string") continue;
        if (writesOnly && /a read$|OpenCode's own bash/.test(line.label)) continue;
        rules.set(line.rule, [...(rules.get(line.rule) ?? []), line]);
    }
    return rules;
}

function table(title: string, tipFile: string, prototypeFile: string, first: string): string[] {
    const tip = byRule(read(tipFile), true);
    const prototype = byRule(read(prototypeFile), true);
    const out = [
        `### ${title}`,
        "",
        `| # | ${first} | tool named to the model | tip: questions | tip: applied | tip: memories | prototype: questions | prototype: applied | prototype: memories | the first call that was not applied, and what the model was told (tip; prototype where it differs) |`,
        "|---|---|---|---|---|---|---|---|---|---|",
    ];
    let row = 0;
    for (const [rule, cells] of tip) {
        if (rule.startsWith("control,")) continue;
        const a = summarize(cells);
        const b = summarize(prototype.get(rule) ?? []);
        const told = a.refused === b.refused || b.refused === "" ? a.refused : [a.refused, b.refused].filter(Boolean).join(" // prototype: ");
        out.push(
            `| ${++row} | \`${rule.replace(/\|/g, "\\|")}\` | ${a.tool} | ${a.questions} | ${a.applied} | ${a.chain} | ${b.questions} | ${b.applied} | ${b.chain} | ${told} |`,
        );
    }
    return [...out, ""];
}

const out: string[] = [
    "# Outside seat h373: the result table of \"may it write that?\"",
    "",
    "Build of the default branch's tip `8bd2fd9e83` (debug `direct_host_fixture` and `eidnara-host`), host x86_64, 30 December 2026.",
    "\"tip\" is the plugins' source at that commit; \"prototype\" is this branch's two changes (the memory tool asks OpenCode; `eidnara_search` carries `readOnlyHint` in Pi).",
    "Every figure is of the final run of each build (`records/*-final.jsonl`); the earlier runs stand beside them.",
    "",
    "A rule's calls, in order: create A, create A again (as a model repeats it), create B, revise A, archive A. Where the tool was not named to the model, the scripted model called it all the same, three times.",
    "\"questions\" counts what the harness put to the person before each call (OpenCode: new entries of `GET /permission`; Pi: `extension_ui_request` dialogs). Where a question came the rig answered: OpenCode once, always, reject, no answer (the rig says no after 6 s), once; Pi yes, yes, no, yes, yes.",
    "\"applied\" is the tool's own `\"outcome\":\"applied\"`; \"memories\" is `eidnara-host workspace show` before the first call and behind each.",
    "",
];
out.push(
    ...table(
        "OpenCode 1.19.6: the agent's `eidnara_memory` under each rule",
        "opencode-tip-final.jsonl",
        "opencode-prototype-final.jsonl",
        "the person's lines in `opencode.json`",
    ),
);
out.push(
    ...table(
        "Pi 1.10.0: the agent's `eidnara_memory` under each means",
        "pi-tip-final.jsonl",
        "pi-prototype-final.jsonl",
        "the person's means",
    ),
);

// The reads under the gate of Pi's documents: a question before a read is the finding.
out.push("### Pi 1.10.0: the two reads under the approval gate of Pi's documents", "");
out.push("| call | tip: questions | prototype: questions | the question |", "|---|---|---|---|");
for (const label of ["search, a read", "get, a read"]) {
    const pick = (file: string) =>
        read(file).find((line) => line.rule === "the approval gate of Pi's documents" && line.label === label);
    const [a, b] = [pick("pi-tip-final.jsonl"), pick("pi-prototype-final.jsonl")];
    const question = (a?.asked ?? []).map((asked: Line) => `${asked.title} ${asked.message}`).join("; ");
    out.push(`| ${label} | ${(a?.asked ?? []).length} | ${(b?.asked ?? []).length} | ${cut(question, 80)} |`);
}
out.push("");

// The same write handed to OpenCode's `general` subagent through `task`.
out.push("### OpenCode 1.19.6: the write handed to the `general` subagent through `task`", "");
out.push(
    "| the person's lines | parent is named the tool | subagent is named the tool | tip: questions, memories | prototype: questions, memories | what the subagent's model was told (tip // prototype where it differs) |",
    "|---|---|---|---|---|---|",
);
const delegated = (file: string) => read(file).filter((line) => typeof line.delegated === "string");
const protoDelegated = delegated("opencode-prototype-final.jsonl");
for (const a of delegated("opencode-tip-final.jsonl")) {
    const b = protoDelegated.find((line) => line.delegated === a.delegated) ?? {};
    const cellOf = (line: Line) =>
        `${(line.asked ?? []).map((asked: Line) => asked.permission).join(",") || "none"}; ${memories(line.before)}→${memories(line.after)}`;
    const told = (line: Line) => cut(line.toldChild ?? line.toldParent ?? "", 110);
    out.push(
        `| \`${a.delegated}\` | ${a.parentHasTool ? "yes" : "no"} | ${(a.childTools ?? []).includes("eidnara_memory") ? "yes" : a.childReached ? "no" : "no subagent ran"} | ${cellOf(a)} | ${cellOf(b)} | ${told(a)}${told(a) === told(b) ? "" : ` // ${told(b)}`} |`,
    );
}
out.push("");

// `opencode run`, the person's own mark, and what "permission": "deny" leaves declared.
const headless = (file: string) => read(file).find((line) => typeof line.headless === "string") ?? {};
out.push("### OpenCode 1.19.6: `opencode run` under `\"permission\": {\"eidnara_memory\": \"ask\"}`, with no terminal", "");
out.push("| build | exit status | what the run printed | memories |", "|---|---|---|---|");
for (const [build, file] of [
    ["tip", "opencode-tip-final.jsonl"],
    ["prototype", "opencode-prototype-final.jsonl"],
] as const) {
    const line = headless(file);
    out.push(`| ${build} | ${line.status} | ${cut(line.stderr, 330)} | ${memories(line.before)}→${memories(line.after)} |`);
}
out.push("");
const mark = read("opencode-tip-final.jsonl").find((line) => typeof line.command === "string") ?? {};
out.push("### OpenCode 1.19.6: the person's own `/eidnara-memory-mark` under `\"permission\": \"deny\"` (tip)", "");
out.push("| typed | answer | questions |", "|---|---|---|");
out.push(`| list | ${cut(mark.list?.answer, 200)} | 0 |`);
out.push(`| mark_stale <id> | ${cut(mark.mark?.answer, 160)} | 0 |`);
out.push(`| mark_stale <id> --yes, typed again | ${cut(mark.confirmed?.answer, 200)} | ${(mark.asked ?? []).length} |`);
out.push("");
out.push("### OpenCode 1.19.6: the tools named to the model under a rule that denies them (tip)", "");
out.push("| the person's lines | plugins | tools named in the turn's request |", "|---|---|---|");
for (const line of read("opencode-tip-final.jsonl").filter((entry) => typeof entry.denyAll === "string")) {
    out.push(`| \`${line.rule}\` | ${line.denyAll} | ${(line.declared?.at(-1) ?? []).join(", ") || "none"} |`);
}
out.push("");
out.push("### Pi 1.10.0: what Pi's own switches leave named to the model (tip; `greet` is a tool of another extension)", "");
out.push("| the switch | tools named in the turn's request |", "|---|---|");
for (const line of read("pi-tip-final.jsonl").filter((entry) => typeof entry.control === "string")) {
    out.push(`| \`${line.control}\` | ${(line.tools ?? []).join(", ")} |`);
}
out.push("");
out.push("### The control of the rig: OpenCode's own question, seen (`\"permission\": \"ask\"`)", "");
out.push("| build | call | questions | answer | memories |", "|---|---|---|---|---|");
for (const [build, file] of [
    ["tip", "opencode-tip-final.jsonl"],
    ["prototype", "opencode-prototype-final.jsonl"],
] as const) {
    for (const line of read(file).filter((entry) => String(entry.rule ?? "").startsWith("control,"))) {
        const asked = (line.asked ?? []).map((entry: Line) => `${entry.permission} ${entry.patterns.join(",")}`).join("; ");
        out.push(`| ${build} | ${line.label} | ${asked || "none"} | ${cut(line.told, 60)} | ${memories(line.before)}→${memories(line.after)} |`);
    }
}
out.push("");
out.push("### OpenCode 1.19.6: a rule that the person types and the sentence that corrects it, read by automatic capture, under a rule that denies the tool (tip's daemon)", "");
out.push(
    "| the person's lines | sentences offered to capture | questions | memories: before, behind the rule, behind the correction | the list behind the rule | the list behind the correction |",
    "|---|---|---|---|---|---|",
);
const listed = (text: string): string =>
    cut(
        String(text ?? "")
            .split("\n")
            .filter((entry) => entry.startsWith("- mem_") || entry.startsWith("  "))
            .join(" "),
        150,
    );
for (const line of read("opencode-typed-under-deny.jsonl")) {
    out.push(
        `| \`${line.typed}\` | ${(line.offeredToCapture ?? []).length} of 2 | ${(line.asked ?? []).length} | ${memories(line.before)}→${memories(line.behindTheRule)}→${memories(line.after)} | ${listed(line.listBehindTheRule)} | ${listed(line.listBehindTheCorrection)} |`,
    );
}
out.push("");
out.push("### OpenCode 1.19.6: the question as the terminal draws it (prototype, `opencode attach` at a pseudo terminal of 140 columns; one run each)", "");
out.push("| the person's keys | the words on the screen | memories |", "|---|---|---|");
const words = (text: string, last: number): string =>
    String(text ?? "")
        .split("\n")
        .filter((line) => !/^[■⬝┃╹▀ ]*$/.test(line))
        .slice(-last)
        .join(" / ");
const once = read("opencode-terminal-prototype.jsonl")[0] ?? {};
const always = read("opencode-terminal-prototype-always.jsonl")[0] ?? {};
out.push(`| none yet: the question stands | ${cut(words(once.atTheQuestion, 17), 400)} | ${memories(once.before)} |`);
out.push(`| Enter (on "Allow once") | the call's line stays, the turn goes on | ${memories(once.before)}→${memories(once.after)} |`);
out.push(`| Right, Enter (on "Allow always") | ${cut(words(always.atAlways, 6), 300)} | ${memories(always.before)} |`);
out.push(`| Enter (on "Confirm") | the turn goes on | ${memories(always.before)}→${memories(always.after)} |`);
writeFileSync(join(HERE, "result-table.md"), `${out.join("\n")}\n`);
console.log(out.join("\n"));
