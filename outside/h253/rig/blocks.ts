// Seat h253: where the product's text stands in two requests of p1: opening 3 (tools missing) and opening 4 (a new session).
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h253.cpI0yr";
for (const l of ["offon-3", "offon-4"]) {
    const r = readFileSync(`${S}/peer-p1/logs/${l}.jsonl`, "utf8").split("\n").filter(Boolean).map((x) => JSON.parse(x)).filter((x) => x.caller === "conversation")[0];
    console.log(`== ${l} ${r.bytes} bytes; system ${r.body.system.map((s: { text?: string }) => (s.text ?? "").length)}`);
    const all = `${r.body.system.map((s: { text?: string }) => s.text ?? "").join("\n@@\n")}`;
    for (const m of all.matchAll(/.{0,100}(eidnara|project-memory).{0,120}/gi)) console.log("  sys:", m[0].slice(0, 240));
    for (const m of r.body.messages) for (const c of m.content) if (/project-memory/.test(c.text ?? "")) console.log("  msg", m.role, (c.text as string).length, "chars:", (c.text as string).slice(0, 220).replaceAll("\n", " | "));
}
