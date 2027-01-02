// Formats rows.jsonl as the text of the walks, in parts of at most 14,000 characters each.
import { readFileSync, writeFileSync } from "node:fs";
const rows = readFileSync("rows.jsonl", "utf8").trim().split("\n").map((l) => JSON.parse(l));
const mine: Record<number, string> = {
  2: "MY HARNESS, not the build: the walk's scene name made the data root 86 bytes long, past the 84 that a data root may have, so the start was refused; the walk below it is the same walk under a short name.",
  27: "MY HARNESS, not the build: my walk sent 60 puts right behind a start and did not send again the ones that were answered `unavailable` while the store opened, as a host does; 15 were written and 15 were exported. The walk below it sends each write again until it is written.",
  28: "MY HARNESS, not the build: the export ran while the store was still starting and was refused with `store_starting`; my walk went on without a file. The walk below it waits for the store.",
  36: "MY HARNESS, not the build, in the step `room again`: strace takes no SIGTERM under `-o` with a command, so the refusal stood for the whole 60 s (61 calls refused) and no room came back; the steps ahead of it and the restart behind it are as run. The walk of the same name below it ends strace with SIGINT under `-I 2`.",
  37: "MY HARNESS, not the build, in the step `room again`, as the row above.",
};
const blocks = rows.map((r: any, i: number) => {
  const head = `### ${i + 1}. ${r.walk}\n\nPair: ${r.pair}. Verdict: ${mine[i] ? "no verdict (superseded)" : r.verdict}.\n`;
  const note = mine[i] ? `\n${mine[i]}\n` : "";
  const steps = r.steps.map((s: string) => `- ${s}`).join("\n");
  const cells = `\nGap told: ${r.gap}\nTwice: ${r.twice}\nBack: ${r.back}${r.note ? `\nNote: ${r.note}` : ""}\n`;
  return head + note + "\n" + steps + "\n" + cells;
});
const parts: string[] = [];
let cur = "";
for (const b of blocks) {
  if (cur.length + b.length > 13200 && cur) { parts.push(cur); cur = ""; }
  cur += b + "\n";
}
if (cur) parts.push(cur);
parts.forEach((p, i) => writeFileSync(`walks-part${i + 1}.md`, p));
console.log(parts.map((p) => p.length));
