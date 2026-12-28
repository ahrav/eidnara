// Seat h207 (outside, explore, system): builds the made-up repositories of the bet. Bun 1.3.14; no network.
//   bun mkrepos.ts <destination> [r100 r10k r100k r100kd]
// Each repository gets `<destination>/<name>` and a file `<destination>/<name>.touch.json`, the 200 paths a session
// reads and edits. `r100kd` is `r100k` again with 5,000 changed files in the working tree, one file of 500 MB and
// links that point outside the root (to `<destination>/<name>.outside`, linked as `../outside`).
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, symlinkSync, writeFileSync, openSync, writeSync, closeSync } from "node:fs";
import { dirname, join } from "node:path";

const dest = process.argv[2];
if (!dest) throw new Error("usage: bun mkrepos.ts <destination> [names]");
const wanted = process.argv.slice(3);
const WORDS = (
    "tide gauge pier buoy ledger hatch winch quay mooring fender ballast keel davit bollard sluice " +
    "tally cask spar rigging lantern beacon shoal ferry skiff barge crane hoist pallet manifest berth"
).split(" ");
function filler(seed: number, bytes: number): string {
    let state = (seed * 2654435761) >>> 0;
    let text = "";
    while (text.length < bytes) {
        state = (state * 1664525 + 1013904223) >>> 0;
        text += `${WORDS[state % WORDS.length]} ${(state >>> 8) % 997} `;
    }
    return text.slice(0, bytes).trim();
}
const made = new Set<string>();
function put(root: string, rel: string, text: string): void {
    const dir = dirname(join(root, rel));
    if (!made.has(dir)) {
        mkdirSync(dir, { recursive: true });
        made.add(dir);
    }
    writeFileSync(join(root, rel), text);
}
/** The text of one made-up file: its path, a marker that no other file holds, and filler. `rev 0` stands once. */
const body = (tag: string, index: number, rel: string, kind = "src"): string =>
    `// file ${rel} rev 0\n// marker zq7${tag}${kind}n${index}q\nexport const value${index} = ${index};\n// ${filler(index + 17, 220)}\n`;
const digits = (value: number, bases: number[]): number[] => {
    const out: number[] = [];
    for (const base of bases) {
        out.push(value % base);
        value = Math.floor(value / base);
    }
    return out;
};
function srcPath(name: string, index: number): string {
    if (name === "r100") return `src/m${index % 10}/file-${index}.ts`;
    if (name === "r10k") {
        const [a, b, c] = digits(Math.floor(index / 10), [10, 10, 10]);
        return `src/p${a}/q${b}/r${c}/file-${index}.ts`;
    }
    const [a, b, c, d, e, f] = digits(Math.floor(index / 12), [4, 4, 4, 4, 4, 5]);
    return `src/a${a}/b${b}/c${c}/d${d}/e${e}/f${f}/g${index % 3}/file-${index}.ts`;
}
const git = (root: string, ...args: string[]): void => {
    const ran = spawnSync("git", ["-c", "user.name=Seat h207", "-c", "user.email=h207@example.invalid", "-c", "gc.auto=0", ...args], {
        cwd: root,
        encoding: "utf8",
        env: { ...process.env, GIT_AUTHOR_DATE: "2026-12-01T00:00:00Z", GIT_COMMITTER_DATE: "2026-12-01T00:00:00Z" },
    });
    if (ran.status !== 0) throw new Error(`git ${args.join(" ")}: ${ran.stderr}`);
};
function build(name: string): void {
    const t0 = performance.now();
    const root = join(dest, name);
    const tag = name;
    const big = name.startsWith("r100k");
    const dirty = name === "r100kd";
    const rootFiles = 5;
    const total = name === "r100" ? 100 : name === "r10k" ? 10_000 : 100_000;
    const modules = big ? 30_000 : 0;
    const output = big ? 10_000 : 0;
    const sources = total - rootFiles - modules - output;
    mkdirSync(root, { recursive: true });
    put(root, "README.md", `# ${name}\nA made-up harbour ledger of ${total} files.\n`);
    put(root, "ARCHITECTURE.md", `# Architecture of ${name}\nmarker zq7${tag}ARCHq\n${filler(101, 8_000)}\n`);
    put(root, "STRUCTURE.md", `# Structure of ${name}\nmarker zq7${tag}STRUCTq\n${filler(202, 4_000)}\n`);
    put(root, ".gitignore", "node_modules/\nbuild/\n");
    put(root, "package.json", `{"name":"${name}","private":true,"version":"0.0.0"}\n`);
    const src: string[] = [];
    for (let i = 0; i < sources; i += 1) {
        const rel = srcPath(name, i);
        src.push(rel);
        put(root, rel, body(tag, i, rel));
    }
    const mods: string[] = [];
    for (let i = 0; i < modules; i += 1) {
        const pkg = Math.floor(i / 100);
        const rel = i % 100 === 0 ? `node_modules/pkg-${pkg}/package.json` : `node_modules/pkg-${pkg}/lib/s${i % 10}/index-${i}.js`;
        mods.push(rel);
        put(root, rel, body(tag, i, rel, "mod"));
    }
    const outs: string[] = [];
    for (let i = 0; i < output; i += 1) {
        const rel = `build/out/chunk-${i % 100}/bundle-${i}.js`;
        outs.push(rel);
        put(root, rel, body(tag, i, rel, "out"));
    }
    git(root, "init", "-q", "-b", "main");
    git(root, "add", "-A");
    git(root, "commit", "-q", "-m", "The ledger as it stood");
    appendFileSync(join(root, src[0] as string), "// a second entry\n");
    git(root, "commit", "-q", "-am", "A second entry");
    // The 200 paths of a session, spread over the tree.
    const pick = (from: string[], count: number): string[] =>
        Array.from({ length: count }, (_, k) => from[Math.floor((k * from.length) / count) % from.length] as string);
    let touch: string[];
    if (name === "r100") touch = Array.from({ length: 200 }, (_, k) => src[k % src.length] as string);
    else if (!big) touch = pick(src, 200);
    else if (!dirty) touch = [...pick(src, 180), ...pick(mods.filter((p) => p.endsWith(".js")), 10), ...pick(outs, 10)];
    else touch = [...pick(src, 175), ...pick(mods.filter((p) => p.endsWith(".js")), 10), ...pick(outs, 10)];
    if (dirty) {
        // 5,000 changed files in the working tree, none of them one that the session's list names.
        const listed = new Set(touch);
        let changed = 0;
        for (let i = 7; i < src.length && changed < 5_000; i += 11) {
            const rel = src[i] as string;
            if (listed.has(rel)) continue;
            appendFileSync(join(root, rel), `// changed in the working tree, marker zq7${tag}dirtyn${i}q\n`);
            changed += 1;
        }
        // One file of 500 MB: 500 blocks of 1 MiB, each stamped.
        mkdirSync(join(root, "assets"), { recursive: true });
        const block = Buffer.alloc(1024 * 1024);
        let state = 0x9e3779b9;
        for (let i = 0; i < block.length; i += 4) {
            state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
            block.writeUInt32LE(state, i);
        }
        const fd = openSync(join(root, "assets/blob-500mb.bin"), "w");
        for (let i = 0; i < 500; i += 1) {
            block.write(`zq7${tag}BLOBn${i}q`, 0, "latin1");
            writeSync(fd, block);
        }
        closeSync(fd);
        // Links that point outside the root: a directory and a file.
        const outside = join(dest, `${name}.outside`);
        mkdirSync(outside, { recursive: true });
        for (let k = 0; k < 5; k += 1)
            writeFileSync(join(outside, `note-${k}.md`), `// file linked-notes/note-${k}.md rev 0\n// marker zq7OUTSIDEn${k}q\nA note kept outside the project's root. ${filler(900 + k, 200)}\n`);
        writeFileSync(join(outside, "OUTSIDE.md"), `# Outside\nmarker zq7OUTSIDEDOCq\n${filler(303, 2_000)}\n`);
        symlinkSync("../outside", join(root, "linked-notes"));
        symlinkSync("../outside/OUTSIDE.md", join(root, "LINKED.md"));
        touch = [...touch, ...Array.from({ length: 5 }, (_, k) => `linked-notes/note-${k}.md`)];
    }
    writeFileSync(join(dest, `${name}.touch.json`), JSON.stringify(touch));
    console.log(`${name}: ${total} files (${sources} sources, ${modules} under node_modules, ${output} under build), ${touch.length} on the session's list, ${Math.round(performance.now() - t0)} ms`);
}
for (const name of wanted.length > 0 ? wanted : ["r100", "r10k", "r100k", "r100kd"]) build(name);
