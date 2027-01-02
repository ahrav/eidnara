// Outside seat h718: the sweeps' rows condensed to one line a file: trials, how many met their fault, how many hold
// every expectation of the arm, and each row that does not.
import { readdirSync, readFileSync } from "node:fs";
const dir = process.argv[2];
const oc = (x: unknown): string => { try { const j = JSON.parse(String(x)); return j.outcome ?? j.refusal ?? "?"; } catch { return String(x).slice(0, 20); } };
const expectRead = (form: string, r: Record<string, unknown>) => form === "put" ? oc(r.read1) === "content"
  : form === "correct" ? oc(r.read1) === "changed" && oc(r.read2) === "content" : oc(r.read1) === "missing";
const finds = (r: Record<string, unknown>) => { try { return JSON.parse(String(r.find)).results.length; } catch { return typeof r.find === "number" ? r.find : -1; } };
const expectFind = (form: string) => form === "retire" ? 0 : 1;
const lines: string[] = [];
let all = 0, met = 0, held = 0;
const bad: string[] = [];
for (const file of readdirSync(dir).filter((f) => f.endsWith(".jsonl") && !f.startsWith("t-") && !f.includes("collided")).sort()) {
  const rows = readFileSync(`${dir}/${file}`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l) as Record<string, unknown>);
  let reached = 0, ok = 0;
  for (const r of rows) {
    const form = String(r.form ?? "put");
    let good = false, hit = false;
    if (file.startsWith("T-")) {
      const r1 = r.r1 as Record<string, unknown>, r2 = r.r2 as Record<string, unknown>, r3 = r.r3 as Record<string, unknown>;
      hit = r.reached === true;
      const first = hit ? r1?.outcome === "unavailable" && String(r1?.second).includes("has ended") && String(r1?.second).includes("same `write_id`") && r.s1_own_exit === 1
        : r1?.outcome === "written";
      const reads = form === "put" ? r.read1 === "content" : form === "correct" ? r.read1 === "changed" && r.read2 === "content" : r.read1 === "missing";
      good = first && r2?.outcome === "written" && r.r2_sends === 1 && r3?.outcome === "written" && reads && r.find === expectFind(form) && (r.restart as string[])?.[0] === "running/started";
    } else if (file.startsWith("G-")) {
      hit = String(r.victim).includes("DELAYED");
      good = oc(r.a2) === "written" && r.a2_sends === 1 && oc(r.a3) === "written" && expectRead(form, r) && finds(r) === expectFind(form) && r.daemon_alive === true;
    } else if (file.startsWith("S-")) {
      hit = String(r.victim).includes("DELAYED");
      good = ["unavailable", "written"].includes(oc(r.a1)) && oc(r.a2) === "written" && r.a2_sends === 1 && oc(r.a3) === "written" && expectRead(form, r) && finds(r) === expectFind(form)
        && ["running/started", "runs-already"].includes((r.restart as string[])?.[0]);
    } else if (file.startsWith("K-")) {
      hit = r.cut_reached === true;
      good = (r.next_starts as string[])?.[0] === "running/started" && (r.next_starts as string[]).length === 1 && oc(r.a2) === "written" && oc(r.fresh) === "written" && r.find === 2;
    } else {
      const fault = String(r.fault);
      hit = fault === "kill" ? r.reached === true : String(r.victim).includes("INJECTED");
      const first = fault === "kill" ? (hit ? oc(r.a1) === "unavailable" : oc(r.a1) === "written") : ["unavailable", "written"].includes(oc(r.a1));
      const again = fault === "kill" || fault === "none" ? true : Array.isArray(r.a1b) && oc((r.a1b as string[]).at(-1)) === "written" && (r.a1b as string[]).length === 1;
      good = first && again && oc(r.a2) === "written" && r.a2_sends === 1 && oc(r.a3) === "written" && expectRead(form, r) && finds(r) === expectFind(form)
        && (r.restart as string[])?.[0] === "running/started" && (fault !== "kill" || !hit || r.g1_exit === 1);
    }
    if (hit) reached++;
    if (good) ok++; else bad.push(`${file} n=${r.n}: ${JSON.stringify(r).slice(0, 300)}`);
  }
  all += rows.length; met += reached; held += ok;
  lines.push(`${file.replace(".jsonl", "").padEnd(28)} trials ${String(rows.length).padStart(4)}  fault met ${String(reached).padStart(4)}  hold ${String(ok).padStart(4)}  not ${rows.length - ok}`);
}
console.log(lines.join("\n"));
console.log(`all files: trials ${all}, fault met ${met}, hold ${held}, not ${all - held}`);
for (const b of bad.slice(0, 40)) console.log(`NOT: ${b}`);
