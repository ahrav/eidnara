// Where the names of Eidnara's tools stand in the first conversation request of a session: bun probe1.ts <lane> <label>...
import { readFileSync } from "node:fs";
const [lane, ...labels] = process.argv.slice(2);
for (const label of labels) {
    const recs = readFileSync(`/data/tsw/tmp/h252.y1G6YZ/peer-${lane}/logs/${label}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
    const r = recs.find((x) => x.caller === "conversation");
    const system = (r.body?.system ?? []).map((b: any) => b.text ?? "").join("\n");
    const msgs = (r.body?.messages ?? []).map((m: any) => (m.content ?? []).map((b: any) => b.text ?? "").join("\n"));
    const count = (t: string, w: string) => t.split(w).length - 1;
    console.log(label, "bytes", r.bytes, "system chars", system.length, "messages", msgs.length, msgs.map((m: string) => m.length).join(","));
    for (const w of ["eidnara_memory", "eidnara_search", "eidnara_note", "eidnara_reduce", "project-memory", "session-history", "Eidnara", "memory"]) console.log("   ", w, "system", count(system, w), "messages", count(msgs.join("\n"), w), "tool descriptions", count(JSON.stringify(r.body?.toolConfig ?? {}), w));
    const at = system.indexOf("eidnara_memory");
    if (at >= 0) console.log("    system near eidnara_memory:", JSON.stringify(system.slice(Math.max(0, at - 300), at + 300)));
    const head = system.search(/Eidnara|eidnara/);
    if (head >= 0) console.log("    first mention in system:", JSON.stringify(system.slice(Math.max(0, head - 200), head + 500)));
}
