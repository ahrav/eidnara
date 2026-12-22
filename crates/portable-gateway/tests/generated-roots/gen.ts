// Generates root vectors for the identity a mapped Bind selects: random trees of directories, files, links and
// `.git` entries, and for each a set of directory spellings and home directories with the plugin's own answer.
// It builds each tree under <base>/<tree's name> and writes the trees' entries and cases to <out.json>, with
// every path relative to its tree, so `check.ts --build` can stand the same trees up on another host.
// Run: bun run gen.ts <seed> <trees> <cases a tree> <base> <out.json>     (GENERATED_ROOTS=wide|closed widens it)
import { realpathSync, writeFileSync } from "node:fs";
import path from "node:path";
import { type Case, type Entry, type Tree, answer, assertNoGitAbove, buildTree, runtime } from "./trees";

const [seedArg, treesArg, casesArg, baseArg, outArg] = process.argv.slice(2);
let state = Number(seedArg) >>> 0;
/** A number below `n`, from the generator of the seed (mulberry32). */
function next(n: number): number {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) % n;
}
const pick = <T>(items: T[]): T => items[next(items.length)] as T;

// `wide` adds names that are not ASCII, composed and decomposed, a name with a blank and one with a line feed,
// names of dots, a name of 200 bytes, and chains of 39 and of 45 links. `closed` makes one directory of some
// trees a directory nobody may enter.
const wide = process.env.GENERATED_ROOTS === "wide";
const closed = process.env.GENERATED_ROOTS === "closed";
const NAMES = wide
    ? ["a", "b", "\u00e9", "e\u0301", "x y", "l\nf", "...", ".h", "-n", "n".repeat(200), "\u{1f600}"]
    : ["a", "b", "c", "d"];

const base = realpathSync(baseArg as string);
assertNoGitAbove(base);
const trees: Tree[] = [];
for (let t = 0; t < Number(treesArg); t++) {
    const entries: Entry[] = [];
    const dirs: string[] = [""];
    const files: string[] = [];
    const links: string[] = [];
    const taken = new Set<string>();
    const under = (parent: string, name: string) => (parent === "" ? name : `${parent}/${name}`);
    for (let i = 0, n = 5 + next(6); i < n; i++) {
        const child = under(pick(dirs), pick(NAMES));
        if (taken.has(child)) continue;
        taken.add(child);
        dirs.push(child);
        entries.push({ dir: child });
    }
    for (let i = 0, n = 1 + next(3); i < n; i++) {
        const file = under(pick(dirs), `f${i}.txt`);
        taken.add(file);
        files.push(file);
        entries.push({ file });
    }
    // A link to a directory, a file, another link, nothing or itself: absolute, relative, or relative with a dot.
    const link = (from: string, to: string): Entry => {
        const mode = next(4);
        if (mode === 0) return { link: from, under: to };
        const relative = path.relative(path.dirname(`/${from}`), `/${to}`) || ".";
        if (mode === 1) return { link: from, to: `${relative}/.` };
        if (mode === 2) return { link: from, to: `./${relative}` };
        return { link: from, to: relative };
    };
    for (let i = 0, n = 2 + next(5); i < n; i++) {
        const from = under(pick(dirs), `l${i}`);
        const kind = next(10);
        if (kind < 5) entries.push(link(from, pick(dirs)));
        else if (kind < 7) entries.push(link(from, pick(files)));
        else if (kind < 8 && links.length > 0) entries.push(link(from, pick(links)));
        else if (kind < 9) entries.push({ link: from, to: "gone" });
        else entries.push({ link: from, to: path.basename(from) });
        taken.add(from);
        links.push(from);
    }
    if (wide) {
        for (const length of [39, 45]) {
            const head = under(pick(dirs), `chain${length}`);
            if (taken.has(`${head}-0`)) continue;
            const end = path.relative(path.dirname(`/${head}`), `/${pick(dirs)}`) || ".";
            for (let i = 0; i < length; i++) {
                const to = i + 1 < length ? `${path.basename(head)}-${i + 1}` : end;
                entries.push({ link: `${head}-${i}`, to });
                taken.add(`${head}-${i}`);
            }
            links.push(`${head}-0`);
        }
    }
    // `.git`: a directory, a file, or a link to a directory, a file, nothing or itself.
    const gits: string[] = [];
    for (let i = 0, n = next(5); i < n; i++) {
        const git = under(pick(dirs), ".git");
        const kind = next(8);
        const made: Entry =
            kind < 3
                ? { dir: git }
                : kind < 4
                  ? { file: git }
                  : kind < 5
                    ? link(git, pick(dirs))
                    : kind < 6
                      ? link(git, pick(files))
                      : { link: git, to: kind < 7 ? "gone" : ".git" };
        if (taken.has(git)) continue;
        taken.add(git);
        gits.push(git);
        entries.push(made);
    }
    if (closed && next(6) === 0 && dirs.length > 2) {
        entries.push({ closed: dirs[1 + next(dirs.length - 1)] as string });
    }
    const nodes = [...dirs, ...dirs, ...dirs, ...files, ...links, ...links, ...gits];
    nodes.push("missing", under(pick(dirs), "missing"));
    const spell = (): string => {
        let spelling = pick(nodes) || ".";
        for (let i = 0, n = next(4); i < n; i++) {
            const step = next(8);
            if (step < 2) spelling += "/..";
            else if (step < 3) spelling += "/.";
            else if (step < 5) spelling += `/${pick(NAMES)}`;
            else if (step < 6 && links.length > 0) spelling += `/${path.basename(pick(links))}`;
            else if (step < 7) spelling += "/.git/..";
            else spelling += "/";
        }
        if (next(8) === 0) spelling = spelling.replaceAll("/", "//");
        if (next(8) === 0) spelling += "/";
        return spelling;
    };
    const name = `t${seedArg}-${t}`;
    buildTree(path.join(base, name), entries);
    const cases: Case[] = [];
    for (let c = 0; c < Number(casesArg); c++) {
        const directory = spell();
        const home = next(5) < 2 ? spell() : null;
        cases.push({ directory, home, ...answer(path.join(base, name), directory, home) });
    }
    trees.push({ name, tree: entries, cases });
}
writeFileSync(outArg as string, `${JSON.stringify({ seed: Number(seedArg), generated_under: runtime(), trees })}\n`);
const all = trees.flatMap((tree) => tree.cases);
console.log(`${runtime()}: ${trees.length} trees, ${all.length} cases, ${all.filter((c) => c.home !== null).length} with a home directory`);
