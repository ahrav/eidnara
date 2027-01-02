// Seam "the day one of them leaves", by the README's "Handing one workspace's memory to another data root": a workspace of
// two named people is written to a file and stored under a second data root, where only the one who stays is named.
import { Gateway, scene, stop, host, extraction, count, envOf } from "./lib";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const M_OWN = "Show me every diff in the pager zqm01.";
const M_PUT = "The nightly build writes every log below the directory zqm02.";
const T_OWN = "Start every branch name with the prefix zqt01.";
const T_PUT = "The release branch is cut on the first Monday zqt02.";
const T_FIX = "The nightly build writes every log below the directory zqt03.";
const user = (id: string, text: string) => [{ id, by: "user", text }];
const content = (summary: string) => ({ content: { category: "FACT", summary, rationale: "" } });
const rows: Record<string, unknown> = {};
const a = scene("la");
const b = scene("lb");
const view = async (g: Gateway) => {
    const found = await g.find("zqm01 zqm02 zqt01 zqt02 zqt03 diff pager nightly build branch release prefix Monday");
    const out = [];
    for (const r of found.results ?? []) {
        const read = await g.read(r.key, r.revision);
        out.push({ key: r.key, revision: r.revision, provenance: r.provenance, summary: read.content?.summary, read_provenance: read.provenance });
    }
    return { sources: found.sources, results: out };
};
const capture = async (g: Gateway, id: string, text: string, word: string) => {
    await g.offer(user(id, text));
    const w = await g.work();
    return (await g.result(w.work_id, extraction(w, [word]))).outcome;
};
const op = (s: any, args: string[]) => {
    const ran = host(s, args);
    return { status: ran.status, out: ran.out.trim(), err: ran.err.trim() };
};
try {
    const mirel = new Gateway(a, "mirel");
    const tovik = new Gateway(a, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1");
    rows.mirel_captures = await capture(mirel, "m-own", M_OWN, "zqm01");
    rows.tovik_captures = await capture(tovik, "t-own", T_OWN, "zqt01");
    const mPut = await mirel.write("w-m-1", { put: content(M_PUT) });
    const tPut = await tovik.write("w-t-1", { put: content(T_PUT) });
    rows.tovik_corrects_mirels_put = await tovik.write("w-t-2", { correct: { key: mPut.key, revision: mPut.revision, ...content(T_FIX) } });
    rows.A_mirel_view = await view(mirel);
    rows.A_tovik_view = await view(tovik);
    await mirel.end();
    await tovik.end();
    rows.A_show = op(a, ["workspace", "show", "--workspace", "ward"]);
    rows.A_archive = op(a, ["workspace", "archive", "--workspace", "ward", "--operator", "op-1"]);
    const file = join(a.root, "ward.export.jsonl");
    rows.A_export = op(a, ["workspace", "export", "--workspace", "ward", "--operator", "op-1", "--to", file]);
    const text = readFileSync(file, "utf8");
    rows.file_lines = text.split("\n").filter(Boolean).length;
    rows.file_words = Object.fromEntries(["zqm01", "zqm02", "zqt01", "zqt02", "zqt03", "mirel", "tovik"].map((w) => [w, count(text, w)]));
    rows.file_first_line = text.split("\n")[0];
    rows.file_line_keys = text.split("\n").filter(Boolean).slice(1, -1).map((l) => Object.keys(JSON.parse(l)).join(","));

    // Under the second data root: the one who stays is named, the one who left is not.
    rows.B_show_before = op(b, ["workspace", "show", "--workspace", "ward"]);
    rows.B_import_naming_mirel_alone = op(b, ["workspace", "import", "--workspace", "ward", "--operator", "op-1", "--from", file, "--principal", "mirel=mirel"]);
    rows.B_show_after_1 = op(b, ["workspace", "show", "--workspace", "ward"]);
    rows.B_import_naming_mirel_and_dropping = op(b, ["workspace", "import", "--workspace", "ward", "--operator", "op-1", "--from", file, "--principal", "mirel=mirel", "--drop-unnamed-authors"]);
    rows.B_show_after_2 = op(b, ["workspace", "show", "--workspace", "ward"]);
    const m2 = new Gateway(b, "mirel");
    const t2 = new Gateway(b, "tovik");
    const n2 = new Gateway(b, "nina");
    await m2.bind("ward", "mirel", "s-1");
    await t2.bind("ward", "tovik", "s-1");
    await n2.bind("ward", "nina", "s-1");
    rows.B_mirel_view = await view(m2);
    rows.B_new_tovik_view = await view(t2);
    rows.B_nina_view = await view(n2);
    await m2.end();
    await t2.end();
    await n2.end();
} finally {
    stop(a);
    stop(b);
}
console.log(JSON.stringify(rows, null, 1));
