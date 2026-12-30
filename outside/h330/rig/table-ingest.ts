// Seat h330 rig, part 14: bun table-ingest.ts <reports>. In each cell of the arms ingest and ingestoff: the write calls that
// carried a word of an upload, against the sends of the page and of the finish, and how many of the nine steps were refused.
import { readdirSync, readFileSync } from "node:fs";
const dir = process.argv[2] as string;
for (const name of readdirSync(dir).filter((n) => n.endsWith(".json")).sort()) {
    const r = JSON.parse(readFileSync(`${dir}/${name}`, "utf8"));
    const at = (code: string) => r.doors.find((d: any) => d.code === code);
    const hits = r.writes.filter((w: any) => w.words.some((word: string) => /^h330(ia|ic|kp|jp)/.test(word)));
    const day = (ms: number) => { const d = new Date(ms); return d.getUTCHours() * 3600_000 + d.getUTCMinutes() * 60_000 + d.getUTCSeconds() * 1000 + d.getUTCMilliseconds(); };
    const of = (time: string) => { const [h, m, s] = time.split(":"); return Number(h) * 3600_000 + Number(m) * 60_000 + Number(s) * 1000; };
    const lines = hits.map((w: any) => `${w.call} ${w.path.replace(/.*\/c\/host\//, "").replace(/[0-9a-f]{64}-\d+/, "<sha256>-<n>")} [${w.words.map((x: string) => x.slice(4, 6)).join(",")}] ${(of(w.time) - day(at("jp").sentMs)).toFixed(1)} ms behind the page's send, ${(of(w.time) - day(at("jf").sentMs)).toFixed(1)} ms behind the finish's send, ${(of(w.time) - day(at("jf").answeredMs)).toFixed(1)} ms against its answer`);
    if (String(r.fault).startsWith("racejf:")) {
        const places = (name: string) => { const scan = r.scans.find((s: any) => s.at === name); if (!scan) return "no search"; const found = [...scan.files.filter((f: any) => Object.keys(f.marks).some((m) => m.startsWith("h330jp"))).map((f: any) => f.path.replace(/.*\/c\/host\/eidnara\/context\//, "").replace(/[0-9a-f]{64}-\d+/, "<sha256>-<n>").replace(/objects\/[0-9a-f]{2}\/[0-9a-f]{62}/, "objects/<2>/<62>")), ...scan.cells.filter((c: any) => /evidence_meta/.test(c.where) && c.digests.length > 0).map((c: any) => c.where.replace(/.*kernel\//, ""))]; return found.length ? found.join(" + ") : "nothing"; };
        console.log(`${r.arm} ${r.fault} ${r.tag}: finish answered: ${at("jf").answer.slice(0, 60)}; write calls with the page's word: ${hits.length}; at the kill: ${places("race-kill:jf")}; 1 s behind the restart: ${places("finished")}; behind the stop: ${places("stopped")}`);
        continue;
    }
    console.log(`${r.arm} ${r.tag}: write calls with a word of an upload: ${hits.length}${lines.length ? `; ${lines.join(" | ")}` : ""}; refused steps: ${r.doors.filter((d: any) => /^(ib|ia|ic|kb|kp|if|jb|jp|jf)$/.test(d.code) && d.answer.includes("admission_policy")).length} of 9; ms to answer of the nine steps: ${r.doors.filter((d: any) => /^(ib|ia|ic|kb|kp|if|jb|jp|jf)$/.test(d.code)).map((d: any) => d.answeredMs - d.sentMs).join(",")}`);
}
