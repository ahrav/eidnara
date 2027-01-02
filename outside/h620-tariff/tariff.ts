#!/usr/bin/env bun
// tariff.ts: margin symbols for a page on file. Seat h620's prototype (explore, fields); no build, no model.
//
// The page at the tag is the sheet on file. Each first-parent commit since the tag that touches the page is a
// revised sheet. For each unit (a sentence, a table row, a line of a code block, a heading) of the filed sheet, or
// of a filed unit's successor, that a commit takes away, the script computes a margin symbol:
//   M  moved: the same text is inserted elsewhere by the same commit
//   T  text only: a successor stands in the same hunk and holds the same facts
//   C- changed: the successor lacks a backticked word or a number of the unit
//   C+ changed: the successor holds every backticked word and number of the unit, and more
//   C2 changed: the successor's words of negation and quantity differ, its backticked words and numbers do not
//   D  discontinued: nothing stands in its place
//   R  restored: the successor is the unit's text as filed
// A unit added since the tag is a draft; a change to it is counted and gets no symbol.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync, readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

type Kind = "heading" | "code" | "row" | "prose";
type Unit = { kind: Kind; text: string; section: string };

const arg = (name: string, fallback?: string): string => {
  const at = process.argv.indexOf(`--${name}`);
  if (at >= 0 && process.argv[at + 1]) return process.argv[at + 1]!;
  if (fallback !== undefined) return fallback;
  throw new Error(`missing --${name}`);
};
const repo = arg("repo", ".");
const page = arg("page", "docs/portable-contract.md");
const filedRev = arg("filed", "contract-release-1");
const tipRev = arg("tip", "origin/main");
const out = import.meta.main ? arg("out") : "";
if (import.meta.main) mkdirSync(out, { recursive: true });

function git(args: string[], okCodes: number[] = [0]): string {
  const run = spawnSync("git", ["-C", repo, ...args], { encoding: "utf8", maxBuffer: 1 << 30 });
  if (run.error) throw run.error;
  if (!okCodes.includes(run.status ?? -1)) throw new Error(`git ${args.join(" ")}: ${run.stderr}`);
  return run.stdout;
}
const show = (rev: string, path: string): string => git(["show", `${rev}:${path}`]);

// A page as units. A paragraph, a list item or a table row is joined to one line and cut into sentences; a line
// of a fenced block and a heading are one unit each.
export function units(doc: string): Unit[] {
  const found: Unit[] = [];
  let section = "";
  let fenced = false;
  let paragraph: string[] = [];
  const flush = () => {
    if (paragraph.length === 0) return;
    const text = paragraph.join(" ").replace(/\s+/g, " ").trim();
    paragraph = [];
    for (const sentence of sentences(text)) found.push({ kind: "prose", text: sentence, section });
  };
  for (const raw of doc.split("\n")) {
    const line = raw.trimEnd();
    const bare = line.trim();
    if (bare.startsWith("```")) {
      flush();
      fenced = !fenced;
      continue;
    }
    if (fenced) {
      if (bare !== "") found.push({ kind: "code", text: bare, section });
      continue;
    }
    if (bare === "") {
      flush();
      continue;
    }
    const heading = /^(#{1,6})\s+(.*)$/.exec(bare);
    if (heading) {
      flush();
      section = heading[2]!;
      found.push({ kind: "heading", text: bare, section });
      continue;
    }
    if (bare.startsWith("|")) {
      flush();
      if (/^\|[-:| ]+\|?$/.test(bare)) continue;
      for (const sentence of sentences(bare.replace(/\s+/g, " "))) {
        found.push({ kind: "row", text: sentence.replace(/\s*\|$/, ""), section });
      }
      continue;
    }
    const item = /^\s*(?:[-*+]|\d+\.)\s+(.*)$/.exec(line);
    if (item) {
      flush();
      paragraph.push(item[1]!);
      continue;
    }
    paragraph.push(bare);
  }
  flush();
  return found;
}

// A sentence ends at a period, a question mark or an exclamation mark that a space and a capital, a digit, a
// backtick, a quote, a bracket or a bold mark follow. A period inside a backticked word ends nothing.
export function sentences(text: string): string[] {
  const cut: string[] = [];
  let start = 0;
  let ticked = false;
  for (let at = 0; at < text.length; at += 1) {
    const char = text[at]!;
    if (char === "`") ticked = !ticked;
    if (ticked || !".?!".includes(char)) continue;
    let end = at + 1;
    while (end < text.length && "*\"')]".includes(text[end]!)) end += 1;
    if (end >= text.length || text[end] !== " ") continue;
    const next = text.slice(end + 1);
    if (!/^(?:\*\*|["'(\[`])*[A-Z0-9`]/.test(next)) continue;
    cut.push(text.slice(start, end).trim());
    start = end + 1;
    at = end;
  }
  const rest = text.slice(start).trim();
  if (rest !== "") cut.push(rest);
  return cut;
}

// The facts of a unit: its backticked words, its numbers, and its words of negation and quantity.
const QUANTITY = new Set(
  (
    "no not never neither nor none nothing nobody cannot without unless except " +
    "all any both each every either only alone always most least exactly once twice " +
    "one first second third half may can must need"
  ).split(" "),
);
const NUMBER_WORD =
  /\b(?:two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen|twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety|hundred|thousand|million)\b/g;
type Facts = { literal: string[]; number: string[]; quantity: string[] };
export function facts(text: string): Facts {
  const literal = [...text.matchAll(/`[^`]*`/g)].map((found) => found[0]);
  const bare = text.replace(/`[^`]*`/g, " ");
  const number = [
    ...[...bare.matchAll(/\d[\d,]*(?:\.\d+)?(?:\^\d+)?/g)].map((found) =>
      found[0].replace(/,(?=\d)/g, "").replace(/[,.]$/, ""),
    ),
    ...[...bare.toLowerCase().matchAll(NUMBER_WORD)].map((found) => found[0]),
  ];
  const quantity = [...bare.toLowerCase().matchAll(/[a-z]+/g)].map((found) => found[0]).filter((word) => QUANTITY.has(word));
  return { literal: literal.sort(), number: number.sort(), quantity: quantity.sort() };
}
// What `from` holds and `to` lacks, as a multiset.
function lacks(from: string[], to: string[]): string[] {
  const left = new Map<string, number>();
  for (const item of to) left.set(item, (left.get(item) ?? 0) + 1);
  const lost: string[] = [];
  for (const item of from) {
    const count = left.get(item) ?? 0;
    if (count > 0) left.set(item, count - 1);
    else lost.push(item);
  }
  return lost;
}

// The hunks between two lists of units, by git's own diff over one unit a line.
type Hunk = { oldAt: number; oldLen: number; newAt: number; newLen: number };
function hunks(before: Unit[], after: Unit[]): Hunk[] {
  const a = join(out, "before.units");
  const b = join(out, "after.units");
  writeFileSync(a, before.map((unit) => unit.text).join("\n") + "\n");
  writeFileSync(b, after.map((unit) => unit.text).join("\n") + "\n");
  const run = spawnSync("git", ["diff", "--no-index", "--no-color", "--minimal", "-U0", a, b], {
    encoding: "utf8",
    maxBuffer: 1 << 30,
  });
  if (run.status !== 0 && run.status !== 1) throw new Error(`git diff --no-index: ${run.stderr}`);
  const found: Hunk[] = [];
  for (const line of run.stdout.split("\n")) {
    const head = /^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/.exec(line);
    if (!head) continue;
    const oldLen = head[2] === undefined ? 1 : Number(head[2]);
    const newLen = head[4] === undefined ? 1 : Number(head[4]);
    // With a length of 0, git names the line before the gap; with a length above 0, the first line.
    found.push({
      oldAt: oldLen === 0 ? Number(head[1]) : Number(head[1]) - 1,
      oldLen,
      newAt: newLen === 0 ? Number(head[3]) : Number(head[3]) - 1,
      newLen,
    });
  }
  return found;
}

// Inside one hunk, the successor of each old unit: the new unit that takes the most of its words in the longest
// common subsequence of the hunk's words, where the old unit also gives that new unit the most of its words.
const words = (text: string): string[] => text.match(/`[^`]*`|[A-Za-z0-9_^]+/g) ?? [];
function successors(before: Unit[], after: Unit[]): number[] {
  const left: { word: string; unit: number }[] = [];
  const right: { word: string; unit: number }[] = [];
  before.forEach((unit, at) => words(unit.text).forEach((word) => left.push({ word, unit: at })));
  after.forEach((unit, at) => words(unit.text).forEach((word) => right.push({ word, unit: at })));
  const width = right.length + 1;
  const table = new Uint32Array((left.length + 1) * width);
  for (let i = left.length - 1; i >= 0; i -= 1) {
    for (let j = right.length - 1; j >= 0; j -= 1) {
      table[i * width + j] =
        left[i]!.word === right[j]!.word
          ? table[(i + 1) * width + j + 1]! + 1
          : Math.max(table[(i + 1) * width + j]!, table[i * width + j + 1]!);
    }
  }
  const shared = before.map(() => new Map<number, number>());
  for (let i = 0, j = 0; i < left.length && j < right.length; ) {
    if (left[i]!.word === right[j]!.word) {
      const row = shared[left[i]!.unit]!;
      row.set(right[j]!.unit, (row.get(right[j]!.unit) ?? 0) + 1);
      i += 1;
      j += 1;
    } else if (table[(i + 1) * width + j]! >= table[i * width + j + 1]!) i += 1;
    else j += 1;
  }
  const best = (row: Map<number, number>): number => {
    let pick = -1;
    let most = 0;
    for (const [unit, count] of row) if (count > most) [pick, most] = [unit, count];
    return pick;
  };
  const taken = after.map(() => new Map<number, number>());
  shared.forEach((row, old) => row.forEach((count, unit) => taken[unit]!.set(old, count)));
  return shared.map((row, old) => {
    const pick = best(row);
    return pick >= 0 && best(taken[pick]!) === old ? pick : -1;
  });
}

// The existing mechanism, read lexically: the string literals of the Rust files that name the page, cut at each
// `{...}` hole; a fragment of 16 bytes or more with a space in it that stands in the page is a pin.
const collapse = (text: string): string => text.split(/\s+/).filter((part) => part !== "").join(" ");
function pins(rev: string, joined: string): Set<string> {
  const files = git(["grep", "-l", "-F", page.split("/").pop()!, rev, "--", "*.rs"], [0, 1])
    .split("\n")
    .filter((line) => line !== "")
    .map((line) => line.slice(line.indexOf(":") + 1));
  const held = new Set<string>();
  for (const file of files) {
    const source = show(rev, file).replace(/^\s*\/\/.*$/gm, "");
    const literals = [
      ...[...source.matchAll(/r(#*)"([\s\S]*?)"\1/g)].map((found) => found[2]!),
      ...[...source.matchAll(/"((?:[^"\\]|\\[\s\S])*)"/g)].map((found) =>
        found[1]!
          .replace(/\\\n\s*/g, "")
          .replace(/\\n/g, " ")
          .replace(/\\(["\\'])/g, "$1"),
      ),
    ];
    for (const literal of literals) {
      for (const piece of literal.split(/\{[^{}]*\}/)) {
        const fragment = collapse(piece);
        if (fragment.length >= 16 && fragment.includes(" ") && joined.includes(fragment)) held.add(fragment);
      }
    }
  }
  return held;
}
function overlaps(joined: string, unit: string, fragment: string): boolean {
  for (let at = joined.indexOf(unit); at >= 0; at = joined.indexOf(unit, at + 1)) {
    const from = Math.max(0, at - fragment.length + 1);
    const near = joined.slice(from, at + unit.length + fragment.length - 1);
    if (near.includes(fragment)) return true;
  }
  return false;
}

// The symbol of one unit against its successor, with what the successor lacks and what it holds more.
type Mark = { symbol: string; lost: string; gained: string };
export function mark(before: string, after: string | undefined): Mark {
  if (after === undefined) return { symbol: "D", lost: "", gained: "" };
  const [old, now] = [facts(before), facts(after)];
  const lost = [...lacks(old.literal, now.literal), ...lacks(old.number, now.number)];
  const gained = [...lacks(now.literal, old.literal), ...lacks(now.number, old.number)];
  const lostWords = lacks(old.quantity, now.quantity);
  const gainedWords = lacks(now.quantity, old.quantity);
  const symbol = lost.length > 0 ? "C-" : gained.length > 0 ? "C+" : lostWords.length + gainedWords.length > 0 ? "C2" : "T";
  return { symbol, lost: [...lost, ...lostWords].join(" "), gained: [...gained, ...gainedWords].join(" ") };
}

// The words that differ between two units, with three words of each side's surroundings: [-taken-] {+put+}.
export function wordDiff(before: string, after: string): string {
  const [left, right] = [before.split(" "), after.split(" ")];
  const width = right.length + 1;
  const table = new Uint32Array((left.length + 1) * width);
  for (let i = left.length - 1; i >= 0; i -= 1) {
    for (let j = right.length - 1; j >= 0; j -= 1) {
      table[i * width + j] =
        left[i] === right[j] ? table[(i + 1) * width + j + 1]! + 1 : Math.max(table[(i + 1) * width + j]!, table[i * width + j + 1]!);
    }
  }
  const parts: { kind: "same" | "taken" | "put"; words: string[] }[] = [];
  const push = (kind: "same" | "taken" | "put", word: string) => {
    const last = parts[parts.length - 1];
    if (last && last.kind === kind) last.words.push(word);
    else parts.push({ kind, words: [word] });
  };
  let [i, j] = [0, 0];
  while (i < left.length || j < right.length) {
    if (i < left.length && j < right.length && left[i] === right[j]) {
      push("same", left[i]!);
      i += 1;
      j += 1;
    } else if (j >= right.length || (i < left.length && table[(i + 1) * width + j]! >= table[i * width + j + 1]!)) {
      push("taken", left[i]!);
      i += 1;
    } else {
      push("put", right[j]!);
      j += 1;
    }
  }
  return parts
    .map((part, at) => {
      if (part.kind === "taken") return `[-${part.words.join(" ")}-]`;
      if (part.kind === "put") return `{+${part.words.join(" ")}+}`;
      if (part.words.length <= 8) return part.words.join(" ");
      const head = at === 0 ? "" : part.words.slice(0, 4).join(" ");
      const tail = at === parts.length - 1 ? "" : part.words.slice(-4).join(" ");
      return `${head} ... ${tail}`.trim();
    })
    .join(" ");
}

type Entry = { id: number; kind: Kind; section: string; filed: string; text: string; standing: boolean; marks: string[] };
type Event = {
  id: string; commit: string; date: string; pull: string; symbol: string; entry: number; section: string;
  before: string; after: string; lost: string; gained: string; pinned: number;
};
const tsv = (cells: (string | number)[]): string => cells.map((cell) => String(cell).replace(/[\t\n]/g, " ")).join("\t");
const SYMBOLS = ["M", "R", "T", "C-", "C+", "C2", "D"];
const RED = new Set(["C-", "C+", "C2", "D"]);

function walk(): void {
  const ledger: Entry[] = units(show(filedRev, page)).map((unit, id) => ({
    id, kind: unit.kind, section: unit.section, filed: unit.text, text: unit.text, standing: true, marks: [],
  }));
  const holders = new Map<string, number[]>();
  const hold = (text: string, id: number) => holders.set(text, [...(holders.get(text) ?? []), id]);
  ledger.forEach((entry) => hold(entry.text, entry.id));
  const log = git(["log", "--first-parent", "--reverse", "--format=%H%x09%cI%x09%s", `${filedRev}..${tipRev}`, "--", page]);
  const events: Event[] = [];
  // The units that a commit puts in and that are nobody's successor: new sentences, which get no symbol.
  const newUnits: string[] = [tsv(["commit", "date_utc", "pull", "section", "kind", "text"])];
  const rows: string[] = [tsv(["commit", "date_utc", "pull", ...SYMBOLS.map((symbol) => `filed_${symbol}`),
    "draft_units_taken", "units_added", "pins_broken", "pins_broken_on_filed", "red", "subject"])];
  for (const line of log.split("\n").filter((entry) => entry !== "")) {
    const [commit, stamp, subject] = line.split("\t") as [string, string, string];
    const date = new Date(stamp).toISOString().slice(0, 16).replace("T", " ");
    const pull = /#(\d+)/.exec(subject)?.[1] ?? "";
    const [pageBefore, pageAfter] = [show(`${commit}^1`, page), show(commit, page)];
    const [before, after] = [units(pageBefore), units(pageAfter)];
    const [joinedBefore, joinedAfter] = [collapse(pageBefore), collapse(pageAfter)];
    const broken = [...pins(`${commit}^1`, joinedBefore)].filter((fragment) => !joinedAfter.includes(fragment));
    const found = hunks(before, after);
    // A unit that a commit takes away in one place and puts in another is moved, and is nobody's successor.
    const open = new Map<string, number>();
    for (const hunk of found) {
      for (const unit of before.slice(hunk.oldAt, hunk.oldAt + hunk.oldLen)) open.set(unit.text, (open.get(unit.text) ?? 0) + 1);
    }
    const spare = new Map<string, number>();
    let added = 0;
    const arrivals = found.map((hunk) =>
      after.slice(hunk.newAt, hunk.newAt + hunk.newLen).filter((unit) => {
        const waiting = open.get(unit.text) ?? 0;
        if (waiting === 0) {
          added += 1;
          return true;
        }
        open.set(unit.text, waiting - 1);
        spare.set(unit.text, (spare.get(unit.text) ?? 0) + 1);
        return false;
      }),
    );
    const count: Record<string, number> = Object.fromEntries([...SYMBOLS, "draft"].map((symbol) => [symbol, 0]));
    const brokenOnFiled = new Set<string>();
    found.forEach((hunk, index) => {
      const gone = before.slice(hunk.oldAt, hunk.oldAt + hunk.oldLen);
      const come = arrivals[index]!;
      const next = successors(gone, come);
      const heirs = new Set(next.filter((at) => at >= 0));
      come.forEach((unit, at) => {
        if (!heirs.has(at)) newUnits.push(tsv([commit.slice(0, 10), date, pull, unit.section, unit.kind, unit.text]));
      });
      gone.forEach((unit, at) => {
        const filed = holders.get(unit.text) ?? [];
        if ((spare.get(unit.text) ?? 0) > 0) {
          spare.set(unit.text, spare.get(unit.text)! - 1);
          if (filed.length > 0) count.M! += 1;
          return;
        }
        if (filed.length === 0) {
          count.draft! += 1;
          return;
        }
        const entry = ledger[filed.shift()!]!;
        const heir = next[at]! >= 0 ? come[next[at]!]! : undefined;
        const made = heir && heir.text === entry.filed ? { symbol: "R", lost: "", gained: "" } : mark(unit.text, heir?.text);
        const pinned = broken.filter((fragment) => overlaps(joinedBefore, unit.text, fragment));
        pinned.forEach((fragment) => brokenOnFiled.add(fragment));
        count[made.symbol]! += 1;
        entry.marks.push(`${made.symbol}@${commit.slice(0, 10)}`);
        if (heir) {
          entry.text = heir.text;
          hold(heir.text, entry.id);
        } else entry.standing = false;
        events.push({
          id: `E${String(events.length + 1).padStart(3, "0")}`, commit: commit.slice(0, 10), date, pull, symbol: made.symbol,
          entry: entry.id, section: unit.section, before: unit.text, after: heir?.text ?? "",
          lost: made.lost, gained: made.gained, pinned: pinned.length,
        });
      });
    });
    const red = SYMBOLS.some((symbol) => RED.has(symbol) && count[symbol]! > 0) ? "red" : "free";
    rows.push(tsv([commit.slice(0, 10), date, pull, ...SYMBOLS.map((symbol) => count[symbol]!), count.draft!,
      added, broken.length, brokenOnFiled.size, red, subject]));
  }
  report(ledger, events, rows, newUnits);
}

function report(ledger: Entry[], events: Event[], rows: string[], added: string[]): void {
  writeFileSync(join(out, "added.tsv"), added.join("\n") + "\n");
  writeFileSync(join(out, "commits.tsv"), rows.join("\n") + "\n");
  writeFileSync(
    join(out, "events.tsv"),
    [tsv(["event", "commit", "date_utc", "pull", "symbol", "entry", "pins_moved", "section", "lost", "gained", "before", "after"]),
      ...events.map((event) => tsv([event.id, event.commit, event.date, event.pull, event.symbol, event.entry, event.pinned,
        event.section, event.lost, event.gained, event.before, event.after]))].join("\n") + "\n",
  );
  writeFileSync(
    join(out, "events.md"),
    events
      .map((event) =>
        [`### ${event.id} ${event.symbol} #${event.pull} ${event.commit} ${event.date} | ${event.section} | entry ${event.entry} | pins moved ${event.pinned}`,
          `- lost: ${event.lost} | gained: ${event.gained}`,
          `- ${event.after === "" ? `[-${event.before}-]` : wordDiff(event.before, event.after)}`, ""].join("\n"))
      .join("\n"),
  );
  const tip = new Map<string, number>();
  for (const unit of units(show(tipRev, page))) tip.set(unit.text, (tip.get(unit.text) ?? 0) + 1);
  const take = (text: string): boolean => {
    const left = tip.get(text) ?? 0;
    if (left > 0) tip.set(text, left - 1);
    return left > 0;
  };
  let astray = 0;
  const fate: Record<string, number> = {};
  const lines = [tsv(["entry", "kind", "fate_at_tip", "marks", "section", "lost", "gained", "filed", "at_tip"])];
  const readable: string[] = [];
  // The units that stand at the tip as filed take their copies first, those never changed ahead of the others.
  const asFiled = ledger.map((entry) => entry.standing && entry.text === entry.filed && take(entry.filed));
  ledger.forEach((entry, at) => {
    if (!asFiled[at]) asFiled[at] = take(entry.filed);
  });
  ledger.forEach((entry, at) => {
    let state: string;
    let made: Mark = { symbol: "", lost: "", gained: "" };
    if (asFiled[at]) state = entry.marks.length === 0 ? "as filed, untouched" : "as filed, restored";
    else if (!entry.standing) state = "D";
    else {
      if (!take(entry.text)) astray += 1;
      made = mark(entry.filed, entry.text);
      state = made.symbol;
    }
    fate[state] = (fate[state] ?? 0) + 1;
    const now = asFiled[at] ? entry.filed : entry.standing ? entry.text : "";
    lines.push(tsv([entry.id, entry.kind, state, entry.marks.join(" "), entry.section, made.lost, made.gained, entry.filed, now]));
    if (!asFiled[at]) {
      readable.push([`### L${String(entry.id).padStart(3, "0")} ${state} | ${entry.section} | ${entry.marks.join(" ")}`,
        `- lost: ${made.lost} | gained: ${made.gained}`,
        `- ${now === "" ? `[-${entry.filed}-]` : wordDiff(entry.filed, now)}`, ""].join("\n"));
    }
  });
  writeFileSync(join(out, "ledger.tsv"), lines.join("\n") + "\n");
  writeFileSync(join(out, "ledger.md"), readable.join("\n"));
  const tally = (symbol: string) => events.filter((event) => event.symbol === symbol).length;
  const red = rows.slice(1).filter((row) => row.split("\t").at(-2) === "red").length;
  console.log(`page ${page}, on file at ${filedRev}, tip ${git(["rev-parse", tipRev]).trim()}`);
  console.log(`filed units ${ledger.length}; at the tip: ${Object.entries(fate).map(([state, count]) => `${state} ${count}`).join(", ")}`);
  console.log(`standing entries whose text the tip does not hold (must be 0): ${astray}`);
  console.log(`commits ${rows.length - 1}: red ${red}, free ${rows.length - 1 - red}`);
  const sum = (column: string): number => {
    const at = rows[0]!.split("\t").indexOf(column);
    return rows.slice(1).reduce((total, row) => total + Number(row.split("\t")[at]), 0);
  };
  console.log(`units the commits put in ${sum("units_added")}, draft units they took away ${sum("draft_units_taken")}, filed units moved ${sum("filed_M")}`);
  console.log(`events on filed units ${events.length}: ${SYMBOLS.slice(1).map((symbol) => `${symbol} ${tally(symbol)}`).join(", ")}`);
  console.log(`events with a pin moved in the same commit: ${events.filter((event) => event.pinned > 0).length}`);
  // `--report <commit>`: what a check on that one change would print, the filed sentences it takes or alters, the old
  // words beside the new, for its author to put a line of reason beside each.
  const wanted = process.argv.indexOf("--report") >= 0 ? process.argv[process.argv.indexOf("--report") + 1] : undefined;
  if (wanted) {
    const mine = events.filter((event) => wanted.startsWith(event.commit) || event.commit.startsWith(wanted));
    console.log(`\n${page}: #${mine[0]?.pull ?? "?"} (${wanted}) changes ${mine.length} sentences of the sheet on file at ${filedRev}.`);
    mine.forEach((event, at) => {
      console.log(`\n${at + 1}. ${event.symbol}, section "${event.section}"`);
      console.log(`   was: ${event.before}`);
      console.log(`   now: ${event.after === "" ? "(nothing stands in its place)" : event.after}`);
      console.log("   reason: ");
    });
  }
}

if (import.meta.main) walk();
