#!/usr/bin/env bun
// hunk.ts: the whole hunk of units around chosen events, for a reader who has to see where a sentence's words went.
// usage: bun hunk.ts --run <directory of a run> --page <path> --events E001,E002 [--repo .]
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { units } from "./tariff.ts";

const arg = (name: string, fallback?: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  if (at >= 0 && process.argv[at + 1]) return process.argv[at + 1]!;
  if (fallback !== undefined) return fallback;
  throw new Error(`missing --${name}`);
};
const repo = arg("repo", ".");
const page = arg("page", "docs/portable-contract.md");
const wanted = new Set(arg("events").split(","));
const room = mkdtempSync(join(process.env.TMPDIR ?? tmpdir(), "h620-hunk."));
const show = (rev: string): string =>
  spawnSync("git", ["-C", repo, "show", `${rev}:${page}`], { encoding: "utf8", maxBuffer: 1 << 30 }).stdout;
const events = readFileSync(join(arg("run"), "events.tsv"), "utf8").split("\n").slice(1).filter((line) => line !== "").map((line) => line.split("\t"));
for (const event of events) {
  if (!wanted.has(event[0]!)) continue;
  const commit = event[1]!;
  const [a, b] = [join(room, "a"), join(room, "b")];
  writeFileSync(a, units(show(`${commit}^1`)).map((unit) => unit.text).join("\n") + "\n");
  writeFileSync(b, units(show(commit)).map((unit) => unit.text).join("\n") + "\n");
  const diff = spawnSync("git", ["diff", "--no-index", "--no-color", "--minimal", "-U0", a, b], { encoding: "utf8", maxBuffer: 1 << 30 }).stdout;
  const parts = diff.split(/^@@ .*$/m).slice(1);
  const hunk = parts.find((part) => part.split("\n").includes(`-${event[10]}`));
  console.log(`##### ${event[0]} ${event[4]} #${event[3]} ${commit} | ${event[7]}`);
  for (const line of (hunk ?? "(hunk not found)").split("\n").filter((entry) => entry !== "")) {
    const mark = line.slice(1) === event[10] ? "-> " : line.slice(1) === event[11] ? "=> " : "   ";
    console.log(`${mark}${line}`);
  }
  console.log("");
}
