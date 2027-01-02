// "The day on which the one who stays is handed something by the one who left": the hand-over's own verb for it, `workspace
// import --principal tovik=mirel`, under a second data root. Tovik's statement stands corrected once by himself (an old
// value zqt20 and the value that replaced it, zqt21). What Mirel finds, reads and is listed in a lease behind the import,
// and whether the old value that he took back comes back as a live statement of hers.
import { Gateway, scene, stop, host, extraction, count, scan } from "./lib";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const user = (id: string, text: string) => [{ id, by: "user", text }];
const rows: Record<string, unknown> = {};
const a = scene("ra");
const b = scene("rb");
const op = (s: any, args: string[]) => {
    const ran = host(s, args);
    return `${ran.status}: ${ran.out.trim()} | ${ran.err.trim().split("; data root")[0].slice(0, 400)}`;
};
const state = async (g: Gateway, id: string, text: string, replacesWord?: string) => {
    await g.offer(user(id, text));
    let w: any = { outcome: "idle" };
    for (let t = 0; t < 20 && w.outcome !== "work"; t += 1) {
        w = await g.work();
        if (w.outcome !== "work") await new Promise((r) => setTimeout(r, 300));
    }
    const prompt = JSON.parse(w.prompt);
    const src = prompt.messages[0];
    const memory: any = { category: "CONFIG_VALUES", content: src.text, quote: src.text, speaker: "user", lifetime: "lasting" };
    const target = replacesWord ? (prompt.existing_memories as any[]).find((e) => e.content.includes(replacesWord)) : undefined;
    if (target) memory.replaces = target.id;
    const outcome = (await g.result(w.work_id, JSON.stringify({ version: 1, decisions: [{ message_id: src.id, memories: [memory] }] }))).outcome;
    return { listed: prompt.existing_memories, replaces: target?.id ?? null, outcome };
};
const view = async (g: Gateway) => {
    const found = await g.find("branch prefix zqt20 zqt21 zqt22 zqm01 diff pager");
    const out = [];
    for (const r of found.results ?? []) {
        const read = await g.read(r.key, r.revision);
        out.push({ key: r.key, revision: r.revision, provenance: r.provenance, label: r.label, summary: read.content?.summary });
    }
    return out;
};
try {
    const mirel = new Gateway(a, "mirel");
    const tovik = new Gateway(a, "tovik");
    await mirel.bind("ward", "mirel", "s-1");
    await tovik.bind("ward", "tovik", "s-1");
    await state(mirel, "m-1", "Show me every diff in the pager zqm01.");
    await state(tovik, "t-1", "Start every branch name with the prefix zqt20.");
    rows.A_tovik_corrects_himself = await state(tovik, "t-2", "Start every branch name with the prefix zqt21 from now on, not zqt20.", "zqt20");
    rows.A_tovik_view = await view(tovik);
    rows.A_mirel_view = await view(mirel);
    await mirel.end();
    await tovik.end();
    rows.A_archive = op(a, ["workspace", "archive", "--workspace", "ward", "--operator", "op-1"]);
    const file = join(a.root, "ward.export.jsonl");
    rows.A_export = op(a, ["workspace", "export", "--workspace", "ward", "--operator", "op-1", "--to", file]);
    const text = readFileSync(file, "utf8");
    rows.file_lines = text.split("\n").filter(Boolean).map((l) => {
        const line = JSON.parse(l);
        return line.object_id ? { object_id: line.object_id, replaces: line.replaces, revision: line.revision, state: line.state, summary: line.summary, own: line.own?.slice(0, 22), rationale_members: line.rationale ? Object.keys(JSON.parse(line.rationale || "{}")) : [] } : line;
    });
    rows.B_import_handing_his_to_her = op(b, ["workspace", "import", "--workspace", "ward", "--operator", "op-1", "--from", file, "--principal", "mirel=mirel", "--principal", "tovik=mirel"]);
    rows.B_show = op(b, ["workspace", "show", "--workspace", "ward"]);
    const m2 = new Gateway(b, "mirel");
    const t2 = new Gateway(b, "tovik");
    await m2.bind("ward", "mirel", "s-1");
    await t2.bind("ward", "tovik", "s-1");
    rows.B_mirel_view = await view(m2);
    rows.B_new_tovik_view = await view(t2);
    rows.B_mirel_lease_for_a_near_sentence = await state(m2, "m-9", "Start every branch name with the prefix zqm22 from now on, not zqt21.", "zqt21");
    rows.B_mirel_view_after = await view(m2);
    rows.B_zqt20_under_the_data_root = scan(join(b.root, "data"), ["zqt20"]);
    await m2.end();
    await t2.end();
} finally {
    stop(a);
    stop(b);
}
console.log(JSON.stringify(rows, null, 1));
