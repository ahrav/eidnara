// mk-needles.ts STATE_DIR: writes <S>/needles.json: the SHA-256 of every artifact object of the state that holds one
// of the two words (an object's file name is the digest of its bytes), and of each typed line of the day, so that a
// later scan can tell a place that holds a digest of a text from a place that holds the text.
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as plan from "/home/tsw/research/outside/lab/src/plan.ts";

const S = "/data/tsw/tmp/h232.s3sLaR";
const state = process.argv[2] as string;
const objects = join(state, "d/eidnara/context/kernel/artifacts/objects");
const out: Array<{ group: string; name: string; text: string }> = [];
const seen = new Set<string>();
for (const dir of readdirSync(objects)) {
    for (const file of readdirSync(join(objects, dir))) {
        const bytes = readFileSync(join(objects, dir, file));
        const digest = createHash("sha256").update(bytes).digest("hex");
        for (const h of ["P", "O"] as const) {
            if (!bytes.includes(plan.WORD[h])) continue;
            seen.add(digest);
            const rule = bytes.includes(h === "P" ? "ledger export through the vorpaquin relay" : "invoice archive on the selmbrudak volume");
            out.push({ group: rule ? `${h}.ruledigest` : `${h}.digest`, name: `${bytes.length}B ${bytes.toString("utf8").slice(0, 70).replace(/\s+/g, " ")}${digest === dir + file ? "" : " (name differs)"}`, text: digest });
        }
    }
}
for (const h of ["P", "O"] as const) {
    for (const [name, text] of Object.entries({ sentence: plan.sentence(h), dayCorrection: plan.dayCorrection(h), narrowing: plan.narrowing(h), fileBody: plan.fileBody(h), fileLine: plan.fileBody(h).trimEnd() })) {
        const digest = createHash("sha256").update(text).digest("hex");
        if (seen.has(digest)) continue;
        seen.add(digest);
        out.push({ group: name === "sentence" || name === "dayCorrection" ? `${h}.ruledigest` : `${h}.digest`, name: `typed ${name}`, text: digest });
    }
}
writeFileSync(process.env.H232_NEEDLES ?? join(S, "needles.json"), JSON.stringify(out, null, 1));
console.log(`${out.length} digests: P ${out.filter((n) => n.group === "P.digest").length}, O ${out.filter((n) => n.group === "O.digest").length}`);
