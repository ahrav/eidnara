import * as L from "./lib.ts";
import { join } from "node:path";
for (const snap of ["c1-night", "after"]) for (const word of ["qzpiwords", "qzocwords"]) console.log(snap, word, JSON.stringify(L.rowsWith(join(L.S, "snap", snap, "data"), word)), "files:", L.filesWith(join(L.S, "snap", snap), word).length);
process.exit(0);
