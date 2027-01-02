#!/usr/bin/env bun
// table.ts: one run of tariff.ts, the seat's readings of its events and the replay of the crate's own tests, as
// markdown. usage: bun table.ts --run <directory of a run> --readings <file> --replay <replay.tsv> --name <title>
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { wordDiff } from "./tariff.ts";

const arg = (name: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  if (at < 0 || !process.argv[at + 1]) throw new Error(`missing --${name}`);
  return process.argv[at + 1]!;
};
const rows = (path: string): string[][] =>
  readFileSync(path, "utf8").split("\n").filter((line) => line !== "").map((line) => line.split("\t"));
const run = arg("run");
const commits = rows(join(run, "commits.tsv"));
const events = rows(join(run, "events.tsv")).slice(1);
const replay = new Map(rows(arg("replay")).slice(1).map((row) => [row[0]!, row[1] === "0" ? "green" : "red"]));
const reading = new Map<string, { kind: string; note: string }>();
for (const line of readFileSync(arg("readings"), "utf8").split("\n").filter((entry) => entry !== "")) {
  const [id, kind, ...note] = line.split(" ");
  reading.set(id!, { kind: kind!, note: note.join(" ") });
}
const head = commits[0]!;
const column = (name: string): number => head.indexOf(name);
const RED_A = ["C-", "C+", "C2", "D"];
const RED_B = ["C-", "C2", "D"];
const kinds = ["L", "S", "G", "E", "X"];

console.log(`## ${arg("name")}\n`);
console.log("| date (UTC) | pull | commit | R | T | C- | C+ | C2 | D | drafts taken | units put in | rule a | rule b | crate's own tests | reds read L | S | G | E or X | under T: L or S |");
console.log("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
const total: Record<string, number> = {};
const add = (key: string, by: number) => (total[key] = (total[key] ?? 0) + by);
for (const row of commits.slice(1)) {
  const commit = row[0]!;
  const mine = events.filter((event) => event[1] === commit);
  const read = (symbols: string[], wanted: string[]): number =>
    mine.filter((event) => symbols.includes(event[4]!) && wanted.includes(reading.get(event[0]!)?.kind ?? "?")).length;
  const count = (symbol: string): number => Number(row[column(`filed_${symbol}`)]);
  const ruleA = RED_A.some((symbol) => count(symbol) > 0);
  const ruleB = RED_B.some((symbol) => count(symbol) > 0);
  const cells = [row[1], `#${row[2]}`, commit, count("R"), count("T"), count("C-"), count("C+"), count("C2"), count("D"),
    row[column("draft_units_taken")], row[column("units_added")], ruleA ? "red" : "free", ruleB ? "red" : "free",
    replay.get(commit) ?? "-", read(RED_A, ["L"]), read(RED_A, ["S"]), read(RED_A, ["G"]), read(RED_A, ["E", "X"]), read(["T"], ["L", "S"])];
  console.log(`| ${cells.join(" | ")} |`);
  add("commits", 1);
  add("ruleA", ruleA ? 1 : 0);
  add("ruleB", ruleB ? 1 : 0);
  add("replayRed", replay.get(commit) === "red" ? 1 : 0);
  add("replayRedAndA", replay.get(commit) === "red" && ruleA ? 1 : 0);
}
console.log("");
const tally = (symbols: string[], wanted: string[]): number =>
  events.filter((event) => symbols.includes(event[4]!) && wanted.includes(reading.get(event[0]!)?.kind ?? "?")).length;
const unread = events.filter((event) => !reading.has(event[0]!)).length;
console.log(`Commits ${total.commits}: red under rule a ${total.ruleA}, under rule b ${total.ruleB}; the crate's own tests of the parent red on the commit's page at ${total.replayRed}, of which ${total.replayRedAndA} are red under rule a. Events without a reading: ${unread}.\n`);
console.log("| symbol | events | read L | read S | read G | read E | read X | read R |");
console.log("|---|---|---|---|---|---|---|---|");
for (const symbol of ["R", "T", "C-", "C+", "C2", "D"]) {
  const all = events.filter((event) => event[4] === symbol).length;
  console.log(`| ${symbol} | ${all} | ${[...kinds, "R"].map((kind) => tally([symbol], [kind])).join(" | ")} |`);
}
console.log(`\nRule a (C-, C+, C2, D): ${tally(RED_A, [...kinds, "R"])} reds; changed for the filed case ${tally(RED_A, ["L", "S"])} (L ${tally(RED_A, ["L"])}, S ${tally(RED_A, ["S"])}), additions ${tally(RED_A, ["G"])}, editorial or draft ${tally(RED_A, ["E", "X"])}; changed for the filed case and not red ${tally(["T", "R"], ["L", "S"])}.`);
console.log(`Rule b (C-, C2, D): ${tally(RED_B, [...kinds, "R"])} reds; changed for the filed case ${tally(RED_B, ["L", "S"])} (L ${tally(RED_B, ["L"])}, S ${tally(RED_B, ["S"])}), additions ${tally(RED_B, ["G"])}, editorial or draft ${tally(RED_B, ["E", "X"])}; changed for the filed case and not red ${tally(["T", "R", "C+"], ["L", "S"])}.\n`);
console.log("### The events read as changed for the filed case (L against or sideways, S in the reader's favour)\n");
for (const event of events) {
  const mine = reading.get(event[0]!);
  if (!mine || !["L", "S"].includes(mine.kind)) continue;
  const shown = event[11] === "" ? `[-${event[10]}-]` : wordDiff(event[10]!, event[11]!);
  console.log(`- **${event[0]} ${mine.kind}** (symbol ${event[4]}, #${event[3]} ${event[1]}, ${event[2]}, section "${event[7]}"${event[6] !== "0" ? ", a pin moved" : ""}): ${mine.note}. \`${shown.replaceAll("`", "'")}\``);
}
console.log("\n### The other reds, by reading\n");
for (const kind of ["G", "E", "X"]) {
  const ids = events.filter((event) => RED_A.includes(event[4]!) && reading.get(event[0]!)?.kind === kind).map((event) => event[0]);
  console.log(`- ${kind} (${ids.length}): ${ids.join(" ")}`);
}
