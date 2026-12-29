// Mends three places of the matrix's fourth part.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-matrix-4.md";
let t = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
rep("no other record of the source matched, …` (611 characters).", "no other record of the source matched, …` (534 characters, the same behind every Find).");
rep("`eidnara daemon status` read `Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0` and `stored 64` before and after.", "`eidnara daemon status` behind it read `Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0`, and its count of stored messages (64, all of Pi's sessions) stood the same at the end of the walk.");
rep("one 7-turn session of OpenCode without the plugin, 36,482 to 41,314 bytes a request,", "one session of six typed lines in OpenCode without the plugin, 36,482 to 41,314 bytes a request,");
writeFileSync(f, t);
console.log("mended");
// The line of the memory switch.
{
    let u = readFileSync(f, "utf8");
    if (!u.includes("read when the binding is made (L1151)")) throw new Error("missing L1151");
    u = u.replace("read when the binding is made (L1151)", "read when the binding is made (L1118)");
    writeFileSync(f, u);
}
