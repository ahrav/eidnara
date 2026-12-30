// One-time edit of the seat's table, part 2, and of its result: the tool mode at a fold at work, as run.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-table-2-the-membership.md";
let s = readFileSync(f, "utf8");
const a = "| **Tool mode, a fold at work** | Not run: a fold is the plugin's and touches no server; the server reads on as in the idle row. | | | |";
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, "| **Tool mode, a fold at work**, on the tip's build with a further member, ivy (Pi: the summarizer's request 06:26:55.976 with 2 of the words, the registration removed 06:26:56.920, the server ended 06:26:57.241, the summary back 06:27:04.978. OpenCode: 06:27:17.801 with 2, removed 06:27:18.849, ended 06:27:18.857, back 06:27:26.803) | Typed: `pi mcp remove tidetool` or the edit of `opencode.jsonc`, then `kill -TERM`. Told: `Removed global MCP server \"tidetool\" …`. | The summary comes back 8 seconds behind the take-back; one request later the request holds 2 of the words, both in the summary. Her next Read in **Pi** answers the text (`call-1`, a gateway 1 second old); in **OpenCode** the tool is gone. Told: nothing. | | C in part, T |");
writeFileSync(f, s);
const r = "/home/tsw/requests/OUTSIDE-use-result.md";
let t = readFileSync(r, "utf8");
const b = "Not run: a real model (no agent's reaction to `denied` was observed), Claude Code, the tool mode at a fold at work, a membership by a shared `principal` name or by one account (seat h239 walked that), and the pinned build of release 1.";
if (!t.includes(b)) throw new Error("nf2");
t = t.replace(b, "Not run: a real model (no agent's reaction to `denied` was observed), Claude Code, a membership by a shared `principal` name or by one account (seat h239 walked that), and the pinned build of release 1.");
const c = "The second and the third walk gave 4, 11, 13 and 11, 1 at the same rows";
if (!t.includes(c)) throw new Error("nf3");
t = t.replace(c, "The second and the third walk gave 4 behind the first take-back, 13 and 11 one fold behind the last, and 1 in a new session");
writeFileSync(r, t);
