#!/usr/bin/env bun
// twins.ts: for the day on which the thing changes and a sentence on another page still says the old. For each
// event of a run that takes a fact or a sentence away (C-, C2, D), the two units of the other pages at the tip
// that are nearest to the old sentence by their rarer words are printed for a reader. No cut is applied: the
// reader sees the nearest two, with their scores, and says whether one of them is a twin that still says the old.
// usage: bun twins.ts --events <run directory> --others <page,page> [--tip origin/main] [--symbols C-,C2,D]
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { units } from "./tariff.ts";

const arg = (name: string, fallback?: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  if (at >= 0 && process.argv[at + 1]) return process.argv[at + 1]!;
  if (fallback !== undefined) return fallback;
  throw new Error(`missing --${name}`);
};
const tip = arg("tip", "origin/main");
const symbols = new Set(arg("symbols", "C-,C2,D").split(","));
const show = (path: string): string =>
  spawnSync("git", ["show", `${tip}:${path}`], { encoding: "utf8", maxBuffer: 1 << 30 }).stdout;
const events = readFileSync(join(arg("events"), "events.tsv"), "utf8").split("\n").slice(1).filter((line) => line !== "").map((line) => line.split("\t"));
const pool = arg("others").split(",").flatMap((path) => units(show(path)).filter((unit) => unit.kind !== "heading").map((unit) => ({ path, unit })));

const words = (text: string): string[] => text.toLowerCase().match(/`[^`]*`|[a-z0-9][a-z0-9_.-]{2,}/g) ?? [];
const frequency = new Map<string, number>();
const bags = pool.map(({ unit }) => {
  const bag = new Map<string, number>();
  for (const word of words(unit.text)) bag.set(word, (bag.get(word) ?? 0) + 1);
  for (const word of bag.keys()) frequency.set(word, (frequency.get(word) ?? 0) + 1);
  return bag;
});
const weight = (word: string): number => Math.log((pool.length + 1) / ((frequency.get(word) ?? 0) + 1));
const vector = (bag: Map<string, number>): Map<string, number> => {
  const made = new Map<string, number>();
  let square = 0;
  for (const [word, count] of bag) {
    const value = count * weight(word);
    made.set(word, value);
    square += value * value;
  }
  const length = Math.sqrt(square) || 1;
  for (const [word, value] of made) made.set(word, value / length);
  return made;
};
const vectors = bags.map(vector);

for (const event of events) {
  const [id, commit, , pull, symbol, , , section, , , before, after] = event as string[];
  if (!symbols.has(symbol!)) continue;
  const bag = new Map<string, number>();
  for (const word of words(before!)) bag.set(word, (bag.get(word) ?? 0) + 1);
  const mine = vector(bag);
  const scored = vectors.map((theirs, at) => {
    let dot = 0;
    for (const [word, value] of mine) dot += value * (theirs.get(word) ?? 0);
    return { at, dot };
  });
  scored.sort((a, b) => b.dot - a.dot);
  console.log(`### ${id} ${symbol} #${pull} ${commit} | ${section}`);
  console.log(`  was: ${before!.slice(0, 330)}`);
  console.log(`  now: ${(after || "(nothing)").slice(0, 330)}`);
  for (const { at, dot } of scored.slice(0, 2)) {
    console.log(`  ${dot.toFixed(2)} ${pool[at]!.path} | ${pool[at]!.unit.section}: ${pool[at]!.unit.text.slice(0, 330)}`);
  }
  console.log("");
}
