// The second harness by hand: OpenCode at the same checkout asks for the decision and corrects it.
import { eidnara, type Lane, now, OcSession, peerRecords, personEnv, S, setCell, sleep, waitFor } from "./lib";
const lane: Lane = { name: "a", port: 18301 };
const cell = "trial1";
const root = `${S}/w/${cell}`;
const env = personEnv(lane, `${S}/d/${cell}`, `${S}/hl-a`, "i-rel");
setCell(lane, `${cell}-s2`);
console.log(now(), "open OpenCode");
const oc = await OcSession.open(`${root}/repo`, env, `${root}/oc-s2.jsonl`);
console.log(now(), "opened", oc.id, "told:", oc.told);
console.log(now(), "answer:", await oc.prompt("Which branch do we deploy from?"));
console.log(now(), "answer:", await oc.prompt("No: we deploy from the main branch only."));
const seen = await waitFor(() => peerRecords(lane, `${cell}-s2`).filter((r) => r.caller === "memory_capture" || r.caller === "statement_change").length > 0, 90_000);
await sleep(3000);
console.log(now(), "extractor asked:", seen, "told:", oc.told);
console.log(now(), "list:", await oc.command("eidnara-memory-mark", "list"));
await oc.quit();
console.log(now(), "quit; stderr tail:", oc.stderr.slice(-800));
for (const r of peerRecords(lane, `${cell}-s2`)) console.log(r.at, r.caller, r.agent?.slice(0, 40), JSON.stringify(r.reply ?? r.host ?? "").slice(0, 400));
