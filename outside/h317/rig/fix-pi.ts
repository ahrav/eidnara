// One-time edit of the seat's request on the tool mode: the second walk and OpenCode's terminal, added behind step 6.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-pi-session-reads-on-behind-taking-out.md";
let s = readFileSync(f, "utf8");
const a = "**What the sentence leaves the reader to believe, and what is so.**";
if (!s.includes(a)) throw new Error("nf");
const add = [
    "7. A second walk with two other people on fresh homes (fay loses, gus stays; `rig/walk.sh`, 05:51 to 05:59, `out/console.log` from line 1351) gave the same at each step: `pi mcp remove tidetool` at 05:55:46 and a Read answered `content` in both harnesses at 05:55:47; `kill -TERM 50971 53993` at 05:55:51.149, then Pi's call answered `content` under `call-1` from a gateway 7 seconds old and OpenCode's `Not connected`; `eidnara daemon stop` at 05:56:05.043 and `start` at 05:56:06.104, then fay's Pi answered `unavailable` once and `content` again from a gateway 0 seconds old, gus's Pi read again, and gus's OpenCode had lost the two tools.",
    "8. In OpenCode's terminal (gus, 06:08, `shots/gus-oc-*.txt`): behind the removal from `opencode.jsonc` and `kill -TERM 181294` the sidebar went on showing `MCP`, `• team Connected`, `• tidetool Connected`; the next request held neither of the two tools, and the sidebar still read `• tidetool Connected`. So the one screen that names the server says the opposite of what the session has.",
    "",
    "",
].join("\n");
s = s.replace(a, add + a);
s = s.replace("**Limits.** One run of each step in the harnesses' RPC and server modes and one in Pi's terminal; OpenCode's terminal was not driven.", "**Limits.** Two runs of each step in the harnesses' RPC and server modes, one in Pi's terminal and one of the removal and the end of the server in OpenCode's terminal.");
writeFileSync(f, s);
