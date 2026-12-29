// the seat's third edit: the daemon of a data root is the process whose program lies under that root and serves.
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("deep.ts", "utf8");
const a = t.indexOf("const daemonPids = ");
const b = t.indexOf("async function tools(");
t = `${t.slice(0, a)}const daemonPids = (): string[] =>
    run("/home/tsw/research/outside/rig/findd.sh", [person.XDG_DATA_HOME as string], person, root)
        .out.split("\\n")
        .filter((l) => l.includes("eidnara-host serve"))
        .map((l) => l.trim());
${t.slice(b)}`;
writeFileSync("deep.ts", t);
