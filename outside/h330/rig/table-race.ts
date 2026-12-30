// Seat h330 rig, part 8: the table over the race cells of the wire rig. bun table-race.ts <outDir>
// One row a cell (an arm and a delay): for each hand-in the daemon was ended <delay> ms behind its send. The row says
// how many hand-ins had their answer by then, and for the doors of capture where each door's word stood at its own kill.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Door { code: string; answer: string; sentMs: number; answeredMs: number }
interface Scan { at: string; files: Array<{ path: string; marks: Record<string, number> }> }
interface Report { tag: string; arm: string; fault: string; doors: Door[]; scans: Scan[]; writes: Array<{ words: string[] }>; failed: boolean }

const outDir = process.argv[2] as string;
const reports = readdirSync(outDir).filter((name) => /^wire-.*race.*\.json$/.test(name)).map((name) => JSON.parse(readFileSync(join(outDir, name), "utf8")) as Report).filter((report) => report.fault.startsWith("race:"))
    .sort((a, b) => a.arm.localeCompare(b.arm) || Number(a.fault.split(":")[1]) - Number(b.fault.split(":")[1]));
const short = (path: string) => path.replace(/^(.*\/)?c\/host\/eidnara\/context\//, "").replace(/\.inspect-[0-9a-f-]+/, ".inspect-*");
const CAPTURE = ["tc", "ta", "tf", "tw", "ts", "tr", "tp", "tu", "da", "dd", "tx"];
const lines = ["| arm | delay ms | hand-ins answered before the kill | doors of capture whose word stood in a file at the door's own kill | other doors whose word stood at their own kill | words in files at the cell's end |", "| --- | --- | --- | --- | --- | --- |"];
for (const report of reports) {
    const answered = report.doors.filter((door) => !door.answer.startsWith("THROWN {\"code\":\"generation_retired") && !door.answer.startsWith("NO ANSWER")).length;
    const at = (code: string) => {
        const word = `h330${code}${report.tag}01q`;
        const scan = report.scans.find((entry) => entry.at === `race-kill:${code}`);
        const files = (scan?.files ?? []).filter((file) => file.marks[word]).map((file) => short(file.path));
        return files.length === 0 ? null : `${code}: ${files.join(", ")}`;
    };
    const capture = CAPTURE.map(at).filter((entry): entry is string => entry !== null);
    const others = report.doors.map((door) => door.code).filter((code) => !CAPTURE.includes(code)).map(at).filter((entry): entry is string => entry !== null);
    const last = report.scans.at(-1);
    const end = [...new Set((last?.files ?? []).flatMap((file) => Object.keys(file.marks).map((word) => word.slice(4, 6))))].sort().join(", ");
    lines.push(`| \`${report.arm}\` | ${report.fault.split(":")[1]} | ${answered} of ${report.doors.length} | ${capture.join("; ") || "none"} | ${others.join("; ") || "none"} | ${end || "none"} |`);
}
console.log(lines.join("\n"));
