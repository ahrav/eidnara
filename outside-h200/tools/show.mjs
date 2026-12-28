// show.mjs SCAN.json [FILTER_REGEX]: one line a cell and kind of count, places shortened
import { readFileSync } from "node:fs";
const j = JSON.parse(readFileSync(process.argv[2], "utf8"));
const filter = new RegExp(process.argv[3] ?? "^(K[1-5]|N|H)\\.");
const short = (w) => w.replace(/^data\/eidnara\/context\//, "").replace(/^data\//, "").replace(/pi\/\.pi\/agent\/sessions\/[^/]*\/[^ ]*\.jsonl/, "PI-SESSION-FILE").replace(/opencode\/snapshot\/global\/[0-9a-f]+/, "OC-SNAPSHOT");
for (const kind of ["live", "raw", "git"]) {
    console.log(`== ${kind}`);
    for (const [cell, places] of Object.entries(j[kind]).sort()) {
        if (!filter.test(cell)) continue;
        console.log(cell, Object.entries(places).map(([w, n]) => `${short(w)}=${n}`).join("  "));
    }
}
