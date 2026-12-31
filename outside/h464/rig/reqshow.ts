// h464 rig: what a model of Eidnara's own was shown around a text. usage: bun reqshow.ts PEER.jsonl TEXT [WIDTH] [all]
// prints, for each request that is not the harness's own conversation (or for each request with `all`), the caller and the
// text around the first place of TEXT in the request's messages.
import { readFileSync } from "node:fs";
const [file, text, width, all] = process.argv.slice(2) as [string, string, string | undefined, string | undefined];
const w = Number(width ?? 500);
for (const line of readFileSync(file, "utf8").split("\n")) {
    if (!line.includes(text)) continue;
    let rec: { at?: string; caller?: string; isTitle?: boolean; body?: string };
    try { rec = JSON.parse(line); } catch { continue; }
    if (rec.caller === "conversation" && !all) continue;
    let body: { system?: Array<{ text?: string }>; messages?: Array<{ role?: string; content?: Array<{ text?: string }> }> };
    try { body = JSON.parse(rec.body ?? "{}"); } catch { continue; }
    const flat = (body.messages ?? []).map((m) => `<<${m.role}>> ${(m.content ?? []).map((c) => c.text ?? JSON.stringify(c)).join(" | ")}`).join("\n");
    const at = flat.indexOf(text);
    if (at < 0) continue;
    console.log(`== ${rec.at} caller=${rec.caller}${rec.isTitle ? " (title)" : ""} system: ${(body.system ?? []).map((s) => s.text ?? "").join(" ").replace(/\s+/g, " ").slice(0, 90)}`);
    console.log(flat.slice(Math.max(0, at - w), at + text.length + w / 2));
    console.log("==");
}
