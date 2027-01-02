// h717 run 17: an archive and an export under a session that writes without a pause. Every put that was answered
// `written` has to stand in the file, and every put behind the archive has to be answered `denied`: a put that is
// `written` and not in the file would be lost at the delete that ends a hand-over.
import { writeFileSync } from "node:fs";
import { OUT, S, linesOf, say, seed, startRoot, transcriptTo, wsAsync } from "./lib";
import { Session } from "./session";

transcriptTo("run17-transcript.log");
const A = "a";
startRoot(A);
const rows: string[] = [];
const row = (text: string) => {
    rows.push(text);
    say(text);
};
const TRIALS = Number(process.env.H717_TRIALS ?? 30);
// The store answers store_starting right behind a start: one seeded memory is sent until it is taken.
seed(A, { workspace: "race-warm", existing_project: false, write: { put: { name: `warm-${Date.now()}`, memory: { category: "FACT", summary: "racemark warm", rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
let [lost, writtenAll, deniedAll, otherAll, lateWritten] = [0, 0, 0, 0, 0];
for (let trial = 1; trial <= TRIALS; trial++) {
    const id = `race-${process.env.H717_SFX ?? ""}${trial}`;
    const writers = await Promise.all([1, 2, 3].map((n) => Session.open(A, id, n === 3 ? "bea" : "ana", `a-race-${trial}-${n}`)));
    const written: string[] = [];
    const words: Record<string, number> = {};
    let stop = false;
    let archivedAt = 0;
    let writtenBehind = 0;
    const writing = writers.map(async (session, at) => {
        for (let n = 0; !stop; n++) {
            const began = performance.now();
            const answer = await session.put(`t${trial}-w${at}-${n}`, { category: "FACT", summary: `racemark trial ${trial} writer ${at} note ${n}`, rationale: "" });
            const word = answer.val.outcome ?? answer.val.refusal ?? "?";
            words[word] = (words[word] ?? 0) + 1;
            if (word === "written") {
                written.push(answer.val.key);
                if (archivedAt && began > archivedAt) writtenBehind += 1;
            }
        }
    });
    await Bun.sleep(150 + (trial % 7) * 40);
    const archived = await wsAsync(A, "archive", id);
    archivedAt = performance.now();
    const path = `${S}/files/run17-${id}.jsonl`;
    const exported = await wsAsync(A, "export", id, ["--to", path]);
    await Bun.sleep(120);
    stop = true;
    await Promise.all(writing);
    const inFile = new Set(linesOf(path).slice(1, -1).map((line) => JSON.parse(line).object_id as string));
    const missing = written.filter((key) => !inFile.has(key));
    lost += missing.length;
    lateWritten += writtenBehind;
    writtenAll += words.written ?? 0;
    deniedAll += words.denied ?? 0;
    otherAll += Object.entries(words).filter(([word]) => word !== "written" && word !== "denied").reduce((sum, [, count]) => sum + count, 0);
    if (missing.length || writtenBehind || archived.status !== 0 || exported.status !== 0 || trial <= 2) {
        row(`trial ${trial}: answers ${JSON.stringify(words)}; the file holds ${inFile.size} records; written and not in the file: ${missing.length}; written by a put that began behind the archive's answer: ${writtenBehind}; archive status ${archived.status}, export status ${exported.status}`);
    }
    for (const session of writers) await session.close();
}
row(`${TRIALS} trials, three sessions writing without a pause: ${writtenAll} puts written, ${deniedAll} denied, ${otherAll} answered otherwise; written and not in the export's file: ${lost}; written by a put that began behind the archive's answer: ${lateWritten}`);
writeFileSync(`${OUT}/run17-table.txt`, rows.join("\n") + "\n");
say("run 17 ended");
process.exit(0);
