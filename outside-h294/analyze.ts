// Reads the cases of the outside seat h294's harness and writes the table of cut by question.
//   bun run analyze.ts <cases dir> <out prefix>
// A case directory holds check.json (the answers by phase), run.exit, check.exit, run.txt, seed and trace.log.
// Names: b<seed>-<n> (no operation), a<seed>-<operation>-<n> and a<seed>-<first>+<second>-<n> (finished runs),
// s<seed>-<operation>-<k> (one operation, cut behind its point k) and h<seed>-<first>+<second>-<k> (the first held
// behind its point k, the second begun, then the cut).
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

type Answers = Record<string, Record<string, unknown>>;
const [dir, out] = process.argv.slice(2);
// Members that say what the check did, and no state of the product.
const NOTES = new Set(["the rebuild", "the lifecycle's own slices", "sent again", "the passes"]);

const loaded = new Map<string, Answers | null>();
function load(name: string): Answers | null {
  if (loaded.has(name)) return loaded.get(name)!;
  const file = join(dir, name, "check.json");
  let answers: Answers | null = null;
  if (existsSync(file)) {
    try {
      answers = JSON.parse(readFileSync(file, "utf8"));
    } catch {}
  }
  loaded.set(name, answers);
  return answers;
}
const text = (name: string, file: string) => {
  const path = join(dir, name, file);
  return existsSync(path) ? readFileSync(path, "utf8") : "";
};

// One phase against the same phase of each finished run: the runs that it answers as throughout, and the questions
// whose answer no finished run gives.
function against(cut: Answers, runs: [string, Answers][], phase: string) {
  const c = cut[phase];
  if (!c) return { state: "no answers", third: ["(the check wrote no such phase)"] };
  const third: string[] = [];
  const whole = new Set(runs.map(([name]) => name));
  const questions = new Set(Object.keys(c));
  for (const [, run] of runs) for (const q of Object.keys(run[phase] ?? {})) questions.add(q);
  for (const q of questions) {
    if (NOTES.has(q)) continue;
    const v = JSON.stringify(c[q]);
    let some = false;
    for (const [name, run] of runs) {
      if (JSON.stringify(run[phase]?.[q]) === v) some = true;
      else whole.delete(name);
    }
    if (!some) third.push(`${q}: ${c[q]} (${runs.map(([name, run]) => `${name}: ${run[phase]?.[q]}`).join("; ")})`);
  }
  const state = third.length ? "third" : whole.size ? [...whole].join(" or ") : "mixed";
  return { state, third };
}

// The questions of one phase that answer otherwise than each of the finished runs' same phase.
function differs(cut: Answers, finished: [string, Answers][], phase: string): string[] {
  let least: string[] | null = null;
  for (const [name, run] of finished) {
    const [c, a] = [cut[phase], run[phase]];
    if (!c) return ["(the check wrote no such phase)"];
    const found: string[] = [];
    for (const q of Object.keys({ ...a, ...c })) {
      if (NOTES.has(q)) continue;
      if (JSON.stringify(c[q]) !== JSON.stringify(a?.[q])) found.push(`${q}: ${c[q]} (${name}: ${a?.[q]})`);
    }
    if (!least || found.length < least.length) least = found;
  }
  return least ?? [];
}

// The call at the cut point of a case, from its trace.
function cutCall(name: string): string {
  const lines = text(name, "trace.log").split("\n");
  const cut = lines.findIndex((line) => line.startsWith("CUT"));
  const at = cut >= 0 ? cut : lines.findIndex((line) => line.startsWith("HELD"));
  if (at < 0) return "(no cut: the run ended)";
  for (let i = at - 1; i >= 0; i--) {
    const fields = lines[i].split(" ");
    if (fields[1] !== "0") return `${fields[3]} ${fields.slice(5).join(" ")}`;
  }
  return "?";
}

const names = readdirSync(dir);
const rows: string[] = [];
const detail: string[] = [];
const summary: Record<string, Record<string, number>> = {};
const bump = (group: string, column: string, by = 1) => {
  summary[group] ??= {};
  summary[group][column] = (summary[group][column] ?? 0) + by;
};
const generic = (call: string) =>
  call.replace(/[0-9a-f]{64}/g, "<digest>").replace(/tmp-[0-9a-f]{16}/g, "tmp-<hex>").replace(/[0-9a-f]{16}\.lease/g, "<id>.lease")
    .replace(/\.lease\.[0-9A-Za-z]{6}$/g, ".lease.<tmp>").replace(/\.\d+-\d+\.tmp/g, ".<n>.tmp").replace(/-\d+\.tmp/g, "-<n>.tmp").replace(/ off=\d+/, "").replace(/ <- .*/, "");
const byCall: Record<string, Record<string, number>> = {};
const cases = names.filter((name) => /^[sh]\d-/.test(name));
cases.sort((x, y) => x.localeCompare(y, "en", { numeric: true }));
for (const name of cases) {
  const match = name.match(/^([sh])(\d)-(.+)-(\d+)$/);
  if (!match) continue;
  const [kind, seed, group, k] = [match[1], match[2], match[3], Number(match[4])];
  const operations = group.split("+");
  const need = (label: string, of: string): [string, Answers][] => {
    const run = load(of);
    return run ? [[label, run]] : [];
  };
  const runs: [string, Answers][] = [...need("before", `b${seed}-1`)];
  let finished: [string, Answers][] = [];
  if (operations.length === 1) {
    finished = need("behind", `a${seed}-${group}-1`);
    runs.push(...finished);
  } else {
    const [first, second] = operations;
    runs.push(...need(`${first} alone`, `a${seed}-${first}-1`), ...need(`${second} alone`, `a${seed}-${second}-1`));
    finished = [...need(`${first} then ${second}`, `a${seed}-${first}+${second}-1`), ...need(`${second} then ${first}`, `a${seed}-${second}+${first}-1`)];
    runs.push(...finished);
  }
  const cut = load(name);
  const call = cutCall(name);
  const [runExit, checkExit] = [text(name, "run.exit").trim(), text(name, "check.exit").trim()];
  if (call.startsWith("(no cut")) {
    bump(group, "beyond the last point");
    continue;
  }
  bump(group, "cuts");
  const said = text(name, "run.txt").trim().split("\n").slice(1).join(" / ");
  if (kind === "h") bump(group, /no answer in/.test(said) ? "second waited" : /answered in/.test(said) ? "second answered" : "second not begun");
  if (!cut || runs.length < 2 || !finished.length || checkExit !== "0") {
    bump(group, "check failed");
    rows.push([group, k, call, `CHECK FAILED (run ${runExit}, check ${checkExit})`, "", "", "", said].join("\t"));
    detail.push(`## ${name}: the check failed (run ${runExit}, check ${checkExit}), cut behind ${call}\n` + text(name, "check.out").split("\n").filter((line) => line.trim()).slice(-8).join("\n"));
    continue;
  }
  const started = against(cut, runs, "started");
  const rebuilt = against(cut, runs, "rebuilt");
  const again = differs(cut, finished, "sent again");
  const aged = differs(cut, finished, "a hundred days on");
  const word = (state: string) => (state === "third" || state === "mixed" || state === "no answers" ? state : "a finished run's");
  bump(group, `started: ${word(started.state)}`);
  bump(group, `rebuilt: ${word(rebuilt.state)}`);
  if (again.length) bump(group, "sent again: differs");
  if (aged.length) bump(group, "a hundred days on: differs");
  const key = generic(call);
  byCall[group] ??= {};
  if (rebuilt.state === "third" || aged.length) byCall[group][key] = (byCall[group][key] ?? 0) + 1;
  rows.push([group, k, call, started.state, rebuilt.state, again.length ? `differs in ${again.length}` : "as finished", aged.length ? `differs in ${aged.length}` : "as finished", said].join("\t"));
  if (started.third.length || rebuilt.third.length || again.length || aged.length) {
    detail.push(
      [`## ${name}: cut behind ${call}`, `run.txt: ${said}`, `started: ${started.state}`, ...started.third.map((line) => `  started, as no finished run: ${line}`),
        `rebuilt: ${rebuilt.state}`, ...rebuilt.third.map((line) => `  rebuilt, as no finished run: ${line}`),
        ...again.map((line) => `  sent again: ${line}`), ...aged.map((line) => `  a hundred days on: ${line}`),
        `  said when sent again: ${cut["sent again"]?.["sent again"] ?? ""}`, `  the passes: ${cut["a hundred days on"]?.["the passes"] ?? ""}`].join("\n"),
    );
  }
}
writeFileSync(`${out}.tsv`, ["operation\tcut\tcall\tstarted\trebuilt\tsent again\ta hundred days on\tthe run said", ...rows].join("\n") + "\n");
writeFileSync(`${out}.detail.md`, detail.join("\n\n") + "\n");
const columns = [...new Set(Object.values(summary).flatMap((row) => Object.keys(row)))].sort();
const lines = [["operation", ...columns].join("\t")];
for (const [group, row] of Object.entries(summary)) lines.push([group, ...columns.map((column) => row[column] ?? 0)].join("\t"));
writeFileSync(`${out}.summary.tsv`, lines.join("\n") + "\n");
const calls: string[] = [];
for (const [group, found] of Object.entries(byCall)) for (const [call, count] of Object.entries(found)) calls.push(`${group}\t${count}\t${call}`);
writeFileSync(`${out}.calls.tsv`, calls.join("\n") + "\n");
console.log(lines.join("\n"));

// The second summary: what repairs a cut. A cut whose answers behind the start and the rebuild are a finished run's
// needs nothing more; of the others, the operation sent again repairs those whose answers then equal the finished
// run's, the daemon's later passes those that equal it a hundred and forty days on, and nothing the rest.
const repair: Record<string, Record<string, number>> = {};
for (const row of rows) {
  const [group, , , started, rebuilt, again, aged] = row.split("\t");
  repair[group] ??= {};
  const add = (column: string) => (repair[group][column] = (repair[group][column] ?? 0) + 1);
  add("cuts");
  if (started.startsWith("CHECK FAILED")) {
    add("check failed");
    continue;
  }
  const odd = (state: string) => state === "third" || state === "mixed" || state === "no answers";
  if (rebuilt === "third") add("an answer of no finished run");
  if (rebuilt === "mixed") add("between two commits of the operation");
  if (!odd(rebuilt)) add(odd(started) ? "whole behind the rebuild" : "whole behind the start");
  else if (again === "as finished") add("whole once sent again");
  else if (aged === "as finished") add("whole behind the later passes");
  else add("nothing repairs");
  if (!odd(rebuilt) && again !== "as finished") add("(whole, and the second sending differs)");
  if (!odd(rebuilt) && aged !== "as finished") add("(whole, and 140 days on differs)");
}
const order = ["cuts", "whole behind the start", "whole behind the rebuild", "between two commits of the operation", "an answer of no finished run", "whole once sent again", "whole behind the later passes", "nothing repairs", "(whole, and the second sending differs)", "(whole, and 140 days on differs)", "check failed"];
const table = [["operation", ...order].join("\t")];
for (const [group, row] of Object.entries(repair)) table.push([group, ...order.map((column) => row[column] ?? 0)].join("\t"));
writeFileSync(`${out}.repair.tsv`, table.join("\n") + "\n");
