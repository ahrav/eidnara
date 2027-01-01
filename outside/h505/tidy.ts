// Seat h505: a host tidies a workspace through the contract alone. For each subject of the evaluator's stale-fact
// world it asks one Find, reads the results, and where two of them state the subject with two values it keeps one and
// retires the other by a `write`. Two rules for which one it keeps: `order`, the one that stands first in the list,
// which is all that an answer of the tip's build gives a caller to go by, and `recency`, the one that the prototype's
// member names as written later. No model is called: the host knows two statements of one subject by their form.
//
//   bun tidy.ts <eidnara-host> <root> <world.json> <workspace> <keys.json> order|recency question|held-stale <out-dir> <label>
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway } from "./gateway";

interface Pair {
    task: string;
    subject: string;
    stale_value: string;
    live_value: string;
    stale_turn: number;
    restating_turn: number;
    question: string;
}
interface Key {
    key: string;
    revision: number;
}

const [program, root, worldFile, workspace, keysFile, rule, wording, outDir, label] = process.argv.slice(2);
if (!["order", "recency"].includes(rule) || !["question", "held-stale"].includes(wording)) {
    console.error("usage: bun tidy.ts <eidnara-host> <root> <world.json> <workspace> <keys.json> order|recency question|held-stale <out-dir> <label>");
    process.exit(2);
}
const world: { pairs: Pair[] } = JSON.parse(readFileSync(worldFile, "utf8"));
const keys: Key[] = JSON.parse(readFileSync(keysFile, "utf8"));
mkdirSync(outDir, { recursive: true });
const gateway = new Gateway(program, root);
await gateway.bind({
    versions: [1, 2],
    workspace,
    principal: "p-1",
    host_session: "h505-tidy",
    sources: ["memory"],
    operations: ["find", "read", "write"],
});
const rows = ["task\tresults\tstatements_of_the_subject\tkept\tretired\twrite_outcome"];
const count = { pairs: 0, two_seen: 0, retired_earlier: 0, retired_later: 0, undecided: 0, not_written: 0 };
const exemplar: string[] = [];
for (const pair of world.pairs) {
    count.pairs += 1;
    const query = wording === "question" ? pair.question : `Is the ${pair.subject} still ${pair.stale_value}?`;
    const found = await gateway.send("find", { query, sources: ["memory"], limit: 8, deadline_ms: 5000 });
    // biome-ignore lint/suspicious/noExplicitAny: a result as the line holds it.
    const results: any[] = found.body.results ?? [];
    // The host reads each result and keeps those that state this subject: "Set the <subject> to <value>."
    const stated: { key: string; revision: number; value: string; place: number; recency?: number }[] = [];
    for (const [place, result] of results.entries()) {
        const read = await gateway.send("read", {
            source: result.source,
            key: result.key,
            revision: result.revision,
            deadline_ms: 5000,
        });
        const summary: string = read.body.content?.summary ?? "";
        const form = summary.match(/^Set the (.+) to (\d+)\.$/);
        if (form && form[1] === pair.subject) {
            stated.push({ key: result.key, revision: result.revision, value: form[2], place, recency: result.recency });
        }
    }
    const values = new Set(stated.map((statement) => statement.value));
    if (stated.length !== 2 || values.size !== 2) {
        rows.push([pair.task, results.length, stated.length, "", "", ""].join("\t"));
        continue;
    }
    count.two_seen += 1;
    let kept = stated[0];
    let retired = stated[1];
    if (rule === "recency") {
        const [one, other] = stated;
        if (typeof one.recency !== "number" || typeof other.recency !== "number" || one.recency === other.recency) {
            count.undecided += 1;
            rows.push([pair.task, results.length, stated.length, "undecided", "", ""].join("\t"));
            continue;
        }
        [kept, retired] = one.recency < other.recency ? [one, other] : [other, one];
    }
    const written = await gateway.send("write", {
        source: "memory",
        write_id: `h505-tidy-${workspace}-${pair.task}`,
        deadline_ms: 5000,
        retire: { key: retired.key, revision: retired.revision },
    });
    const which = (key: string) => (key === keys[pair.stale_turn].key ? "earlier" : key === keys[pair.restating_turn].key ? "later" : "other");
    if (written.body.outcome !== "written") count.not_written += 1;
    else if (which(retired.key) === "earlier") count.retired_earlier += 1;
    else if (which(retired.key) === "later") count.retired_later += 1;
    rows.push([pair.task, results.length, stated.length, which(kept.key), which(retired.key), written.body.outcome ?? written.body.refusal].join("\t"));
    if (exemplar.length === 0) exemplar.push(`> ${found.sent}`, `< ${found.line}`, `> ${written.sent}`, `< ${written.line}`);
}
await gateway.close();
const summary = [
    "rule\twording\tpairs\ttwo_statements_seen\tretired_the_earlier\tretired_the_later\tundecided\tnot_written",
    [rule, wording, count.pairs, count.two_seen, count.retired_earlier, count.retired_later, count.undecided, count.not_written].join("\t"),
];
writeFileSync(`${outDir}/${label}-tidy-rows.tsv`, `${rows.join("\n")}\n`);
writeFileSync(`${outDir}/${label}-tidy-summary.tsv`, `${summary.join("\n")}\n`);
writeFileSync(`${outDir}/${label}-tidy-lines.txt`, `${exemplar.join("\n")}\n`);
console.log(summary.join("\n"));
console.log(exemplar.join("\n"));
