// Seat h330 rig, part 10: the table over the cells that end the daemon behind the send of the work's hand-back. bun table-plan.ts <outDir>
// Arm on: where the user's word stood at the kill, by the delay. Arms plan and planyes: what stands behind each later act.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

interface Door { code: string; answer: string }
interface Scan { at: string; files: Array<{ path: string; marks: Record<string, number> }>; cells: Array<{ where: string; marks: Record<string, number> }> }
interface Row { role?: string; text?: string; prepared_json?: string; error?: string }
interface Report { tag: string; arm: string; fault: string; doors: Door[]; scans: Scan[]; queue: Array<{ at: string; rows: Row[] }>; failed: boolean }

const outDir = process.argv[2] as string;
const reports = readdirSync(outDir).filter((name) => /^wire-.*racews.*\.json$/.test(name)).map((name) => JSON.parse(readFileSync(join(outDir, name), "utf8")) as Report)
    .sort((a, b) => a.arm.localeCompare(b.arm) || Number(a.fault.split(":")[1]) - Number(b.fault.split(":")[1]) || a.tag.localeCompare(b.tag));
const short = (where: string) => where.replace(/^(.*\/)?c\/host\/eidnara\/context\//, "").replace(/^store\.db:/, "");
const answer = (report: Report, code: string) => {
    const said = report.doors.find((door) => door.code === code)?.answer;
    if (said === undefined) return "not sent";
    if (said.startsWith("THROWN {\"code\":\"generation_retired") || said.startsWith("NO ANSWER")) return "no answer";
    return said.replace(/"through":"[^"]*"/, "\"through\":\"...\"").slice(0, 90).replace(/\|/g, "/");
};
const cellsAt = (report: Report, at: string, code: string) => {
    const word = `h330${code}${report.tag}01q`;
    const scan = report.scans.find((entry) => entry.at === at);
    if (!scan) return "not searched";
    const places = scan.cells.filter((cell) => cell.marks[word]).map((cell) => short(cell.where));
    const files = scan.files.filter((file) => file.marks[word]).map((file) => short(file.path)).filter((file) => !places.some((place) => place.startsWith(file.replace("store.db", "")) || file === "store.db"));
    return [...places, ...files].join("; ") || "0";
};
const queueAt = (report: Report, at: string) => {
    const rows = report.queue.find((entry) => entry.at === at)?.rows;
    if (!rows) return "not read";
    if (rows.length === 0) return "no row";
    return rows.map((row) => `${row.role}: ${(row.text ?? "") === "" ? "empty" : "text"}${row.prepared_json ? " + plan" : ""}${row.error ? ` (${row.error})` : ""}`).join(", ");
};

const lines: string[] = [];
lines.push("### Arm `on`: the daemon ended behind the send of the hand-back (`memory.capture.submit`)\n");
lines.push("| delay ms | cell | the hand-back's answer | where the user's word stood at the kill | the queue's rows behind the restart |");
lines.push("| --- | --- | --- | --- | --- |");
for (const report of reports.filter((entry) => entry.arm === "on")) {
    lines.push(`| ${report.fault.split(":")[1]} | \`${report.tag}\` | ${answer(report, "ws")} | ${cellsAt(report, "race-kill:ws", "tc")} | ${queueAt(report, "behind submit")} |`);
}
lines.push("\n### Arms `plan` and `planyes`: behind that kill the user's file turns capture off, the harness asks for work, and the user drops what waits\n");
lines.push("| arm | delay ms | cell | `next` under the no | the drop's count | the drop | the queue behind the drop | `session.status` | behind `workspace delete-memory` of the project | behind `session.delete` | behind a yes and a `next` (arm `planyes`) |");
lines.push("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const report of reports.filter((entry) => entry.arm.startsWith("plan"))) {
    const status = report.doors.find((door) => door.code === "st")?.answer ?? "";
    const said = `${(/"capture":"[a-z_]*"/.exec(status) ?? ["no member capture"])[0]}; ${/"waiting_messages"/.test(status) ? (/"waiting_messages":[^,}]*/.exec(status) ?? [""])[0] : "no member waiting_messages"}`;
    const yes = report.arm === "planyes" ? `${answer(report, "wy")}; queue: ${queueAt(report, "plan behind the yes")}; the word: ${cellsAt(report, "plan-behind-yes", "tc")}` : "not run";
    const deleted = report.arm === "plan" ? `queue: ${queueAt(report, "plan behind the project's delete")}; the word: ${cellsAt(report, "plan-behind-delete", "tc")}` : "not run";
    const session = report.arm === "plan" ? `${answer(report, "sx")}; queue: ${queueAt(report, "plan behind the session's deletion")}; the word: ${cellsAt(report, "plan-behind-session-delete", "tc")}` : "not run";
    lines.push(`| \`${report.arm}\` | ${report.fault.split(":")[1]} | \`${report.tag}\` | ${answer(report, "wp")} | ${answer(report, "pv")} | ${answer(report, "pp")} | ${queueAt(report, "plan behind the drop")}; the word: ${cellsAt(report, "plan-behind-drop", "tc")} | ${said.replace(/"/g, "")} | ${deleted} | ${session} | ${yes} |`);
}
console.log(lines.join("\n"));
