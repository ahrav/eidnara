// Seat h279: what each capability did in the run where all four are on, and in the run where one other is off.
//   bun pairs.ts   -> prints, for each harness and ordered pair (first, second), the first's figures with the second on and off,
//   in each of the four states of the two others, for both replicates.
import { readFileSync } from "node:fs";
import { S } from "./lib";

const CAPS = ["capture", "select", "summarize", "edit"] as const;
type Fp = Record<string, any>;
const reps = ["1", "2"].map((r) => JSON.parse(readFileSync(`${S}/out/fingerprints-r${r}.json`, "utf8")) as Record<string, Fp>);

const waitingText = (f: Fp): number => Object.entries(f.capture.jobs as Record<string, string>).filter(([k]) => k.endsWith("-waiting")).reduce((n, [, v]) => n + Number(/, (\d+) bytes/.exec(v)?.[1] ?? 0), 0);
const rows = (f: Fp, what: string): number => Object.entries(f.capture.jobs as Record<string, string>).filter(([k]) => k.endsWith(`-${what}`)).reduce((n, [, v]) => n + Number(/^(\d+) rows/.exec(v)?.[1] ?? 0), 0);
export const figures: Record<(typeof CAPS)[number], (f: Fp) => string> = {
    capture: (f) => `memories ${f.capture.memoriesListed}, the user's rules stored ${f.capture.userStated ? f.capture.userStated.split(",").length : 0}, extraction calls ${f.capture.calls}, queue rows stored ${rows(f, "stored")} waiting ${rows(f, "waiting")} (${waitingText(f)} bytes of text)`,
    select: (f) => `block in ${f.select.requestsWithBlock} of ${f.select.requests} requests, ${f.select.blockBytesSum} bytes; long session's last request ${f.select.s3last}; behind the restart ${f.select.s3b}; next morning ${f.select.s2first}; last session ${f.select.s4first}`,
    summarize: (f) => `summarizer calls ${f.summarize.calls}, segments ${f.summarize.segmentsAnswered}, rows in history_segments ${f.summarize.segmentRows}${f.cell.startsWith("pi") ? `, compaction entries in Pi's session file ${f.summarize.piCompactionEntries}` : ""}`,
    edit: (f) => `first summary at long turn ${f.edit.foldedAtLongTurn}, requests that hold a summary ${f.edit.requestsWithSummary}, the long session's last request ${f.edit.r5}, behind the restart ${f.edit.s3b}, eidnara_reduce offered in ${f.edit.reduceTool} of ${f.select.requests} requests`,
};
// The figures without what the day's own length moves: used to say whether a pair differs.
const core: Record<(typeof CAPS)[number], (f: Fp) => string> = {
    capture: (f) => `${f.capture.memoriesListed}|${f.capture.userStated}|${rows(f, "waiting") > 0}|${rows(f, "stored") > 0}`,
    select: (f) => `${f.select.requestsWithBlock > 0}|${f.select.s3last}|${f.select.s3b}|${f.select.s2first}|${f.select.s4first}`,
    summarize: (f) => `${f.summarize.calls}|${f.summarize.segmentsAnswered}|${f.summarize.segmentRows}`,
    edit: (f) => `${f.edit.foldedAtLongTurn}|${f.edit.requestsWithSummary}|${f.edit.reduceTool > 0}`,
};
const flip = (combo: string, at: number, to: string): string => combo.slice(0, at) + to + combo.slice(at + 1);

for (const h of ["pi", "oc"]) {
    for (let a = 0; a < 4; a++) {
        for (let b = 0; b < 4; b++) {
            if (a === b) continue;
            const others = [0, 1, 2, 3].filter((i) => i !== a && i !== b);
            let differs = 0;
            let alike = 0;
            const notes: string[] = [];
            for (const x of ["1", "0"])
                for (const y of ["1", "0"]) {
                    let on = "1111";
                    on = flip(flip(on, others[0] as number, x), others[1] as number, y);
                    const off = flip(on, b, "0");
                    const perRep = reps.map((rep) => [core[CAPS[a] as "capture"](rep[`${h}-${on}`] as Fp), core[CAPS[a] as "capture"](rep[`${h}-${off}`] as Fp)]);
                    const steady = perRep[0]?.[0] === perRep[1]?.[0] && perRep[0]?.[1] === perRep[1]?.[1];
                    const d = perRep[0]?.[0] !== perRep[0]?.[1];
                    if (d) differs += 1;
                    else alike += 1;
                    notes.push(`${on}>${off}:${d ? "differs" : "alike"}${steady ? "" : " (the two runs disagree)"}`);
                }
            const on = reps[0]?.[`${h}-1111`] as Fp;
            const off = reps[0]?.[`${h}-${flip("1111", b, "0")}`] as Fp;
            console.log(`\n## ${h}: ${CAPS[a]} with ${CAPS[b]} off  -- differs in ${differs} of 4 states of the other two (${notes.join("; ")})`);
            console.log(`all on (${h}-1111): ${figures[CAPS[a] as "capture"](on)}`);
            console.log(`${CAPS[b]} off (${h}-${flip("1111", b, "0")}): ${figures[CAPS[a] as "capture"](off)}`);
        }
    }
}
