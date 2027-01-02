#!/usr/bin/env bun
// rules.ts: four rules for what is red, held against one reader's readings of the same events.
// usage: bun rules.ts --run <directory of a run> --readings <file>
//   a: C-, C+, C2, D            b: C-, C2, D
//   c: a word of the unit is taken away (the unit is no subsequence of its successor)
//   d: rule c, or the successor gains a word of negation or of leave (no, not, never, neither, nor, none, nothing,
//      nobody, cannot, without, unless, except, only, may, can)
import { readFileSync } from "node:fs";
import { join } from "node:path";

const arg = (name: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  if (at < 0 || !process.argv[at + 1]) throw new Error(`missing --${name}`);
  return process.argv[at + 1]!;
};
const events = readFileSync(join(arg("run"), "events.tsv"), "utf8").split("\n").slice(1).filter((line) => line !== "").map((line) => line.split("\t"));
const reading = new Map(readFileSync(arg("readings"), "utf8").split("\n").filter((line) => line !== "").map((line) => [line.split(" ")[0]!, line.split(" ")[1]!]));
const LEAVE = new Set("no not never neither nor none nothing nobody cannot without unless except only may can".split(" "));
// A closing mark is no word: "it." and "it," are the word "it".
const words = (text: string): string[] => text.split(" ").map((word) => word.replace(/[.,;:]+$/, "")).filter((word) => word !== "");
const inserted = (before: string, after: string): boolean => {
  const [left, right] = [words(before), words(after)];
  let at = 0;
  for (const word of right) if (at < left.length && left[at] === word) at += 1;
  return at === left.length;
};
const rules: Record<string, (event: string[]) => boolean> = {
  a: (event) => ["C-", "C+", "C2", "D"].includes(event[4]!),
  b: (event) => ["C-", "C2", "D"].includes(event[4]!),
  c: (event) => event[4] !== "R" && (event[11] === "" || !inserted(event[10]!, event[11]!)),
  d: (event) =>
    event[4] !== "R" &&
    (event[11] === "" || !inserted(event[10]!, event[11]!) || event[9]!.split(" ").some((word) => LEAVE.has(word))),
};
console.log("| rule | red events | commits red | read L | read S | read G | read E or X | L or S not red |");
console.log("|---|---|---|---|---|---|---|---|");
for (const [name, red] of Object.entries(rules)) {
  const reds = events.filter(red);
  const count = (kinds: string[]): number => reds.filter((event) => kinds.includes(reading.get(event[0]!) ?? "?")).length;
  const missed = events.filter((event) => !red(event) && ["L", "S"].includes(reading.get(event[0]!) ?? "?")).map((event) => event[0]);
  const commits = new Set(reds.map((event) => event[1])).size;
  console.log(`| ${name} | ${reds.length} | ${commits} | ${count(["L"])} | ${count(["S"])} | ${count(["G"])} | ${count(["E", "X"])} | ${missed.length}${missed.length > 0 ? ` (${missed.join(" ")})` : ""} |`);
}
