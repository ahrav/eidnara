// One-time edit of the seat's request "nobody is told": the lines a session was told, counted for the two walks alone.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-nobody-is-told.md";
let s = readFileSync(f, "utf8");
const a = s.indexOf('`grep "told:" out/console.log`, less the context meter');
const b = s.indexOf("three notices of a fold.", a);
if (a < 0 || b < 0) throw new Error("nf");
s = s.slice(0, a) + "The lines `told:` of the two walks in `out/console.log` (to 05:30 and from 05:51), less the context meter, are ten: eight answers to commands that were typed (`/eidnara-memory-mark`, `/mcp`, `/eidnara-status`) and two notices of a fold." + s.slice(b + "three notices of a fold.".length);
writeFileSync(f, s);
