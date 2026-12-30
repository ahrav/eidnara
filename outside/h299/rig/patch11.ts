// Seat h299: a rule and its correction across a change of the name. The scripted extractor proposes a replacement of a
// stored rule on the same subject where the daemon allows one (`can_replace`), as a model that follows the capture
// instructions does; the act `d:<branch>:<mark>` types "We always deploy from the <branch> branch in the zqwalk project <mark>.": bun patch11.ts
import { readFileSync, writeFileSync } from "node:fs";
const swap = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 60)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
swap("peer.ts", [
    [
        "                    const memory: Record<string, unknown> = { category: \"PROJECT_RULES\", content: quote, quote, lifetime: \"lasting\", speaker: \"user\" };\n                    if (same) memory.duplicate_of = same.id;",
        "                    const memory: Record<string, unknown> = { category: \"PROJECT_RULES\", content: quote, quote, lifetime: \"lasting\", speaker: \"user\" };\n                    if (same) memory.duplicate_of = same.id;\n                    // A rule on where the project deploys from changes the stored rule of another branch, where one may be replaced.\n                    const branch = branchOf(quote);\n                    const old = branch === undefined ? [] : existing.filter((e) => e.can_replace === true && branchOf(existingText(e)) !== undefined && branchOf(existingText(e)) !== branch);\n                    if (old.length > 0) {\n                        memory.replaces = (old[0] as Existing).id;\n                        if (old.length > 1) memory.also_replaces = old.slice(1).map((e) => e.id);\n                    }",
    ],
    ["const markOf = (text: string)", "const branchOf = (text: string): string | undefined => /deploy from the (\\w+) branch/i.exec(text)?.[1]?.toLowerCase();\nconst markOf = (text: string)"],
    [
        "        return { caller: \"statement_change\", reply: { kind: \"text\", text: JSON.stringify({ changes: [] }) } };",
        "        return { caller: \"statement_change\", reply: { kind: \"text\", text: changeAnswer(lastUser) } };",
    ],
    [
        "function classifyAnswer(prompt: string): string {",
        "/** What a model that follows the instructions says of a message beside the statements that were delivered: a rule on the\n * deploy branch replaces a delivered rule of another branch. */\nfunction changeAnswer(lastUser: string): string {\n    let parsed: { delivered?: Array<{ id: string; text?: string; statement?: string }>; message?: unknown } = {};\n    try {\n        parsed = JSON.parse(lastUser.slice(lastUser.indexOf(\"{\")));\n    } catch {\n        return JSON.stringify({ changes: [] });\n    }\n    const message = typeof parsed.message === \"string\" ? parsed.message : JSON.stringify(parsed.message ?? \"\");\n    const changes: Record<string, unknown>[] = [];\n    for (const quote of sentences(message)) {\n        const branch = branchOf(quote);\n        if (!FACT.test(quote) || branch === undefined) continue;\n        const target = (parsed.delivered ?? []).find((d) => {\n            const t = String(d.text ?? d.statement ?? JSON.stringify(d));\n            return branchOf(t) !== undefined && branchOf(t) !== branch;\n        });\n        if (target) changes.push({ quote, changes: target.id, how: \"replaces\", speaker: \"user\", sure: true });\n    }\n    return JSON.stringify({ changes });\n}\n\nfunction classifyAnswer(prompt: string): string {",
    ],
]);
swap("story.ts", [
    [
        "    } else if (kind === \"q\") {",
        "    } else if (kind === \"d\") {\n        const mark = a.split(\":\")[2] as string;\n        const answer = await open.prompt(`We always deploy from the ${arg} branch in the zqwalk project ${mark}.`);\n        const captured = await waitFor(() => extractorHolds(label, mark), 30_000, 500);\n        if (captured) await waitFor(() => disk(root).held.some((h) => h.mark === mark && h.decisions.length > 0), 15_000, 500);\n        await sleep(1_500);\n        seen.push({ ...base, answer: short(answer, 200), extractorAsked: extractorAsked(label, mark), extractorAnswered: extractorHolds(label, mark), extractorSaid: peerRecords(lane, label).filter((r) => (r.caller === \"memory_capture\" || r.caller === \"statement_change\") && (r.reply?.text ?? \"\").includes(mark)).map((r) => `${r.caller}: ${(r.reply?.text ?? \"\").slice(0, 400)}`), onDisk: ownerLine(root, mark), ms: Date.now() - t });\n    } else if (kind === \"q\") {",
    ],
    [
        "const allMarks: string[] = [...new Set(story.epochs.flatMap((e) => e.do.filter((a) => /^(c|w|n|q|say|mark):/.test(a)).map((a) => a.split(\":\")[1] as string)))];",
        "const allMarks: string[] = [...new Set(story.epochs.flatMap((e) => e.do.filter((a) => /^(c|w|n|q|d|say|mark):/.test(a)).map((a) => (a.startsWith(\"d:\") ? a.split(\":\")[2] : a.split(\":\")[1]) as string)))];",
    ],
]);
let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
const story = (id: string, title: string, n1: string, n2: string, n3: string[]): string => `    ${id}: {
        title: "${title}",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: ${n1}, do: ["d:release:zq${id.slice(1)}d1", "read"] },
            { tag: "e2", name: ${n2}, do: ["read", "d:main:zq${id.slice(1)}d2", "read"] },
${n3.map((n, i) => `            { tag: "e${i + 3}", name: ${n}, do: ["read"] },`).join("\n")}
        ],
    },
`;
st = st.replace(
    end,
    `${story("s21", "a rule of before the name, corrected under the name", "null", "A", ["A", "null"])}${story("s22", "the control: a rule and its correction, both under no name", "null", "null", ["null"])}${story("s23", "a rule of the name, corrected once the name was taken out", "A", "null", ["A", "null"])}${story("s24", "the control: a rule and its correction, both under the name", "A", "A", ["A"])}} as unknown as Record<string, Story>);\n`,
);
writeFileSync("stories.ts", st);
let tb = readFileSync("table.ts", "utf8");
tb = tb.replace('const m = /^(c|w|n|say|q):(.+)$/.exec(a.act);', 'const m = /^(c|w|n|say|q):(.+)$/.exec(a.act) ?? (/^d:/.test(a.act) ? (["", "c", a.act.split(":")[2]] as unknown as RegExpExecArray) : null);');
writeFileSync("table.ts", tb);
console.log("patched");
