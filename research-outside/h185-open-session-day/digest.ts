// Prints what one logged model request held of project memory. Usage: bun digest.ts <seq> [<seq>...]
import { readFileSync } from "node:fs";
const LOG = process.env.H185_MODEL_LOG ?? "/data/tsw/tmp/h185.lktZ/proxy/model-requests.jsonl";
const RULES: Record<string, string> = JSON.parse(
    readFileSync(process.env.H185_NAMES ?? "/data/tsw/tmp/h185.lktZ/proxy/names.json", "utf8"),
);
const rows = readFileSync(LOG, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const TAGS = ["project-memory", "memory-updates", "new-notes", "new-memories", "system-reminder", "eidnara-search-hint", "session-history", "session-history-since", "new-history_segments"];
for (const want of process.argv.slice(2).map(Number)) {
    const r = rows.find((x) => x.seq === want);
    if (!r) { console.log(`seq ${want}: not found`); continue; }
    const whole = `${r.system}\n\u0000\n${r.messages}`;
    const end = whole.lastIndexOf("</project-memory>");
    const start = whole.lastIndexOf("<project-memory>", end);
    const block = end < 0 || start < 0 ? "" : whole.slice(start, end + "</project-memory>".length);
    const where = start < 0 ? "none" : start < r.system.length ? "system" : "messages";
    const blocks = whole.split("<project-memory>").length - 1;
    const outside = start < 0 ? whole : whole.slice(0, start) + whole.slice(end);
    const inBlock = Object.entries(RULES).filter(([, s]) => block.includes(s)).map(([k]) => k);
    const elsewhere = Object.entries(RULES).filter(([, s]) => outside.includes(s)).map(([k]) => k);
    const tags = TAGS.filter((t) => r.messages.includes(`<${t}>`) || (t !== "project-memory" && false));
    console.log(`seq ${r.seq} ${r.at} ${r.caller} ua=${String(r.userAgent).slice(0, 24)} block@${where} (opening tags in request: ${blocks}) bytes=${block.length}`);
    console.log(`  rules in block: ${inBlock.join(" ") || "-"}`);
    console.log(`  rule text outside the block: ${elsewhere.join(" ") || "-"}`);
    console.log(`  tags in messages: ${tags.join(" ") || "-"}`);
    if (process.env.H185_SHOW_BLOCK) console.log(block.split("\n").map((l) => `  | ${l}`).join("\n"));
}
