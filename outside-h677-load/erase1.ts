// Seat h677: one look at the time of an erase: with the asking gateway still bound, and with no gateway of the seat bound.
import { Gateway, hostCmd } from "./lib";
import { tag } from "./gen";
const [root, projDir, baseText] = process.argv.slice(2);
const dir = `${projDir}/proj-04`;
const base = Number(baseText);
for (const [label, idxs] of [["gateway still bound", [base, base + 6, base + 12]], ["no gateway bound", [base + 18, base + 24, base + 30]]] as [string, number[]][]) {
  for (const idx of idxs) {
    const g = new Gateway(root);
    await g.bind("proj-04", "alice", { directory: dir, existing_project: true, host_session: `erase1-${idx}` });
    const f = await g.find(tag("a", 4, idx), 5);
    const hit = (f.answer.results ?? [])[0];
    if (label === "no gateway bound") await g.close();
    if (!hit) { console.log(`${label}: no hit for ${idx}`); if (label !== "no gateway bound") await g.close(); continue; }
    const e = await hostCmd(root, ["workspace", "erase-record", "--workspace", "any", "--directory", dir, "--key", hit.key, "--operator", "h677", "--principal", "alice"]);
    console.log(`${label}: ${e.ms.toFixed(0)} ms exit ${e.code} ${e.out.trim()}`);
    if (label !== "no gateway bound") await g.close();
  }
}
