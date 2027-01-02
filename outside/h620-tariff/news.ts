#!/usr/bin/env bun
// news.ts: the sentences that a commit puts into a page on file and that take no filed sentence's place. tariff.ts
// marks what a change does to a filed sentence and gives a new sentence no symbol. A tariff marks new matter too,
// with (N), since a new rule can bind the reader of the sheet on file though none of its sentences changes. For each
// new unit of a run (added.tsv of tariff.ts) this script says whether it stands under a heading of the sheet on
// file, whether each of its backticked words stands on that sheet, whether it names a version that the sheet does
// not name, and whether it stands at the tip as it arrived. It reads nothing for the reader: the class
// "under a filed heading, in the sheet's own words" is the list that a reader then goes through.
// usage: bun news.ts --run <run directory> [--page docs/portable-contract.md] [--filed contract-release-1] [--tip origin/main]
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { units } from "./tariff.ts";

const arg = (name: string, fallback?: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  if (at >= 0 && process.argv[at + 1]) return process.argv[at + 1]!;
  if (fallback !== undefined) return fallback;
  throw new Error(`missing --${name}`);
};
const run = arg("run");
const page = arg("page", "docs/portable-contract.md");
const show = (rev: string): string => {
  const made = spawnSync("git", ["show", `${rev}:${page}`], { encoding: "utf8", maxBuffer: 1 << 30 });
  if (made.status !== 0) throw new Error(`git show ${rev}:${page}: ${made.stderr}`);
  return made.stdout;
};
const filed = units(show(arg("filed", "contract-release-1")));
const atTip = new Set(units(show(arg("tip", "origin/main"))).map((unit) => unit.text));
const headings = new Set(filed.map((unit) => unit.section));
const literals = new Set(filed.flatMap((unit) => unit.text.match(/`[^`]*`/g) ?? []));
const versions = (text: string): string[] => [...text.matchAll(/\bversions? (\d+)/gi)].map((found) => found[1]!);
const filedVersions = new Set(filed.flatMap((unit) => versions(unit.text)));

const lines = readFileSync(join(run, "added.tsv"), "utf8").split("\n").slice(1).filter((line) => line !== "");
const all = lines.map((line) => line.split("\t"));
const news = all.filter((row) => row[4] === "prose" || row[4] === "row").map((row, at) => {
  const text = row[5]!;
  return {
    id: `N${String(at + 1).padStart(3, "0")}`, commit: row[0]!, date: row[1]!, pull: row[2]!, section: row[3]!, kind: row[4]!, text,
    heading: headings.has(row[3]!) ? "filed" : "new",
    words: (text.match(/`[^`]*`/g) ?? []).every((word) => literals.has(word)) ? "filed" : "new",
    version: versions(text).every((version) => filedVersions.has(version)) ? "filed" : "later",
    tip: atTip.has(text) ? "yes" : "no",
  };
});
const tsv = (cells: (string | number)[]): string => cells.join("\t");
writeFileSync(
  join(run, "news.tsv"),
  [tsv(["id", "commit", "date_utc", "pull", "heading", "words", "version", "at_tip_as_arrived", "section", "kind", "text"]),
    ...news.map((unit) => tsv([unit.id, unit.commit, unit.date, unit.pull, unit.heading, unit.words, unit.version, unit.tip, unit.section, unit.kind, unit.text]))].join("\n") + "\n",
);

type News = (typeof news)[number];
const own = news.filter((unit) => unit.heading === "filed" && unit.words === "filed" && unit.version === "filed");
// How a list falls on the commits that a check would print it for.
const spread = (list: News[]): string => {
  const perCommit = new Map<string, number>();
  for (const unit of list) perCommit.set(unit.commit, (perCommit.get(unit.commit) ?? 0) + 1);
  const counts = [...perCommit.values()].sort((left, right) => left - right);
  const half = counts.length >> 1;
  const middle = counts.length === 0 ? 0 : counts.length % 2 === 1 ? counts[half]! : (counts[half - 1]! + counts[half]!) / 2;
  return `in ${counts.length} commits, a commit's median ${middle}, the most ${counts.at(-1) ?? 0}`;
};
const underFiled = news.filter((unit) => unit.heading === "filed");
// The sections of the page that bind every client of every version; the default is the contract page's two.
const binding = arg("sections", "Client rules,Evolution").split(",");
const inSections = news.filter((unit) => binding.includes(unit.section));
console.log(`new units ${all.length}: sentences and table rows ${news.length} (${spread(news)}), lines of code blocks and headings ${all.length - news.length}`);
console.log(`under a heading of the sheet on file ${underFiled.length}, under a heading that the sheet does not hold ${news.length - underFiled.length}`);
console.log(`under a filed heading: with a backticked word that the sheet lacks ${underFiled.filter((unit) => unit.words === "new").length}, ` +
  `naming a version that the sheet does not name ${underFiled.filter((unit) => unit.version === "later").length}, with either ${underFiled.length - own.length}`);
console.log(`under a filed heading, in the sheet's own words ${own.length}: ${spread(own)}; at the tip as they arrived ${own.filter((unit) => unit.tip === "yes").length}`);
const bySection = new Map<string, number>();
for (const unit of own) bySection.set(unit.section, (bySection.get(unit.section) ?? 0) + 1);
for (const [section, count] of [...bySection].sort((left, right) => right[1] - left[1])) console.log(`  ${String(count).padStart(4)}  ${section}`);
console.log(`under ${binding.map((name) => `"${name}"`).join(" or ")} ${inSections.length}: ${spread(inSections)}`);

// `--readings <file>`: one reader's class for each unit of the list in the sheet's own words, a line "R N024 N025"
// with a note behind a number sign. The script holds the file to the list and counts, for each list that a check
// could print, the units of each class that the list names.
const readingsAt = process.argv.indexOf("--readings");
if (readingsAt >= 0) {
  const read = new Map<string, string>();
  for (const line of readFileSync(process.argv[readingsAt + 1]!, "utf8").split("\n")) {
    const [kind, ...ids] = line.split("#")[0]!.trim().split(/\s+/);
    if (!kind) continue;
    for (const id of ids) {
      if (read.has(id)) throw new Error(`${id} is read twice`);
      read.set(id, kind);
    }
  }
  const unread = own.filter((unit) => !read.has(unit.id));
  const stray = [...read.keys()].filter((id) => !own.some((unit) => unit.id === id));
  if (unread.length > 0 || stray.length > 0) {
    throw new Error(`without a reading: ${unread.map((unit) => unit.id).join(" ")}; read and not on the list: ${stray.join(" ")}`);
  }
  const classes = [...new Set(read.values())].sort();
  const tally = (list: News[]): string => classes.map((kind) => `${kind} ${list.filter((unit) => read.get(unit.id) === kind).length}`).join(", ");
  console.log(`one reader's classes of the ${own.length}: ${tally(own)}`);
  for (const kind of classes) {
    const held = own.filter((unit) => read.get(unit.id) === kind);
    console.log(`  ${kind}: ${spread(held)}; pull requests ${[...new Set(held.map((unit) => `#${unit.pull}`))].join(" ")}`);
  }
  console.log(`of the ${inSections.length} under ${binding.map((name) => `"${name}"`).join(" or ")}, read ${inSections.filter((unit) => read.has(unit.id)).length}: ${tally(inSections)}`);
  // Two rules by a sentence's words, for the count of what each would name and what it would let pass.
  const rules: [string, RegExp][] = [
    ["name a client, a host or a caller", /\b(?:a|the) (?:client|host|caller)\b/i],
    ["hold a word of leave or of limit (may, only, until, unless, except, alone, no longer)", /\b(?:may|only|until|unless|except|alone|no longer)\b/i],
  ];
  for (const [name, pattern] of rules) {
    const named = own.filter((unit) => pattern.test(unit.text));
    console.log(`of the ${own.length}, those that ${name} ${named.length}: ${tally(named)}`);
  }
}

// `--report <commit>`: what a check on that one change would print beside its changed sentences: each sentence that
// the change puts under the sections that bind every client, for its author to say which versions' clients it binds.
const wanted = process.argv.indexOf("--report") >= 0 ? process.argv[process.argv.indexOf("--report") + 1] : undefined;
if (wanted) {
  const mine = inSections.filter((unit) => wanted.startsWith(unit.commit) || unit.commit.startsWith(wanted));
  console.log(`\n${page}: #${mine[0]?.pull ?? "?"} (${wanted}) puts ${mine.length} new sentences under ${binding.map((name) => `"${name}"`).join(" or ")}.`);
  mine.forEach((unit, at) => {
    console.log(`\n${at + 1}. section "${unit.section}"`);
    console.log(`   new: ${unit.text}`);
    console.log("   binds the clients of: ");
  });
}
