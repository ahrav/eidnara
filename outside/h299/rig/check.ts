// Seat h299: the counts under the table, from the records of one round: bun check.ts [out dir name]
// For every read of every run: is each row served by the reference's rule R2 (a session under X is served X's rows and
// the project's, and no row of another name)? Counts the reads, the cells, and each departure by its kind.
import { readdirSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h299.VbNU";
const dir = `${S}/${process.argv[2] ?? "out"}`;
let runs = 0;
let reads = 0;
let cells = 0;
const out: Record<string, string[]> = { servedToAnotherName: [], ownRowNotServedToItsName: [], projectRowNotServed: [], ownFlagWrong: [], inHistoryUnderAnotherName: [], fileNameDiffersFromOwner: [], waitsUnderANameTheFileNoLongerHas: [], notOfferedInARefusedSession: [] };
const proto = process.argv[3] === "proto";
for (const file of readdirSync(dir).filter((f) => (proto ? /^s\d+[a-z]?-[a-z]+-p\.json$/ : /^s\d+[a-z]?-[a-z]+\.json$/).test(f)).sort()) {
    const o = JSON.parse(readFileSync(`${dir}/${file}`, "utf8")) as { run: string; epochs: Array<Record<string, any>> };
    runs += 1;
    let running: string | null = null;
    const written = new Set<string>();
    const ownerOf = (e: Record<string, any>, mark: string): string | undefined => {
        const d = (e.disk?.held ?? []).find((h: any) => h.mark === mark)?.decisions?.find((x: any) => x.id.startsWith("mem_"));
        return d ? (d.owner as string) : undefined;
    };
    for (const e of o.epochs) {
        const fileName: string | null = e.fileName === "{env:EIDNARA_WHO}" ? (e.who ?? null) : e.fileName;
        // A new process reads the file. A process that goes on keeps its name; Pi reads the file anew for a new session in it.
        const madeNew = (e.acts ?? []).some((a: any) => a.act === "newsession");
        if (e.session !== "same" || (madeNew && e.harness === "pi")) running = fileName;
        const name = running ?? "project";
        const marks: string[] = (e.disk?.held ?? []).map((h: any) => h.mark);
        for (const a of e.acts ?? []) {
            if (/^c:/.test(a.act) && a.extractorAsked === true && a.onDisk && !String(a.onDisk).startsWith(fileName ?? "project")) out.fileNameDiffersFromOwner.push(`${o.run} ${e.tag} ${a.act}: file ${fileName ?? "none"}, stored for ${a.onDisk}`);
            if (/^c:/.test(a.act) && a.extractorAsked === false && (e.told ?? []).some((t: string) => /another folder|does not belong to|another name/.test(t))) out.notOfferedInARefusedSession.push(`${o.run} ${e.tag} ${a.act}`);
            const made = /^(c|n|w|q):(.+)$/.exec(a.act);
            if (made) written.add(made[2] as string);
            if (/^d:/.test(a.act)) written.add(a.act.split(":")[2] as string);
            if (a.act !== "read") continue;
            reads += 1;
            for (const mark of marks) {
                const owner = ownerOf(e, mark);
                if (owner === undefined || !written.has(mark)) continue;
                cells += 1;
                const live = (e.disk.held.find((h: any) => h.mark === mark).decisions.find((x: any) => x.id.startsWith("mem_")) as any).live;
                const inBlock = a.lastBlock?.marks?.includes(mark) || a.firstBlock?.marks?.includes(mark);
                const served = inBlock || a.list.includes(mark) || a.search.includes(mark) || a.direct.includes(mark);
                const flagged = a.lastBlock?.ownMarks?.includes(mark) || a.firstBlock?.ownMarks?.includes(mark);
                if (owner !== "project" && owner !== name && served) out.servedToAnotherName.push(`${o.run} ${e.tag} ${mark}: owner ${owner}, session under ${name}`);
                if (owner !== "project" && owner !== name && !served && a.lastBlock?.outsideMarks?.includes(mark)) out.inHistoryUnderAnotherName.push(`${o.run} ${e.tag} ${mark}: owner ${owner}, session under ${name}`);
                if (owner !== "project" && owner === name && live && !(a.list.includes(mark) || a.search.includes(mark))) out.ownRowNotServedToItsName.push(`${o.run} ${e.tag} ${mark}`);
                if (owner === "project" && live && !(a.list.includes(mark) || a.search.includes(mark))) out.projectRowNotServed.push(`${o.run} ${e.tag} ${mark}`);
                if (inBlock && flagged !== (owner !== "project")) out.ownFlagWrong.push(`${o.run} ${e.tag} ${mark}: owner ${owner}, flagged ${flagged}`);
            }
        }
    }
    const end = o.epochs.at(-1) as Record<string, any>;
    const endName: string | null = end.fileName === "{env:EIDNARA_WHO}" ? (end.who ?? null) : end.fileName;
    for (const q of end.disk?.queues ?? []) {
        const owner = String(q.queue).slice(9);
        if (Number(q.waiting) > 0 && owner !== (endName ?? "project")) out.waitsUnderANameTheFileNoLongerHas.push(`${o.run}: ${q.waiting} in the queue of ${owner}/${q.harness}, the file ends with ${endName ?? "no name"}`);
    }
}
console.log(`${dir}: ${runs} runs, ${reads} reads, ${cells} cells (a row that stands on disk, at one read)`);
for (const [kind, list] of Object.entries(out)) {
    console.log(`\n${kind}: ${list.length}`);
    for (const l of list) console.log(`  ${l}`);
}
