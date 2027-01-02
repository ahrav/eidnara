// The hand-over, read twice: what was kept for the one who left is stored for one person by a first import; a second
// import of the same file names another person for him, then his own name, then nobody. README: "A later import names
// each person that an earlier one named, by the same new name: one that gives the author of a memory that stands another
// name is refused".
import { Gateway, scene, stop, host, extraction } from "./lib";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const a = scene("ia");
const b = scene("ib");
const op = (s: any, args: string[]) => {
    const ran = host(s, args);
    return `${ran.status}: ${ran.out.trim()} | ${ran.err.trim().split("; data root")[0].slice(0, 330)}`;
};
const finds = async (s: any, name: string) => {
    const g = new Gateway(s, `${name}-reader`);
    await g.bind("ward", name, "s-1");
    const found = await g.find("branch prefix diff pager zqt01 zqm01");
    const out = [];
    for (const r of found.results ?? []) out.push({ summary: (await g.read(r.key, r.revision)).content?.summary, provenance: r.provenance });
    await g.end();
    return out;
};
try {
    const mirel = new Gateway(a, "mirel");
    const tovik = new Gateway(a, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1");
    for (const [g, id, text, word] of [[mirel, "m-1", "Show me every diff in the pager zqm01.", "zqm01"], [tovik, "t-1", "Start every branch name with the prefix zqt01.", "zqt01"]] as const) {
        await g.offer(user(id, text));
        const w = await g.work();
        await g.result(w.work_id, extraction(w, [word]));
    }
    await mirel.end();
    await tovik.end();
    op(a, ["workspace", "archive", "--workspace", "ward", "--operator", "op-1"]);
    const file = join(a.root, "ward.export.jsonl");
    rows["0_export"] = op(a, ["workspace", "export", "--workspace", "ward", "--operator", "op-1", "--to", file]);
    const imp = (...names: string[]) => op(b, ["workspace", "import", "--workspace", "ward", "--operator", "op-1", "--from", file, ...names.flatMap((n) => ["--principal", n])]);
    rows["1_first_import_tovik_is_mirel"] = imp("mirel=mirel", "tovik=mirel");
    rows["1_mirel_finds"] = await finds(b, "mirel");
    rows["2_second_import_tovik_is_nina"] = imp("mirel=mirel", "tovik=nina");
    rows["3_third_import_tovik_is_tovik"] = imp("mirel=mirel", "tovik=tovik");
    rows["4_fourth_import_naming_mirel_alone"] = imp("mirel=mirel");
    rows["5_fifth_import_naming_nobody"] = imp();
    rows["6_mirel_finds"] = await finds(b, "mirel");
    rows["6_nina_finds"] = await finds(b, "nina");
    rows["6_tovik_finds"] = await finds(b, "tovik");
    rows["7_show"] = op(b, ["workspace", "show", "--workspace", "ward"]);
} finally {
    stop(a);
    stop(b);
}
console.log(JSON.stringify(rows, null, 1));
