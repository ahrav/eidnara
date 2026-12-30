// One-time edit of the seat's request "nobody is told": the acts outside the three walks.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-nobody-is-told.md";
let s = readFileSync(f, "utf8");
const a = "\n\n**What each person does meet, word for word.**";
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, " Seven further acts outside the walks brought no line either: a removal and an end of a server in OpenCode's terminal (gus, 06:08), a removal by mistake (ivy, 06:24), and a removal and an end of a server at a fold at work in each harness (ivy, 06:26 and 06:27)." + a);
writeFileSync(f, s);
