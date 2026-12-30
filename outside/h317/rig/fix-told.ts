// One-time edit of the seat's request "nobody is told": the count of the acts, taken from the records line by line.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-nobody-is-told.md";
let s = readFileSync(f, "utf8");
const from = s.indexOf("**The count.**");
const to = s.indexOf("**What each person does meet, word for word.**");
if (from < 0 || to < 0) throw new Error("nf");
const count = "**The count.** Twenty-two acts that take something back: nine of a grant (`end` with a `source`: ben's at idle, twice in a turn in flight and at two folds at work; cyd's by mistake; fay's at idle and at two folds at work), five of a membership by a host (`end` of the binding: ben's at idle, in a turn and at two folds; fay's at idle), three removals of a tool-mode registration (ben's, fay's, and eve's in Pi's terminal), three ends of tool-mode servers by `kill -TERM`, and two stops of the team's daemon. The fourteen of a host are the lines `roster now` of `out/console.log` that hold less than the line before; the others are its lines with `mcp remove`, `kill -TERM` and `daemon stop`, and those of `shots/typed.log`. At none of them did any session show a line: not in Pi's RPC stream (`extension_ui_request`), not in OpenCode's events (`tui.toast.show`), and not on the screen in the one check in Pi's terminal (\"the screen did not change\"). `grep \"told:\" out/console.log`, less the context meter, gives ten lines for the two walks: seven answers to commands that were typed (`/eidnara-memory-mark`, `/mcp`, `/eidnara-status`) and three notices of a fold.\n\n";
s = s.slice(0, from) + count + s.slice(to);
s = s.replace("OUTSIDE use: at twenty-three take-backs in two walks no person was told anything", "OUTSIDE use: at twenty-two take-backs in two walks no person was told anything");
writeFileSync(f, s);
